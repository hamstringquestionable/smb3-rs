use clap::Parser;
use std::fs;
use std::path::PathBuf;
use std::process;

use smb3_rs::{
    DamageSystem, DejaVuMode, EnemyMode, HazardLimit, HintMode, ITEMS, MAZE_WANDS_WANDOM, Options,
    PiranhaMode, STARTING_LIVES_VALUES, SpecialSuits, SuitBlocks, Tri, WildChaser,
    item_display_name, item_id,
};

/// Human-readable label for a tri-state flag in the run summary.
fn tri_str(t: Tri) -> &'static str {
    match t {
        Tri::Off => "off",
        Tri::On => "on",
        Tri::Maybe => "maybe (seed decides)",
    }
}

/// Parse a NES color byte from hex ("16", "0x16", "$16") and require it to be
/// chromatic (hue nibble 1-C, value <= 0x3C) so the palette scheme has a hue
/// to anchor on.
fn parse_nes_color(s: &str) -> Result<u8, String> {
    let hex = s.trim_start_matches("0x").trim_start_matches("0X").trim_start_matches('$');
    let n = u8::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
    let hue = n & 0x0F;
    if n <= 0x3C && (1..=0x0C).contains(&hue) {
        Ok(n)
    } else {
        Err(format!(
            "0x{n:02X} is not a chromatic NES color (need value <= 0x3C with low nibble 1-C; grays/blacks can't anchor a color scheme)"
        ))
    }
}

/// CLI validator for `--starting-lives` — only the four canonical values
/// that map cleanly to the 2-bit flag-key encoding are accepted.
fn parse_starting_lives(s: &str) -> Result<u8, String> {
    let n: u8 = s.parse().map_err(|e: std::num::ParseIntError| e.to_string())?;
    if STARTING_LIVES_VALUES.contains(&n) {
        Ok(n)
    } else {
        Err(format!(
            "must be one of {} (got {})",
            STARTING_LIVES_VALUES.iter().map(u8::to_string).collect::<Vec<_>>().join(", "),
            n
        ))
    }
}

/// CLI validator for `--maze-wands`: 0-7, or `?` (also `wandom`) for Wandom.
fn parse_maze_wands(s: &str) -> Result<u8, String> {
    if s == "?" || s.eq_ignore_ascii_case("wandom") {
        return Ok(MAZE_WANDS_WANDOM);
    }
    match s.parse::<u8>() {
        Ok(n) if n <= 7 => Ok(n),
        _ => Err(format!("must be 0-7 or ? (got {s})")),
    }
}

/// clap value parser for the per-class enemy flags (off/shuffle/wild).
fn parse_enemy_mode(s: &str) -> Result<EnemyMode, String> {
    match s {
        "off" => Ok(EnemyMode::Off),
        "shuffle" => Ok(EnemyMode::Shuffle),
        "wild" => Ok(EnemyMode::Wild),
        _ => Err("valid values: off, shuffle, wild".to_string()),
    }
}

/// clap value parser for `--damage` (standard/japanese/ohko).
fn parse_damage(s: &str) -> Result<DamageSystem, String> {
    match s {
        "standard" => Ok(DamageSystem::Standard),
        "japanese" => Ok(DamageSystem::Japanese),
        "ohko" => Ok(DamageSystem::OneHitKo),
        _ => Err("valid values: standard, japanese, ohko".to_string()),
    }
}

/// clap value parser for `--limit-hazards` (off/some/all).
fn parse_hazard_limit(s: &str) -> Result<HazardLimit, String> {
    match s {
        "off" => Ok(HazardLimit::Off),
        "some" => Ok(HazardLimit::Sparse),
        "all" => Ok(HazardLimit::All),
        _ => Err("valid values: off, some, all".to_string()),
    }
}

/// clap value parser for `--deja-vu` (off/double/wild).
fn parse_deja_vu(s: &str) -> Result<DejaVuMode, String> {
    match s {
        "off" => Ok(DejaVuMode::Off),
        "double" => Ok(DejaVuMode::Double),
        "wild" => Ok(DejaVuMode::Wild),
        _ => Err("valid values: off, double, wild".to_string()),
    }
}

/// clap value parser for `--hints` (off/some/most/full).
fn parse_hints(s: &str) -> Result<HintMode, String> {
    match s {
        "off" => Ok(HintMode::Off),
        "some" => Ok(HintMode::Partial),
        "most" => Ok(HintMode::Most),
        "full" => Ok(HintMode::Full),
        _ => Err("valid values: off, some, most, full".to_string()),
    }
}

/// clap value parser for `--suit-blocks` (off/on/wild).
fn parse_suit_blocks(s: &str) -> Result<SuitBlocks, String> {
    match s {
        "off" => Ok(SuitBlocks::Off),
        "on" => Ok(SuitBlocks::On),
        "wild" => Ok(SuitBlocks::Wild),
        _ => Err("valid values: off, on, wild".to_string()),
    }
}

/// clap value parser for `--special-suits` (off/shell).
fn parse_special_suits(s: &str) -> Result<SpecialSuits, String> {
    match s {
        "off" => Ok(SpecialSuits::Off),
        "shell" => Ok(SpecialSuits::Shell),
        _ => Err("valid values: off, shell".to_string()),
    }
}

/// clap value parser for `--piranha-shuffle` (off/on/wild).
fn parse_piranha(s: &str) -> Result<PiranhaMode, String> {
    match s {
        "off" => Ok(PiranhaMode::Off),
        "on" => Ok(PiranhaMode::On),
        "wild" => Ok(PiranhaMode::Wild),
        _ => Err("valid values: off, on, wild".to_string()),
    }
}

/// A whole `--wild-injections` value. Newtype rather than a bare
/// `Vec<WildChaser>` because clap's derive reads a `Vec` field as a repeatable
/// single-value arg, and would then expect the parser below to return one
/// `WildChaser` per occurrence — a mismatch that panics at runtime rather than
/// failing to compile (see `cli_parses_a_chaser_set`). Wrapping keeps the
/// whole set in one parser, which is what makes `off` and `all` expressible.
#[derive(Clone, Debug)]
struct ChaserSet(Vec<WildChaser>);

/// clap value parser for `--wild-injections`: a comma-separated set of chasers
/// (`sun`, `lakitu`, `bass`), `all` for every one, or `off` for none. Returned
/// in `WildChaser::ALL` order, which is the order the flag key stores.
fn parse_wild_injections(s: &str) -> Result<ChaserSet, String> {
    const VALID: &str = "valid values: off, all, or a comma-separated set of sun, lakitu, bass";
    if s == "off" || s.is_empty() {
        return Ok(ChaserSet(Vec::new()));
    }
    if s == "all" {
        return Ok(ChaserSet(WildChaser::ALL.to_vec()));
    }
    let mut out = Vec::new();
    for part in s.split(',') {
        let part = part.trim();
        let Some(&c) = WildChaser::ALL.iter().find(|c| c.name() == part) else {
            return Err(format!("unknown chaser {part:?} -- {VALID}"));
        };
        if !out.contains(&c) {
            out.push(c);
        }
    }
    out.sort();
    Ok(ChaserSet(out))
}

/// clap value parser for the tri-state flags (off/on/maybe).
fn parse_tri(s: &str) -> Result<Tri, String> {
    match s {
        "off" => Ok(Tri::Off),
        "on" => Ok(Tri::On),
        "maybe" => Ok(Tri::Maybe),
        _ => Err("valid values: off, on, maybe".to_string()),
    }
}

#[derive(Parser)]
#[command(name = "smb3-rs", version, about = "Super Mario Bros. 3 Randomizer")]
struct Cli {
    /// Path to the SMB3 ROM file (user must provide their own)
    rom: PathBuf,

    /// Random seed (default: random)
    #[arg(long)]
    seed: Option<u64>,

    /// Output file path (default: smb3-rs_<seed>.ips or .nes)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Output a patched ROM instead of an IPS patch
    #[arg(long)]
    patched_rom: bool,

    /// Disable power-up randomization
    #[arg(long)]
    no_powerups: bool,

    /// Random Power Up locations: a power-up in a row or pattern of look-alike
    /// blocks trades places with the plain blocks around it
    #[arg(long)]
    powerup_locations: bool,

    /// Boom-Boom Room: new places and widths for the floating platforms in
    /// fortress boss rooms
    #[arg(long)]
    boom_boom_room: bool,

    /// Disable player color randomization (keep the brothers' vanilla outfits)
    #[arg(long)]
    no_palettes: bool,

    /// Keep the full-screen flash/fade animation (the "Remove Flashing"
    /// accessibility patch is on by default). Cosmetic; not in the flag key.
    #[arg(long)]
    keep_flashing: bool,

    /// Keep vanilla's own king rescue dialogue instead of a randomized quote.
    /// Cosmetic; not in the flag key, and consumes the same RNG either way.
    #[arg(long)]
    vanilla_king_quotes: bool,

    /// Turn every fireball into a heart (MaCobra52). Cosmetic; not in the
    /// flag key. Overrides a --sprite-patch that redraws fireballs too.
    #[arg(long)]
    fireball_hearts: bool,

    /// Give each level its own song remap. Cosmetic; not in the flag key,
    /// and moves no other part of the seed.
    #[arg(long)]
    level_music: bool,

    /// Recolor levels, enemies, and world maps with a random theme (world
    /// colors). Independent of player colors.
    /// Cosmetic; not encoded in the flag key.
    #[arg(long)]
    themed_palettes: bool,

    /// Anchor the character palettes on a chosen NES color (hex, e.g. "16" or
    /// "0x12"): Mario wears it, Luigi and the suits are derived from it.
    /// Must be a chromatic NES color (hue nibble 1-C, value <= 0x3C).
    /// Cosmetic; requires palettes enabled. Default: random colors.
    #[arg(long, value_parser = parse_nes_color)]
    player_color: Option<u8>,

    /// Enable world order randomization
    #[arg(long)]
    world_order: bool,

    /// Number of worlds before Dark Land (0-7, default 7; 0 starts the game in
    /// Dark Land itself. Requires --world-order; ignored under --world-maze,
    /// which always uses all eight worlds)
    #[arg(long, default_value_t = 7, value_parser = clap::value_parser!(u8).range(0..=7))]
    world_count: u8,

    /// World maze: the eight maps become one Metroidvania, linked by telepads,
    /// with cross-world locks and a whistle that fast-travels between visited
    /// worlds. Forces --world-order on.
    #[arg(long)]
    world_maze: bool,

    /// Wands Bowser's castle demands in world-maze mode (0-7, default 3), or `?`
    /// for Wandom: the seed rolls a number from --wandom-min to --wandom-max
    /// (default 2-6) and hides it behind an obelisk level
    #[arg(long, default_value_t = 3, value_parser = parse_maze_wands)]
    maze_wands: u8,

    /// Wandom's lowest possible wand count (0-7). Only read with --maze-wands ?
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(0..=7))]
    wandom_min: u8,

    /// Wandom's highest possible wand count (0-7). Only read with --maze-wands ?
    #[arg(long, default_value_t = 6, value_parser = clap::value_parser!(u8).range(0..=7))]
    wandom_max: u8,

    /// Lock ways forward behind the item that opens them, with the item placed
    /// where it can be reached without it. Today that is the boats: canoes park
    /// one tile offshore and calling one over means using an Anchor while
    /// standing on a dock. Requires --world-maze; ignored without it.
    #[arg(long)]
    item_gates: bool,

    /// Lock each power-up behind a key level, drawn as a dancing flower. Until
    /// it is beaten, that power-up's blocks give a coin; Big ? suit boxes give
    /// 1-ups and suit blocks only what is unlocked. Levels that need a power-up
    /// to finish never come before their keys. Turns Special Suits off.
    /// Requires --world-maze; ignored without it.
    #[arg(long)]
    powerup_gates: bool,

    /// Let a telepad join any two depths of the maze rather than capping the
    /// jump. Allows big jumps, does not force them, but they become common:
    /// routes run about a level shorter. Requires --world-maze.
    #[arg(long)]
    uncapped_pad_jumps: bool,

    /// Hide the world number — the banner on entering a world and both status
    /// bars show × — until the player beats a second obelisk level. Requires
    /// --world-maze.
    #[arg(long)]
    hidden_worlds: bool,

    /// Maze Lite: worlds come in small groups along the route (mostly pairs,
    /// World 8 alone); warp pads, locks and moved fortresses stay inside a
    /// group, and one or two World 8 fortresses can move to earlier worlds.
    /// Requires --world-maze.
    #[arg(long)]
    maze_lite: bool,

    /// Enable Big ? Block randomization
    #[arg(long)]
    big_q_blocks: bool,

    /// Keep autoscrollers enabled (they are disabled by default)
    #[arg(long)]
    keep_autoscroll: bool,

    /// Disable chest/reward item randomization
    #[arg(long)]
    no_chest_items: bool,

    /// Keep warp whistles (they are removed by default)
    #[arg(long)]
    keep_whistles: bool,

    /// Disable airship shuffle (on by default)
    #[arg(long)]
    no_shuffle_airships: bool,

    /// Disable Hammer Bro location shuffle (on by default)
    #[arg(long)]
    no_shuffle_hammer_bros: bool,

    /// Add extra hammer-breakable rocks (W1 6,5 and W8 3,37 decorations):
    /// off, on, or maybe (the seed decides, hidden from the flag key). Default: off.
    #[arg(long, default_value = "off", value_parser = parse_tri)]
    more_hammer_rocks: Tri,

    /// 8s are Wild: enable the W8 Dark World canoe (screen 0) and extra paths
    /// (screen 2): off, on, or maybe (the seed decides, hidden from the flag
    /// key). Default: off.
    #[arg(long, default_value = "off", value_parser = parse_tri)]
    eights_are_wild: Tri,

    /// Antechamber shuffle: the levels that open with an entry area piping
    /// into the level's interior (2-Pyr, 4-3, 5-2, 5-3, 6-6, 6-9, 7-1, 7-4,
    /// 7-5, 7-6, 7-7, plus beta stage β4 when --include-beta-stages is set)
    /// get their interiors randomly permuted, so one level's entry pipe can
    /// drop into another's interior: off, on, or maybe (the seed decides,
    /// hidden from the flag key). Default: off.
    #[arg(long, default_value = "off", value_parser = parse_tri)]
    antechamber_shuffle: Tri,

    /// Disable card speed clear (one-of-each skips cutscene, on by default)
    #[arg(long)]
    no_card_speed_clear: bool,

    /// Keep N-card (N-Spade) panels on the overworld map (removed by default)
    #[arg(long)]
    keep_n_cards: bool,

    /// Keep the wand falling cutscene after defeating a Koopaling (skipped by default)
    #[arg(long)]
    keep_wand_cutscene: bool,

    /// Keep vanilla boss hitboxes (adjusted by default for easier hits on Bowser/Koopalings)
    #[arg(long)]
    keep_boss_hitboxes: bool,

    /// Keep vanilla Koopaling stomp counts (3 hits each; randomized 1–5 per Koopaling by default)
    #[arg(long)]
    keep_koopaling_stomps: bool,

    /// Keep vanilla Boom-Boom stomp counts (3 hits each; randomized 1–5 per fortress by default)
    #[arg(long)]
    keep_boomboom_stomps: bool,

    /// Make Koopalings vulnerable to thrown hammers (off by default)
    #[arg(long)]
    hammer_vulnerable_koopalings: bool,

    /// Randomize which Koopaling appears in each world (off by default)
    #[arg(long)]
    random_koopalings: bool,

    /// Hammer item also breaks fortress lock tiles on the overworld map:
    /// off, on, or maybe (the seed decides, hidden from the flag key). Default: off.
    #[arg(long, default_value = "off", value_parser = parse_tri)]
    hammer_breaks_locks: Tri,

    /// Hammer item also breaks water gap (bridge) tiles on the overworld map:
    /// off, on, or maybe (the seed decides, hidden from the flag key). Default: off.
    #[arg(long, default_value = "off", value_parser = parse_tri)]
    hammer_breaks_bridges: Tri,

    /// Angry Sun begins swooping immediately on spawn (MaCobra52's "Early Sun" patch)
    #[arg(long)]
    early_sun: bool,

    /// Gate wandering Hammer Bros' overworld movement so they roam less aggressively ("Limit Bro Movement" patch)
    #[arg(long)]
    limit_bro_movement: bool,

    /// Hammer / Boomerang / Heavy / Fire Bro encounters start with a 10-second clock
    #[arg(long)]
    bro_battle_timer: bool,

    /// What a hit does: standard (demote one tier), japanese (any power-up drops to Small; MaCobra52's patch) or ohko (any hit kills)
    #[arg(long, default_value = "standard", value_parser = parse_damage)]
    damage: DamageSystem,

    /// Toad / Mushroom Houses can be visited any number of times (MaCobra52's "Infinite use Mushroom Houses" patch)
    #[arg(long)]
    infinite_mushroom_houses: bool,

    /// Skip the entry-input-lock and shorten the exit transition for Toad / Mushroom Houses (MaCobra52)
    #[arg(long)]
    fast_mushroom_house: bool,

    /// Reduce tail-swipe slowdown; bundles a slight flight-time cut and 7-6 wall adjustment so level design holds (MaCobra52)
    #[arg(long)]
    faster_tail_speed: bool,

    /// Game Over no longer wipes reserve inventory, world map progress, or card state (MaCobra52)
    #[arg(long)]
    no_game_over_penalty: bool,

    /// Permadeath challenge mode: no 1-Ups anywhere, and Game Over ends the run (MaCobra52's "No Extra Lives" + "No Continues")
    #[arg(long)]
    mariomon: bool,

    /// Speed up Frog-Suit swimming and running ("Faster Frog", tail-attack-while-swimming compatible)
    #[arg(long)]
    faster_frog: bool,

    /// Keep 7-6's arrow lifts at their vanilla speed (they move a little over 2x by default)
    #[arg(long)]
    slow_arrow_lifts: bool,

    /// Defeated Lakitus stay down instead of coming back
    #[arg(long)]
    lakitu_stays_down: bool,

    /// Shuffle which bonus room each Big ? pipe opens, drawing from 19 rooms: the 11 vanilla ones plus 8 in the unreferenced "Unused Level 5". Off by default
    #[arg(long)]
    shuffle_big_q_rooms: bool,

    /// Every 1-Up Mushroom becomes a Poison Mushroom that hurts you (MaCobra52's "All 1UPs are Poison Mushrooms" patch)
    #[arg(long)]
    poison_mushrooms: bool,

    /// Small Mario grabbing a Fire Flower or suit gets its power without turning Big first (MaCobra52's "Easy Power-up System" patch)
    #[arg(long)]
    modern_powerups: bool,

    /// Suit Blocks: off, on or wild (bare `--suit-blocks` = on). Blocks hand
    /// out a colour-cycling mushroom that shows what it is only when taken.
    /// `on`: a star, Tanooki, Frog or Hammer Suit, from ? blocks alongside
    /// flower and leaf, and from every brick, note and wood star. `wild`: every
    /// power-up block is one (or, about 1 in 6, a plain star), giving Fire
    /// Flower, Super Leaf or a suit; small Mario gets a mushroom.
    /// Needs the power-up reroll (no effect with --no-powerups)
    #[arg(long, default_value = "off", num_args = 0..=1, default_missing_value = "on",
          value_parser = parse_suit_blocks)]
    suit_blocks: SuitBlocks,

    /// Special Suits: off or shell (default: off). `shell` adds the Shell Suit —
    /// a green Hammer Suit that ducks under fireballs, stomps like a Kuribo's
    /// Shoe and walks on munchers, but throws no hammers — to Wild suit
    /// blocks, and to Big ? blocks in place of the Mushroom box (upside-down).
    /// Needs `--suit-blocks wild` or `--big-q-blocks`
    #[arg(long, default_value = "off", value_parser = parse_special_suits)]
    special_suits: SpecialSuits,

    /// Piranha shuffle: release the two W7 piranha plant levels into the level
    /// pool — off, on, or wild (default: off). `on` = their plant sprites follow
    /// them; `wild` = plants scatter onto ~1 random level slot per world instead.
    #[arg(long, default_value = "off", value_parser = parse_piranha)]
    piranha_shuffle: PiranhaMode,

    /// Disable spade-game shuffle (on by default; off keeps vanilla spade positions)
    #[arg(long)]
    no_shuffle_spade_games: bool,

    /// Disable Toad House shuffle (on by default; off keeps vanilla Toad House positions)
    #[arg(long)]
    no_shuffle_toad_houses: bool,

    /// Disable hand-trap level slots (on by default; ~10% of levels become visible 0xE6 hand-traps that grab the player on arrival)
    #[arg(long)]
    no_hands_levels: bool,

    /// Troll-pipe level slots (up to one regular level per world W2-W8
    /// disguised as a pipe tile): off, on, or maybe (the seed decides, hidden
    /// from the flag key). Default: on.
    #[arg(long, default_value = "on", value_parser = parse_tri)]
    troll_pipes: Tri,

    /// Include ~9 unreferenced beta levels in the overworld shuffle pool (off by default)
    #[arg(long)]
    include_beta_stages: bool,

    /// For each W1-W7, independently coin-flip to swap Mario's start tile with
    /// the airship tile. W8 is never swapped. Off by default.
    #[arg(long)]
    swap_start_airship: bool,

    /// Cosmetic: every inventory item displays as the Anchor sprite while
    /// keeping its original behavior. Covers the world-map reserve grid,
    /// Toad House chests, in-level treasure boxes, and the Princess letter
    /// cutscene.
    #[arg(long)]
    anchor_visuals: bool,

    /// Ground enemies: off, shuffle, or wild (default: shuffle)
    #[arg(long, default_value = "shuffle", value_parser = parse_enemy_mode)]
    ground: EnemyMode,

    /// Shell enemies: off, shuffle, or wild (default: shuffle)
    #[arg(long, default_value = "shuffle", value_parser = parse_enemy_mode)]
    shell: EnemyMode,

    /// Flying enemies: off, shuffle, or wild (default: shuffle)
    #[arg(long, default_value = "shuffle", value_parser = parse_enemy_mode)]
    flying: EnemyMode,

    /// Piranha plant variants: off, shuffle, or wild (default: shuffle)
    #[arg(long, default_value = "shuffle", value_parser = parse_enemy_mode)]
    piranhas: EnemyMode,

    /// Ghost house enemies: off, shuffle, or wild (default: shuffle)
    #[arg(long, default_value = "shuffle", value_parser = parse_enemy_mode)]
    ghosts: EnemyMode,

    /// Thwomp variants: off, shuffle, or wild (default: off)
    #[arg(long, default_value = "off", value_parser = parse_enemy_mode)]
    thwomps: EnemyMode,

    /// Rotodisc variants: off, shuffle, or wild (default: off)
    #[arg(long, default_value = "off", value_parser = parse_enemy_mode)]
    rotodiscs: EnemyMode,

    /// Cannon fire variants: off, shuffle, or wild (default: off)
    #[arg(long, default_value = "off", value_parser = parse_enemy_mode)]
    cannons: EnemyMode,

    /// Water enemies: off, shuffle, or wild (default: shuffle)
    #[arg(long, default_value = "shuffle", value_parser = parse_enemy_mode)]
    water: EnemyMode,

    /// Swimming water enemies (Bloopers, Cheeps) can be stomped from dry land
    #[arg(long)]
    water_stomp: bool,

    /// Generated Overworld: draw every world's map afresh instead of vanilla's
    /// layout (forces Hammer Bro and Piranha shuffle on)
    #[arg(long)]
    generated_overworld: bool,

    /// Hammer/Boomerang/Fire Bros: off, shuffle, or wild (default: shuffle)
    #[arg(long, default_value = "shuffle", value_parser = parse_enemy_mode)]
    bros: EnemyMode,

    /// HB encounter segments: off, shuffle, or wild (default: off)
    #[arg(long, default_value = "off", value_parser = parse_enemy_mode)]
    hb_encounters: EnemyMode,

    /// Stop swaps introducing hazards a level wasn't built with: off, some
    /// (one per room), or all (default: off)
    #[arg(long, default_value = "off", value_parser = parse_hazard_limit)]
    limit_hazards: HazardLimit,

    /// Hold the harshest levels out of the shuffle pool (2-3, 5-3, 6-6, 7-5,
    /// 7-8, 8-1), refilling with beta stages and duplicates of what remains.
    /// Forts 7F2 and 8F1 are held out the same way, so they do not appear at
    /// all, and their tiles take a second visit to a fort that stayed
    #[arg(long)]
    friendlier_levels: bool,

    /// Tricky Spots: let the enemy shuffle use three placements players have
    /// found hard to pass without getting hit (a dropping Thwomp at 8B's Hot
    /// Foot, a Lakitu in 7-9, a Nipper by β1's last pipe)
    #[arg(long)]
    tricky_spots: bool,

    /// Deja Vu: let one level appear on more than one map tile — off, double,
    /// or wild (default: off). `double` puts two copies of every level in the
    /// deck; `wild` deals with replacement, so a level can appear any number of
    /// times or not at all. Levels holding a one-off item are dealt once either
    /// way. (MaCobra52's idea.)
    #[arg(long, default_value = "off", value_parser = parse_deja_vu)]
    deja_vu: DejaVuMode,

    /// World maze: how much the map tells you about which fortress opens which
    /// lock — off, some, most, or full (default: some). `some` gives each
    /// fortress a design saying whether its lock is local, elsewhere, or in
    /// World 8, and tints a lock whose key is in another world and gives it a
    /// nub; `full` keeps the colours and stamps that lock with the world number
    /// in place of the nub; `most` is `full` except World 8's locks, which stay
    /// as on `some`. Ignored outside `--world-maze`.
    #[arg(long, default_value = "some", value_parser = parse_hints)]
    hints: HintMode,

    /// Deja Vu counts fortresses too, in whatever mode `--deja-vu` is set to,
    /// so a fortress can take two map tiles or none. Ignored with `--deja-vu
    /// off`. 1-F is always dealt exactly once: it holds the warp whistle, and
    /// its secret exit skips Boom-Boom
    #[arg(long)]
    deja_vu_forts: bool,

    /// Seed a level-wide chaser into a fraction of levels. A comma-separated
    /// set of `sun`, `lakitu`, `bass`; or `all`; or `off` (default). A level
    /// whose CHR can't fit an allowed chaser is skipped rather than given one
    /// you didn't ask for.
    #[arg(long, default_value = "off", value_parser = parse_wild_injections)]
    wild_injections: ChaserSet,

    /// Set starting lives. Must be one of 0, 5, 20, 99 (default: 5). 0 means the first death is Game Over.
    #[arg(long, default_value_t = 5, value_parser = parse_starting_lives)]
    starting_lives: u8,

    /// Start with up to 3 items in inventory (comma-separated names)
    /// Valid: mushroom, fire, leaf, frog, tanooki, hammer-suit, cloud, p-wing, star, anchor, hammer, whistle, music-box, random, random-no-whistle, random-suit-only, random-no-suits
    #[arg(long, value_delimiter = ',')]
    starting_items: Vec<String>,

    /// Apply options from a flag key (e.g. SMB3R-3GFR0P...). Overrides all other flag options.
    #[arg(long)]
    flags: Option<String>,

    /// Apply a sprite IPS patch to the ROM before randomizing
    #[arg(long)]
    sprite_patch: Option<PathBuf>,

    /// Apply the bundled Super Toad (Blue) sprite swap by JosueCr4ft.
    /// Source: https://mfgg.net/index.php?act=resdb&param=02&c=7&id=38435
    #[arg(long)]
    toad: bool,

    /// Dump the write log to a file (shows every ROM byte changed, grouped by module)
    #[arg(long)]
    write_log: Option<PathBuf>,

    /// Print the per-bank free-space budget and exit, without randomizing.
    /// Derived from the vanilla ROM and the allocation registry, so it is the
    /// same for every seed and option set.
    #[arg(long)]
    free_space: bool,

    /// With --free-space: list every unclaimed gap that would hold N bytes,
    /// instead of the per-bank summary. This is the question to ask when
    /// siting a new patch — a bank total can be scraps.
    #[arg(long, value_name = "N")]
    fit: Option<usize>,

    /// Skip the SMB3 (USA) header / page-count / size checks so modded or
    /// translated ROMs can be loaded. The title-screen seed hash is also
    /// skipped, since its hooks assume the vanilla ROM layout.
    #[arg(long)]
    skip_rom_validation: bool,
}

/// Assemble the randomizer `Options` from parsed CLI arguments (or from a
/// `--flags` key, which overrides everything except the cosmetic overlays).
/// Exits with an error message on invalid starting items or flag key.
fn build_options(cli: &Cli) -> Options {
    let starting_items: Vec<u8> = cli
        .starting_items
        .iter()
        .map(|name| {
            item_id(name).unwrap_or_else(|| {
                eprintln!("Unknown item: {name}");
                let valid: Vec<&str> = ITEMS.iter().map(|&(n, _, _)| n).collect();
                eprintln!("Valid: {}", valid.join(", "));
                process::exit(1);
            })
        })
        .collect();
    if starting_items.len() > 3 {
        eprintln!("At most 3 starting items allowed (got {})", starting_items.len());
        process::exit(1);
    }

    if let Some(ref flag_key) = cli.flags {
        match Options::from_flag_key(flag_key) {
            Ok(mut opts) => {
                // palette_themed is cosmetic and deliberately not encoded in the
                // flag key, so --themed-palettes must overlay on top of a decoded key.
                if cli.themed_palettes {
                    opts.palette_themed = true;
                }
                // player_color is cosmetic too — overlay like palette_themed.
                if cli.player_color.is_some() {
                    opts.player_color = cli.player_color;
                }
                // remove_flashing is a cosmetic/accessibility default-on option,
                // not in the flag key; --keep-flashing overlays it off.
                if cli.keep_flashing {
                    opts.remove_flashing = false;
                }
                // Same for king_quotes — cosmetic, default-on, absent from the
                // key; --vanilla-king-quotes overlays it off.
                if cli.vanilla_king_quotes {
                    opts.king_quotes = false;
                }
                // And fireball_hearts — cosmetic, absent from the key.
                if cli.fireball_hearts {
                    opts.fireball_hearts = true;
                }
                // And level_music — cosmetic, absent from the key.
                if cli.level_music {
                    opts.level_music = true;
                }
                // Same for skip_rom_validation — a property of the input ROM.
                if cli.skip_rom_validation {
                    opts.skip_rom_validation = true;
                }
                opts
            }
            Err(e) => {
                eprintln!("Invalid --flags value: {e}");
                process::exit(1);
            }
        }
    } else {
        Options {
            powerups: !cli.no_powerups,
            powerup_locations: cli.powerup_locations,
            boom_boom_room: cli.boom_boom_room,
            palettes: !cli.no_palettes,
            palette_themed: cli.themed_palettes,
            player_color: cli.player_color,
            remove_flashing: !cli.keep_flashing,
            king_quotes: !cli.vanilla_king_quotes,
            fireball_hearts: cli.fireball_hearts,
            level_music: cli.level_music,
            // The maze reads `world_order`'s table as its airship spine and
            // chains the wand counter through the routine it installs, so it
            // cannot run without it.
            world_order: cli.world_order || cli.world_maze,
            world_count: cli.world_count,
            world_maze: cli.world_maze,
            maze_wands: cli.maze_wands,
            maze_wands_min: cli.wandom_min,
            maze_wands_max: cli.wandom_max,
            item_gates: cli.item_gates,
            powerup_gates: cli.powerup_gates,
            uncapped_pad_jumps: cli.uncapped_pad_jumps,
            hidden_worlds: cli.hidden_worlds,
            maze_lite: cli.maze_lite,
            big_q_blocks: cli.big_q_blocks,
            shuffle_airships: !cli.no_shuffle_airships,
            shuffle_hammer_bros: !cli.no_shuffle_hammer_bros,
            disable_autoscroll: !cli.keep_autoscroll,
            chest_items: !cli.no_chest_items,
            remove_whistles: !cli.keep_whistles,
            more_hammer_rocks: cli.more_hammer_rocks,
            eights_are_wild: cli.eights_are_wild,
            antechamber_shuffle: cli.antechamber_shuffle,
            card_speed_clear: !cli.no_card_speed_clear,
            remove_n_cards: !cli.keep_n_cards,
            skip_wand_cutscene: !cli.keep_wand_cutscene,
            adjust_boss_hitboxes: !cli.keep_boss_hitboxes,
            koopaling_hits: !cli.keep_koopaling_stomps,
            boomboom_hits: !cli.keep_boomboom_stomps,
            hammer_vulnerable_koopalings: cli.hammer_vulnerable_koopalings,
            random_koopalings: cli.random_koopalings,
            hammer_breaks_locks: cli.hammer_breaks_locks,
            hammer_breaks_bridges: cli.hammer_breaks_bridges,
            early_sun: cli.early_sun,
            limit_bro_movement: cli.limit_bro_movement,
            bro_battle_timer: cli.bro_battle_timer,
            damage: cli.damage,
            infinite_mushroom_houses: cli.infinite_mushroom_houses,
            fast_mushroom_house: cli.fast_mushroom_house,
            faster_tail_speed: cli.faster_tail_speed,
            no_game_over_penalty: cli.no_game_over_penalty,
            mariomon: cli.mariomon,
            faster_frog: cli.faster_frog,
            faster_arrow_lifts: !cli.slow_arrow_lifts,
            lakitu_stays_down: cli.lakitu_stays_down,
            shuffle_big_q_rooms: cli.shuffle_big_q_rooms,
            poison_mushrooms: cli.poison_mushrooms,
            modern_powerups: cli.modern_powerups,
            suit_blocks: cli.suit_blocks,
            special_suits: cli.special_suits,
            piranha_shuffle: cli.piranha_shuffle,
            shuffle_spade_games: !cli.no_shuffle_spade_games,
            shuffle_toad_houses: !cli.no_shuffle_toad_houses,
            hands_levels: !cli.no_hands_levels,
            troll_pipes: cli.troll_pipes,
            include_beta_stages: cli.include_beta_stages,
            swap_start_airship: cli.swap_start_airship,
            anchor_visuals: cli.anchor_visuals,
            ground: cli.ground,
            shell: cli.shell,
            flying: cli.flying,
            piranhas: cli.piranhas,
            ghosts: cli.ghosts,
            thwomps: cli.thwomps,
            rotodiscs: cli.rotodiscs,
            cannons: cli.cannons,
            water: cli.water,
            water_stomp: cli.water_stomp,
            bros: cli.bros,
            hb_encounters: cli.hb_encounters,
            limit_hazards: cli.limit_hazards,
            friendlier_levels: cli.friendlier_levels,
            tricky_spots: cli.tricky_spots,
            deja_vu: cli.deja_vu,
            deja_vu_forts: cli.deja_vu_forts,
            hints: cli.hints,
            wild_injections: cli.wild_injections.0.clone(),
            starting_lives: cli.starting_lives,
            starting_items,
            skip_rom_validation: cli.skip_rom_validation,
            generated_overworld: cli.generated_overworld,
            // Per world; `testrom --generate-world` turns it on.
            generated_worlds: 0,
        }
    }
}

/// Print the run summary (seed, flag key, active options, output path) to stderr.
fn print_summary(options: &Options, seed: u64, output_path: &std::path::Path) {
    eprintln!("SMB3 Randomizer v{}", env!("CARGO_PKG_VERSION"));
    eprintln!("  Seed: {seed}");
    eprintln!("  Flags: {}", options.to_flag_key());
    eprintln!("  Powerups: {}", if options.powerups { "on" } else { "off" });
    eprintln!(
        "  Power-up locations: {}",
        if options.powerup_locations { "shuffled" } else { "vanilla" }
    );
    eprintln!("  Boom-Boom rooms: {}", if options.boom_boom_room { "shuffled" } else { "vanilla" });
    eprintln!(
        "  Player colors: {}",
        match (options.palettes, options.player_color) {
            (false, _) => "vanilla".to_string(),
            (true, None) => "random".to_string(),
            (true, Some(c)) => format!("${c:02X}"),
        }
    );
    eprintln!("  World colors: {}", if options.palette_themed { "themed" } else { "vanilla" });
    eprintln!("  Remove flashing: {}", if options.remove_flashing { "on" } else { "off" });
    eprintln!("  King quotes: {}", if options.king_quotes { "random" } else { "vanilla" });
    eprintln!("  Fireballs: {}", if options.fireball_hearts { "hearts" } else { "vanilla" });
    eprintln!("  Level music: {}", if options.level_music { "random" } else { "vanilla" });
    eprintln!("  Enemies:  {}", if options.any_enemies_active() { "on" } else { "off" });
    eprintln!(
        "  Limit hazards: {}",
        match options.limit_hazards {
            HazardLimit::Off => "off",
            HazardLimit::Sparse => "some (the occasional one)",
            HazardLimit::All => "all",
        }
    );
    eprintln!("  Friendlier levels: {}", if options.friendlier_levels { "on" } else { "off" });
    eprintln!(
        "  Deja Vu: {}{}",
        match options.deja_vu {
            DejaVuMode::Off => "off",
            DejaVuMode::Double => "double",
            DejaVuMode::Wild => "wild",
        },
        if options.deja_vu != DejaVuMode::Off && options.deja_vu_forts {
            " (forts too)"
        } else {
            ""
        }
    );
    eprintln!("  World order: {}", if options.world_order { "on" } else { "off" });
    if options.world_maze {
        if options.maze_wands == MAZE_WANDS_WANDOM {
            let (lo, hi) = (
                options.maze_wands_min.min(options.maze_wands_max),
                options.maze_wands_min.max(options.maze_wands_max),
            );
            eprintln!("  World maze: on (Wandom: {lo}-{hi} wands, revealed by the obelisk)");
        } else {
            eprintln!("  World maze: on ({} wand(s) to open the castle)", options.maze_wands);
        }
        // Only under the mode: outside it the option is inert, so reporting it
        // would name a setting the run ignores.
        eprintln!(
            "  Item gates: {}",
            if options.item_gates { "on (boats need an Anchor)" } else { "off" }
        );
        eprintln!(
            "  Power-up gates: {}",
            if options.powerup_gates { "on (power-ups need their key level)" } else { "off" }
        );
        if options.uncapped_pad_jumps {
            eprintln!("  Pad jumps: uncapped");
        }
        if options.hidden_worlds {
            eprintln!("  World numbers: hidden until the obelisk");
        }
        if options.maze_lite {
            eprintln!("  Maze Lite: worlds grouped, nothing crosses a group but the airship");
        }
    }
    // Silent under --world-maze: the mode pins the spine to all eight worlds, so
    // printing the player's value would report a setting the run ignores.
    if options.world_order && !options.world_maze && options.world_count < 7 {
        if options.world_count == 0 {
            eprintln!("  World count: 0 (the game starts in Dark Land)");
        } else {
            eprintln!("  World count: {}", options.world_count);
        }
    }
    eprintln!("  Big ? Blocks: {}", if options.big_q_blocks { "on" } else { "off" });
    eprintln!(
        "  Big ? Rooms: {}",
        if options.shuffle_big_q_rooms { "shuffled" } else { "vanilla" }
    );
    eprintln!("  Starting Lives: {}", options.starting_lives);
    eprintln!("  Airship shuffle: {}", if options.shuffle_airships { "on" } else { "off" });
    eprintln!("  Hammer Bro shuffle: {}", if options.shuffle_hammer_bros { "on" } else { "off" });
    eprintln!("  Autoscroll: {}", if options.disable_autoscroll { "disabled" } else { "enabled" });
    eprintln!("  Chest items: {}", if options.chest_items { "on" } else { "off" });
    eprintln!(
        "  Warp whistles: {}",
        match (options.world_maze, options.remove_whistles) {
            // The maze turns the whistle into fast travel, so it is kept
            // whatever the option says — and saying "removed" here would be a
            // straight lie about the ROM that was just written.
            (true, _) => "fast travel (world maze)",
            (false, true) => "removed",
            (false, false) => "kept",
        }
    );
    eprintln!("  More hammer rocks: {}", tri_str(options.more_hammer_rocks));
    eprintln!("  8s are Wild: {}", tri_str(options.eights_are_wild));
    eprintln!("  Antechamber shuffle: {}", tri_str(options.antechamber_shuffle));
    eprintln!("  Suit blocks: {:?}", options.suit_blocks);
    // Power-up Gates turns them off in the pipeline; say so, not what was asked.
    let gated = options.world_maze && options.powerup_gates;
    let special_off = gated && options.special_suits != SpecialSuits::Off;
    let special = if special_off { " (off: Power-up Gates)" } else { "" };
    eprintln!("  Special suits: {:?}{special}", options.special_suits);
    eprintln!(
        "  Piranha shuffle: {}",
        match options.piranha_shuffle {
            PiranhaMode::Off => "off",
            PiranhaMode::On => "on",
            PiranhaMode::Wild => "wild",
        }
    );
    eprintln!(
        "  Wild injections: {}",
        if options.wild_injections.is_empty() {
            "off".to_string()
        } else {
            options.wild_injections.iter().map(|c| c.name()).collect::<Vec<_>>().join(" + ")
        }
    );
    if !options.starting_items.is_empty() {
        let item_names: Vec<&str> =
            options.starting_items.iter().map(|&id| item_display_name(id)).collect();
        eprintln!("  Starting items: {}", item_names.join(", "));
    }
    eprintln!("  Output:   {}", output_path.display());
}

fn main() {
    let cli = Cli::parse();

    let rom_data = match fs::read(&cli.rom) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Error reading ROM: {e}");
            process::exit(1);
        }
    };

    // Identify the revision up front: a Rev 0 dump is converted to Rev 1 on
    // load, and the player has to be told, because the ROM they get back is
    // not the revision they supplied. Every path below reloads the bytes, so
    // this only reports — the conversion itself happens inside `Rom`.
    match smb3_rs::validate_rom_bytes(&rom_data, cli.skip_rom_validation) {
        Ok(smb3_rs::RomRevision::Prg0Converted) => {
            eprintln!(
                "Note: this is \"Super Mario Bros. 3 (USA)\" (Rev 0 / PRG0). The randomizer\n\
                 targets Rev 1, so a bundled revision patch is applied first — output is\n\
                 built on Rev 1. An .ips includes that conversion, so apply it to this same\n\
                 Rev 0 ROM."
            );
        }
        Ok(smb3_rs::RomRevision::Rev1) => {}
        Err(e) => {
            eprintln!("Error: {e}");
            process::exit(1);
        }
    }

    if cli.free_space {
        use smb3_rs::randomize::rom_data::{format_bank_budget, format_gaps_fitting};
        match smb3_rs::rom::Rom::from_bytes_lax(&rom_data, cli.skip_rom_validation) {
            Ok(rom) => {
                match cli.fit {
                    Some(need) => print!("{}", format_gaps_fitting(&rom, need)),
                    None => print!("{}", format_bank_budget(&rom)),
                }
                return;
            }
            Err(e) => {
                eprintln!("Error: {e}");
                process::exit(1);
            }
        }
    }

    let seed = cli.seed.unwrap_or_else(rand::random);

    let options = build_options(&cli);

    let ext = if cli.patched_rom { "nes" } else { "ips" };
    let output_path =
        cli.output.clone().unwrap_or_else(|| PathBuf::from(format!("smb3-rs_{seed}.{ext}")));

    print_summary(&options, seed, &output_path);

    // Visual patches are handed to the randomizer rather than pre-applied to
    // the raw bytes, and the distinction is load-bearing: patching first moves
    // the payload CRC, so the revision check recognizes neither Rev 0 nor Rev 1
    // and the ROM is rejected. Applied inside, they land after the Rom is built
    // (so after a Rev 0 input has become Rev 1), before randomization (so the
    // randomizer's writes take priority), and each one is tagged in the write
    // log. --toad goes on first; --sprite-patch layers on top.
    const TOAD_IPS: &[u8] = include_bytes!("../web/visual-patches/super-toad-josuecr4ft.ips");
    let sprite_patch_data = match cli.sprite_patch {
        Some(ref patch_path) => match fs::read(patch_path) {
            Ok(data) => Some(data),
            Err(e) => {
                eprintln!("Error reading sprite patch: {e}");
                process::exit(1);
            }
        },
        None => None,
    };

    let mut visual_patches: Vec<(&str, &[u8])> = Vec::new();
    if cli.toad {
        eprintln!("  Sprite swap: Super Toad (Blue) by JosueCr4ft");
        eprintln!("               https://mfgg.net/index.php?act=resdb&param=02&c=7&id=38435");
        visual_patches.push(("super-toad-josuecr4ft.ips", TOAD_IPS));
    }
    if let (Some(path), Some(data)) = (&cli.sprite_patch, &sprite_patch_data) {
        eprintln!("  Sprite patch: {}", path.display());
        visual_patches.push(("sprite_patch", data));
    }

    let rom = match smb3_rs::randomize_rom_with_patches(&rom_data, seed, &options, &visual_patches)
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Error: {e}");
            process::exit(1);
        }
    };

    // Dump write log and collision report if requested
    if let Some(ref log_path) = cli.write_log {
        let mut log = rom.format_write_log();

        let collisions = rom.find_collisions();
        if !collisions.is_empty() {
            log.push_str(&format!("\n--- {} write collision(s) ---\n", collisions.len()));
            for (off, tag1, tag2) in &collisions {
                log.push_str(&format!("  0x{off:05X}: {tag1} vs {tag2}\n"));
            }
        }

        // Free space is the scarcest resource here, so the log that says what
        // was written also says what it cost and what is left.
        log.push_str(&smb3_rs::randomize::rom_data::format_free_space_report(&rom));

        if let Err(e) = fs::write(log_path, &log) {
            eprintln!("Error writing log: {e}");
        } else {
            eprintln!("  Write log: {}", log_path.display());
        }
    }

    let output_data = if cli.patched_rom {
        rom.output_bytes().to_vec()
    } else {
        // Same baseline the library uses, rather than a second copy of the
        // rule: what the user supplied, with a synthesized header stripped
        // back off, and pre-visual-patch so the IPS is self-contained.
        smb3_rs::ips::build_ips_patch(rom.ips_baseline_bytes(), rom.output_bytes())
    };

    if let Err(e) = fs::write(&output_path, &output_data) {
        eprintln!("Error writing output: {e}");
        process::exit(1);
    }
    eprintln!("Done! Wrote {} bytes to {}", output_data.len(), output_path.display());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parse a real argv, which is the only place this mistake shows up.
    ///
    /// clap's derive reads a `Vec` field as a repeatable single-value arg, so a
    /// `value_parser` returning the whole set downcasts to the wrong type and
    /// panics during argument parsing — before any of this crate runs. There is
    /// no compile error, and `Cli::command().debug_assert()` passes (checked:
    /// it did, while the binary panicked on every invocation). Only converting
    /// matches back into the struct reaches the downcast, so only a test that
    /// parses an argv catches it.
    #[test]
    fn cli_parses_a_chaser_set() {
        let cli = Cli::try_parse_from(["smb3-rs", "rom.nes", "--wild-injections", "sun,bass"])
            .expect("argv should parse");
        assert_eq!(cli.wild_injections.0, vec![WildChaser::Sun, WildChaser::Bass]);

        let off = Cli::try_parse_from(["smb3-rs", "rom.nes"]).expect("argv should parse");
        assert!(off.wild_injections.0.is_empty(), "default must be off");
    }

    #[test]
    fn wild_injection_sets_parse() {
        let set = |s: &str| parse_wild_injections(s).map(|c| c.0);
        assert_eq!(set("off").unwrap(), vec![]);
        assert_eq!(set("all").unwrap(), WildChaser::ALL.to_vec());
        assert_eq!(set("bass").unwrap(), vec![WildChaser::Bass]);
        // Canonical order regardless of how they were typed, so two spellings
        // of one set produce the same flag key.
        assert_eq!(set("bass,sun").unwrap(), vec![WildChaser::Sun, WildChaser::Bass]);
        assert_eq!(set("sun, bass").unwrap(), set("bass,sun").unwrap());
        // Duplicates collapse rather than double-weighting anything.
        assert_eq!(set("sun,sun").unwrap(), vec![WildChaser::Sun]);
        assert!(set("eel").is_err());
        assert!(set("sun,eel").is_err());
    }
}
