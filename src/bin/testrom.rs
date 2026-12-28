//! `testrom` — build a ROM for playtesting.
//!
//! Thin CLI over `smb3_rs::testrom`. All the ROM knowledge lives in the
//! library; this file only parses flags and does file I/O.

use std::fs;
use std::path::PathBuf;
use std::process;

use clap::Parser;

use smb3_rs::Options;
use smb3_rs::testrom::{self, Base, EnemyOverride, LayoutOverride, Placement, Reskin, TestRomSpec};

const DEFAULT_ROM: &str = "roms/Super Mario Bros. 3 (USA) (Rev 1).nes";
const DEFAULT_PRACTICE_IPS: &str = "patches/smb3practice_SE.ips";

/// Parse an `A:B` world-pair argument, both worlds 1-8.
///
/// `>` reads better and is accepted, but `:` is the documented spelling because
/// an unquoted `--portal 2>5` is a shell redirect, not an argument.
fn parse_world_pair(s: &str) -> Result<(u8, u8), String> {
    let (src, dst) =
        s.split_once([':', '>']).ok_or_else(|| format!("'{s}': expected A:B, e.g. 2:5"))?;
    let world = |t: &str| -> Result<u8, String> {
        t.trim()
            .trim_start_matches(['w', 'W'])
            .parse::<u8>()
            .ok()
            .filter(|n| (1..=8).contains(n))
            .ok_or_else(|| format!("'{t}': world must be 1-8"))
    };
    Ok((world(src)?, world(dst)?))
}

#[derive(Parser)]
#[command(
    name = "testrom",
    about = "Build a Super Mario Bros. 3 ROM for playtesting",
    long_about = "Build a playtest ROM by composing independent knobs: what levels to \
park on the map, whether the base map is vanilla or randomized, which world to start \
in, and how much of the map is walkable.\n\n\
By default the map is fully open — locks removed, water gaps bridged, and open \
movement patched in so Mario walks over level and fortress tiles without entering \
them. Pass --keep-locks when the locks are what you're testing.\n\n\
EXAMPLES:\n  \
  testrom --place 6F1                    park 6-F1 on tile 1 of World 1\n  \
  testrom --place 6F1 5F1 8B             park three levels on tiles 1, 2, 3\n  \
  testrom --place 3:8B                   park Bowser's Castle on tile 3\n  \
  testrom --place 5-7/1                  park 5-7's sub-area (area 1) on tile 1\n  \
  testrom --place 7A --world 7           test World 7's airship on its home map\n  \
  testrom --randomize --seed 12345       playtest a randomized overworld\n  \
  testrom --randomize --keep-locks       test lock placement on a real seed\n  \
  testrom --place-all 7F1                every numbered level in W1 becomes 7-F1\n  \
  testrom --list                         show every placeable level name"
)]
struct Cli {
    /// Vanilla ROM to build from.
    #[arg(short, long, default_value = DEFAULT_ROM)]
    rom: PathBuf,

    /// Output ROM path.
    #[arg(short, long, default_value = "test_level.nes")]
    output: PathBuf,

    /// Level(s) to park on numbered tiles, in order: "6F1", or "3:8B" to pick
    /// the tile. Names are case-insensitive and dashes are optional. Append
    /// "@ts10" to show the level under another tileset (its layout is copied
    /// into that tileset's bank), or "@raw13" to change the tileset byte alone.
    /// "5-7/1" places area 1 of 5-7 (its sub-area), numbered as `rominfo
    /// --level` prints them.
    #[arg(short, long, num_args = 1..)]
    place: Vec<String>,

    /// Replace every numbered level in the starting world with this one.
    #[arg(long, value_name = "LEVEL")]
    place_all: Option<String>,

    /// List every placeable level name and exit.
    #[arg(long)]
    list: bool,

    /// Include the 9 unreferenced beta stages as placeable names.
    #[arg(long)]
    beta: bool,

    /// Build on a randomized map instead of vanilla. Use when testing the
    /// overworld itself rather than a level's contents.
    #[arg(long)]
    randomize: bool,

    /// Seed for --randomize (default: random).
    #[arg(long)]
    seed: Option<u64>,

    /// Flag key for --randomize, e.g. SMB3R-01FFFD14.
    #[arg(long)]
    flags: Option<String>,

    /// Search seeds until the map satisfies this, e.g. "lock@w8:s2",
    /// "fort@w3>=2", "tile:0x54@w8". Implies --randomize.
    /// Classes: lock, gap, fortress, level, pipe, toadhouse, airship, bowser.
    #[arg(long, value_name = "PREDICATE")]
    require: Option<String>,

    /// Give this world a generated map instead of vanilla's layout
    /// (experimental). Repeatable; any world can be generated, only with
    /// Hammer Bro shuffle on. Implies --randomize.
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u8).range(1..=8))]
    generate_world: Vec<u8>,

    /// How many seeds --require may try before giving up.
    #[arg(long, default_value_t = 500)]
    search: usize,

    /// First seed --require tries. Ascending and reproducible; bump it to get
    /// a different map that still satisfies the predicate.
    #[arg(long, default_value_t = 1)]
    seed_from: u64,

    /// Starting world, 1-8 (default: the ROM's own).
    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=8))]
    world: Option<u8>,

    /// World-maze POC: keep each world's map progress across transitions
    /// instead of wiping it. Pair with --telepad for a way to leave a world.
    #[arg(long)]
    world_persist: bool,

    /// World-maze POC: a telepad pair, as A:B (e.g. --telepad 1:5). Stands on
    /// each world's first spade panel and teleports straight across with no
    /// transit room. Repeatable. Implies --world-persist.
    #[arg(long, value_name = "A:B", value_parser = parse_world_pair)]
    telepad: Vec<(u8, u8)>,

    /// Leave lock tiles in place (default: removed).
    #[arg(long)]
    keep_locks: bool,

    /// Leave water gaps in place (default: bridged).
    #[arg(long)]
    keep_gaps: bool,

    /// Apply the always-on gameplay patches (stomp fairness, real-time clock, MaCobra bundle) to a
    /// vanilla base. Use when playtesting one of them — a plain vanilla base
    /// does not contain them, so the test silently exercises vanilla instead.
    /// Ignored on a --randomize base, which already has them.
    #[arg(long)]
    patches: bool,

    /// Skip the open-movement patch, so tiles must be entered and cleared.
    ///
    /// **Required for anything that tests map completion.** Open movement is 13
    /// bytes at PRG010 `$CDBC` — the map power-up palette tables, which the
    /// engine's enterable-tile scan overruns into (`prg010.asm` documents the
    /// bug at `Map_EnterSpecialTiles`). The patched values include `$07` and
    /// `$08`, which are level-panel tiles, so panels match the "enterable
    /// special tile" list and the engine takes a branch that never calls
    /// `Map_MarkLevelComplete`. Completions are then silently never recorded:
    /// the M still appears — painted straight into nametable 2 — while
    /// `Map_Completions` stays zero, and nothing reads it back until a map
    /// rebuild. This cost a full session before it was found.
    #[arg(long)]
    no_walk: bool,

    /// Apply the open-movement records that don't clash with randomizer
    /// patches, instead of refusing. Open movement is then PARTIAL — verify
    /// in-game that you can actually walk where you need to.
    #[arg(long)]
    walk_skip_conflicts: bool,

    /// Start with these inventory items, up to 3, e.g. "hammer,leaf,fire".
    /// Run --list-items for the full set.
    #[arg(long, value_delimiter = ',')]
    starting_items: Vec<String>,

    /// Starting lives (only applied alongside --starting-items).
    #[arg(long, default_value_t = 5)]
    starting_lives: u8,

    /// Put bro encounters (Hammer / Boomerang / Heavy / Fire) on a 10-second clock.
    #[arg(long)]
    bro_battle_timer: bool,

    /// Gate the canoe on the Anchor: boats park one tile out of reach, and
    /// only an anchor used from the inventory while standing on a dock calls
    /// one alongside. Pair with `--starting-items anchor` to test the unlock.
    #[arg(long)]
    canoe_gate: bool,

    /// Move a Wandom seed's reveal to the level at W:ROW,COL (1-based world,
    /// map row and column), e.g. --obelisk-at 1:2,4. Beating that level then
    /// plays the 1-up and shows K. Needs --flags with Wands To Enter on ?.
    #[arg(long, value_parser = parse_obelisk_at)]
    obelisk_at: Option<(u8, (usize, usize))>,

    /// Move a hidden-worlds seed's world-number obelisk to the level at
    /// W:ROW,COL, as --obelisk-at does for Wandom's. Beating that level then
    /// plays the 1-up and shows every world number. Needs --flags with Hidden
    /// World Numbers on.
    #[arg(long, value_parser = parse_obelisk_at)]
    world_obelisk_at: Option<(u8, (usize, usize))>,

    /// Install the power-up gate: every ? block, brick, note and wood block
    /// pays a coin until its power-up is unlocked. Needs --flags with World
    /// Maze on (the unlock bits are maze SRAM, cleared on a new game). Use
    /// --powerup-key to make levels unlock them.
    #[arg(long)]
    powerup_gates: bool,

    /// Make the level at W:ROW,COL the key for a power-up, as ITEM@W:ROW,COL
    /// (e.g. --powerup-key mushroom@1:2,4). Beating it plays the 1-up and
    /// unlocks that power-up. ITEM is mushroom, flower, leaf, star, tanooki, frog or hammer.
    /// Repeatable. Needs --powerup-gates.
    #[arg(long, value_parser = parse_powerup_key)]
    powerup_key: Vec<testrom::PowerUpKey>,

    /// Let the Hammer item break fortress lock tiles on the map.
    #[arg(long)]
    hammer_locks: bool,

    /// Let the Hammer item break water-gap (bridge) tiles on the map.
    #[arg(long)]
    hammer_bridges: bool,

    /// Let Mario stomp swimming water enemies (Bloopers, Cheeps) from dry land.
    #[arg(long)]
    water_stomp: bool,

    /// Shuffle where each power-up sits in its row or pattern of look-alike
    /// blocks (Random Power Up locations), dealt from this seed.
    #[arg(long, value_name = "SEED")]
    powerup_locations: Option<u64>,

    /// Deal new places and widths for the floating platforms in fortress boss
    /// rooms (Boom-Boom Room), from this seed.
    #[arg(long, value_name = "SEED")]
    boom_boom_room: Option<u64>,

    /// Make 3-9 a Frog gate: a downward water current at its exit pipe, as
    /// Power-up Gates ships it. For a vanilla base (`--place 3-9`); a
    /// --randomize base with Power-up Gates on already has it.
    #[arg(long)]
    frog_gate: bool,

    /// Overwrite one enemy slot outright, as "PTR:SLOT:ID" in hex, e.g.
    /// "DA0F:1:66" to put a downward water current in the Coin Ship fight's
    /// second slot. Repeatable. Use to see what an object actually does in a
    /// room the randomizer's pools would never put it in.
    /// Append ":COL:ROW" (hex) to move the slot as well.
    #[arg(long, value_name = "PTR:SLOT:ID[:COL:ROW]")]
    set_enemy: Vec<String>,

    /// Overwrite layout bytes of a level, as "NAME:OFFSET:HEX", e.g.
    /// "2HB1:36:360814360A07". OFFSET is decimal, counted from the start of
    /// the layout (its 9-byte header is 0-8). Repeatable. Use to try different
    /// generator commands in a room.
    #[arg(long, value_name = "NAME:OFFSET:HEX")]
    set_layout: Vec<String>,

    /// Overwrite raw ROM bytes, as "OFFSET:HEX" with OFFSET a hex file offset
    /// (iNES header included, as every offset in rom_data is), e.g.
    /// "A9C5:00". Repeatable. Applied last, after every other edit, so it
    /// always wins. For trying an engine change before writing it properly.
    #[arg(long, value_name = "OFFSET:HEX")]
    poke: Vec<String>,

    /// Overwrite one world-map colour in every world, as "PAGE:INDEX:COLOR"
    /// with COLOR in hex, e.g. "0:1:16" paints palette page 0's index 1 red.
    /// Repeatable. A probe for which tiles and screens a colour slot reaches.
    #[arg(long, value_name = "PAGE:INDEX:COLOR")]
    map_color: Vec<String>,

    /// Open "Unused Level 5" -- the unreferenced test level holding eight Big
    /// [?] Block rooms -- from every Big [?] pipe in the game, landing 5-2's
    /// pipe in the room on this screen (0-7). Screen 3 reproduces 5-2's
    /// vanilla arrival column. Pair with --place 5-2.
    #[arg(long, value_name = "SCREEN", value_parser = clap::value_parser!(u8).range(0..=7))]
    bigq_unused5: Option<u8>,

    /// BG palette (0-7) for those rooms. The level's own 6 is the placeholder
    /// palette -- black and white. Real fortresses use 0, 1, 3 or 4.
    #[arg(long, value_name = "INDEX", default_value_t = 0,
          value_parser = clap::value_parser!(u8).range(0..=7))]
    bigq_palette: u8,

    /// Override where --bigq-unused5 puts the player, as "COL,YIDX". Y index
    /// is into LevelJct_YLHStarts: 0 = row 0, 4 = row 15, 5 = row 20,
    /// 6 = row 23. Use when a room's table entry lands badly.
    #[arg(long, value_name = "COL,YIDX")]
    bigq_aim: Option<String>,

    /// Retype screen 2's two coins as note blocks, so a player who rides its
    /// shaft to the floor can still climb to the Big [?] block instead of
    /// spending the room. Optionally takes their positions as "ROW,COL;ROW,COL";
    /// bare, it uses what a randomized ROM ships. Needs --bigq-unused5.
    #[arg(long, value_name = "ROW,COL;ROW,COL", num_args = 0..=1)]
    bigq_notes: Option<Option<String>>,

    /// List valid --starting-items names and exit.
    #[arg(long)]
    list_items: bool,

    /// Apply a whole IPS patch to the base before test edits. Repeatable.
    /// Use for the full practice ROM (level select + warp whistles) or
    /// anything in patches/ — unlike the default movement patch, this applies
    /// every record.
    #[arg(long, value_name = "PATH")]
    apply_ips: Vec<PathBuf>,

    /// Stop --apply-ips patches from rewriting the overworld maps. The full
    /// practice patch removes lock tiles as a side effect; this keeps the
    /// map you started with. (Enemy data is not protected.)
    #[arg(long)]
    protect_map: bool,

    /// Practice patch supplying open map movement.
    #[arg(long, default_value = DEFAULT_PRACTICE_IPS)]
    practice_ips: PathBuf,
}

fn die(msg: impl std::fmt::Display) -> ! {
    eprintln!("error: {msg}");
    process::exit(1);
}

/// Parse a `--place` item: `"6F1"`, `"3:6F1"` (tile number : level name), and
/// an optional tileset override suffix — `"1HB1@ts10"` copies the layout into
/// tileset 10's bank, `"4HB1@raw13"` changes the tileset byte alone.
fn parse_placement(spec: &str) -> Result<Placement, String> {
    let (rest, reskin) = match spec.split_once('@') {
        Some((rest, suffix)) => {
            let bad = || format!("bad tileset override in {spec:?} (expected @ts10 or @raw13)");
            let suffix = suffix.trim().to_lowercase();
            let reskin = if let Some(n) = suffix.strip_prefix("ts") {
                Reskin::Copy(n.parse().map_err(|_| bad())?)
            } else if let Some(n) = suffix.strip_prefix("raw") {
                Reskin::Raw(n.parse().map_err(|_| bad())?)
            } else {
                return Err(bad());
            };
            (rest, Some(reskin))
        }
        None => (spec, None),
    };
    match rest.split_once(':') {
        Some((slot, level)) => {
            let slot: u8 = slot
                .trim()
                .parse()
                .map_err(|_| format!("bad tile number in {spec:?} (expected e.g. 3:8B)"))?;
            Ok(Placement { level: level.trim().to_string(), slot: Some(slot), reskin })
        }
        None => Ok(Placement { level: rest.trim().to_string(), slot: None, reskin }),
    }
}

/// Parse a `--set-enemy` item: `"DA0F:1:66"` — enemy pointer, slot, object ID
/// — optionally followed by `":0B:14"`, a new column and row.
/// Everything is hex (a leading `0x` is accepted) except the slot, in decimal.
fn parse_set_enemy(spec: &str) -> Result<EnemyOverride, String> {
    fn hex(s: &str) -> &str {
        s.trim().trim_start_matches("0x").trim_start_matches("0X")
    }
    let bad =
        || format!("bad --set-enemy {spec:?} (expected PTR:SLOT:ID[:COL:ROW], e.g. DA0F:1:66)");
    let byte = |s: &str| u8::from_str_radix(hex(s), 16).map_err(|_| bad());
    let parts: Vec<&str> = spec.split(':').collect();
    let pos = match parts.len() {
        3 => None,
        5 => Some((byte(parts[3])?, byte(parts[4])?)),
        _ => return Err(bad()),
    };
    let enemy_ptr = u16::from_str_radix(hex(parts[0]), 16).map_err(|_| bad())?;
    if !(0xC000..=0xDFFF).contains(&enemy_ptr) {
        return Err(format!("enemy pointer ${enemy_ptr:04X} is outside $C000-$DFFF"));
    }
    Ok(EnemyOverride {
        enemy_ptr,
        slot: parts[1].trim().parse().map_err(|_| bad())?,
        id: byte(parts[2])?,
        pos,
    })
}

/// Parse a `--poke` item: `"A9C5:00"` — a hex file offset and the hex bytes
/// to write there.
fn parse_poke(spec: &str) -> Result<(usize, Vec<u8>), String> {
    let bad = || format!("bad --poke {spec:?} (expected OFFSET:HEX, e.g. A9C5:00)");
    let (offset, hex) = spec.split_once(':').ok_or_else(bad)?;
    let offset =
        usize::from_str_radix(offset.trim().trim_start_matches("0x"), 16).map_err(|_| bad())?;
    let hex = hex.trim();
    if hex.is_empty() || hex.len() % 2 != 0 {
        return Err(bad());
    }
    let bytes = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| bad()))
        .collect::<Result<Vec<u8>, String>>()?;
    Ok((offset, bytes))
}

/// Parse a `--map-color` item: `"0:1:16"` — palette page, colour index, and
/// the NES colour in hex.
fn parse_map_color(spec: &str) -> Result<(u8, u8, u8), String> {
    let bad = || format!("bad --map-color {spec:?} (expected PAGE:INDEX:COLOR, e.g. 0:1:16)");
    let parts: Vec<&str> = spec.split(':').map(str::trim).collect();
    let [page, index, color] = parts[..] else { return Err(bad()) };
    let page: u8 = page.parse().map_err(|_| bad())?;
    let index: u8 = index.parse().map_err(|_| bad())?;
    let color = u8::from_str_radix(color.trim_start_matches("0x"), 16).map_err(|_| bad())?;
    if page > 3 || index > 3 || color > 0x3F {
        return Err(bad());
    }
    Ok((page, index, color))
}

/// Parse a `--set-layout` item: `"2HB1:36:360814360A07"` — level name, decimal
/// byte offset into its layout, and the hex bytes to write there.
fn parse_set_layout(spec: &str) -> Result<LayoutOverride, String> {
    let bad = || format!("bad --set-layout {spec:?} (expected NAME:OFFSET:HEX, e.g. 2HB1:36:3608)");
    let mut parts = spec.rsplitn(3, ':');
    let (hex, offset, level) = match (parts.next(), parts.next(), parts.next()) {
        (Some(h), Some(o), Some(l)) => (h.trim(), o, l),
        _ => return Err(bad()),
    };
    if hex.is_empty() || hex.len() % 2 != 0 {
        return Err(bad());
    }
    let bytes = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| bad()))
        .collect::<Result<Vec<u8>, String>>()?;
    Ok(LayoutOverride {
        level: level.trim().to_string(),
        offset: offset.trim().parse().map_err(|_| bad())?,
        bytes,
    })
}

/// `--obelisk-at W:ROW,COL`.
fn parse_obelisk_at(s: &str) -> Result<(u8, (usize, usize)), String> {
    let bad = || format!("expected W:ROW,COL (e.g. 1:2,4), got {s:?}");
    let (w, rc) = s.split_once(':').ok_or_else(bad)?;
    let (r, c) = rc.split_once(',').ok_or_else(bad)?;
    let n = |x: &str| x.trim().parse().map_err(|_| bad());
    Ok((w.trim().parse().map_err(|_| bad())?, (n(r)?, n(c)?)))
}

/// `ITEM@W:ROW,COL` for --powerup-key.
fn parse_powerup_key(s: &str) -> Result<testrom::PowerUpKey, String> {
    let (item, cell) = s
        .split_once('@')
        .ok_or_else(|| format!("expected ITEM@W:ROW,COL (e.g. leaf@1:2,4), got {s:?}"))?;
    let (world, cell) = parse_obelisk_at(cell)?;
    Ok(testrom::PowerUpKey { item: item.trim().to_string(), world, cell })
}

fn main() {
    let cli = Cli::parse();

    if cli.list_items {
        for &(name, id, display) in smb3_rs::ITEMS {
            println!("{name:<20} 0x{id:02X}  {display}");
        }
        return;
    }

    let vanilla =
        fs::read(&cli.rom).unwrap_or_else(|e| die(format!("reading {}: {e}", cli.rom.display())));

    if cli.list {
        match testrom::list_levels(&vanilla, cli.beta) {
            Ok(names) => {
                for name in names {
                    println!("{name}");
                }
                return;
            }
            Err(e) => die(e),
        }
    }

    // Randomizer options only matter with --randomize; reject the combination
    // that silently does nothing rather than pretending it worked.
    let randomize = cli.randomize || cli.require.is_some() || !cli.generate_world.is_empty();
    if !randomize && (cli.seed.is_some() || cli.flags.is_some()) {
        die("--seed/--flags require --randomize (vanilla base ignores them)");
    }
    if cli.require.is_some() && cli.seed.is_some() {
        die("--require searches for a seed; drop --seed (or use --seed-from)");
    }

    let base = if randomize {
        let mut options = match &cli.flags {
            Some(key) => Options::from_flag_key(key)
                .unwrap_or_else(|e| die(format!("invalid --flags value: {e}"))),
            None => Options::default(),
        };
        for &w in &cli.generate_world {
            options.generated_worlds |= 1 << (w - 1);
        }

        let seed = match &cli.require {
            Some(spec) => {
                let req = testrom::Requirement::parse(spec).unwrap_or_else(|e| die(e));
                eprintln!("searching for {} ...", req.describe());
                match testrom::search_seed(&vanilla, &options, &req, cli.seed_from, cli.search)
                    .unwrap_or_else(|e| die(e))
                {
                    Some(hit) => {
                        for line in &hit.report {
                            eprintln!("  {line}");
                        }
                        eprintln!("  (tried {} seed(s))\n", hit.tried);
                        hit.seed
                    }
                    None => die(format!(
                        "no seed satisfying {} in {} tried from {}\n       \
                         raise --search, change --seed-from, or relax the predicate",
                        req.describe(),
                        cli.search,
                        cli.seed_from
                    )),
                }
            }
            None => cli.seed.unwrap_or_else(rand::random),
        };
        Base::Randomized { seed, options: Box::new(options) }
    } else {
        Base::Vanilla
    };

    let movement_patch = if cli.no_walk {
        None
    } else {
        match fs::read(&cli.practice_ips) {
            Ok(bytes) => Some(bytes),
            Err(e) => die(format!(
                "reading {}: {e}\n       pass --no-walk to build without open movement",
                cli.practice_ips.display()
            )),
        }
    };

    // "COL,YIDX" -> (col, Y-start index). This overrides where --bigq-unused5
    // drops the player, which is how a badly-landing room gets re-aimed.
    let big_q_aim = cli.bigq_aim.as_deref().map(|a| {
        let (c, y) = a
            .split_once(',')
            .unwrap_or_else(|| die(format!("--bigq-aim wants \"COL,YIDX\", got \"{a}\"")));
        let col: u8 = c.trim().parse().unwrap_or_else(|_| die(format!("bad column \"{c}\"")));
        let y_idx: u8 = y.trim().parse().unwrap_or_else(|_| die(format!("bad Y index \"{y}\"")));
        if col > 15 || y_idx > 7 {
            die("--bigq-aim: column is 0-15, Y index 0-7".to_string());
        }
        (col, y_idx)
    });

    // "ROW,COL;ROW,COL" -> the two note-block positions --bigq-notes writes over
    // screen 2's coins. Ranges are checked in testrom.rs, next to the write.
    let big_q_notes = cli.bigq_notes.as_ref().map(|given| {
        let Some(n) = given.as_deref() else { return testrom::unused5_screen2_notes() };
        let pair = |p: &str| -> (u8, u8) {
            p.split_once(',')
                .and_then(|(r, c)| Some((r.trim().parse().ok()?, c.trim().parse().ok()?)))
                .unwrap_or_else(|| die(format!("--bigq-notes wants \"ROW,COL\", got \"{p}\"")))
        };
        let (a, b) = n
            .split_once(';')
            .unwrap_or_else(|| die(format!("--bigq-notes wants two ROW,COL pairs, got \"{n}\"")));
        [pair(a), pair(b)]
    });
    if big_q_notes.is_some() && cli.bigq_unused5.is_none() {
        die("--bigq-notes needs --bigq-unused5".to_string());
    }

    let placements: Vec<Placement> =
        cli.place.iter().map(|s| parse_placement(s).unwrap_or_else(|e| die(e))).collect();

    let set_enemies: Vec<EnemyOverride> =
        cli.set_enemy.iter().map(|s| parse_set_enemy(s).unwrap_or_else(|e| die(e))).collect();

    let set_layouts: Vec<LayoutOverride> =
        cli.set_layout.iter().map(|s| parse_set_layout(s).unwrap_or_else(|e| die(e))).collect();

    let map_colors: Vec<(u8, u8, u8)> =
        cli.map_color.iter().map(|s| parse_map_color(s).unwrap_or_else(|e| die(e))).collect();

    let pokes: Vec<(usize, Vec<u8>)> =
        cli.poke.iter().map(|s| parse_poke(s).unwrap_or_else(|e| die(e))).collect();

    let starting_items: Vec<u8> = cli
        .starting_items
        .iter()
        .map(|name| {
            smb3_rs::item_id(name).unwrap_or_else(|| {
                let valid: Vec<&str> = smb3_rs::ITEMS.iter().map(|&(n, _, _)| n).collect();
                die(format!("unknown item {name:?}\n       valid: {}", valid.join(", ")))
            })
        })
        .collect();

    if starting_items.len() > 3 {
        die(format!(
            "at most 3 starting items (got {}) — the inventory has 3 slots",
            starting_items.len()
        ));
    }

    // Labelled by filename: the label is what the write log and any collision
    // report name, so a second patch clashing with the first is legible.
    let extra_patches: Vec<(String, Vec<u8>)> = cli
        .apply_ips
        .iter()
        .map(|p| {
            let bytes =
                fs::read(p).unwrap_or_else(|e| die(format!("reading {}: {e}", p.display())));
            let label = p
                .file_name()
                .map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned());
            (label, bytes)
        })
        .collect();

    let spec = TestRomSpec {
        base,
        placements,
        place_all: cli.place_all.clone(),
        world: cli.world,
        extra_patches,
        protect_map: cli.protect_map,
        movement_patch,
        always_on_patches: cli.patches,
        walk_skip_conflicts: cli.walk_skip_conflicts,
        world_persist: cli.world_persist,
        telepads: cli.telepad.clone(),
        remove_locks: !cli.keep_locks,
        remove_gaps: !cli.keep_gaps,
        starting_items,
        starting_lives: cli.starting_lives,
        bro_battle_timer: cli.bro_battle_timer,
        canoe_gate: cli.canoe_gate,
        obelisk_at: cli.obelisk_at,
        world_obelisk_at: cli.world_obelisk_at,
        powerup_gates: cli.powerup_gates,
        powerup_keys: cli.powerup_key.clone(),
        hammer_breaks_locks: cli.hammer_locks,
        hammer_breaks_bridges: cli.hammer_bridges,
        water_stomp: cli.water_stomp,
        powerup_locations: cli.powerup_locations,
        boom_boom_room: cli.boom_boom_room,
        frog_gate: cli.frog_gate,
        include_beta: cli.beta,
        big_q_unused5: cli.bigq_unused5,
        big_q_palette: Some(cli.bigq_palette),
        big_q_notes,
        big_q_aim,
        set_enemies,
        set_layouts,
        map_colors,
    };

    let mut built = testrom::build(&vanilla, &spec).unwrap_or_else(|e| die(e));

    // Last, so a poke overrides whatever the build wrote there.
    for (offset, bytes) in &pokes {
        let end = offset + bytes.len();
        if *offset < 0x10 || end > built.bytes.len() {
            die(format!("--poke {offset:#07X} is outside the ROM's PRG/CHR data"));
        }
        let old = &built.bytes[*offset..end];
        let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02X}")).collect::<Vec<_>>().join(" ");
        built.report.push(format!("poke {offset:#07X}: {} -> {}", hex(old), hex(bytes)));
        built.bytes[*offset..end].copy_from_slice(bytes);
    }

    fs::write(&cli.output, &built.bytes)
        .unwrap_or_else(|e| die(format!("writing {}: {e}", cli.output.display())));

    for line in &built.report {
        eprintln!("  {line}");
    }
    eprintln!("\nWrote {}", cli.output.display());
}
