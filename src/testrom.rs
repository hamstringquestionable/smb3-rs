//! Test-ROM builder: assemble a playtest ROM from orthogonal, omposable knobs.
//!
//! This exists because playtesting needs ROMs that the randomizer proper would
//! never produce: a specific level parked on tile 1, a map with every lock
//! removed, a fortress reachable without clearing three levels first. Those
//! edits used to be a prose procedure re-derived by hand each time; here they
//! are code, driven by [`TestRomSpec`].
//!
//! The knobs are deliberately independent — what to place, what to walk
//! through, where to start, and whether the base map is vanilla or randomized
//! are four separate axes, so level testing, overworld testing, airship
//! testing, and lock testing are all combinations rather than named modes.

use crate::ips;
use crate::randomize::cosmetic::map_background::PALSET_MAPS;
use crate::randomize::levels::big_q_rooms;
use crate::randomize::overworld::node_catalog::{EntryView, NodeCatalog, level_name_key};
use crate::randomize::overworld::world_order::WORLD_INIT_OPERAND;
use crate::randomize::rom_data::{self, LevelEntry, level_index};
use crate::rom::Rom;
use crate::{Options, randomize_rom};

/// Bytes per map screen: 9 rows × 16 columns, stored screen-major.
const SCREEN_BYTES: usize = 144;

/// File-offset window covering PRG010–011 of the ROM.
///
/// Practice-patch records outside this window rewrite PRG006/PRG012 (enemy
/// data and the overworld map) and would clobber whatever the randomizer just
/// produced, so the movement patch is applied as a subset over this range only.
const MOVEMENT_RECORD_RANGE: (usize, usize) = (0x14010, 0x18010);

// Lock/gap classification and the path each restores to come from
// `rom_data::tiles` — see `is_lock`, `is_water_gap`, `path_for_gap_tile`. The
// inverse is lossy (a vertical path variant comes back as the plain vertical
// path), which for a test ROM is a cosmetic difference on a tile you are about
// to walk over.

// ---------------------------------------------------------------------------
// Seed requirements
// ---------------------------------------------------------------------------

/// A class of map tile a requirement can look for.
///
/// Deliberately a small named set plus a raw-byte escape hatch, rather than an
/// expression language — add a class when a test actually needs one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TileClass {
    Lock,
    Gap,
    Fortress,
    Level,
    Pipe,
    ToadHouse,
    Airship,
    Bowser,
    Raw(u8),
}

impl TileClass {
    fn parse(s: &str) -> Result<Self, String> {
        if let Some(hex) = s.strip_prefix("tile:") {
            let hex = hex.trim_start_matches("0x").trim_start_matches("0X");
            return u8::from_str_radix(hex, 16)
                .map(TileClass::Raw)
                .map_err(|_| format!("bad tile byte {s:?} (expected e.g. tile:0x54)"));
        }
        Ok(match s {
            "lock" => TileClass::Lock,
            "gap" => TileClass::Gap,
            "fortress" | "fort" => TileClass::Fortress,
            "level" => TileClass::Level,
            "pipe" => TileClass::Pipe,
            "toadhouse" => TileClass::ToadHouse,
            "airship" => TileClass::Airship,
            "bowser" => TileClass::Bowser,
            _ => {
                return Err(format!(
                    "unknown tile class {s:?} (lock, gap, fortress, level, pipe, \
                     toadhouse, airship, bowser, or tile:0xNN)"
                ));
            }
        })
    }

    fn matches(&self, tile: u8) -> bool {
        match self {
            TileClass::Lock => rom_data::is_lock(tile),
            TileClass::Gap => rom_data::is_water_gap(tile),
            TileClass::Fortress => rom_data::is_fortress(tile),
            TileClass::Level => rom_data::is_numbered_level(tile),
            TileClass::Pipe => tile == rom_data::TILE_PIPE,
            TileClass::ToadHouse => tile == rom_data::TILE_TOAD_HOUSE,
            TileClass::Airship => tile == rom_data::TILE_AIRSHIP,
            TileClass::Bowser => tile == rom_data::TILE_BOWSER,
            TileClass::Raw(b) => tile == *b,
        }
    }

    fn label(&self) -> String {
        match self {
            TileClass::Lock => "lock".into(),
            TileClass::Gap => "gap".into(),
            TileClass::Fortress => "fortress".into(),
            TileClass::Level => "level".into(),
            TileClass::Pipe => "pipe".into(),
            TileClass::ToadHouse => "toad house".into(),
            TileClass::Airship => "airship".into(),
            TileClass::Bowser => "bowser".into(),
            TileClass::Raw(b) => format!("tile {b:#04X}"),
        }
    }
}

/// "at least `min_count` of `what` in world `world_idx`, optionally restricted
/// to one screen." Parsed from `lock@w8:s2>=2`.
pub struct Requirement {
    what: TileClass,
    world_idx: usize,
    /// `None` matches anywhere in the world.
    screen: Option<usize>,
    min_count: usize,
}

impl Requirement {
    /// Parse `<class>@w<N>[:s<M>][>=<K>]`, e.g. `lock@w8:s2` or `fort@w3>=2`.
    pub fn parse(spec: &str) -> Result<Self, String> {
        let bad = || {
            format!("bad --require {spec:?} (expected e.g. lock@w8:s2, fort@w3>=2, tile:0x54@w8)")
        };

        let (head, min_count) = match spec.split_once(">=") {
            Some((h, n)) => (h, n.trim().parse::<usize>().map_err(|_| bad())?),
            None => (spec, 1),
        };
        if min_count == 0 {
            return Err("--require count must be at least 1".to_string());
        }

        let (what, loc) = head.rsplit_once('@').ok_or_else(bad)?;
        let what = TileClass::parse(what.trim())?;

        let (world, screen) = match loc.split_once(':') {
            Some((w, s)) => (w, Some(s)),
            None => (loc, None),
        };

        let world_num: usize =
            world.trim().trim_start_matches(['w', 'W']).parse().map_err(|_| bad())?;
        if !(1..=8).contains(&world_num) {
            return Err(format!("world must be 1-8 in --require {spec:?}"));
        }
        let world_idx = world_num - 1;

        let screen = match screen {
            Some(s) => {
                let n: usize =
                    s.trim().trim_start_matches(['s', 'S']).parse().map_err(|_| bad())?;
                let screens = rom_data::MAP_TILE_GRIDS[world_idx].screens;
                if n >= screens {
                    return Err(format!(
                        "W{world_num} has {screens} screen(s) (0-{}), got s{n}",
                        screens - 1
                    ));
                }
                Some(n)
            }
            None => None,
        };

        Ok(Requirement { what, world_idx, screen, min_count })
    }

    /// Positions in the target ROM matching this requirement.
    fn find(&self, rom: &Rom) -> Vec<(usize, usize)> {
        let grid = rom_data::read_tile_grid(rom, self.world_idx);
        let (lo, hi) = match self.screen {
            Some(s) => (s * 16, s * 16 + 16),
            None => (0, grid.cols),
        };
        (0..grid.rows())
            .flat_map(|r| (lo..hi.min(grid.cols)).map(move |c| (r, c)))
            .filter(|&(r, c)| self.what.matches(grid.get(r, c)))
            .collect()
    }

    /// One-line English rendering, for progress and error messages.
    pub fn describe(&self) -> String {
        let where_ = match self.screen {
            Some(s) => format!("W{} screen {s}", self.world_idx + 1),
            None => format!("W{}", self.world_idx + 1),
        };
        if self.min_count == 1 {
            format!("a {} on {where_}", self.what.label())
        } else {
            format!("{}× {} on {where_}", self.min_count, self.what.label())
        }
    }
}

/// Outcome of a seed search.
pub struct SeedHit {
    pub seed: u64,
    pub tried: usize,
    /// Human-readable account of what matched, and a census of the target area
    /// so the match can be eyeballed rather than trusted.
    pub report: Vec<String>,
}

/// Find the lowest seed at or after `from` whose randomized output satisfies
/// `req`, trying at most `limit` seeds.
///
/// Rejection sampling on purpose: biasing the builder to *place* the feature
/// would produce a map the randomizer never generates, which is worthless for
/// verifying a fix. This keeps the real distribution and just skips seeds that
/// don't happen to exercise the thing under test.
///
/// Runs entirely in memory — only the winning seed is ever written to disk.
pub fn search_seed(
    vanilla: &[u8],
    options: &Options,
    req: &Requirement,
    from: u64,
    limit: usize,
) -> Result<Option<SeedHit>, String> {
    for i in 0..limit {
        let seed = from.wrapping_add(i as u64);
        let rom = randomize_rom(vanilla, seed, options, None)?;
        let hits = req.find(&rom);
        if hits.len() >= req.min_count {
            let mut report =
                vec![format!("seed {seed}: {} — {} match(es)", req.describe(), hits.len())];
            for (r, c) in &hits {
                report.push(format!("  {} at W{} ({r},{c})", req.what.label(), req.world_idx + 1));
            }
            report.extend(census(&rom, req));
            return Ok(Some(SeedHit { seed, tried: i + 1, report }));
        }
    }
    Ok(None)
}

/// Count the notable tiles in the requirement's target area.
///
/// A predicate can pass while the ROM still fails to test what you meant — a
/// lock with no fortress beside it is broken by a hammer, not by a fortress
/// clear, which is a different code path. Printing the surroundings makes the
/// match checkable instead of trusted.
fn census(rom: &Rom, req: &Requirement) -> Vec<String> {
    let classes =
        [TileClass::Fortress, TileClass::Lock, TileClass::Gap, TileClass::Level, TileClass::Pipe];
    let counts: Vec<String> = classes
        .iter()
        .map(|c| {
            let probe = Requirement {
                what: *c,
                min_count: 1,
                screen: req.screen,
                world_idx: req.world_idx,
            };
            (c, probe.find(rom).len())
        })
        .filter(|(_, n)| *n > 0)
        .map(|(c, n)| format!("{} {}", n, c.label()))
        .collect();

    let where_ = match req.screen {
        Some(s) => format!("W{} screen {s}", req.world_idx + 1),
        None => format!("W{}", req.world_idx + 1),
    };
    vec![
        format!("  {where_} contains: {}", counts.join(", ")),
        "  (eyeball it: tools/map_viz.py <rom.nes> --world N)".to_string(),
    ]
}

/// Where the map and level layout come from before test edits are applied.
pub enum Base {
    /// Untouched vanilla ROM. The right base for testing a level's contents.
    Vanilla,
    /// Randomizer output. The right base for testing the overworld itself.
    Randomized { seed: u64, options: Box<Options> },
}

/// One `--powerup-key` request: the level at this cell unlocks this power-up.
#[derive(Clone, Debug)]
pub struct PowerUpKey {
    /// The power-up, as `testrom` spells it: mushroom, flower, leaf, star,
    /// tanooki, frog or hammer.
    pub item: String,
    /// 1-based world.
    pub world: u8,
    /// Map grid `(row, col)`.
    pub cell: (usize, usize),
}

/// One `--place` request: a level name and where to park it.
pub struct Placement {
    /// Level name as the catalog spells it, e.g. `6F1`, `8B`, `7A`, `1-4`.
    pub level: String,
    /// Target numbered tile (1-based). `None` means "next free slot".
    pub slot: Option<u8>,
    /// Show the level under a different tileset. `None` places it as it is.
    pub reskin: Option<Reskin>,
}

/// A tileset override on a placement, for seeing what a layout looks like in
/// graphics it was not authored for.
///
/// Two forms because a tileset is not just a skin: `PAGE_A000_BY_TILESET`
/// picks the bank the layout pointer is resolved in, so changing the byte
/// alone only keeps pointing at the same layout when both tilesets share a
/// bank (5/11/13, 4/12, 6/7/8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reskin {
    /// Change the entry's tileset byte and nothing else. Refused across banks,
    /// where the pointer would land on unrelated data.
    Raw(u8),
    /// Copy the layout into filler in the target tileset's bank and point its
    /// header at that tileset's usual graphics page and palette.
    Copy(u8),
}

/// Longest layout `Reskin::Copy` will move. The end is found by scanning for
/// the `$FF` terminator, which is only trustworthy on a short layout: a long
/// one can carry `$FF` as a generator parameter. Every bro arena is under 50.
const RESKIN_MAX_LEN: usize = 64;

/// `(Level_BG_Page1_2, tile palette)` a vanilla level of each tileset usually
/// carries in its header, indexed by tileset. The page is the tileset number
/// except for hills (19, the alternate hills page every tileset-3 level uses)
/// and underground (3, shared with hills).
const RESKIN_HEADER: [(u8, u8); 15] = [
    (0, 0),
    (1, 2),
    (2, 4),
    (19, 0),
    (4, 0),
    (5, 0),
    (6, 0),
    (7, 0),
    (8, 0),
    (9, 0),
    (10, 6),
    (11, 0),
    (12, 0),
    (13, 0),
    (3, 4),
];

/// One enemy slot overwritten by hand, for "what does object X actually do in
/// room Y" experiments the randomizer's pools would never produce.
///
/// Addressed by the room's enemy pointer rather than a file offset, so the
/// arithmetic stays in `rom_data::enemy_ptr_to_file_offset` instead of being
/// re-derived by whoever is running the test.
pub struct EnemyOverride {
    /// CPU enemy pointer of the segment, e.g. `0xDA0F` for the Coin Ship fight.
    pub enemy_ptr: u16,
    /// 0-based entry within the segment, past the leading page byte.
    pub slot: usize,
    /// Object ID to write.
    pub id: u8,
    /// Replacement `(column, row)`, or `None` to leave the slot where it is.
    pub pos: Option<(u8, u8)>,
}

/// Bytes written over part of a level's layout, for trying a different set of
/// generator commands in a room before committing to a patch.
///
/// Addressed by level name and an offset into its layout (header included),
/// so the bank arithmetic stays in `rom_data::layout_file_offset`.
pub struct LayoutOverride {
    /// Level name as the catalog spells it.
    pub level: String,
    /// Byte offset from the start of the layout; the 9-byte header is 0..9.
    pub offset: usize,
    pub bytes: Vec<u8>,
}

/// A full description of the test ROM to build.
pub struct TestRomSpec {
    pub base: Base,
    /// Levels to park on numbered tiles of the starting world.
    pub placements: Vec<Placement>,
    /// Replace *every* numbered level in the starting world with this one.
    pub place_all: Option<String>,
    /// Starting world, 1-based. `None` leaves the ROM's own starting world.
    pub world: Option<u8>,
    /// Whole IPS patches to apply to the base, in order, before any test edits,
    /// as `(label, bytes)`. The label names the patch in the write log and in
    /// collision reports — pass the filename.
    ///
    /// Test edits deliberately land *after* these, so `--place`/`--keep-locks`
    /// win over anything a patch writes to the same bytes. Use this for the
    /// full practice ROM (level select + warp whistles) or any patch in
    /// `patches/`; `movement_patch` is the narrow subset instead.
    pub extra_patches: Vec<(String, Vec<u8>)>,
    /// Apply the always-on gameplay patches to a vanilla base.
    ///
    /// `--place` builds on vanilla, which does *not* contain the patches
    /// `randomize_rom` applies unconditionally — so playtesting one of them on
    /// a vanilla-base test ROM silently tests vanilla instead. The old
    /// workaround was a randomized base plus an all-off flag key, but that
    /// brings the overworld builder with it, which both fights the open-movement
    /// patch for free space and can leave a fortress in the way.
    ///
    /// This applies the self-contained always-on patches directly, so a vanilla
    /// base keeps full open movement and the vanilla map.
    pub always_on_patches: bool,
    /// Keep `extra_patches` from touching the 8 overworld map grids.
    ///
    /// The full practice patch rewrites the maps (49 of its records land in
    /// the grid region) and removes lock tiles along the way, which destroys
    /// any test that needs a lock. This snapshots the grids before patching
    /// and restores them after, so the patch's code changes land but its map
    /// does not — for a randomized base that also protects the built map,
    /// which is the hazard that made the old procedure apply only a subset.
    pub protect_map: bool,
    /// Practice-patch bytes supplying open map movement (walk over level,
    /// fortress and lock tiles without entering or clearing them).
    pub movement_patch: Option<Vec<u8>>,
    /// Apply the movement records that don't clash with randomizer patches
    /// instead of refusing outright. Yields *partial* open movement.
    pub walk_skip_conflicts: bool,
    /// Replace lock tiles with walkable path.
    pub remove_locks: bool,
    /// Replace water-gap tiles with bridges.
    pub remove_gaps: bool,
    /// Item IDs to start with, up to 3 (the trampoline's slot count).
    pub starting_items: Vec<u8>,
    /// Starting lives. Only written when `starting_items` is non-empty, since
    /// the two share one trampoline.
    pub starting_lives: u8,
    /// Gate the canoe on the Anchor: boats park out of reach, and only an
    /// anchor used from the inventory while standing on a dock calls one over.
    /// Pair with `--starting-items anchor` to test the unlock; without it the
    /// wall is what gets tested.
    pub canoe_gate: bool,
    /// Move a Wandom seed's reveal trigger to this cell, as `(world, (row,
    /// col))` with a 1-based world: beating the level there reveals K instead
    /// of the obelisk's. The obelisk tile stays where the seed drew it.
    /// Needs a `--flags` base with Wands To Enter on `?`.
    pub obelisk_at: Option<(u8, (usize, usize))>,
    /// The same for the world-number obelisk: beating the level at this cell
    /// reveals the world numbers. Needs a `--flags` base with hidden worlds on.
    pub world_obelisk_at: Option<(u8, (usize, usize))>,
    /// Install the power-up gate: blocks pay a coin until their power-up is
    /// unlocked. Needs a `--flags` base with World Maze on, whose new-game
    /// signal clears the unlock bits.
    pub powerup_gates: bool,
    /// Key levels: beating the level at each one's cell unlocks its power-up.
    /// Needs `powerup_gates`.
    pub powerup_keys: Vec<PowerUpKey>,
    /// Let the Hammer item break fortress lock tiles on the map.
    pub hammer_breaks_locks: bool,
    /// Let the Hammer item break water-gap (bridge) tiles on the map.
    pub hammer_breaks_bridges: bool,
    /// Let Mario stomp swimming water enemies from dry land.
    pub water_stomp: bool,
    /// Random Power Up locations, dealt from this seed.
    pub powerup_locations: Option<u64>,
    /// Boom-Boom Room platforms, dealt from this seed.
    pub boom_boom_room: Option<u64>,
    /// 3-9 as a Frog gate: the downward current at its exit pipe
    /// (`levels::frog_gate`). For a vanilla base; a randomized base with
    /// Power-up Gates on already has it.
    pub frog_gate: bool,
    /// **World-maze POC.** Keep every world's map progress across transitions
    /// — pack the world being left, expand the one being entered — instead of
    /// wiping `Map_Completions`. Beat a level, leave the world by any route the
    /// game offers, come back: it should still be beaten. Use `--telepad` to
    /// have a way of leaving. See `randomize::maze::world_persist`.
    pub world_persist: bool,
    /// **World-maze POC.** Telepads, as `(world A, world B)` pairs, both
    /// 1-based. A pad in each world; stepping on one teleports straight to the
    /// other with no transit room. Uses the world's first spade panel as the
    /// pad tile, so it spends no pipe and no destination-table slot.
    pub telepads: Vec<(u8, u8)>,
    /// Put bro encounters on the 10-second clock (`bro_battle_timer`).
    pub bro_battle_timer: bool,
    /// Include the 9 unreferenced beta stages as placeable names.
    pub include_beta: bool,
    /// Repoint every Big [?] Block bonus area at "Unused Level 5" (the
    /// unreferenced eight-room test level) and land 5-2's bonus pipe in the
    /// room on this screen, 0-7. `None` leaves the vanilla areas alone.
    pub big_q_unused5: Option<u8>,
    /// BG palette index (0-7) to write into Unused Level 5's header. Its
    /// vanilla 6 is the placeholder palette — monochrome. Only read when
    /// `big_q_unused5` is set.
    pub big_q_palette: Option<u8>,
    /// Override the arrival for `big_q_unused5` as `(col, Y-start index)`.
    /// Y indices are into `LevelJct_YLHStarts`: 0 = row 0, 4 = row 15,
    /// 5 = row 20, 6 = row 23.
    pub big_q_aim: Option<(u8, u8)>,
    /// Turn screen 2's two coins into note blocks at these `(row, col)`
    /// positions. Only read when `big_q_unused5` is set.
    pub big_q_notes: Option<[(u8, u8); 2]>,
    /// Enemy slots to overwrite outright. Applied last, so they win over the
    /// randomizer's own choices on a `--randomize` base.
    pub set_enemies: Vec<EnemyOverride>,
    /// Layout bytes overwritten by hand, applied with the enemy overrides.
    pub set_layouts: Vec<LayoutOverride>,
    /// World-map colours to overwrite, as `(page, index, colour)`: palette
    /// page 0-3 (the tile byte's top two bits), colour index 0-3 within it,
    /// and the NES colour to put there. Written into all eight BG rows of
    /// `PalSet_Maps`, so every world shows it. A probe for what a map colour
    /// slot paints.
    pub map_colors: Vec<(u8, u8, u8)>,
}

/// Result of a build: the ROM bytes plus a human-readable account of what was
/// changed, so the caller can report it without re-deriving anything.
#[derive(Debug)]
pub struct TestRom {
    pub bytes: Vec<u8>,
    pub report: Vec<String>,
}

/// Catalog of the vanilla ROM, used to resolve source level names.
///
/// Always built from vanilla even when the base is randomized: `--place 6F1`
/// means "the level that is 6F1 in the original game", regardless of where the
/// randomizer has since moved it.
fn source_catalog(vanilla: &[u8], include_beta: bool) -> Result<Vec<EntryView>, String> {
    let rom = Rom::from_bytes_lax(vanilla, true).map_err(|e| e.to_string())?;
    Ok(NodeCatalog::build(&rom, include_beta).entry_views())
}

/// Resolve a level name to the data that travels with it when placed.
///
/// `UNLISTED_LEVELS` is checked first: those levels have no pointer table entry
/// for the catalog to have classified, so they can only be resolved by name.
///
/// A `/N` suffix names area `N` of the level instead (`5-7/1` is 5-7's
/// sub-area), numbered as `rominfo --level` prints them. The area is traced
/// in vanilla and placed as an entry of its own, so a sub-area normally
/// reached through a pipe can be walked into from the map.
fn resolve(vanilla: &[u8], catalog: &[EntryView], name: &str) -> Result<LevelEntry, String> {
    let Some((base, area)) = name.split_once('/') else {
        return resolve_level(catalog, name);
    };
    let entry = resolve_level(catalog, base)?;
    let n: usize = area.trim().parse().map_err(|_| format!("bad area number in {name:?}"))?;
    let rom = Rom::from_bytes_lax(vanilla, true).map_err(|e| e.to_string())?;
    let (areas, _) = level_index::trace(&rom, &entry)
        .map_err(|dead| format!("{base} does not lead to a level area: {dead:?}"))?;
    let a =
        areas.get(n).ok_or_else(|| format!("{base} has {} area(s); no area {n}", areas.len()))?;
    let [lay_lo, lay_hi] = a.layout_ptr.to_le_bytes();
    let [obj_lo, obj_hi] = a.objects_ptr.to_le_bytes();
    Ok(LevelEntry { tileset: a.tileset, obj_lo, obj_hi, lay_lo, lay_hi })
}

fn resolve_level(catalog: &[EntryView], name: &str) -> Result<LevelEntry, String> {
    let want = level_name_key(name);
    if let Some((_, entry)) =
        rom_data::UNLISTED_LEVELS.iter().find(|(n, _)| level_name_key(n) == want)
    {
        return Ok(entry.clone());
    }
    let hit = catalog
        .iter()
        .find(|e| level_name_key(&e.name) == want)
        .ok_or_else(|| format!("unknown level {name:?} (try --list)"))?;

    hit.level_entry
        .clone()
        .ok_or_else(|| format!("{name:?} is a {} and has no level data to place", hit.kind_label))
}

/// Apply a [`Reskin`] to an entry about to be placed, returning the entry to
/// write and a report line.
///
/// `used` tracks bytes already carved from each filler gap (keyed by the gap's
/// file offset), so several copies into one bank sit end to end.
fn reskin_entry(
    rom: &mut Rom,
    entry: &LevelEntry,
    reskin: Reskin,
    used: &mut std::collections::HashMap<usize, usize>,
) -> Result<(LevelEntry, String), String> {
    let (Reskin::Raw(ts) | Reskin::Copy(ts)) = reskin;
    if !(1..RESKIN_HEADER.len()).contains(&(ts as usize)) {
        return Err(format!("tileset {ts} is not a level tileset (expected 1-14)"));
    }
    let src_bank = rom_data::PAGE_A000_BY_TILESET[entry.tileset as usize];
    let bank = rom_data::PAGE_A000_BY_TILESET[ts as usize];
    let mut out = entry.clone();
    out.tileset = ts;

    if let Reskin::Raw(_) = reskin {
        if bank != src_bank {
            return Err(format!(
                "tileset {} lives in PRG{src_bank:03} and tileset {ts} in PRG{bank:03}; a raw \
                 swap needs both in one bank — use @ts{ts} to copy the layout across",
                entry.tileset
            ));
        }
        return Ok((out, format!("tileset {} -> {ts}, layout untouched", entry.tileset)));
    }

    let lay = (entry.lay_hi as u16) << 8 | entry.lay_lo as u16;
    let src = rom_data::layout_file_offset(lay, entry.tileset)
        .ok_or_else(|| format!("layout ${lay:04X} is not level data"))?;
    let body = (9..RESKIN_MAX_LEN)
        .find(|&i| rom.read_byte(src + i) == 0xFF)
        .ok_or_else(|| format!("layout ${lay:04X} is longer than {RESKIN_MAX_LEN} bytes"))?;
    let mut bytes: Vec<u8> = (0..=body).map(|i| rom.read_byte(src + i)).collect();

    let (bg_page, palette) = RESKIN_HEADER[ts as usize];
    bytes[5] = (bytes[5] & !0x07) | palette;
    bytes[6] = (bytes[6] & 0xF0) | ts;
    bytes[7] = (bytes[7] & 0xE0) | bg_page;

    let gaps = &rom_data::free_space_map(rom)[bank].gaps;
    let dest = gaps
        .iter()
        .find_map(|g| {
            let taken = used.entry(g.offset).or_insert(0);
            (g.len - *taken >= bytes.len()).then(|| {
                let at = g.offset + *taken;
                *taken += bytes.len();
                at
            })
        })
        .ok_or_else(|| format!("PRG{bank:03} has no {}-byte filler run left", bytes.len()))?;
    rom.write_range(dest, &bytes);

    let cpu = rom_data::prg_bank_file_to_cpu(bank, dest);
    out.lay_lo = cpu as u8;
    out.lay_hi = (cpu >> 8) as u8;
    Ok((
        out,
        format!(
            "tileset {} -> {ts}, {} bytes copied to PRG{bank:03} ${cpu:04X}",
            entry.tileset,
            bytes.len()
        ),
    ))
}

/// Numbered-level slots in a world, ordered by level number.
///
/// Read from the *target* ROM so this works on a randomized base, where the
/// numbered tiles no longer sit where vanilla put them.
fn numbered_slots(rom: &Rom, world_idx: usize, include_beta: bool) -> Vec<(u8, usize)> {
    let mut slots: Vec<(u8, usize)> = NodeCatalog::build(rom, include_beta)
        .entry_views()
        .into_iter()
        .filter(|e| {
            e.world_idx == world_idx && e.is_numbered_level && rom_data::is_numbered_level(e.tile)
        })
        .map(|e| (e.tile - 2, e.entry_idx))
        .collect();
    slots.sort_unstable();
    slots.dedup_by_key(|(num, _)| *num);
    slots
}

/// Where to put the player in each of Unused Level 5's eight rooms, as
/// `(column, Y-start index)`.
///
/// Six of the rooms hang a ceiling pipe over the block room; the arrival aims
/// at that pipe's column and at a Y index *inside* the pipe, so the player
/// falls out of its mouth the way vanilla does — 5-2's own `$73` puts the
/// player at row 0 in BigQ5's screen 3, which is inside that room's pipe.
/// Rooms 6 and 7 have no ceiling pipe at all (their only pipe is the floor one
/// you leave by), so those two land beside it instead.
///
/// Pipe positions come from the level's own layout, decoded with the fortress
/// tileset's command sizes; the Y index is into `LevelJct_YLHStarts` (PRG026):
/// 0 = row 0, 4 = row 15, 5 = row 20, 6 = row 23.
const UNUSED5_ARRIVALS: [(u8, u8); 8] = [
    (2, 0), // screen 0: ceiling pipe col 2, rows 0-1
    (1, 4), // screen 1: ceiling pipe col 1, rows 12-16
    (2, 0), // screen 2: ceiling pipe col 2, rows 0-1. Drifting right at rows
    //           8-9 reaches the block directly; ride the shaft to the floor
    //           instead and the note blocks are the way back up.
    (1, 5), // screen 3: ceiling pipe col 1, rows 16-21
    (2, 5), // screen 4: ceiling pipe col 2, rows 16-21
    (7, 0), // screen 5: ceiling pipe col 7, rows 0-2
    // No ceiling pipe on these two, so there is no mouth to drop out of and
    // the aim was found by playtesting (2026-08-28). Both were originally Y
    // index 6 — row 23, the floor pipe's own row — which put the player inside
    // the pipe on screen 6 and past the end of the floor on screen 7.
    (3, 5), // screen 6: col 3 row 20, beside the floor pipe at col 1
    (2, 3), // screen 7: col 2 row 11, falling into the floor pipe
];

/// Three-byte commands in Unused Level 5 we can overwrite with a return
/// junction, as `(file offset, the bytes that must be there, screen)`.
///
/// The level has no group-7 commands of its own, and its layout stream is
/// byte-tight — it terminates at 0x2B889 and World 8's fortress layout starts
/// at 0x2B88A — so a return junction has to *replace* a command rather than
/// extend the stream. Both of these are a single `Coin` generator (fortress
/// generator 22), the cheapest thing in the level to lose, and the caller picks
/// one that is not in the room being tested so the room itself is untouched.
///
/// The second spare is one of screen 4's ten decorative coins rather than one of
/// screen 2's two, because a randomized ROM spends screen 2's pair on note
/// blocks — see `big_q_rooms::write_screen2_notes`.
const UNUSED5_SPARE_COMMANDS: [(usize, [u8; 3], u8); 2] =
    [(0x2B78D, [0x2C, 0x03, 0x80], 0), (0x2B813, [0x27, 0x4C, 0x80], 4)];

/// The positions `--bigq-notes` uses when given none — what a randomized ROM
/// ships, so a bare `--bigq-notes` reproduces the real thing rather than a
/// testrom-only variant.
pub fn unused5_screen2_notes() -> [(u8, u8); 2] {
    big_q_rooms::screen2_notes()
}

/// Retype screen 2's two coins as note blocks and move them to `at`.
///
/// The write itself is `big_q_rooms`, which is what a randomized ROM runs; this
/// only adds the base check and the range check, because a test ROM is built
/// from whatever base the caller passed and should say so rather than corrupt
/// a stream it did not recognise.
fn big_q_screen2_notes(rom: &mut Rom, at: [(u8, u8); 2]) -> Result<Vec<String>, String> {
    for (off, expect) in big_q_rooms::screen2_coins() {
        if rom.read_range(off, 3) != expect {
            return Err(format!(
                "0x{off:05X} is not the expected Coin command {expect:02X?} — \
                 Unused Level 5's layout is not vanilla here"
            ));
        }
    }
    for (row, col) in at {
        if row > 26 || col > 15 {
            return Err(format!("--bigq-notes: row is 0-26, column 0-15, got {row},{col}"));
        }
    }
    big_q_rooms::place_screen2_notes(rom, at);
    Ok(vec![format!(
        "  screen 2: coins -> note blocks at (row, col) {at:?}; block is at row 10, col 10"
    )])
}

/// Repoint every Big [?] Block bonus area at "Unused Level 5", aim 5-2's bonus
/// pipe at one of its eight rooms, and give that room a return junction.
///
/// Three things have to line up for a Big [?] pipe to open a room and bring the
/// player home again:
///
/// 1. **Which area** — `LevelJct_BigQuestionBlock` loads the layout/objects
///    pointers and the tileset from three 8-entry tables indexed by room
///    number. Every entry is rewritten here rather than just the one 5-2 uses,
///    so *any* Big [?] pipe in the game reaches this level no matter which
///    world its host ended up in. That also sidesteps vanilla's `LDY World_Num`
///    selection, which a vanilla-base test ROM still has.
/// 2. **Where inside it** — the arrival comes from the *source* level's own
///    junction command: byte2 is `(col << 4) | screen`, byte1 is
///    `(Y-start index << 4) | pipe-exit dir`. See `UNUSED5_ARRIVALS`.
/// 3. **Where it returns to** — supplied by the *bonus area*, not the host: on
///    the way out the engine reads `Level_JctXLHStart[Player_XHi]` with the
///    player's screen *in the bonus room*. This level defines no group-7
///    commands, so without this write the slot holds whatever the host left
///    there — for room 0 that is 5-2's own front door, whose byte1 bit 7 is the
///    "destination is vertical" flag, which renders the horizontal lobby as a
///    vertical level. The return bytes are copied from BigQ5's slot-3 command,
///    which is vanilla's own answer for 5-2.
///
/// The pipe the player leaves by needs no edit: `Player_DoSpecialTiles` (PRG008
/// $BCC4) ANDs the pipe-tile index with 1 while `LevelJctBQ_Flag` is set, which
/// collapses all four pipe-1/pipe-2 end tiles ($AD-$B0) onto the Big [?]
/// junction type. Loaded normally these same pipes exit to the world map, which
/// is what TCRF describes.
fn big_q_unused5(
    rom: &mut Rom,
    screen: u8,
    palette: Option<u8>,
    aim: Option<(u8, u8)>,
) -> Result<Vec<String>, String> {
    // Read the rooms out of the level's own object stream rather than
    // hardcoding them: entries are [id, (screen << 4) | col, row].
    let seg = rom_data::enemy_ptr_to_file_offset(rom_data::UNUSED5_OBJECT_PTR);
    let mut rooms: Vec<(u8, u8, u8, u8)> = Vec::new();
    let mut off = seg + 1; // skip the segment's page byte
    while rom.read_byte(off) != 0xFF {
        let (id, pos, row) = (rom.read_byte(off), rom.read_byte(off + 1), rom.read_byte(off + 2));
        rooms.push((pos >> 4, pos & 0x0F, row, id));
        off += 3;
    }

    let &(scr, block_col, block_row, id) =
        rooms.iter().find(|(s, ..)| *s == screen).ok_or_else(|| {
            format!(
                "Unused Level 5 has no Big [?] room on screen {screen} (rooms: {})",
                rooms.iter().map(|(s, ..)| s.to_string()).collect::<Vec<_>>().join(", ")
            )
        })?;
    // `aim` overrides the table so a bad landing can be re-aimed without a
    // rebuild-edit-rebuild loop. Screens 6 and 7 have no ceiling pipe and their
    // table entries drop the player through the floor, so finding a spot that
    // works means trying several — see docs/big_q_rooms_design.md.
    let (col, y_idx) = aim.unwrap_or(UNUSED5_ARRIVALS[scr as usize]);

    for room in 0..rom_data::BIG_Q_AREA_COUNT {
        rom.write_range(
            rom_data::BIG_Q_AREA_LAYOUTS + room * 2,
            &rom_data::UNUSED5_LAYOUT_PTR.to_le_bytes(),
        );
        rom.write_range(
            rom_data::BIG_Q_AREA_OBJECTS + room * 2,
            &rom_data::UNUSED5_OBJECT_PTR.to_le_bytes(),
        );
        rom.write_byte(rom_data::BIG_Q_AREA_TILESETS + room, rom_data::UNUSED5_TILESET);
    }

    // Outbound: keep 5-2's own pipe-exit direction in byte1's low nibble and
    // its slot nibble in byte0 — the slot names 5-2's pipe screen, which is a
    // property of 5-2 and not of the destination.
    let dir = rom.read_byte(rom_data::W52_BIG_Q_JUNCTION + 1) & 0x0F;
    let (now1, now2) = ((y_idx << 4) | dir, (col << 4) | scr);
    rom.write_byte(rom_data::W52_BIG_Q_JUNCTION + 1, now1);
    rom.write_byte(rom_data::W52_BIG_Q_JUNCTION + 2, now2);

    // Inbound: a group-7 command in this room's own slot, carrying vanilla's
    // return position for 5-2.
    let &(victim, expect, victim_scr) = UNUSED5_SPARE_COMMANDS
        .iter()
        .find(|(_, _, s)| *s != scr)
        .expect("two spare commands on different screens");
    if rom.read_range(victim, 3) != expect {
        return Err(format!(
            "0x{victim:05X} is not the expected Coin command {expect:02X?} — \
             Unused Level 5's layout is not vanilla here"
        ));
    }
    let ret = [
        0xE0 | scr,
        rom.read_byte(rom_data::BIGQ5_SLOT3_JUNCTION + 1),
        rom.read_byte(rom_data::BIGQ5_SLOT3_JUNCTION + 2),
    ];
    rom.write_range(victim, &ret);

    // The header's BG palette index. Vanilla 6 is the placeholder palette every
    // unused fortress-tileset level carries, which draws the rooms in black and
    // white; the loader re-reads palettes from the target header on a junction,
    // so one byte here recolours the whole area.
    let mut pal_note = Some(format!(
        "  BG palette: left at the level's own {} — the placeholder index, black and white",
        rom_data::UNUSED5_VANILLA_BGPAL
    ));
    if let Some(pal) = palette {
        if pal > 7 {
            return Err(format!("BG palette index {pal} is out of range (0-7)"));
        }
        let hdr = rom_data::prg_bank_cpu_to_file(
            rom_data::UNUSED5_LAYOUT_BANK,
            rom_data::UNUSED5_LAYOUT_PTR,
        ) + 5;
        let was = rom.read_byte(hdr);
        rom.write_byte(hdr, (was & !0x07) | pal);
        pal_note = Some(format!(
            "  BG palette: {} -> {pal} (header byte5 {was:#04X} -> {:#04X})",
            was & 0x07,
            (was & !0x07) | pal
        ));
    }

    let mut report = vec![
        format!(
            "big [?] rooms: all {} areas -> Unused Level 5 (layout ${:04X}, objects ${:04X}, tileset {})",
            rom_data::BIG_Q_AREA_COUNT,
            rom_data::UNUSED5_LAYOUT_PTR,
            rom_data::UNUSED5_OBJECT_PTR,
            rom_data::UNUSED5_TILESET
        ),
        format!(
            "  5-2's bonus pipe -> {now1:#04X} {now2:#04X}: room {scr}, arrive col {col} / \
             Y index {y_idx} (block {id:#04X} at col {block_col}, row {block_row})"
        ),
        format!(
            "  return junction {:02X?} written over the Coin at 0x{victim:05X} (screen \
             {victim_scr}); copied from BigQ5 slot 3",
            ret
        ),
    ];
    report.extend(pal_note);
    Ok(report)
}

/// Rewrite lock and/or water-gap tiles across all 8 world maps.
fn open_map(rom: &mut Rom, remove_locks: bool, remove_gaps: bool) -> usize {
    let mut swaps: Vec<(u8, u8)> = Vec::new();
    for tile in 0u8..=0xFF {
        let wanted = (remove_locks && rom_data::is_lock(tile))
            || (remove_gaps && rom_data::is_water_gap(tile));
        if let Some(path) = rom_data::path_for_gap_tile(tile).filter(|_| wanted) {
            swaps.push((tile, path));
        }
    }
    if swaps.is_empty() {
        return 0;
    }

    let mut changed = 0;
    for world_idx in 0..8 {
        let grid = rom_data::read_tile_grid(rom, world_idx);
        for row in 0..grid.rows() {
            for col in 0..grid.cols {
                let tile = grid.get(row, col);
                if let Some(&(_, path)) = swaps.iter().find(|(lock, _)| *lock == tile) {
                    // Grids are stored screen-major (144 bytes per screen), so
                    // the offset is not `base + row * columns + col`.
                    rom.write_byte(rom_data::map_tile_offset(world_idx, row, col), path);
                    changed += 1;
                }
            }
        }
    }
    changed
}

/// Records in `patch` that would land on bytes the randomizer has already
/// written — i.e. free space our own 6502 patches are using.
///
/// The free-space map in `rom_data` describes *vanilla*. Once a randomizer
/// pass has claimed a region, an outside IPS applied on top silently shreds
/// it: the practice patch's movement records overlap `fx_screen_check` by 19
/// bytes, which corrupts the cross-screen lock routine on any randomized ROM.
/// Ordering can't fix it — the two genuinely want the same bytes — so the only
/// honest options are to refuse or to drop the patch.
fn collisions(
    rom: &Rom,
    patch: &[u8],
    range: Option<(usize, usize)>,
) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    for rec in ips::parse_ips_records(patch)? {
        if range.is_some_and(|(lo, hi)| !(lo..hi).contains(&rec.offset)) {
            continue;
        }
        let end = rec.offset + rec.payload.len();
        for w in rom.writes_in_range(rec.offset, end) {
            let desc = format!("0x{:05X}..0x{end:05X} overlaps `{}`", rec.offset, w.tag);
            if !found.contains(&desc) {
                found.push(desc);
            }
        }
    }
    Ok(found)
}

/// Apply only the map-movement records of a practice patch.
///
/// With `skip_conflicts`, records landing on randomizer-owned bytes are
/// dropped instead of shredding them. Returns the skipped count so the caller
/// can say so out loud — a silently degraded movement patch is its own trap.
fn apply_movement(
    rom: &mut Rom,
    patch: &[u8],
    skip_conflicts: bool,
) -> Result<(usize, usize, usize), String> {
    let (start, end) = MOVEMENT_RECORD_RANGE;
    let rom_len = rom.output_bytes().len();

    let mut applied = 0;
    let mut written = 0;
    let mut skipped = 0;
    for rec in ips::parse_ips_records(patch)? {
        if !(start..end).contains(&rec.offset) {
            continue;
        }
        if skip_conflicts
            && !rom.writes_in_range(rec.offset, rec.offset + rec.payload.len()).is_empty()
        {
            skipped += 1;
            continue;
        }
        if rec.offset + rec.payload.len() > rom_len {
            return Err(format!(
                "movement record at 0x{:06X} (+{}) exceeds ROM size {rom_len}",
                rec.offset,
                rec.payload.len()
            ));
        }
        rom.write_range(rec.offset, &rec.payload);
        applied += 1;
        written += rec.payload.len();
    }
    Ok((applied, written, skipped))
}

/// Turn `--telepad A:B` pairs into a pad in each world, aimed at each other.
///
/// A pad is a *tile*, not a level: the enter hook fires on `World_Map_Tile`
/// and the player's map position, before any pointer entry is consulted. So a
/// pad costs no transit room, no destination-table slot and no pipe — which is
/// the whole reason to prefer it over a portal pipe.
///
/// Pads stand on spade panels, taken in catalog order so a world can host as
/// many as it owns — W3 has five, W1 one, W8 none. A spade panel is a cell
/// vanilla already put on the walkable lattice with a pointer entry behind it,
/// which is why it is the convenient site; the cell is then **restamped as
/// `TILE_TELEPAD`** by [`stamp_telepad_tiles`], exactly as the randomizer does,
/// so a playtest ROM shows the same tile a real maze does.
fn resolve_telepads(
    rom: &Rom,
    specs: &[(u8, u8)],
) -> Result<Vec<crate::randomize::maze::world_persist::Telepad>, String> {
    use crate::randomize::maze::world_persist::{PORTAL_MAX, Telepad};
    if specs.is_empty() {
        return Ok(Vec::new());
    }
    if specs.len() * 2 > PORTAL_MAX {
        return Err(format!(
            "{} telepad pairs need {} arrival ids; the ROM holds {PORTAL_MAX}",
            specs.len(),
            specs.len() * 2
        ));
    }

    let spades = NodeCatalog::build(rom, false).bonus_game_views();
    let mut taken: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    let mut claim = |world: usize| -> Result<(usize, usize), String> {
        let owned: Vec<(usize, usize)> =
            spades.iter().filter(|(w, _)| *w == world).map(|(_, pos)| *pos).collect();
        if owned.is_empty() {
            return Err(format!("W{} has no spade panel to stand a telepad on", world + 1));
        }
        let nth = taken.entry(world).or_insert(0);
        let pos = *owned.get(*nth).ok_or_else(|| {
            format!(
                "W{} owns only {} spade panel(s) and {} telepads were asked of it",
                world + 1,
                owned.len(),
                *nth + 1
            )
        })?;
        *nth += 1;
        Ok(pos)
    };

    let mut out = Vec::new();
    for &(a, b) in specs {
        let (aw, bw) = (a as usize - 1, b as usize - 1);
        let (a_pos, b_pos) = (claim(aw)?, claim(bw)?);
        out.push(Telepad {
            world: aw as u8,
            dest_world: bw as u8,
            dest_pos: b_pos,
            src_pos: a_pos,
        });
        out.push(Telepad {
            world: bw as u8,
            dest_world: aw as u8,
            dest_pos: a_pos,
            src_pos: b_pos,
        });
    }
    Ok(out)
}

/// Stamp [`TILE_TELEPAD`](crate::randomize::rom_data::TILE_TELEPAD) over each pad's cell, and compose the metatile it
/// wears.
///
/// `world_persist::PAD_ENTER` keys on `World_Map_Tile`, so a pad whose cell
/// still holds the spade panel it was placed on is a pad that never fires — it
/// enters the card game instead. That is the bug the randomizer's own stamp
/// exists for, and a playtest ROM has to reproduce the shipping tile rather
/// than an older one.
fn stamp_telepad_tiles(rom: &mut Rom, telepads: &[crate::randomize::maze::world_persist::Telepad]) {
    use crate::randomize::rom_data::{
        PRG012_FILE_BASE, TELEPAD_QUADRANTS, TILE_TELEPAD, map_tile_offset,
    };
    if telepads.is_empty() {
        return;
    }
    for (plane, &pattern) in TELEPAD_QUADRANTS.iter().enumerate() {
        rom.write_byte(PRG012_FILE_BASE + plane * 256 + TILE_TELEPAD as usize, pattern);
    }
    for pad in telepads {
        let (row, col) = pad.src_pos;
        rom.write_byte(map_tile_offset(pad.world as usize, row, col), TILE_TELEPAD);
    }
}

/// Build a test ROM from vanilla bytes and a spec.
pub fn build(vanilla: &[u8], spec: &TestRomSpec) -> Result<TestRom, String> {
    let mut report = Vec::new();

    // 1. Base ROM — vanilla, or a full randomizer run.
    //
    // The randomized `Rom` is kept rather than round-tripped through bytes, so
    // its write log survives; `collisions` below relies on it to catch patches
    // landing on top of randomizer-owned free space.
    let mut rom = match &spec.base {
        Base::Vanilla => {
            report.push("base: vanilla".to_string());
            Rom::from_bytes_lax(vanilla, true).map_err(|e| e.to_string())?
        }
        Base::Randomized { seed, options } => {
            report.push(format!("base: randomized (seed {seed})"));
            randomize_rom(vanilla, *seed, options, None)?
        }
    };

    // 1a. Always-on gameplay patches, for a vanilla base that would otherwise
    //     lack them. Skipped on a randomized base, which already has them.
    if spec.always_on_patches {
        if matches!(spec.base, Base::Vanilla) {
            rom.set_tag("stomp_fairness");
            crate::randomize::enemies::stomp_fairness::apply(&mut rom);
            rom.set_tag("qol/real_time_clock");
            crate::randomize::qol::apply_real_time_clock(&mut rom);
            rom.set_tag("qol/desert_bro_arena");
            crate::randomize::qol::rebuild_desert_bro_arena(&mut rom);
            rom.set_tag("qol/big_q_blocks");
            crate::randomize::qol::fix_big_q_block_rooms(&mut rom);
            rom.set_tag("qol/macobra");
            crate::randomize::qol::apply_macobra_patches(&mut rom);
            rom.set_tag("qol/statue_suit");
            crate::randomize::qol::fix_statue_suit_softlock(&mut rom);
            rom.set_tag("qol/whistle_edge");
            crate::randomize::qol::fix_whistle_edge_loop(&mut rom);
            report.push(
                "always-on patches: stomp_fairness, real_time_clock, desert_bro_arena, big_q_blocks, macobra, statue_suit, whistle_edge"
                    .to_string(),
            );
        } else {
            report.push("always-on patches: already present (randomized base)".to_string());
        }
    }

    // 1b. Whole IPS patches, before any test edit, so test edits win on
    //     overlapping bytes.
    if !spec.extra_patches.is_empty() {
        let saved_grids: Option<Vec<Vec<u8>>> = spec.protect_map.then(|| {
            rom_data::MAP_TILE_GRIDS
                .iter()
                .map(|g| rom.read_range(g.file_offset, g.screens * SCREEN_BYTES).to_vec())
                .collect()
        });

        for (label, patch) in &spec.extra_patches {
            let clashes = collisions(&rom, patch, None)?;
            if !clashes.is_empty() {
                return Err(format!(
                    "this patch would overwrite randomizer patches:\n       {}\n       \
                     A third-party IPS uses the ROM's free space for its own code, and \n       \
                     rom_data's free-space map describes vanilla, not a patched ROM.\n       \
                     Build on a vanilla base, or drop the conflicting randomizer feature.",
                    clashes.join("\n       ")
                ));
            }
            let records = ips::parse_ips_records(patch)?;
            let bytes: usize = records.iter().map(|r| r.payload.len()).sum();
            rom.apply_ips_patch(patch, label)?;
            report.push(format!("patch {label}: {} records ({bytes} bytes)", records.len()));
        }

        if let Some(grids) = saved_grids {
            let mut restored = 0;
            for (g, saved) in rom_data::MAP_TILE_GRIDS.iter().zip(&grids) {
                restored += saved
                    .iter()
                    .enumerate()
                    .filter(|(i, b)| rom.read_byte(g.file_offset + i) != **b)
                    .count();
                rom.write_range(g.file_offset, saved);
            }
            report.push(format!("map protected: {restored} byte(s) reverted"));
        }
    }

    // 2. Starting world. Resolved before placement so placements land in the
    //    world the player actually boots into.
    let world_idx = match spec.world {
        Some(w) => {
            let idx = (w as usize) - 1;
            rom.write_byte(WORLD_INIT_OPERAND, idx as u8);
            report.push(format!("start world: W{w}"));
            idx
        }
        None => rom.read_byte(WORLD_INIT_OPERAND) as usize,
    };
    if world_idx >= 8 {
        return Err(format!("starting world index {world_idx} out of range"));
    }

    // Beta stages are only playable with their layout fixes, which the
    // pipeline applies whenever it can place them; do the same here.
    if spec.include_beta {
        crate::randomize::qol::fix_beta_stages(&mut rom);
        report.push("beta layout fixes applied".to_string());
    }

    // 3. Level placement.
    if spec.place_all.is_some() || !spec.placements.is_empty() {
        let catalog = source_catalog(vanilla, spec.include_beta)?;
        let slots = numbered_slots(&rom, world_idx, spec.include_beta);
        let world = &rom_data::world_tables(&rom, world_idx);

        if let Some(name) = &spec.place_all {
            let entry = resolve(vanilla, &catalog, name)?;
            for (_, entry_idx) in &slots {
                rom_data::write_entry(&mut rom, world, *entry_idx, &entry);
            }
            report.push(format!(
                "placed {name} on all {} numbered tiles of W{}",
                slots.len(),
                world_idx + 1
            ));
        }

        let mut next_free = 0usize;
        let mut reskin_used = std::collections::HashMap::new();
        for placement in &spec.placements {
            let mut entry = resolve(vanilla, &catalog, &placement.level)?;
            let mut reskin_note = String::new();
            if let Some(reskin) = placement.reskin {
                let (reskinned, note) = reskin_entry(&mut rom, &entry, reskin, &mut reskin_used)?;
                entry = reskinned;
                reskin_note = format!(" ({note})");
            }
            let (num, entry_idx) = match placement.slot {
                Some(want) => *slots.iter().find(|(num, _)| *num == want).ok_or_else(|| {
                    format!(
                        "W{} has no numbered tile {want} (available: {})",
                        world_idx + 1,
                        slots.iter().map(|(n, _)| n.to_string()).collect::<Vec<_>>().join(", ")
                    )
                })?,
                None => {
                    let slot = *slots.get(next_free).ok_or_else(|| {
                        format!(
                            "W{} has only {} numbered tiles; too many --place entries",
                            world_idx + 1,
                            slots.len()
                        )
                    })?;
                    next_free += 1;
                    slot
                }
            };
            rom_data::write_entry(&mut rom, world, entry_idx, &entry);
            report.push(format!(
                "placed {} on W{}-{num}{reskin_note}",
                placement.level,
                world_idx + 1
            ));
        }
    }

    // 3a. Big [?] Block bonus rooms from the unreferenced test level.
    if let Some(screen) = spec.big_q_unused5 {
        report.extend(big_q_unused5(&mut rom, screen, spec.big_q_palette, spec.big_q_aim)?);
        // After the return junction, which never claims a screen 2 command.
        if let Some(at) = spec.big_q_notes {
            report.extend(big_q_screen2_notes(&mut rom, at)?);
        }
    }

    // 4. Open the map up.
    let opened = open_map(&mut rom, spec.remove_locks, spec.remove_gaps);
    if opened > 0 {
        let what = match (spec.remove_locks, spec.remove_gaps) {
            (true, true) => "locks + water gaps",
            (true, false) => "locks",
            _ => "water gaps",
        };
        report.push(format!("removed {opened} {what} across all 8 maps"));
    }
    if !spec.remove_locks {
        report.push("locks: kept".to_string());
    }

    // 5. Open movement (walk over level/fortress/lock tiles).
    match &spec.movement_patch {
        Some(patch) => {
            let clashes = collisions(&rom, patch, Some(MOVEMENT_RECORD_RANGE))?;
            if !clashes.is_empty() && !spec.walk_skip_conflicts {
                return Err(format!(
                    "the open-movement patch would overwrite randomizer patches:\n       {}\n       \
                     Their free space is the same space — applying both corrupts the routine.\n       \
                     --walk-skip-conflicts applies only the records that don't clash\n       \
                     (partial open movement); --no-walk drops it entirely.",
                    clashes.join("\n       ")
                ));
            }
            let (applied, written, skipped) =
                apply_movement(&mut rom, patch, spec.walk_skip_conflicts)?;
            report.push(format!("open movement: {applied} records ({written} bytes)"));
            if skipped > 0 {
                report.push(format!(
                    "  WARNING: {skipped} record(s) skipped — they overlap randomizer \
                     patches.\n           Open movement is PARTIAL; verify in-game that you \
                     can actually walk."
                ));
            }
        }
        None => report.push("open movement: off".to_string()),
    }

    // 5c. The canoe gate. Applied here rather than through `Options` for the
    //     same reason as the hammer below: it works on a vanilla base, where
    //     testing what an Anchor does to a boat needs no map behind it.
    //
    //     The real option (`Options::canoe_gate`, maze only) reaches this path
    //     through `--flags`, and that arm has already gated the worlds its key
    //     placement could key. Applying on top would move those boats a second
    //     time — two tiles out, past the water — so the flag defers to it and
    //     says so.
    if spec.canoe_gate {
        if crate::randomize::maze::canoe_gate::is_installed(&rom) {
            report.push("canoe gate: already installed by the seed's own flags".to_string());
        } else {
            crate::randomize::maze::canoe_gate::apply(&mut rom, &[true; 8]);
            report.push("canoe gate: boats offshore, anchor summons".to_string());
        }
    }

    // 5d. Wandom's trigger, moved. Only a seed that installed the hook has one
    //     to move, so a base without it is an error rather than a silent no-op.
    if let Some((world, (row, col))) = spec.obelisk_at {
        let w = usize::from(world)
            .checked_sub(1)
            .filter(|&w| w < 8)
            .ok_or_else(|| format!("--obelisk-at world {world} is out of range (1-8)"))?;
        if !crate::randomize::maze::wandom::retarget(&mut rom, (w, (row, col))) {
            return Err(
                "--obelisk-at needs a Wandom seed: --flags with Wands To Enter on ?".to_string()
            );
        }
        let tile = rom.read_byte(crate::randomize::rom_data::map_tile_offset(w, row, col));
        report.push(format!(
            "obelisk trigger: W{world} row {row} col {col} (tile {tile:#04X}) now reveals K"
        ));
    }
    if let Some((world, (row, col))) = spec.world_obelisk_at {
        let w = usize::from(world)
            .checked_sub(1)
            .filter(|&w| w < 8)
            .ok_or_else(|| format!("--world-obelisk-at world {world} is out of range (1-8)"))?;
        if !crate::randomize::maze::hidden_worlds::retarget(&mut rom, (w, (row, col))) {
            return Err("--world-obelisk-at needs a hidden-worlds seed: --flags with \
                        Hidden World Numbers on"
                .to_string());
        }
        let tile = rom.read_byte(crate::randomize::rom_data::map_tile_offset(w, row, col));
        report.push(format!(
            "world-number obelisk: W{world} row {row} col {col} (tile {tile:#04X}) now reveals \
             the world numbers"
        ));
    }

    // 5e. The power-up gate and its key levels. After the seed's own patches,
    //     because the gate installs over Modern Power-ups and Suit Blocks and
    //     has to know which of them the base has. Maze only: the unlock bits
    //     are maze SRAM, and only the maze's new-game signal clears them.
    if spec.powerup_gates {
        use crate::randomize::maze::{on_clear, powerup_gate};
        let Base::Randomized { options, seed } = &spec.base else {
            return Err("--powerup-gates needs --flags with World Maze on".to_string());
        };
        if !options.world_maze {
            return Err("--powerup-gates needs --flags with World Maze on".to_string());
        }
        if options.powerup_gates {
            return Err("--powerup-gates: the --flags already have Power-up Gates on, \
                        which places the gates and keys itself"
                .to_string());
        }
        use crate::randomize::items::block_spawn;
        let suits = if options.powerups { options.suit_blocks } else { crate::SuitBlocks::Off };
        // The pipeline's own rule (stage `macobra_layer`): the gated suit pick
        // sits on the Shell Suit's bytes, so a base with the Shell cannot be gated.
        if options.special_suits == crate::SpecialSuits::Shell
            && (suits == crate::SuitBlocks::Wild || options.big_q_blocks)
        {
            return Err("--powerup-gates: turn Special Suits off in --flags; the gated suit \
                        pick takes the Shell Suit's bytes"
                .to_string());
        }
        let suit_blocks = suits.any();
        powerup_gate::apply(&mut rom, options.modern_powerups);
        powerup_gate::install_icon(&mut rom);
        if suit_blocks {
            let base = block_spawn::SpawnFlags {
                poison_mushrooms: options.poison_mushrooms,
                suits,
                modern_powerups: options.modern_powerups,
                shell: false,
                powerup_gates: false,
            };
            block_spawn::install_gate(&mut rom, base, block_spawn::Seeded::from_seed(*seed));
        }
        report.push(format!(
            "power-up gate: blocks pay a coin until unlocked ({} arm{})",
            if options.modern_powerups { "Modern Power-ups" } else { "classic" },
            if suit_blocks { ", suit blocks gated" } else { "" }
        ));

        let existing = on_clear::installed(&rom);
        let mut triggers = existing.clone().unwrap_or_default();
        for PowerUpKey { item: name, world, cell: (row, col) } in &spec.powerup_keys {
            let p = powerup_gate::PowerUp::from_name(name).ok_or_else(|| {
                format!(
                    "--powerup-key: unknown power-up {name:?} \
                     (mushroom, flower, leaf, star, tanooki, frog, hammer)"
                )
            })?;
            let w = usize::from(*world)
                .checked_sub(1)
                .filter(|&w| w < 8)
                .ok_or_else(|| format!("--powerup-key world {world} is out of range (1-8)"))?;
            triggers.push(powerup_gate::trigger((w, (*row, *col)), p));
            let tile = rom.read_byte(crate::randomize::rom_data::map_tile_offset(w, *row, *col));
            report.push(format!(
                "power-up key: W{world} row {row} col {col} (tile {tile:#04X}) unlocks {p:?}"
            ));
        }
        if !spec.powerup_keys.is_empty() {
            on_clear::apply(&mut rom, &triggers);
            // A seed with no trigger of its own never pointed op 8 at the table.
            if existing.is_none() {
                crate::randomize::overworld::lock_keys::install_on_clear(&mut rom);
            }
        }
    } else if !spec.powerup_keys.is_empty() {
        return Err("--powerup-key needs --powerup-gates".to_string());
    }

    // 6. Hammer tile-breaking. Applied here rather than via `Options` so it
    //    works on a vanilla base too — testing what a hammer does to a lock
    //    shouldn't require randomizing the map first.
    if spec.hammer_breaks_locks || spec.hammer_breaks_bridges {
        // Read the allocated lock tiles back: there is no overworld writer on
        // this path, so the ROM's removable table is the record. Empty on a
        // vanilla base, which has only vanilla's locks.
        let allocated = crate::randomize::overworld::lock_keys::allocated_pairs_on_rom(&rom);
        crate::randomize::qol::hammer_breaks_tiles(
            &mut rom,
            spec.hammer_breaks_locks,
            spec.hammer_breaks_bridges,
            &allocated,
        );
        let what = match (spec.hammer_breaks_locks, spec.hammer_breaks_bridges) {
            (true, true) => "locks + bridges",
            (true, false) => "locks",
            _ => "bridges",
        };
        report.push(format!("hammer breaks: {what}"));
    }

    if spec.water_stomp {
        rom.set_tag("water_stomp");
        crate::randomize::enemies::water_stomp::apply(&mut rom);
        report.push("water stomp: bloopers + cheeps stompable on land".to_string());
    }

    if let Some(seed) = spec.powerup_locations {
        rom.set_tag("items/powerup_locations");
        crate::randomize::items::powerup_locations::randomize(&mut rom, seed);
        report.push(format!("power-up locations: shuffled (seed {seed})"));
    }

    if let Some(seed) = spec.boom_boom_room {
        rom.set_tag("levels/boom_boom_room");
        crate::randomize::levels::boom_boom_room::randomize(&mut rom, seed, false);
        report.push(format!("boom-boom rooms: platforms dealt (seed {seed})"));
    }

    if spec.frog_gate {
        rom.set_tag("frog_gate");
        crate::randomize::levels::frog_gate::apply(&mut rom);
        report.push("3-9: downward current at the exit pipe (Frog gate)".to_string());
    }

    // 6b. Bro-encounter clock. Same reasoning as the hammer patch above: it is
    //     applied directly so a vanilla-base ROM can walk into W1's Hammer Bro
    //     and see the 10-second clock without randomizing anything.
    if spec.bro_battle_timer {
        crate::randomize::qol::apply_bro_battle_timer(&mut rom);
        report.push("bro battle timer: 10".to_string());
    }

    // 6c. World-maze persistence POC. Direct like the two above so it can be
    //     tested on a plain vanilla map, which is the point — the question is
    //     whether the engine re-renders a world's completions, and a randomized
    //     map only adds variables.
    if spec.world_persist || !spec.telepads.is_empty() {
        let telepads = resolve_telepads(&rom, &spec.telepads)?;
        stamp_telepad_tiles(&mut rom, &telepads);
        // Read the grids back, rather than being handed them: there is no
        // overworld writer on this path — the map here is whatever the base ROM
        // had, plus the pad tiles stamped a line above — so the ROM *is* the
        // record. That is the reader case `CompletionMap::from_rom` exists for.
        let grids: Vec<crate::randomize::rom_data::Grid> =
            (0..8).map(|w| crate::randomize::rom_data::read_tile_grid(&rom, w)).collect();
        // No HELP-bubble retirement: this path patches whatever base ROM it
        // was given, and on a vanilla one the airship cutscene is still live,
        // so slot 0 is the dock tile's token. (Nothing on this path writes the
        // wand table either, so the tail would never fire — `false` is just the
        // honest value.)
        crate::randomize::maze::world_persist::apply(&mut rom, &telepads, &grids, false);
        for pad in &telepads {
            report.push(format!(
                "telepad: W{} row {} col {}  ->  W{} row {} col {}",
                pad.world + 1,
                pad.src_pos.0,
                pad.src_pos.1,
                pad.dest_world + 1,
                pad.dest_pos.0,
                pad.dest_pos.1,
            ));
        }
        report.push("world persist: completions packed per world".to_string());
    }

    // 7. Starting inventory. Last, mirroring the randomizer's own ordering —
    //    the trampoline overwrites title-screen bytes and must win.
    if !spec.starting_items.is_empty() {
        let items: Vec<u8> = spec.starting_items.iter().copied().take(3).collect();
        // Seed only drives the intro-skip menu music; any fixed value is fine
        // for a test ROM and keeps output reproducible.
        // Slot 0 unless the base is a maze seed, which has already put its
        // permanent whistle there — see `write_starting_items`.
        let maze_base =
            matches!(&spec.base, Base::Randomized { options, .. } if options.world_maze);
        crate::randomize::qol::write_starting_items(
            &mut rom,
            0,
            spec.starting_lives,
            &items,
            u8::from(maze_base),
        );
        report.push(format!(
            "inventory: {} ({} lives)",
            items.iter().map(|&id| crate::item_display_name(id)).collect::<Vec<_>>().join(", "),
            spec.starting_lives
        ));
        if spec.starting_items.len() > 3 {
            report.push(format!(
                "  note: {} extra item(s) dropped — only 3 inventory slots exist",
                spec.starting_items.len() - 3
            ));
        }
    }

    // 8. Hand-set enemy slots. Last of all, so they survive everything above.
    for ov in &spec.set_enemies {
        let seg = rom_data::enemy_ptr_to_file_offset(ov.enemy_ptr);
        // Walk the segment the way the engine does — page byte, then 3-byte
        // entries to the 0xFF terminator — so a slot past the end is an error
        // rather than a silent write into the next room's data.
        let off = seg + 1 + ov.slot * 3;
        let mut probe = seg + 1;
        let mut len = 0usize;
        while rom.read_range(probe, 1)[0] != 0xFF {
            len += 1;
            probe += 3;
        }
        if ov.slot >= len {
            return Err(format!(
                "segment ${:04X} has {len} enemy slot(s); slot {} is past the end",
                ov.enemy_ptr, ov.slot
            ));
        }
        let was = rom.read_range(off, 1)[0];
        rom.write_byte(off, ov.id);
        report.push(format!(
            "enemy ${:04X}[{}] @ 0x{off:05X}: {was:#04X} -> {:#04X}",
            ov.enemy_ptr, ov.slot, ov.id
        ));
        if let Some((col, row)) = ov.pos {
            rom.write_range(off + 1, &[col, row]);
            report.push(format!("  moved to column {col:#04X}, row {row:#04X}"));
        }
    }

    // 9. Hand-set layout bytes.
    if !spec.set_layouts.is_empty() {
        let catalog = source_catalog(vanilla, spec.include_beta)?;
        for ov in &spec.set_layouts {
            let entry = resolve(vanilla, &catalog, &ov.level)?;
            let lay = (entry.lay_hi as u16) << 8 | entry.lay_lo as u16;
            let base = rom_data::layout_file_offset(lay, entry.tileset)
                .ok_or_else(|| format!("{:?} has no layout data", ov.level))?;
            let was = rom.read_range(base + ov.offset, ov.bytes.len()).to_vec();
            rom.write_range(base + ov.offset, &ov.bytes);
            report.push(format!(
                "layout {} (${lay:04X}) +{} @ 0x{:05X}: {was:02X?} -> {:02X?}",
                ov.level,
                ov.offset,
                base + ov.offset,
                ov.bytes
            ));
        }
    }

    // 10. Hand-set map colours.
    for &(page, index, color) in &spec.map_colors {
        if page > 3 || index > 3 || color > 0x3F {
            return Err(format!("bad map colour {page}:{index}:{color:#04X}"));
        }
        for set in 0..8 {
            let off = PALSET_MAPS + set * 16 + page as usize * 4 + index as usize;
            rom.write_range(off, &[color]);
        }
        report.push(format!("map palette {page} index {index} -> {color:#04X} in all 8 BG rows"));
    }

    Ok(TestRom { bytes: rom.output_bytes().to_vec(), report })
}

/// All placeable level names, for `--list`.
pub fn list_levels(vanilla: &[u8], include_beta: bool) -> Result<Vec<String>, String> {
    let catalog = source_catalog(vanilla, include_beta)?;
    Ok(catalog
        .iter()
        .filter(|e| e.level_entry.is_some())
        .map(|e| format!("{:<8} {}", e.name, e.kind_label))
        .chain(
            rom_data::UNLISTED_LEVELS
                .iter()
                .map(|(n, _)| format!("{n:<8} unlisted (no pointer table entry)")),
        )
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const VANILLA: &str = "roms/Super Mario Bros. 3 (USA) (Rev 1).nes";

    fn vanilla() -> Option<Vec<u8>> {
        std::fs::read(VANILLA).ok()
    }

    /// `5-7/1` names 5-7's sub-area: the plains area its sky half pipes
    /// into, which `rominfo --level 5-7` lists as area 1.
    #[test]
    fn an_area_suffix_resolves_to_that_area() {
        let Some(bytes) = vanilla() else { return };
        let catalog = source_catalog(&bytes, false).unwrap();
        let sub = resolve(&bytes, &catalog, "5-7/1").unwrap();
        assert_eq!(
            (sub.tileset, sub.lay_hi, sub.lay_lo, sub.obj_hi, sub.obj_lo),
            (1, 0xA4, 0xF9, 0xC1, 0x66)
        );
        assert_eq!(
            resolve(&bytes, &catalog, "5-7/0").unwrap(),
            resolve(&bytes, &catalog, "5-7").unwrap()
        );
        assert!(resolve(&bytes, &catalog, "5-7/2").unwrap_err().contains("no area 2"));
    }

    fn spec() -> TestRomSpec {
        TestRomSpec {
            base: Base::Vanilla,
            placements: Vec::new(),
            place_all: None,
            world: None,
            extra_patches: Vec::new(),
            protect_map: false,
            movement_patch: None,
            always_on_patches: false,
            walk_skip_conflicts: false,
            remove_locks: false,
            remove_gaps: false,
            starting_items: Vec::new(),
            starting_lives: 5,
            canoe_gate: false,
            obelisk_at: None,
            world_obelisk_at: None,
            powerup_gates: false,
            powerup_keys: Vec::new(),
            hammer_breaks_locks: false,
            hammer_breaks_bridges: false,
            water_stomp: false,
            powerup_locations: None,
            boom_boom_room: None,
            frog_gate: false,
            world_persist: false,
            telepads: Vec::new(),
            bro_battle_timer: false,
            include_beta: false,
            big_q_unused5: None,
            big_q_palette: None,
            big_q_aim: None,
            big_q_notes: None,
            set_enemies: Vec::new(),
            set_layouts: Vec::new(),
            map_colors: Vec::new(),
        }
    }

    /// The packed base table is derived from the map grids when
    /// `completion_bits::apply` runs, and re-derived from them on the console
    /// at every world load. If anything moves a map tile *after* that point,
    /// the two disagree and a world's progress comes back attached to the wrong
    /// cells — silently, and only on the console.
    ///
    /// A full test-ROM build is the place to catch it: `--remove-locks` alone
    /// turns 62 completion-unsafe tiles into path.
    #[test]
    fn packed_base_table_matches_the_finished_map() {
        let Some(v) = vanilla() else {
            eprintln!("SKIP: requires the ROM");
            return;
        };
        let built = build(
            &v,
            &TestRomSpec {
                world_persist: true,
                remove_locks: true,
                placements: vec![Placement { slot: Some(1), level: "6F1".into(), reskin: None }],
                ..spec()
            },
        )
        .expect("build");
        let rom = Rom::from_bytes_lax(&built.bytes, true).expect("parse");
        let want =
            crate::randomize::maze::completion_bits::CompletionMap::from_rom(&rom).base_table();
        let got: Vec<u8> = (0..9)
            .map(|i| rom.read_byte(crate::randomize::rom_data::FS_COMPLETION_BASES + i))
            .collect();
        assert_eq!(got, want, "the emitted base table no longer matches the finished map grids");
    }

    /// `--powerup-key` lands in the on-clear table with the power-up's bit,
    /// and op 8 is pointed at the table even though the seed had no trigger
    /// of its own. Without the hook the rows are written and never read.
    #[test]
    fn powerup_keys_reach_the_on_clear_table() {
        use crate::randomize::maze::{on_clear, powerup_gate};
        let Some(v) = vanilla() else {
            eprintln!("SKIP: requires the ROM");
            return;
        };
        let options = Options { world_maze: true, ..Options::default() };
        let built = build(
            &v,
            &TestRomSpec {
                base: Base::Randomized { seed: 1, options: Box::new(options) },
                powerup_gates: true,
                powerup_keys: vec![
                    PowerUpKey { item: "mushroom".into(), world: 1, cell: (4, 6) },
                    PowerUpKey { item: "star".into(), world: 1, cell: (6, 8) },
                ],
                ..spec()
            },
        )
        .expect("build");
        let rom = Rom::from_bytes_lax(&built.bytes, true).expect("parse");
        let rows = on_clear::installed(&rom).expect("the on-clear table was not installed");
        let want = [
            powerup_gate::trigger((0, (4, 6)), powerup_gate::PowerUp::Mushroom),
            powerup_gate::trigger((0, (6, 8)), powerup_gate::PowerUp::Star),
        ];
        for w in &want {
            assert!(rows.contains(w), "missing {w:?} in {rows:?}");
        }
        let fx = rom.read_range(rom_data::FS_FORTRESS_FX, 35);
        let [lo, hi] = crate::randomize::overworld::lock_keys::ON_CLEAR_CPU.to_le_bytes();
        assert!(
            fx.windows(3).any(|w| w == [0x4C, lo, hi]),
            "op 8 does not jump to the on-clear routine"
        );
    }

    /// Without a maze base there is no new-game clear for the unlock bits, so
    /// the gate refuses rather than building a ROM that starts with whatever
    /// SRAM held.
    #[test]
    fn powerup_gates_refuse_a_non_maze_base() {
        let Some(v) = vanilla() else {
            eprintln!("SKIP: requires the ROM");
            return;
        };
        let err = build(&v, &TestRomSpec { powerup_gates: true, ..spec() }).unwrap_err();
        assert!(err.contains("World Maze"), "{err}");
    }

    #[test]
    fn name_normalization_accepts_both_spellings() {
        assert_eq!(level_name_key("6-F1"), level_name_key("6f1"));
        assert_eq!(level_name_key("8B"), level_name_key("8b"));
        assert_eq!(level_name_key("8-Tank"), level_name_key("8tank"));
    }

    #[test]
    fn placement_writes_the_source_levels_pointers() {
        let Some(van) = vanilla() else {
            eprintln!("SKIP: requires the ROM, which is not included in the repo");
            return;
        };

        // 6F1 is W6's first fortress: FORTRESS_ENTRIES lists it at (5, 9).
        let src = Rom::from_bytes_lax(&van, true).unwrap();
        let want = rom_data::read_entry(&src, &rom_data::world_tables(&src, 5), 9);

        let built = build(
            &van,
            &TestRomSpec {
                placements: vec![Placement { level: "6-F1".into(), slot: Some(1), reskin: None }],
                world: Some(1),
                ..spec()
            },
        )
        .unwrap();

        let out = Rom::from_bytes_lax(&built.bytes, true).unwrap();
        let slot = numbered_slots(&out, 0, false)
            .into_iter()
            .find(|(num, _)| *num == 1)
            .expect("W1 has a tile 1");
        assert_eq!(rom_data::read_entry(&out, &rom_data::world_tables(&out, 0), slot.1), want);
    }

    /// `--bigq-unused5` has to line up two independent things: the three
    /// per-world area tables (which area) and 5-2's own junction command (which
    /// room inside it). This pins both, and pins the constants to the data they
    /// claim to name — a wrong `UNUSED5_*` address would still write cleanly.
    #[test]
    fn big_q_unused5_repoints_every_area_and_aims_5_2() {
        let Some(van) = vanilla() else {
            eprintln!("SKIP: requires the ROM, which is not included in the repo");
            return;
        };

        let src = Rom::from_bytes_lax(&van, true).unwrap();

        // The addresses really are Unused Level 5: an object stream of nothing
        // but Big [?] Blocks, and a layout header whose size field spans the
        // eight screens they sit on.
        let obj = rom_data::enemy_ptr_to_file_offset(rom_data::UNUSED5_OBJECT_PTR);
        let mut screens: Vec<u8> = Vec::new();
        let mut off = obj + 1;
        while src.read_byte(off) != 0xFF {
            let id = src.read_byte(off);
            assert!((0x94..=0x9A).contains(&id), "entry {id:#04X} is not a Big [?] Block");
            screens.push(src.read_byte(off + 1) >> 4);
            off += 3;
        }
        screens.sort_unstable();
        assert_eq!(screens, (0..8).collect::<Vec<u8>>(), "one room per screen 0-7");

        let lay = rom_data::prg_bank_cpu_to_file(21, rom_data::UNUSED5_LAYOUT_PTR);
        assert_eq!(
            src.read_range(lay, 4),
            &[0x00, 0x00, 0x00, 0x00],
            "a standalone area has null alt pointers"
        );

        // The header's palette nibble is where the docs say, and vanilla's value
        // is the placeholder index shared only with `Empty`.
        let hdr = rom_data::prg_bank_cpu_to_file(
            rom_data::UNUSED5_LAYOUT_BANK,
            rom_data::UNUSED5_LAYOUT_PTR,
        ) + 5;
        assert_eq!(src.read_byte(hdr) & 0x07, rom_data::UNUSED5_VANILLA_BGPAL);

        let built =
            build(&van, &TestRomSpec { big_q_unused5: Some(5), big_q_palette: Some(4), ..spec() })
                .unwrap();
        let out = Rom::from_bytes_lax(&built.bytes, true).unwrap();

        for room in 0..rom_data::BIG_Q_AREA_COUNT {
            assert_eq!(
                out.read_range(rom_data::BIG_Q_AREA_LAYOUTS + room * 2, 2),
                &rom_data::UNUSED5_LAYOUT_PTR.to_le_bytes(),
                "room {room} layout"
            );
            assert_eq!(
                out.read_range(rom_data::BIG_Q_AREA_OBJECTS + room * 2, 2),
                &rom_data::UNUSED5_OBJECT_PTR.to_le_bytes(),
                "room {room} objects"
            );
            assert_eq!(
                out.read_byte(rom_data::BIG_Q_AREA_TILESETS + room),
                rom_data::UNUSED5_TILESET,
                "room {room} tileset"
            );
        }

        // Screen 5 arrives at column 7 (its ceiling pipe), Y index 0: byte2 =
        // (7 << 4) | 5, byte1 = (0 << 4) | 5-2's own exit dir (2).
        assert_eq!(out.read_byte(rom_data::W52_BIG_Q_JUNCTION + 2), 0x75);
        assert_eq!(out.read_byte(rom_data::W52_BIG_Q_JUNCTION + 1), 0x02);
        // The return junction went in on a screen other than the one tested,
        // in this room's own slot, carrying BigQ5's return bytes.
        let (victim, _, victim_scr) = UNUSED5_SPARE_COMMANDS[0];
        assert_ne!(victim_scr, 5);
        assert_eq!(
            out.read_range(victim, 3),
            &[
                0xE5,
                src.read_byte(rom_data::BIGQ5_SLOT3_JUNCTION + 1),
                src.read_byte(rom_data::BIGQ5_SLOT3_JUNCTION + 2)
            ]
        );
        // BigQ5's slot-3 command is the one being copied from: group 7, slot 3.
        assert_eq!(src.read_byte(rom_data::BIGQ5_SLOT3_JUNCTION), 0xE3);
        // Every spare command really is where it claims to be in vanilla.
        for (off, bytes, _) in UNUSED5_SPARE_COMMANDS {
            assert_eq!(src.read_range(off, 3), &bytes, "spare command at {off:#07X}");
        }
        // ...and so are the two coins --bigq-notes overwrites. A wrong offset
        // here would silently retype some other room's tile.
        for (off, bytes) in big_q_rooms::screen2_coins() {
            assert_eq!(src.read_range(off, 3), &bytes, "screen 2 coin at {off:#07X}");
        }
        // The return junction must never land on one of them, or the note
        // blocks and the way home would fight over the same three bytes.
        for (coin, _) in big_q_rooms::screen2_coins() {
            assert!(
                UNUSED5_SPARE_COMMANDS.iter().all(|&(spare, ..)| spare != coin),
                "spare command {coin:#07X} is also a screen 2 coin"
            );
        }
        // byte0 is untouched — its slot nibble names 5-2's own pipe screen,
        // which is a property of 5-2 and not of the destination.
        assert_eq!(
            out.read_byte(rom_data::W52_BIG_Q_JUNCTION),
            src.read_byte(rom_data::W52_BIG_Q_JUNCTION)
        );
        // Every arrival fits the nibble/table it is written into.
        for &(col, y_idx) in &UNUSED5_ARRIVALS {
            assert!(col < 16, "column {col} does not fit a nibble");
            assert!(y_idx < 8, "Y index {y_idx} is past LevelJct_YLHStarts");
        }

        // Only the palette bits move; object palette and X-start are preserved.
        assert_eq!(out.read_byte(hdr) & 0x07, 4);
        assert_eq!(out.read_byte(hdr) & !0x07, src.read_byte(hdr) & !0x07);

        let err = build(&van, &TestRomSpec { big_q_unused5: Some(9), ..spec() }).unwrap_err();
        assert!(err.contains("no Big [?] room on screen 9"), "{err}");
    }

    /// The Coin Ship has no world pointer table entry, so the catalog cannot
    /// name it — `resolve` has to reach it through `UNLISTED_LEVELS`. Placing it
    /// must write the exact triple `MO_CoinShip` sets up: tileset 10, objects
    /// `$DA04`, layout `$BC15`.
    #[test]
    fn coin_ship_places_the_triple_mo_coinship_loads() {
        let Some(van) = vanilla() else {
            eprintln!("SKIP: requires the ROM, which is not included in the repo");
            return;
        };

        let built = build(
            &van,
            &TestRomSpec {
                placements: vec![Placement {
                    level: "coinship".into(),
                    slot: Some(1),
                    reskin: None,
                }],
                world: Some(1),
                ..spec()
            },
        )
        .unwrap();

        let out = Rom::from_bytes_lax(&built.bytes, true).unwrap();
        let slot = numbered_slots(&out, 0, false)
            .into_iter()
            .find(|(num, _)| *num == 1)
            .expect("W1 has a tile 1");
        let got = rom_data::read_entry(&out, &rom_data::world_tables(&out, 0), slot.1);
        assert_eq!(got.tileset, 10);
        assert_eq!((got.obj_hi, got.obj_lo), (0xDA, 0x04));
        assert_eq!((got.lay_hi, got.lay_lo), (0xBC, 0x15));
    }

    /// Regression: map grids are screen-major, so a row-major offset walks off
    /// into the wrong screen and corrupts unrelated tiles. Unlocking must leave
    /// zero lock bytes behind and must not touch anything else.
    #[test]
    fn unlocking_clears_every_lock_and_nothing_else() {
        let Some(van) = vanilla() else {
            eprintln!("SKIP: requires the ROM, which is not included in the repo");
            return;
        };

        let built = build(&van, &TestRomSpec { remove_locks: true, ..spec() }).unwrap();
        let out = Rom::from_bytes_lax(&built.bytes, true).unwrap();

        let locks: Vec<u8> = rom_data::LOCK_TILES.to_vec();
        for world_idx in 0..8 {
            let grid = rom_data::read_tile_grid(&out, world_idx);
            for row in 0..grid.rows() {
                for col in 0..grid.cols {
                    assert!(
                        !locks.contains(&grid.get(row, col)),
                        "lock survived at W{} ({row},{col})",
                        world_idx + 1
                    );
                }
            }
        }

        // Every changed byte must be a lock→path swap, nothing collateral.
        for (i, (before, after)) in van.iter().zip(built.bytes.iter()).enumerate() {
            if before != after {
                assert!(
                    rom_data::path_for_gap_tile(*before) == Some(*after),
                    "unexpected write at 0x{i:05X}: {before:#04X} -> {after:#04X}"
                );
            }
        }
    }

    #[test]
    fn gaps_and_locks_are_independent_knobs() {
        let Some(van) = vanilla() else {
            eprintln!("SKIP: requires the ROM, which is not included in the repo");
            return;
        };

        let locks_only = build(&van, &TestRomSpec { remove_locks: true, ..spec() }).unwrap();
        for (i, (before, after)) in van.iter().zip(locks_only.bytes.iter()).enumerate() {
            assert!(
                before == after || *before != 0x9D,
                "water gap at 0x{i:05X} cleared despite remove_gaps = false"
            );
        }

        let gaps_only = build(&van, &TestRomSpec { remove_gaps: true, ..spec() }).unwrap();
        for (i, (before, after)) in van.iter().zip(gaps_only.bytes.iter()).enumerate() {
            assert!(
                before == after || *before == 0x9D,
                "non-gap byte changed at 0x{i:05X} despite remove_locks = false"
            );
        }
    }

    #[test]
    fn starting_world_is_written() {
        let Some(van) = vanilla() else {
            eprintln!("SKIP: requires the ROM, which is not included in the repo");
            return;
        };
        let built = build(&van, &TestRomSpec { world: Some(7), ..spec() }).unwrap();
        assert_eq!(built.bytes[WORLD_INIT_OPERAND], 6);
    }

    /// The inventory bytes must actually reach the trampoline, and asking for
    /// items must not disturb the map.
    #[test]
    fn starting_items_are_written_and_touch_nothing_on_the_map() {
        let Some(van) = vanilla() else {
            eprintln!("SKIP: requires the ROM, which is not included in the repo");
            return;
        };

        let built = build(
            &van,
            &TestRomSpec {
                starting_items: vec![0x0B, 0x03, 0x02], // hammer, leaf, fire
                starting_lives: 25,
                ..spec()
            },
        )
        .unwrap();

        // Each item is written by an `LDA #item / STA $7D80+i` pair.
        for (i, item) in [0x0Bu8, 0x03, 0x02].into_iter().enumerate() {
            let pair = [0xA9, item, 0x8D, 0x80 + i as u8, 0x7D];
            assert!(
                built.bytes.windows(5).any(|w| w == pair),
                "no write found for item {item:#04X} in slot {i}"
            );
        }
        assert!(built.bytes.windows(2).any(|w| w == [0xA9, 25]), "lives not written");

        for world_idx in 0..8 {
            let before = Rom::from_bytes_lax(&van, true).unwrap();
            let after = Rom::from_bytes_lax(&built.bytes, true).unwrap();
            assert_eq!(
                rom_data::read_tile_grid(&before, world_idx).tiles,
                rom_data::read_tile_grid(&after, world_idx).tiles,
                "starting items changed W{}'s map",
                world_idx + 1
            );
        }
    }

    /// `--telepad A:B` is 1-based; `World_Num` is 0-based. The unit test on
    /// `apply` passes already-converted indices, so it cannot see this — and the
    /// first cut of the portal shipped with the conversion missing, sending
    /// World 2 to World 3. Check the bytes that actually land in the ROM.
    #[test]
    fn telepad_worlds_are_converted_to_zero_based_indices() {
        let Some(van) = vanilla() else { return };
        // W3 owns five spade panels, so it can be one end of every pair asked
        // here; W8 owns none and cannot hold a pad at all.
        for world in (1u8..=7).filter(|&w| w != 3) {
            let rom = build(&van, &TestRomSpec { telepads: vec![(3, world)], ..spec() })
                .expect("build with a telepad pair");
            let table = crate::randomize::rom_data::FS_PORTAL_ARRIVAL
                + crate::randomize::maze::world_persist::PORTAL_TABLE_OFF;
            // A pair is two arrivals: id 0 leaves W3, id 1 comes back.
            assert_eq!(
                rom.bytes[table],
                world - 1,
                "--telepad 3:{world} must send id 0 to World_Num {}",
                world - 1
            );
            assert_eq!(rom.bytes[table + 1], 2, "and id 1 must come back to W3");
        }
    }

    /// A world hosts as many pads as it owns spade panels, and asking for more
    /// is an error rather than a silent reuse of one tile.
    #[test]
    fn a_world_can_hold_more_than_one_telepad() {
        let Some(van) = vanilla() else { return };
        let built = build(&van, &TestRomSpec { telepads: vec![(3, 1), (3, 2)], ..spec() })
            .expect("build with two telepad pairs out of W3");
        let lines: Vec<&String> =
            built.report.iter().filter(|l| l.starts_with("telepad:")).collect();
        assert_eq!(lines.len(), 4, "report: {:?}", built.report);

        // Decoded through `world_persist`, which owns the key layout, so a
        // change to the row shape cannot leave this quietly reading the old one.
        let out = Rom::from_bytes_lax(&built.bytes, true).unwrap();
        let pads = crate::randomize::maze::world_persist::decode_pad_rows(&out);
        assert_eq!(pads.len(), 4, "two pairs is four pad rows");
        // Rows 0 and 2 are W3's two pads; their cells must differ, or both
        // pairs claimed the same tile.
        assert_eq!(pads[0].0, 2, "row 0 stands in W3");
        assert_eq!(pads[2].0, 2, "row 2 stands in W3");
        assert_ne!(
            (pads[0].1, pads[0].2),
            (pads[2].1, pads[2].2),
            "both W3 pads claimed the same spade panel"
        );

        // W1 owns one spade panel, so it can be one end of one pair.
        assert!(
            build(&van, &TestRomSpec { telepads: vec![(1, 3), (1, 3)], ..spec() }).is_err(),
            "asking a world for more spade panels than it owns must fail loudly"
        );
        // W8 owns none at all.
        assert!(
            build(&van, &TestRomSpec { telepads: vec![(8, 3)], ..spec() }).is_err(),
            "W8 has no spade panel and cannot hold a pad"
        );
    }

    /// Locks must survive `--keep-locks` even when the hammer can break them —
    /// that combination is the whole point of lock-FX testing.
    #[test]
    fn hammer_breaks_locks_leaves_the_locks_in_place() {
        let Some(van) = vanilla() else {
            eprintln!("SKIP: requires the ROM, which is not included in the repo");
            return;
        };

        let built =
            build(&van, &TestRomSpec { hammer_breaks_locks: true, remove_locks: false, ..spec() })
                .unwrap();

        let out = Rom::from_bytes_lax(&built.bytes, true).unwrap();
        let locks: Vec<u8> = rom_data::LOCK_TILES.to_vec();
        let surviving: usize = (0..8)
            .map(|w| {
                let grid = rom_data::read_tile_grid(&out, w);
                (0..grid.rows())
                    .flat_map(|r| (0..grid.cols).map(move |c| (r, c)))
                    .filter(|&(r, c)| locks.contains(&grid.get(r, c)))
                    .count()
            })
            .sum();
        assert!(surviving > 0, "hammer patch removed the locks it should break at runtime");
    }

    #[test]
    fn requirement_parses_every_documented_form() {
        let r = Requirement::parse("lock@w8:s2").unwrap();
        assert_eq!(r.what, TileClass::Lock);
        assert_eq!(r.world_idx, 7);
        assert_eq!(r.screen, Some(2));
        assert_eq!(r.min_count, 1);

        let r = Requirement::parse("fort@w3>=2").unwrap();
        assert_eq!(r.what, TileClass::Fortress);
        assert_eq!(r.world_idx, 2);
        assert_eq!(r.screen, None);
        assert_eq!(r.min_count, 2);

        assert_eq!(Requirement::parse("tile:0x54@w8").unwrap().what, TileClass::Raw(0x54));
        assert_eq!(Requirement::parse("tile:54@w8").unwrap().what, TileClass::Raw(0x54));
    }

    #[test]
    fn requirement_rejects_nonsense_rather_than_guessing() {
        for bad in [
            "lock",       // no world
            "lock@w9:s0", // world out of range
            "lock@w1:s7", // W1 has 1 screen
            "banana@w1",  // unknown class
            "lock@w1>=0", // pointless count
            "tile:zz@w1", // bad hex
        ] {
            assert!(Requirement::parse(bad).is_err(), "should have rejected {bad:?}");
        }
    }

    /// W1 has a single screen, so `s0` is valid and `s1` is not — the check is
    /// per-world, not a fixed maximum.
    #[test]
    fn screen_bound_is_per_world() {
        assert!(Requirement::parse("lock@w1:s0").is_ok());
        assert!(Requirement::parse("lock@w1:s1").is_err());
        assert!(Requirement::parse("lock@w8:s3").is_ok()); // W8 has 4 screens
        assert!(Requirement::parse("lock@w8:s4").is_err());
    }

    /// The predicate must be evaluated against the randomized map, and the
    /// seed it reports must actually satisfy it.
    #[test]
    fn search_returns_a_seed_that_really_matches() {
        let Some(van) = vanilla() else {
            eprintln!("SKIP: requires the ROM, which is not included in the repo");
            return;
        };

        let req = Requirement::parse("lock@w8:s2").unwrap();
        let hit = search_seed(&van, &Options::default(), &req, 1, 8)
            .unwrap()
            .expect("a dark-page lock should appear within 8 seeds");

        let rom = randomize_rom(&van, hit.seed, &Options::default(), None).unwrap();
        assert!(
            req.find(&rom).len() >= req.min_count,
            "reported seed {} does not satisfy the predicate",
            hit.seed
        );
        // Matches are reported, not just counted — a silent pass is worse than
        // no predicate (a lock with no fortress beside it tests a different
        // code path than a fortress clear).
        assert!(hit.report.iter().any(|l| l.contains("lock at W8")));
        assert!(hit.report.iter().any(|l| l.contains("contains:")));
    }

    #[test]
    fn search_gives_up_cleanly_when_nothing_matches() {
        let Some(van) = vanilla() else {
            eprintln!("SKIP: requires the ROM, which is not included in the repo");
            return;
        };
        // W1 has no Bowser castle, so this can never be satisfied.
        let req = Requirement::parse("bowser@w1").unwrap();
        assert!(search_seed(&van, &Options::default(), &req, 1, 3).unwrap().is_none());
    }

    #[test]
    fn unknown_level_name_is_an_error() {
        let Some(van) = vanilla() else {
            eprintln!("SKIP: requires the ROM, which is not included in the repo");
            return;
        };
        let err = build(
            &van,
            &TestRomSpec {
                placements: vec![Placement { level: "9-9".into(), slot: None, reskin: None }],
                ..spec()
            },
        )
        .unwrap_err();
        assert!(err.contains("unknown level"), "got: {err}");
    }

    /// A hammer bro / toad house has no placeable level data; the failure
    /// should name the kind rather than silently writing garbage pointers.
    #[test]
    fn placing_a_non_level_entry_explains_why() {
        let Some(van) = vanilla() else {
            eprintln!("SKIP: requires the ROM, which is not included in the repo");
            return;
        };
        let err = build(
            &van,
            &TestRomSpec {
                placements: vec![Placement { level: "1S".into(), slot: None, reskin: None }],
                ..spec()
            },
        )
        .unwrap_err();
        assert!(err.contains("start") || err.contains("unknown"), "got: {err}");
    }

    #[test]
    fn big_q_notes_retypes_screen_2s_coins_as_note_blocks() {
        let Some(van) = vanilla() else { return };
        let built = build(
            &van,
            &TestRomSpec {
                big_q_unused5: Some(2),
                big_q_notes: Some(big_q_rooms::screen2_notes()),
                ..spec()
            },
        )
        .unwrap();
        let out = Rom::from_bytes_lax(&built.bytes, true).unwrap();

        for (i, (off, _)) in big_q_rooms::screen2_coins().into_iter().enumerate() {
            let (row, col) = big_q_rooms::screen2_notes()[i];
            let cmd = out.read_range(off, 3);
            // byte2 $60 is LoadLevel_BlockRun's note block, run length 1.
            assert_eq!(cmd[2], 0x60, "block type at {off:#07X}");
            // Round-trip the position back out of bytes 0 and 1.
            assert_eq!((cmd[0] & 0x0F) + 16 * ((cmd[0] >> 4) & 1), row, "row at {off:#07X}");
            assert_eq!(cmd[1] & 0x0F, col, "column at {off:#07X}");
            assert_eq!(cmd[1] >> 4, 2, "screen at {off:#07X}");
            // Group 1 — the group whose variable-size base makes $6 a note
            // block. A different group would decode as another generator.
            assert_eq!(cmd[0] >> 5, 1, "generator group at {off:#07X}");
        }
    }

    #[test]
    fn big_q_notes_refuses_a_position_off_the_screen() {
        let Some(van) = vanilla() else { return };
        let err = build(
            &van,
            &TestRomSpec {
                big_q_unused5: Some(2),
                big_q_notes: Some([(27, 1), (12, 4)]),
                ..spec()
            },
        )
        .unwrap_err();
        assert!(err.contains("row is 0-26"), "{err}");
    }
}
