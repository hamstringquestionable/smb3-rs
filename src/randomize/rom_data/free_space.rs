//! Central registry of ROM free-space allocations (assembled code + data
//! tables). The overlap test guards against collisions between rows;
//! `audit_free_space` guards against the registry drifting from what the
//! randomizer actually writes, and `free_space_map` measures what is left.
//! Both are printed by `--write-log`, which is where the per-bank numbers
//! below and the `reserved / used` comments should be regenerated from.
//!
//! **Free space is the scarcest resource in this project — size every patch
//! accordingly.** See the "ROM Free Space Is Scarce" section in `CLAUDE.md`
//! for the per-bank budget and the size techniques that have paid off.
//!
//! The aggregate free-space number is misleading: space is per-bank, and a
//! routine must live in a bank mapped when it runs. The always-mapped banks
//! are effectively full — PRG031 (`$E000–$FFFF`) has 81 bytes left but a
//! largest contiguous gap of only 30, and PRG030 (`$8000–$9FFF`) has 58 with
//! a largest gap of 42. Swapped banks are roomier (PRG010 896, PRG026 2485,
//! and the in-level banks PRG004 426 / PRG006 1392 in one run each).
//!
//! Reserving some headroom in an allocation is fine and encouraged — a routine
//! that has to grow later is far safer to extend in place than to relocate
//! (several allocations here are origin-locked by self-referential absolute
//! addresses). Note both numbers when they differ, e.g. "112 reserved, 97
//! used". What is *not* fine is letting the code itself be sloppy: reserve
//! room, but write the bytes as tight as they will go.

use crate::rom::Rom;

/// One reserved region of ROM free space.
///
/// `owners` lists the write-log tags allowed to write here. Each matches as a
/// run of whole `/`-separated components, so the short name `fx_screen_check`
/// owns writes tagged `overworld_writer/fx_screen_check`, and `big_q_blocks`
/// owns both `qol/big_q_blocks` and `enemies/big_q_blocks`. The auditor
/// (`audit_free_space`) uses this to flag a module writing into free space it
/// does not own.
///
/// Most regions have exactly one owner. A second entry means the region is
/// shared on purpose — the cloned enemy streams are built by one module and
/// then have their item byte randomized by another — and is the place to say
/// so, not a licence to let an unrelated pass wander in.
pub struct FreeSpaceAlloc {
    pub(crate) offset: usize,
    pub(crate) size: usize,
    pub(crate) owners: &'static [&'static str],
    pub(crate) label: &'static str,
}

/// Shorthand so registry rows stay one line each.
const fn fs(
    offset: usize,
    size: usize,
    owners: &'static [&'static str],
    label: &'static str,
) -> FreeSpaceAlloc {
    FreeSpaceAlloc { offset, size, owners, label }
}

/// Every region of ROM free space this project has claimed.
///
/// `test_free_space_no_overlap` checks that no two rows share a byte;
/// `audit_free_space` checks the rows against what a real run actually wrote.
///
/// # Why this is a static map and not an allocator
///
/// Evaluated 2026-08-04 and deferred, so it does not get re-proposed blind.
///
/// The obvious objection to a static registry is that a flag-gated patch
/// reserves its bytes whether or not the feature is on — and that is a real
/// waste in the bank where it hurts most: under default options, 104 of
/// PRG031's 208 reserved bytes go unwritten (`start_airship_swap` 71,
/// `starting_items` 33), in a bank whose largest free gap is 30.
///
/// It is still the right trade, for two reasons the audit can now quantify:
///
/// * **Packing tighter buys almost nothing.** The ROM is generated per seed, so
///   an unwritten reservation is already `$FF` in the output — nobody pays for
///   it at runtime. Assigning offsets dynamically would only recover the
///   *headroom* inside allocations, and `audit_free_space` measures that at
///   about 39 bytes ROM-wide (`fx_screen_check` 30, `fire_flower` 6, three
///   others 1 each), an upper bound at that.
/// * **The only real win is overcommit, and it costs a guarantee.** Letting the
///   sum of reservations exceed a bank means some flag combinations stop
///   generating. A static map that fits always works; that property is worth
///   more than 40 bytes to a randomizer whose users tick arbitrary boxes.
///
/// On top of which the routines are not relocatable: hooks already are
/// (`jsr_into_bank` derives its operand from the allocation), but internal
/// absolute references are not — `FS_CANOE_SUMMON` is origin-locked by its own
/// `JMP $DEB7` and `ADC $DF2D` table reads, and the `FS_SAS_*` tables are read
/// from another bank. Moving patches at generation time means carrying
/// relocations per patch: a small linker, paid for by all 36 existing patches
/// and every future one.
///
/// **Reach for placement first.** Scarcity here is per-bank, so the cheap fix
/// when a tight bank fills is to move a flag-gated patch to a roomy one behind
/// a trampoline — PRG004 (426 bytes) and PRG006 (1392) are both empty.
///
/// **Revisit when** an always-mapped bank cannot hold a patch that genuinely
/// must run there (no trampoline available), *or* two features are provably
/// never on together. The second case does not need an allocator at all: a
/// registry row can name both owners, and the audit already knows how to check
/// that only one of them wrote.
pub const FREE_SPACE_ALLOCATIONS: &[FreeSpaceAlloc] = &[
    // PRG030 (fixed bank, always mapped $8000–$9FFF, file 0x3C010)
    fs(0x3DF20, 28, &["world_order"], "routine + tables"),
    fs(
        0x3DF3C,
        20,
        &["big_q_blocks"],
        "big_q_block: entry save + GotIt clear (20 reserved, 19 used)",
    ),
    fs(
        0x3DF70,
        30,
        &["bro_battle_timer"],
        "bro_timer: 10-second clock for bro encounters (30 reserved, 25 used)",
    ),
    fs(
        0x3DFA0,
        16,
        &["wand_gate"],
        "world-maze: mark this world's wand on an airship clear (16 reserved, 14 used — \
         the $FF run here is exactly 16 bytes, so this cannot grow in place)",
    ),
    fs(
        0x3DFC6,
        32,
        &["stomp_fairness"],
        "stomp_rise: rise-aware stomp height (32 reserved, 26 used)",
    ),
    fs(
        0x3DFE6,
        24,
        &["player_worlds"],
        "world-maze: turn hand-over router, per-player worlds (24 reserved, 22 used — the \
         bottom of PRG030's last run, leaving the $9FF4 question at its top untouched)",
    ),
    fs(
        0x3D35C,
        72,
        &["shell_suit"],
        "Shell Suit: the is-it-a-Shell test behind the stomp, muncher, throw and palette \
         hooks (72 reserved, 61 used — the head of the retired 2P Vs Challenge's 301)",
    ),
    // PRG031 (always mapped $E000–$FFFF, file 0x3E010)
    fs(0x3E924, 25, &["title_screen"], "sprite copy routine"),
    fs(0x3E93D, 40, &["title_screen"], "sprite data table"),
    fs(
        0x3E260,
        33,
        &["starting_items"],
        "lives + intro skip + menu music + inventory init trampoline",
    ),
    fs(
        0x3E281,
        71,
        &["start_airship_swap"],
        "4 tables (X/XHi/ScrL/ScrH × 8) + Map_Init seed helper",
    ),
    fs(0x3E965, 13, &["title_screen"], "intro skip + menu music routine"),
    fs(
        0x3E972,
        30,
        &["anchor_dedup"],
        "world-maze: does the player already hold an Anchor (30 reserved, 27 used)",
    ),
    fs(
        0x3FF3A,
        22,
        &["anchor_dedup"],
        "world-maze: Player_GetItem hook body — Hammer Bro + chest (22 reserved, 18 used)",
    ),
    fs(0x3FFF0, 26, &["card_speed_clear"], "XOR trampoline"),
    // PRG025 (file 0x32010, CPU $C000–$DFFF while the title screen runs)
    fs(
        0x33FB0,
        64,
        &["completion_bits"],
        "world-maze: the title screen's new-game signal (64 reserved, 55 used)",
    ),
    fs(0x33FF0, 32, &["title_screen"], "title menu B-to-mute toggle (32 reserved, 22 used)"),
    // PRG026 (file 0x34010, CPU $A000–$BFFF)
    fs(
        0x356FD,
        32,
        &["wand_readout"],
        "world-maze: carry the wand count through the item-box flip (32 reserved, 20 used)",
    ),
    fs(
        0x35530,
        48,
        &["wand_readout"],
        "world-maze: N/K wand count in the map status bar (48 reserved, 40 used)",
    ),
    fs(0x35572, 13, &["mystery_anchor"], "item redirect trampoline (13 reserved, 10 used)"),
    fs(0x3557F, 50, &["hammer_breaks_tiles"], "hammer_locks: tile check subroutine (32 used)"),
    fs(
        0x3569D,
        96,
        &["hammer_breaks_tiles"],
        "hammer_locks: breakable / replacement / animation tables, three per entry \
         (96 reserved, up to 72 used)",
    ),
    fs(0x355B1, 12, &["anchor_visuals"], "items-vs-cards index guard trampoline"),
    fs(
        0x3571D,
        40,
        &["canoe_gate"],
        "world-maze: use an Anchor on a dock to summon the boat (40 reserved, 23 used)",
    ),
    fs(
        0x35745,
        192,
        &["on_clear"],
        "on-clear dispatcher + trigger table, 32 rows (192 reserved, 50 + 4 per row used)",
    ),
    fs(
        0x35805,
        16,
        &["hidden_worlds"],
        "world-maze: status-bar world digit, × until revealed (16 reserved, 14 used)",
    ),
    fs(
        0x35815,
        8,
        &["shell_suit"],
        "Shell Suit: a suit used from the inventory clears the Shell marker (8 reserved, 7 used)",
    ),
    fs(
        0x3581D,
        144,
        &["powerup_gate"],
        "world-maze: a key level's power-up icon in the middle card box (144 reserved, 126 used)",
    ),
    fs(
        0x355BD,
        224,
        &["big_q_blocks"],
        "big_q_block: two-pass lookup + slot seeding + 7 13-entry tables (224 reserved, 207 used)",
    ),
    // PRG027 (file 0x36010, CPU $A000–$BFFF)
    fs(0x379D9, 894, &["king_quotes"], "7 quotes + hook (7×120 + 54)"),
    fs(
        0x37D57,
        24,
        &["anchor_dedup"],
        "world-maze: Princess letter Anchor suppression (24 reserved, 15 used)",
    ),
    fs(
        0x37D6F,
        16,
        &["player_worlds"],
        "world-maze: keep the partner's map camera across the wand-return cutscene \
         (16 reserved, 12 used)",
    ),
    fs(
        0x37D7F,
        20,
        &["shell_suit"],
        "Shell Suit: the map's first palette load gives a Shell its green (20 reserved, 16 used)",
    ),
    // PRG029 (file 0x3A010, CPU $C000-$DFFF)
    fs(
        0x3BFFC,
        20,
        &["anchor_dedup"],
        "world-maze: Toad House Anchor suppression (20 reserved, 14 used)",
    ),
    // PRG010 (file 0x14010, CPU $C000–$DFFF during map)
    fs(
        0x14E9A,
        29,
        &["shell_suit"],
        "Shell Suit: a Shell's green after each map move, on the 2P Vs collision compares \
         `two_player_vs` jumps over (29 reserved, 16 used)",
    ),
    fs(
        0x147CD,
        496,
        &["lock_keys"],
        "MO_DoFortressFX, rewritten position-keyed (496 reserved, 484 used)",
    ),
    fs(
        0x149BD,
        16,
        &["on_clear"],
        "on-clear hook: map op 8 after a clear with no orb, into PRG026 (16 reserved, 14 used)",
    ),
    fs(
        0x149CD,
        16,
        &["hidden_worlds"],
        "world-maze: world-intro banner digit, × until revealed (16 reserved, 14 used)",
    ),
    fs(0x15554, 112, &["lock_keys"], "position-keyed lock table: 28 entries of (fortress, lock)"),
    fs(
        0x155C4,
        40,
        &["completion_bits"],
        "world-maze: pack one world, both planes (40 reserved, 33 used)",
    ),
    fs(
        0x19DF0,
        64,
        &["stamp"],
        "flag key + seed stamp (64 reserved, up to 42 used at the largest key)",
    ),
    fs(
        0x19E40,
        128,
        &["wand_gate"],
        "world-maze: the wand gate's opener, two entry points (128 reserved, 37 used)",
    ),
    fs(
        0x19EC0,
        64,
        &["lock_keys"],
        "Map_Removable_Tiles / Map_RemoveTo_Tiles, relocated so they can grow \
         (64 reserved = 32 entries per table, 56 used — 24 entries in each half, \
         spanning the stride between them)",
    ),
    fs(
        0x19F00,
        32,
        &["lock_keys"],
        "ml_range: the reload's M/L test as a per-page range (32 reserved, 15 used)",
    ),
    fs(
        0x1566C,
        64,
        &["world_persist"],
        "world_persist POC: arrival-position restore after Map_Init (64 reserved, 59 used)",
    ),
    fs(
        0x156AC,
        24,
        &["player_worlds"],
        "world-maze: hide the other player's map marker when they are in another world \
         (24 reserved, 15 used)",
    ),
    fs(
        0x156C4,
        24,
        &["player_worlds"],
        "world-maze: stop Map_Init's player loop after the live player (24 reserved, 21 used)",
    ),
    fs(
        0x156DC,
        128,
        &["completion_bits"],
        "world-maze: derive a world's completion-bit stencil from its map grid",
    ),
    fs(
        0x1575C,
        48,
        &["completion_bits"],
        "world-maze: the engine's own completable-tile test, as a subroutine",
    ),
    fs(0x1578C, 8, &["completion_bits"], "world-maze: map columns per world"),
    fs(
        0x15794,
        112,
        &["completion_bits"],
        "world-maze: compress one Map_Completions half (112 reserved, 99 used)",
    ),
    fs(
        0x15F4C,
        80,
        &["completion_bits"],
        "world-maze: expand one Map_Completions half (80 reserved, 72 used)",
    ),
    fs(
        0x15804,
        12,
        &["completion_bits"],
        "world-maze: per-world plane offsets, emitted per seed (12 reserved, 9 used)",
    ),
    fs(
        0x15F9C,
        36,
        &["completion_bits"],
        "world-maze: unpack one world, both planes (36 reserved, 33 used)",
    ),
    fs(
        0x15FC0,
        60,
        &["completion_bits"],
        "world-maze: the Map_Completions wipe, replaced (60 reserved, 34 used)",
    ),
    fs(
        0x15FFC,
        20,
        &["completion_bits"],
        "world-maze: unpack-on-change, then reload, at the hook (20 reserved, 18 used)",
    ),
    fs(
        0x155EC,
        64,
        &["world_travel"],
        "world-maze: mark a world visited on its start tile + start-column key table (64 reserved, 48 used)",
    ),
    fs(
        0x1562C,
        32,
        &["world_travel"],
        "world-maze: game over returns to the starting world (32 reserved, 16 used)",
    ),
    fs(
        0x1564C,
        32,
        &["player_worlds"],
        "world-maze: gate Map_Init's player loop — which players may be repositioned \
         (32 reserved, 29 used)",
    ),
    fs(
        0x15DD0,
        32,
        &["world_persist"],
        "world-maze: divert to the map init once the telepad's box-in has closed (32 reserved, 22 used)",
    ),
    fs(0x15DF0, 35, &["fix_canoe_softlock"], "canoe_fix: death respawn position save"),
    fs(0x15E13, 162, &["map_warp"], "2P Start+Select warp-to-partner routine"),
    fs(
        0x15EB5,
        151,
        &["canoe_summon", "canoe_gate"],
        "A-on-dock call-the-boat routine + offset tables — the gate writes the same routine and          then removes the A-press hook, so both modes own it",
    ),
    // PRG011 (file 0x16010, CPU $A000–$BFFF during map)
    fs(0x17C87, 36, &["start_airship_swap"], "game-over twirl finalize helper"),
    fs(
        0x17CAB,
        24,
        &["map_objects"],
        "world-maze: mark a beaten map object dead (24 reserved, 22 used)",
    ),
    fs(
        0x17CC3,
        48,
        &["map_objects"],
        "world-maze: empty the runtime slot pool + re-clear beaten map objects \
         after Map_Init, and retire the HELP bubble in a cleared world \
         (48 reserved, 44 used; 34 with --keep-autoscroll)",
    ),
    fs(
        0x17D00,
        66,
        &["fix_canoe_softlock"],
        "canoe_fix: backup/restore subroutines (CANOE_BACKUP_ROUTINE)",
    ),
    fs(
        0x17D50,
        26,
        &["no_game_over_penalty"],
        "MaCobra NGO routine (macobra.rs NGO_ROUTINE_OFFSET)",
    ),
    fs(0x17D70, 107, &["march_veto"], "landing-veto trampoline + per-world coord registry"),
    fs(
        0x17DDB,
        160,
        &["world_persist"],
        "world-maze: portal arrival stash + 6 x 16 portal table (160 reserved, 142 used)",
    ),
    fs(
        0x17E7B,
        128,
        &["world_persist"],
        "world-maze: telepad enter hook + 3 x 16 pad key table (128 reserved, 101 used)",
    ),
    fs(
        0x17EFB,
        128,
        &["world_travel"],
        "world-maze: whistle fast travel to the next visited world in play order \
         (128 reserved, 41 used: 33 code + an 8-byte successor table)",
    ),
    fs(
        0x17F7B,
        144,
        &["lock_keys"],
        "removable-tile + CHR-quadrant mirror of PRG012 (24 entries x 6 bytes; the run holds 149)",
    ),
    // PRG001 (file 0x02010, CPU $A000–$BFFF)
    fs(0x0382A, 23, &["koopalings"], "koopa_hits: subroutine + defeat JMP + threshold table"),
    fs(0x03841, 13, &["koopalings"], "koopa_collision_guard: no hurt just after a stomp"),
    fs(0x0384E, 16, &["koopalings"], "bowser_door_buffer_clear: empty graphics buffer at the door"),
    fs(
        0x0385E,
        12,
        &["koopalings"],
        "koopa_fire_preset: set stomp counter from threshold table for fireball defeat",
    ),
    fs(
        0x0386A,
        38,
        // Two owners, **one per seed**: the pipeline turns Special Suits off
        // under power-up gates, so the Shell's grant and the gated pick never
        // meet. Both fill the whole gap.
        &["shell_suit", "block_spawn"],
        "Shell Suit: the suit grant that keeps a Shell apart from a Hammer Suit, Big ? box \
         included (33 used); or, under power-up gates, the suit-block pick from the \
         unlocked slots (38 used) — 38 reserved, the whole gap",
    ),
    fs(
        0x03FE6,
        20,
        // Two owners, one per seed, like the row at 0x0386A above.
        &["shell_suit", "block_spawn"],
        "Shell Suit: the Big ? Shell box's suit comes out upside-down (16 used); or, under \
         power-up gates, Wild small Mario's mushroom-or-1-up (16 used) — 20 reserved",
    ),
    fs(0x03FD0, 22, &["koopalings"], "koopa_x_clamp: keep the Koopaling's X on screen"),
    fs(0x0400A, 6, &["koopalings"], "koopa_jump_base: Koopaling_JumpYVelsBase for hit counts 0-5"),
    fs(
        0x02713,
        17,
        &["poison_mushrooms"],
        "object $0A init+hit stubs (Norm reuses 1-Up; reclaimed dead Obj0A code)",
    ),
    fs(
        0x02724,
        106,
        &["block_spawn"],
        "block-spawn hook: suit-block pick (On/Wild) + poison 1-up, mystery-object Hit stubs (rest of the dead Obj0A code; 106 reserved, 100 used at Wild + poison)",
    ),
    // PRG008 (file 0x10010, CPU $A000–$BFFF in levels)
    //
    // Two owners, **one at a time per byte**: Modern Power-ups writes two
    // operands inside vanilla `LATP_Flower`/`LATP_Leaf` here (0x11802,
    // 0x11810), and the power-up gate later replaces the whole run, carrying
    // that option in its own Modern arm instead.
    fs(
        0x117FC,
        36,
        &["powerup_gate", "qol/modern_powerups"],
        "world-maze: power-up gate over LATP_Flower/Leaf/Star (36 reserved, 36 used: 34 code, 2 filler)",
    ),
    fs(
        0x1191D,
        10,
        &["block_spawn"],
        "suit-block item handler over LATP_BrickAltClear (code B; only the unused pipeworks tile reached it)",
    ),
    // PRG007 (file 0x0E010, CPU $A000–$BFFF in levels) — the tail after
    // `PRG007_BFDC`'s RTS ("Rest of ROM bank was empty")
    fs(0x0FFF5, 16, &["shell_suit"], "Shell Suit: no hammers (16 reserved, 12 used)"),
    // PRG003 (file 0x06010, CPU $A000–$BFFF) — object AI bank (Boom-Boom lives here)
    fs(
        0x06609,
        8,
        &["macobra"],
        "tail_stay_dead: MaCobra respawn-suppress routine (CPU $A5F9 gap)",
    ),
    fs(0x07FCF, 16, &["boomboom"], "boomboom_hits: per-fortress threshold table"),
    fs(0x07FDF, 44, &["boomboom"], "boomboom_hits: decoupled stomp-count subroutine"),
    // PRG005 (file 0x0A010, CPU $A000–$BFFF) — object AI bank (Big ? boxes)
    fs(
        0x0BFD6,
        32,
        &["powerup_gate"],
        "world-maze: a locked Big ? suit box becomes the 3-Up box (32 reserved, 29 used)",
    ),
    // PRG006 (file 0x0C010, CPU $C000–$DFFF) — level enemy data bank
    // `items` co-owns both clone blocks: the cloning module builds the stream,
    // then item randomization rewrites the OBJ_TREASURESET byte inside it
    // (items.rs reads the offsets from HAND_ROOM_CLONE_*_ITEM / P*_ROOM_ITEM).
    fs(
        0x0DA74,
        22,
        &["hand_rooms", "items"],
        "2 cloned enemy streams for unique 8-Hnd treasure rooms",
    ),
    fs(
        0x0DA8A,
        22,
        &["piranha_rooms", "items"],
        "2 cloned chest-room streams with OBJ_TREASURESET for 7-P1/7-P2",
    ),
    // PRG029 (file 0x3A010, CPU $C000–$DFFF) — swim physics bank
    fs(0x3A600, 24, &["faster_frog"], "Frog-Suit swim-speed boost routine"),
    // PRG000 (file 0x00010) — dead code at CPU $C918 (bytes skipped by the
    // vanilla `JMP $C927` at $C915), reused for MaCobra's hold-left fix helper.
    fs(0x00928, 7, &["macobra"], "hold_left_fix: scroll-commit helper (STA $FD; STA $0780; RTS)"),
];

// PRG030
pub(crate) const FS_WORLD_ORDER: usize = 0x3DF20; // 28 bytes

/// CPU address of the world-order routine ($9F10). PRG030 is the MMC3 fixed
/// bank at $8000-$9FFF (file 0x3C010), so `prg_bank_file_to_cpu` (which assumes
/// the $A000 window) does not apply — `prg030_file_to_cpu` is its counterpart.
pub(crate) const WORLD_ORDER_CPU: u16 = super::prg030_file_to_cpu(FS_WORLD_ORDER);

pub(crate) const FS_BIG_Q_SAVE: usize = 0x3DF3C; // 20 reserved, 19 used

// The 30-byte run at 0x3DF70 ($9F60-$9F7D) is the "probably unused space"
// southbird's `prg030.asm` shows between `PRG030_SUB_9F50`'s `RTS` and
// `IntIRQ_32PixelPartition_Part5` at $9F7E. Both neighbours are IRQ raster
// helpers, but nothing falls through into the gap — the one above ends in
// `RTS`, the one below is entered by jump — so code parked here never runs and
// cannot disturb their cycle counts. It is unreferenced: a PRG-wide scan of
// absolute-addressing opcodes finds no operand in $9F60-$9F7D (the nine
// byte-pair matches all sit inside CHR/tile data tables in banks 1, 13, 16, 19
// and 21, none of them preceded by an addressing opcode).
pub(crate) const FS_BRO_TIMER: usize = 0x3DF70; // 30 reserved, 25 used

/// CPU address of the bro-encounter clock routine ($9F60).
pub(crate) const BRO_TIMER_CPU: u16 = super::prg030_file_to_cpu(FS_BRO_TIMER);

// PRG031
pub(crate) const FS_SEED_HASH_ROUTINE: usize = 0x3E924; // 25 bytes

pub(crate) const FS_SEED_HASH_DATA: usize = 0x3E93D; // 40 bytes

pub(crate) const FS_INTRO_SKIP: usize = 0x3E965; // 13 bytes

pub(crate) const FS_CARD_CLEAR: usize = 0x3FFF0; // 26 bytes

// PRG025 — the title-screen bank at $C000–$DFFF (PRG030's title entry loads
// page 24 into $A000 and page 25 into $C000 before `Do_Title_Screen`). The
// disassembly ends this bank with "Rest of ROM bank was empty" at 0x33529, so
// the whole 2791-byte run to the bank end is unreferenced filler; only 72 bytes
// are claimed here. Costs nothing from the always-mapped banks, which is what
// makes this the right home for a title-only routine.
//
// Sited at the *end* of that run rather than its start, and deliberately: a
// third-party title-screen hack that needs room in this bank starts at the
// first $FF it finds, which is 0x33529. Super Princess Peach does exactly that
// — its five 36-byte logo VRAM-upload blocks run 0x33530..0x336A7 — and the
// routine used to sit right on top of the first one, so a Peach seed drew a
// band of garbage tiles across the title screen (`visual_patches_clear_the_free
// _space_registry` guards the whole registry against the bundled patches now).
pub(crate) const FS_TITLE_MUTE: usize = 0x33FF0; // 32 reserved, 22 used

// The world maze's new-game signal, hooked over the title menu's
// `STA Debug_Flag` at 0x30CC7 (PRG024 CPU $ACB7). Same bank and the same
// reasoning as FS_TITLE_MUTE — PRG025 is at $C000 for the whole title screen —
// and sited immediately *before* it, so the two sit at the tail of the run
// together and a bundled title hack starting at 0x33529 still has 2695 bytes
// of clear filler ahead of them.
pub(crate) const FS_NEW_GAME_INIT: usize = 0x33FB0; // 64 reserved, 55 used

// The five world-maze constants below are **offset reservations**: the address
// is decided here, in one place, so the features being built alongside each
// other cannot collide over a gap. Each one's `FREE_SPACE_ALLOCATIONS` row
// lands with the code that writes it — the audit requires every row to be
// exercised, so a row without a writer fails rather than sitting unproven.

/// World-maze fast travel: the whistle takes the player to the next world they
/// have already visited, wrapping. PRG011, CPU `$BEEB` — the map banks PRG011
/// at `$A000` for its whole life, so a map-side feature pays no always-mapped
/// rent. Sited at the head of PRG011's 277-byte tail so
/// [`FS_LOCK_MIRROR`] can follow it in the same run.
// Native-only, like every other world-maze routine constant: the mode is
// gated to native, and CI's wasm clippy pass flags a constant nothing on that
// target can read. The FREE_SPACE_ALLOCATIONS rows stay ungated -- the
// accounting has to be complete on every target.
pub(crate) const FS_MAZE_TRAVEL: usize = 0x17EFB;

/// World-maze: mark a world visited when the player stands on its start tile.
/// PRG010, CPU `$D5DC` — the head of the 128-byte run the retired debug world
/// jump left behind, and the same bank `MO_NormalMoveEnter` runs in.
// Native-only, like every other world-maze routine constant: the mode is
// gated to native, and CI's wasm clippy pass flags a constant nothing on that
// target can read. The FREE_SPACE_ALLOCATIONS rows stay ungated -- the
// accounting has to be complete on every target.
pub(crate) const FS_MAZE_VISITED: usize = 0x155EC;

/// World-maze: game over returns the player to the world a new game starts in.
/// PRG010, CPU `$D61C` — the second half of the same 128-byte run
/// [`FS_MAZE_VISITED`] opens, and PRG010 is the bank mapped at `$C000` through
/// the whole game-over sequence (`PRG030_927E` calls `GameOver_Loop` there
/// every frame of it).
// Native-only, like every other world-maze routine constant: the mode is
// gated to native, and CI's wasm clippy pass flags a constant nothing on that
// target can read. The FREE_SPACE_ALLOCATIONS rows stay ungated -- the
// accounting has to be complete on every target.
pub(crate) const FS_MAZE_GAMEOVER: usize = 0x1562C;

/// The flag key + seed stamp: `"S3R"`, a length byte, the flag-key bytes and
/// the seed. **This is not new** — `pipeline::STAMP_OFFSET` has written here
/// since long before the registry existed, with no row to say so, which is
/// exactly how the world-maze wand gate came to be sited on top of it. Sized
/// for the largest flag key the format can produce (3 magic + 1 length + up to
/// 30 key bytes + 8 seed = 42) with room for the key to grow.
pub(crate) const FS_SEED_STAMP: usize = 0x19DF0;

/// World-maze: the wand gate on World 8's bridge, and the check that lifts it.
/// PRG012, CPU `$BE30` — mapped at `$A000` whenever the map is reloaded, which
/// is when the gate is decided. Sited AFTER [`FS_SEED_STAMP`], not at the head
/// of the gap. The 576-byte gap here had its unreferenced
/// check on 2026-09-05: `prg012.asm` ends with "Rest of ROM bank was empty"
/// after the unlabelled block at `$BC4A-$BDBF`, the run is `$FF` with no
/// exceptions, and an operand scan across PRG010/011/012/030/031 for absolute
/// references into `$BDC0-$BFFF` found 83 hits, every one of them a misaligned
/// read inside a data table. The preceding 374 bytes at `$BC4A-$BDBF` are
/// unclaimed but are NOT filler — do not extend into them without their own
/// check.
pub(crate) const FS_MAZE_WAND_GATE: usize = 0x19E40;

/// World-maze: mark the cleared world's wand when an airship is cleared.
/// PRG030, which is always mapped — the airship path runs there and
/// `FS_WORLD_ORDER` next door is 28/28 full, so this needs its own row.
///
/// The routine is 14 bytes and the gap is exactly 16, which is why the wand
/// state is a table the *gate* sums rather than a counter this site keeps: the
/// per-world guard a counter needs did not fit here, and PRG012 (where the gate
/// lives) has room to spare.
pub(crate) const FS_MAZE_WAND_COUNT: usize = 0x3DFA0;

/// `Map_Removable_Tiles` / `Map_RemoveTo_Tiles`, relocated out of their vanilla
/// home so they can grow. PRG012, CPU `$BEB0`, in the tail of the same
/// `$BDC0-$BFFF` gap [`FS_MAZE_WAND_GATE`] records the unreferenced check for.
///
/// **The vanilla tables cannot be extended in place.** `$A437` (removable, 8),
/// `$A43F` (remove-to, 8) and `$A447` (`Map_Completable_Tiles`, 5) are
/// contiguous, so a ninth removable entry would land on the remove-to table's
/// first byte. Relocating is cheap because only two instructions in the ROM name
/// the pair — `prg012.asm:361` and `:368`, whose operands this row's writer
/// patches — plus the `LDX #` at file `0x1855A` that sizes the scan. The
/// fortress FX never reads them at all: it reads [`FS_LOCK_MIRROR`], which
/// `lock_keys::mirror_bytes` rebuilds from whatever these tables hold.
///
/// Two parallel tables of [`REMOVABLE_STRIDE`] entries: removable at `+0`,
/// remove-to at `+REMOVABLE_STRIDE`. 64 reserved, 16 used.
pub(crate) const FS_MAP_REMOVABLE: usize = 0x19EC0;

/// The M/L-range helper: `Map_Reload_with_Completions`' "is this completed tile
/// flipped to a Mario/Luigi marker" test, turned from a per-page *threshold*
/// into a per-page *range*. PRG012, CPU `$BEF0`, immediately after
/// [`FS_MAP_REMOVABLE`] in the same checked gap — and PRG012 is what both
/// callers already require at `$A000`.
///
/// **Why a range.** `Tile_Attributes_TS0` says "at or above this, flip it", and
/// every undefined metatile index in the ROM is above one — which is exactly why
/// those ranges were free. Bounding the top of each page's window releases the
/// undefined tail to the *obstacle* role: such a tile falls through to the
/// removable scan instead of becoming an M/L panel.
///
/// It changes only that one test. The `+4` row of the same table — enterable,
/// and whether a clear FX plays — is read from the RAM copy at `$7E98` by four
/// other sites and is untouched, so level entry cannot be affected.
///
/// 32 reserved, 15 used (11 code + a 4-byte bound table).
pub(crate) const FS_ML_RANGE: usize = 0x19F00;

/// Entries reserved in each half of [`FS_MAP_REMOVABLE`].
///
/// Fixed rather than packed tight, so adding an obstacle variant is a byte
/// write and a count bump instead of a relocation of the second table. Vanilla
/// fills 8 of the 32.
pub(crate) const REMOVABLE_STRIDE: usize = 32;

/// The removable-tile and CHR-quadrant mirror of PRG012, which is not banked in
/// during map play. PRG011, CPU `$BF6B`, immediately after [`FS_MAZE_TRAVEL`] in
/// the same 277-byte run; both map banks are mapped for the whole map, so the
/// PRG010 effect reads it freely. Sited here rather than beside the routine so
/// the routine has the whole freed fortress-FX block to grow into. 48 of the
/// run's 128 bytes; the remaining 80 are unclaimed.
pub(crate) const FS_LOCK_MIRROR: usize = 0x17F7B;

/// World-maze: set a map object's "already beaten" bit at the one site that
/// empties its slot. PRG011, CPU `$BC9B` — the hook is in PRG011 and the world
/// bit comes from PRG011's own `Map_CompleteBit`, so the routine pays no
/// always-mapped rent and borrows a table instead of shipping one.
///
/// Unreferenced check, 2026-09-05: `prg011.asm` ends with "Rest of ROM bank was
/// empty" after `Map_NoAnimUpdate`'s `RTS`, and this gap sits between two rows
/// that already claim the same filler run ([`FS_SAS_GAMEOVER_FINALIZE`] before
/// it, [`FS_CANOE_BACKUP`] after).
pub(crate) const FS_MAZE_OBJ_MARK: usize = 0x17CAB; // 24 reserved, 22 used

/// World-maze: re-clear the map objects a world has already lost, straight
/// after `Map_Init` reloaded all nine of them from ROM. PRG011, CPU `$BCB3`,
/// immediately after [`FS_MAZE_OBJ_MARK`] in the same run.
pub(crate) const FS_MAZE_OBJ_RESTORE: usize = 0x17CC3; // 48 reserved, 44 used

pub(crate) const FS_STARTING_ITEMS: usize = 0x3E260; // 33 bytes

// PRG031 — start_airship_swap engine scaffolding. One ~71-byte block: 4 × 8-byte
// per-world tables followed by a single assembled seed subroutine. PRG031 is
// always-mapped at $E000-$FFFF so Map_Init / GameOver_TwirlToStart (PRG011) can
// read the tables regardless of which bank is at $A000. NOTE: the PRG031 free run
// at 0x3E281 ends at 0x3E2D0 (real code follows) — only 79 bytes; do not grow this
// block past that ceiling.
pub(crate) const FS_SAS_BLOCK: usize = 0x3E281; // 71 bytes used (79 max)

pub(crate) const FS_SAS_X_TABLE: usize = FS_SAS_BLOCK; // 8 bytes — Mario X-low pixel per world

pub(crate) const FS_SAS_XHI_TABLE: usize = FS_SAS_BLOCK + 8; // 8 bytes — Mario screen index per world

pub(crate) const FS_SAS_SCRL_TABLE: usize = FS_SAS_BLOCK + 16; // 8 bytes — camera scroll low per world ($0722 / $7986)

pub(crate) const FS_SAS_SCRH_TABLE: usize = FS_SAS_BLOCK + 24; // 8 bytes — camera scroll high per world ($0724 / $7988)

// Single Map_Init seed subroutine: writes Mario's start position plus the primary
// AND secondary scroll backups from the four tables (replaces the former x/xhi
// helper pair). Reached via `JSR` from the Map_Init scroll-store site.
pub(crate) const FS_SAS_SEED_HELPER: usize = FS_SAS_BLOCK + 32; // 39 bytes

// The game-over twirl finalize helper lives in PRG011 free space (not FS_SAS_BLOCK
// — that PRG031 run has no room for it). PRG011 is the hook's own bank, so the JSR
// is bank-local; the helper still reads the FS_SAS_* tables in always-resident
// PRG031.
pub(crate) const FS_SAS_GAMEOVER_FINALIZE: usize = 0x17C87; // PRG011, 36 bytes — stamps World_Map_X/XHi + primary/secondary scroll backup + live Horz_Scroll/Hi at twirl finalize (clean gap before FS_CANOE_BACKUP)

// Vanilla 8-byte Map_Y_Starts table (per-world Mario spawn Y-pixel). Lives in
// PRG030's world-enter routine. The start_airship_swap module rewrites this
// in place so swapped worlds spawn Mario at the airship row instead of the
// vanilla start row.
pub(crate) const MAP_Y_STARTS_OFF: usize = 0x3C39A;

// Map_Init inline patch site in PRG011 (CPU $A237). The start_airship_swap module
// replaces the vanilla `STA $0724,X` scroll-store with `JSR seed_helper`, which
// overwrites the whole start position + scroll block from the FS_SAS_* tables. The
// earlier vanilla `LDA #$20 / STA $797A,X / STA $7982,X` X-low store at 0x16257 is
// left intact — the seed helper re-stamps $797A/$7982 later in the same loop
// iteration (before any draw), so the vanilla value is harmlessly overwritten.
pub(crate) const MAP_INIT_SCROLL_SITE: usize = 0x1627E; // 3 bytes — `STA $0724,X`

// GameOver_TwirlToStart finalize hook in PRG011 (CPU $A6AA). The twirl is a
// delta-animation: it spirals Mario back to the start by a per-frame X/Y delta,
// then at finalize copies World_Map_X/XHi/Y into Map_Previous_*. The delta is
// low-byte/within-screen only and has a second hardcoded column-2 ($20) for the
// skid direction, so a swapped start on a different column/screen is unreachable
// by patching the delta. Instead we let the vanilla animation play and STAMP the
// correct start position at finalize: replace `STA Map_Prev_XHi2,X` (the last
// store before the World_Map → Map_Previous copies) with `JSR finalize helper`,
// which overwrites World_Map_X ($79,X) / World_Map_XHi ($77,X), the camera scroll
// ($0722/$0724,X) and both secondary backups ($7986/$7988) from the FS_SAS_*
// tables. The displaced `STA $7988` (A=0) is intentionally dropped: the helper now
// stamps $7988 with the start screen instead of zeroing it (nothing between the
// hook and the following copies reads it).
pub(crate) const GAMEOVER_FINALIZE_SITE: usize = 0x166BA; // 3 bytes — `STA $7988,X` (Map_Prev_XHi2,X)

// Map_Object slot 1 == the airship sprite per southbird's disassembly:
// "NOTE: Assumes Index 1 is the Airship!"
pub(crate) const AIRSHIP_OBJ_SLOT: usize = 1;
// Map_Object slot 0 == the HELP bubble beside the castle, in W1-W7.
pub(crate) const HELP_OBJ_SLOT: usize = 0;

// PRG026 — two-pass Big ? Block lookup + spawn-slot seeding (qol/big_q.rs),
// relocated off the old 0x35530 slot into tail free space. The $FF run this
// sits in continues to 0x36000, so it has room to grow in place.
pub(crate) const FS_BIG_Q_LOOKUP: usize = 0x355BD; // 224 reserved, 199 used (CPU $B5AD)

// PRG027
pub(crate) const FS_KING_QUOTES: usize = 0x379D9; // 894 reserved, 891 used (7 x 120 quotes + 51-byte hook)

// PRG010
// The position-keyed lock table (`lock_keys`). It inherited the run Fred's
// screen-check patch used to hold: that check is now inline in a routine we
// own, so its 112 bytes went to the table instead. The $FF run continues to
// 0x15810, so there is room to grow.
pub(crate) const FS_LOCK_ENTRIES: usize = 0x15554; // 112 reserved, 4 per lock

// NOT $FF filler — this is the vanilla fortress-FX subsystem, retired
// wholesale. `lock_keys::MAP_OP8_VECTOR` (the one word in the ROM that names
// `MO_DoFortressFX`) is repointed into FS_FORTRESS_FX, at which point the 236
// bytes of slot tables at $C7BD and the 301-byte routine at $C8A9 are
// unreferenced. Nothing else reaches into either: every label inside the
// routine is internal to it, and the tables were read only by the routine.
// Together they are one 537-byte contiguous run, by far the largest in the map
// bank. The routine takes the first 496 (484 used, 12 headroom) — the mirror
// lives in PRG011 so this one can grow without anything moving — and
// FS_ON_CLEAR takes the next 16, FS_WORLD_DIGIT_MAP the 16 after that, and
// the last 9 are unclaimed.
pub(crate) const FS_FORTRESS_FX: usize = 0x147CD; // 496 reserved, 484 used

// The tail of the same retired run: the routine FORTRESS_FX's unarmed exit
// jumps to (`lock_keys::install_on_clear`). It is a fixed trampoline into
// FS_ON_CLEAR_DISPATCH (`maze::on_clear`), so a "beat this level, do that"
// feature adds a table row and never edits map-bank code again. It ends
// `JMP advance` back into FS_FORTRESS_FX, at an offset the prologue swap never
// moves. Mapped at $C000 for the whole map, which is the only time op 8 runs.
//
// Was 41 bytes holding Wandom's routine inline; the 25 it gave back went to
// FS_WORLD_DIGIT_MAP (16) and 9 unclaimed bytes (0x149DD-0x149E5, CPU
// $C9CD-$C9D5) -- reclaimed vanilla code, so `--free-space` cannot see them.
pub(crate) const FS_ON_CLEAR: usize = 0x149BD; // 16 reserved, 14 used (CPU $C9AD)

// Hidden world numbers (`maze::hidden_worlds`): the "WORLD n" digit for the
// world-intro banner, `×` until the world-number obelisk is beaten. The banner
// (`Map_ConfigWorldIntro`) runs in PRG010 on the map, so its copy lives here,
// in the tail of the retired fortress-FX run FS_ON_CLEAR shrank out of.
pub(crate) const FS_WORLD_DIGIT_MAP: usize = 0x149CD; // 16 reserved, 14 used (CPU $C9BD)

// World-maze POC. Sits in the tail of the same $FF run as
// FS_LOCK_ENTRIES, which reserves 112 from 0x15554 and leaves the run
// going to 0x15810.
// Gated like `world_persist` itself: only `testrom` applies that patch, and
// the CI wasm clippy pass flags a constant nothing on that target can read.
// The FREE_SPACE_ALLOCATIONS rows below are NOT gated — the accounting has to
// be complete on every target, or the per-bank budget lies on one of them.
// Was FS_WORLD_PERSIST_SWAP, the POC's two-world raw bank swap. Retired when
// the packed path replaced it; the gap now holds PACK_WORLD.
pub(crate) const FS_PACK_WORLD: usize = 0x155C4; // 40 reserved, 33 used
// 0x155EC..0x1566C is the 128-byte run the retired SELECT+START debug
// world-jump left behind — `FS_MAZE_VISITED` takes the first 64,
// `FS_MAZE_GAMEOVER` the next 32 and `FS_MAP_INIT_GATE` the last 32.
pub(crate) const FS_RESTORE_ARRIVAL: usize = 0x1566C; // 64 reserved, 59 used

// `Map_Init`'s player-loop gate (`player_worlds`): decides whether the loop is
// allowed to reposition the players, and records which world they are in. The
// tail of the retired SELECT+START debug world-jump's 128-byte run, which the
// three allocations above it already share — so the same note covers it.
//
// PRG010 is safe for a routine reached from inside `Map_Init` (PRG011) because
// `Map_Init` has exactly one caller: `PRG030_84A0`'s `JSR` at `$84AD`, and
// `$84A0`'s first act is to map PRG010 into `$C000` and PRG011 into `$A000`.
pub(crate) const FS_MAP_INIT_GATE: usize = 0x1564C; // 32 reserved, 29 used

// The other-player marker gate (`player_worlds`), hooked from PRG010's own
// `Map_No_Pan`, so the bank is its caller's and no window has to be argued
// about. Sited in the unclaimed middle of the same $FF run FS_LOCK_ENTRIES
// opens and FS_COMPLETION_BASES closes: the 48 bytes from 0x156AC to
// FS_MASK_BUILD's 0x156DC, with our own allocations on both sides of it.
pub(crate) const FS_MARKER_GATE: usize = 0x156AC; // 24 reserved, 15 used

// The other end of `Map_Init`'s player loop (`player_worlds`), hooked over the
// `DEX / BPL` that would otherwise carry the loop on to the second player.
// Takes the rest of FS_MARKER_GATE's 48-byte gap, which ends at FS_MASK_BUILD.
//
// **Byte-adjacent to `MAP_INIT_SCROLL_SITE`** (0x1627E), which is the store
// immediately before that `DEX` and which `start_airship_swap` splices its own
// `JSR` over. The two hooks do not overlap, and the interaction is right: the
// SAS helper re-stamps whichever player's slot the loop is on, so a single pass
// stamps one player and the skipped loop stamps none.
pub(crate) const FS_LOOP_TAIL: usize = 0x156C4; // 24 reserved, 21 used

// PRG027 (file 0x36010, CPU $A000-$BFFF)
// Keep the partner's map camera across the king's-wand-return cutscene
// (`player_worlds`), which zeroes both players' scroll backups.
//
// **PRG027 and not an always-mapped bank**, which is the whole saving: the
// cutscene sets PAGE_A000 = 27 before its loop and nothing between there and
// the hook rebanks — vanilla calls `CineKing_DoWandReturn` at $A000 every
// iteration, and `Clear_RAM_thru_ZeroPage` writes only RAM below $0700 while
// PAGE_A000 lives at $0720. So this costs nothing from PRG030's last 18 bytes
// or PRG031's last 16.
pub(crate) const FS_CAMERA_KEEP: usize = 0x37D6F; // 16 reserved, 12 used

// The portal arrival stash and the table it reads, together because the stash
// addresses the table absolutely and so is origin-locked to it.
//
// PRG011, not PRG010. Both banks are mapped when this runs -- `$84A0` sets
// PAGE_A000 = 11 and PAGE_C000 = 10 four instructions before the hook site --
// and PRG010 has no run left that holds 147 bytes, while `prg011.asm` ends with
// "Rest of ROM bank was empty" and leaves 565 unbroken from here to the bank
// end. The stash also has to reach `Map_Init`, which is PRG011's own code.
pub(crate) const FS_PORTAL_ARRIVAL: usize = 0x17DDB; // 160 reserved, 142 used

// The telepad enter hook. PRG010 is mapped at $C000 whenever the map runs, so
// unlike the pipe portal's level-exit trigger this pays no always-mapped-bank
// rent at all — it can sit in PRG011 beside the arrival stash it feeds.
pub(crate) const FS_PAD_ENTER: usize = 0x17E7B; // 128 reserved, 101 used

// World-maze phase 1: the completion-bit stencil, derived on the console.
// The $FF run FS_LOCK_ENTRIES opened continues past FS_STASH_ARRIVAL to
// 0x15810 unbroken, and `prg010.asm` ends with "Rest of ROM bank was empty"
// after the DMC samples, so nothing reads it. PRG010 is mapped at $C000 for
// the whole world-map init, which is where these run.
pub(crate) const FS_MASK_BUILD: usize = 0x156DC; // 128 reserved
pub(crate) const FS_IS_COMPLETABLE: usize = 0x1575C; // 48 reserved
pub(crate) const FS_WORLD_COLS: usize = 0x1578C; // 8 reserved
pub(crate) const FS_PACK_PLANE: usize = 0x15794; // 112 reserved, 99 used
// The tail of PRG010, picking up where FS_CANOE_SUMMON stops: 196 bytes of
// $FF running to the bank end at 0x16010.
pub(crate) const FS_UNPACK_PLANE: usize = 0x15F4C; // 80 reserved, 72 used
pub(crate) const FS_COMPLETION_BASES: usize = 0x15804; // 12 reserved, 9 used
pub(crate) const FS_UNPACK_WORLD: usize = 0x15F9C; // 36 reserved, 33 used
pub(crate) const FS_WIPE_REPLACEMENT: usize = 0x15FC0; // 60 reserved, 34 used
// Runs to 0x16010, the end of PRG010.
pub(crate) const FS_SWAP_AT_RELOAD: usize = 0x15FFC; // 20 reserved, 18 used

// The head of PRG010's tail filler, immediately after the DMC samples:
// `prg010.asm`'s last `.byte` line before `DMC08_End` matches the sixteen bytes
// at 0x15DC0 verbatim, so the run from 0x15DD0 to the bank end is filler and
// nothing reads it.
//
// **Do not take PRG010's other advertised runs without this check.** The 64
// bytes at 0x15B50 (CPU $DB40) that `--free-space` reports as this bank's
// largest single gap sit *inside* a DPCM sample — sample data either side of
// them — and `$FF` in a DMC stream is audio, not filler. The scan cannot tell
// the difference.
pub(crate) const FS_PAD_BOX_DONE: usize = 0x15DD0; // 32 reserved, 22 used

pub(crate) const FS_CANOE_RESPAWN: usize = 0x15DF0; // 35 bytes
pub(crate) const FS_MAP_WARP: usize = 0x15E13; // 162 bytes (CPU $DE03)

// Canoe "call the boat" routine (CPU $DEA5). ORIGIN-LOCKED: the assembled bytes
// contain self-referential absolute addresses (JMP $DEB7, and the ADC $DF2D/31/35
// offset-table reads), so this MUST live at exactly 0x15EB5. See canoe_summon.rs.
pub(crate) const FS_CANOE_SUMMON: usize = 0x15EB5; // 151 bytes (CPU $DEA5)

// PRG011
pub(crate) const FS_CANOE_BACKUP: usize = 0x17D00; // 66 bytes

// March landing-veto trampoline + per-world coordinate registry (CPU $BD60).
// 59-byte routine + 8-byte per-world offset table + 40-byte address list.
// Hooked from Map_MarchValidateTravel's landing-zone PickTravel call at
// $B3FD; keeps wandering map objects off plant/army nodes and hand traps.
// Sits just past the 26-byte NGO routine (macobra.rs NGO_ROUTINE_OFFSET).
pub(crate) const FS_MARCH_VETO: usize = 0x17D70; // 107 bytes (CPU $BD60)

// PRG026 (cont.)
// PRG026 — the wand readout's other half: carry StatusBar_Time through the
// item-box flip, which patches only lives and score into the copied template
// and would otherwise let the readout revert to the static "000". Sits at the
// front of the bank's 2323-byte tail run rather than in the 18 bytes left
// beside FS_WAND_READOUT, which stay that allocation's headroom.
pub(crate) const FS_WAND_READOUT_FLIP: usize = 0x356FD; // 32 reserved, 20 used (CPU $B6ED)

// PRG026 — the world-maze wand readout (wand_readout.rs). Sits in the 66-byte
// run that opened up when big_q_blocks was relocated off 0x35530 into the bank
// tail; the run ends exactly where FS_MYSTERY_ANCHOR begins, so the reserve
// below is the most it can ever hold.
pub(crate) const FS_WAND_READOUT: usize = 0x35530; // 48 reserved, 40 used (35 without Wandom) (CPU $B520)

pub(crate) const FS_MYSTERY_ANCHOR: usize = 0x35572; // 13 reserved, 10 used

// PRG026 - the anchor's inventory handler under the canoe gate (canoe_gate.rs):
// test the dock tile, JSR the canoe summon, poof, and flip back to the map.
// Sits in the bank's dead tail, after the last assembled byte (prg026.asm ends
// at PRG026_B51F with "Rest of ROM bank was empty"), and after every other
// allocation already sited there.
//
// Registered since the gate was wired to `world_maze`: a real run now places
// an Anchor and installs this, so the audit -- which requires every row to be
// written by a real run -- has a writer to find. It was deliberately left out
// while `testrom` was the only caller, because a registered row with no writer
// fails the audit, and registering it early would have traded that failure for
// a stranded seed.
pub(crate) const FS_ANCHOR_USE: usize = 0x3571D; // 40 reserved, 23 used (CPU $B70D)

// PRG026 - the on-clear dispatcher and its trigger table (`maze::on_clear`):
// every "beat this cell, set this flag" row, scanned after each ordinary level
// clear. FS_ON_CLEAR maps this bank in for it. Next after FS_ANCHOR_USE in the
// same dead tail (prg026.asm ends at PRG026_B51F, "Rest of ROM bank was
// empty"), so it is unreferenced filler. Sized for 32 rows: the bank has room,
// and a trigger should never have to relocate the table to be added.
pub(crate) const FS_ON_CLEAR_DISPATCH: usize = 0x35745; // 192 reserved, 50 code + 4 per row (CPU $B735)

// PRG026 - the same digit routine as FS_WORLD_DIGIT_MAP, for
// `StatusBar_Fill_World`, which is in this bank and so runs with it mapped
// (map and level status bars both). Next after FS_ON_CLEAR_DISPATCH in the
// bank's dead tail.
pub(crate) const FS_WORLD_DIGIT_BAR: usize = 0x35805; // 16 reserved, 14 used (CPU $B7F5)

// PRG026 - the power-up gate's unlock icon (`maze::powerup_gate`): after a key
// level's clear, the on-clear dispatcher calls this instead of
// StatusBar_Fill_World to draw the icon in the middle card box. Next after
// FS_SHELL_INVENTORY in the bank's dead tail.
pub(crate) const FS_POWERUP_ICON: usize = 0x3581D; // 144 reserved, 126 used (CPU $B80D)

/// The shared "do you already hold an Anchor" test, and the three hook bodies
/// that call it.
///
/// **The test must be always mapped**, because the three grant paths run in
/// three different bank configurations: `Player_GetItem` is reached from level
/// banks, the Toad House tail from PRG029, the letter from PRG027. That is why
/// it sits in PRG031 rather than somewhere roomier.
///
/// PRG031's 30-byte scrap rather than PRG030's 42-byte run, deliberately: that
/// run is the only always-mapped gap left big enough for a feature needing a
/// real allocation, and 27 bytes of scrap was never going to hold one. Both
/// PRG031 gaps were checked unreferenced (2026-09-24) — `0x3E972` continues the
/// filler `title_screen` already carves into and ends before the `55` data
/// table at `0x3E990`; `0x3FF3A` sits between a routine's `RTS` at `0x3FF39`
/// and the reset handler at `0x3FF50`.
pub(crate) const FS_ANCHOR_HAS: usize = 0x3E972; // 30 reserved, 27 used (CPU $E962)
pub(crate) const FS_ANCHOR_GET_GLUE: usize = 0x3FF3A; // 22 reserved, 18 used (CPU $FF2A)

/// Toad House suppression, in PRG029's documented tail (`prg029.asm` ends
/// "Rest of ROM bank was empty" after `PRG029_DFEB`).
pub(crate) const FS_ANCHOR_HOUSE: usize = 0x3BFFC; // 20 reserved, 14 used (CPU $DFEC)

/// Princess letter suppression, in PRG027's tail — the run begins exactly where
/// `FS_KING_QUOTES` ends.
pub(crate) const FS_ANCHOR_LETTER: usize = 0x37D57; // 24 reserved, 15 used (CPU $BD47)

pub(crate) const FS_HAMMER_LOCKS: usize = 0x3557F; // 50 bytes

/// The hammer check's three parallel tables — breakable tile, what it becomes,
/// which break animation — sited apart from the routine that reads them.
///
/// **They had to move out.** They used to sit immediately after the 32 bytes of
/// code inside [`FS_HAMMER_LOCKS`], which held six entries and no more, and
/// `FS_ANCHOR_VISUALS` starts at the next byte so the allocation cannot grow.
/// The tables are addressed by absolute operands the routine computes, so they
/// are free to live anywhere in PRG026; the code is the origin-locked half and
/// stays where it is.
///
/// Sized for the widest table a map can need — the same bound
/// `lock_keys::removable_rows` proves, since a hammer breaks the same obstacles
/// the fortresses do. Same `$FF` run as the three allocations before it.
pub(crate) const FS_HAMMER_TABLES: usize = 0x3569D;

pub(crate) const FS_ANCHOR_ITEM_GUARD: usize = 0x355B1; // 12 bytes (CPU $B5A1)

// Stomp fairness — rise-aware stomp height, hooked from PRG000 at CPU $D22E.
// PRG030 is mapped at $8000–$9FFF at all times, so a JSR out of PRG000 reaches
// it whatever the $C000 window holds.
//
// The 74-byte run at 0x3DFC6 is the tail of PRG030 and is $FF in vanilla. It is
// unreferenced: a PRG-wide scan of every absolute-addressing opcode finds no
// operand in $9FB6-$9FD5. (The same scan reports two `JSR $9FF4` further up the
// run, at file 0x15D1F and 0x19D1F — those are byte-identical map data in
// PRG010 and PRG012, disassembled as data by southbird, not code. They sit
// outside this reservation either way, but anyone taking the remaining 42 bytes
// should confirm that before trusting the top of the gap.)
pub(crate) const FS_STOMP_RISE: usize = 0x3DFC6; // 32 reserved, 26 used

// The world maze's turn hand-over router (`player_worlds`). It has to be in an
// always-mapped bank: the map loop banks PRG026 into $A000 on its way to the
// hand-over, and `PRG030_84D7` is entered with arbitrary banks from the death
// path — so a jump into the map bank from this site would be a bet on the
// window. The routine touches only RAM and jumps back into PRG030, so it needs
// no window at all.
//
// It takes the BOTTOM of the 42-byte run above deliberately: the `JSR $9FF4`
// question FS_STOMP_RISE's note leaves open is at the run's top ($9FF4 is file
// 0x3E004), and this reservation ends at 0x3DFFA, well below it.
pub(crate) const FS_TURN_SWAP: usize = 0x3DFE6; // 24 reserved, 22 used

/// CPU address of the rise-aware stomp-height routine ($9FB6).
pub(crate) const STOMP_RISE_CPU: u16 = super::prg030_file_to_cpu(FS_STOMP_RISE);

// PRG001 (file 0x02010, CPU $A000–$BFFF)
// Koopaling stomp handler is ObjHit_Koopaling in prg001.asm (southbird disassembly).
pub(crate) const FS_KOOPA_HITS_SUB: usize = 0x0382A; // 13 code + 3 JMP + 7 table = 23 bytes

pub(crate) const FS_KOOPA_HITS_TABLE: usize = 0x0383A; // 7 bytes (sub + 16)

/// CPU address of the subroutine: $A000 + (0x0382A - 0x02010) = $B81A
pub(crate) const KOOPA_HITS_SUB_CPU: u16 = 0xB81A;

/// CPU address of the threshold table: $A000 + (0x0383A - 0x02010) = $B82A
pub(crate) const KOOPA_HITS_TABLE_CPU: u16 = 0xB82A;

// Koopaling collision guard — bounce instead of Player_GetHurt for ~16 frames
// after a stomp. Source: Fred. See `koopalings::koopaling_collision_guard`.
pub(crate) const FS_KOOPA_COLLISION_GUARD: usize = 0x03841; // 13 bytes

pub(crate) const KOOPA_COLLISION_GUARD_CPU: u16 = 0xB831; // $A000 + (0x03841 - 0x02010)

// Bowser final-door graphics-buffer clear — empty $0300/$0301 each frame of the
// door scene, where Graphics_Queue = 6 keeps the buffer from being flushed.
// Source: Fred. See `koopalings::bowser_door_buffer_clear`.
pub(crate) const FS_BOWSER_DOOR_BUFFER_CLEAR: usize = 0x0384E; // 16 bytes

pub(crate) const BOWSER_DOOR_BUFFER_CLEAR_CPU: u16 = 0xB83E; // $A000 + (0x0384E - 0x02010)

// Koopaling X clamp — keeps the Koopaling's X inside $08-$E7 on frames 0-3
// ($91 is Objects_X; ported as a "Y clamp"). Source: Fred.
// See `koopalings::koopaling_x_clamp`.
pub(crate) const FS_KOOPA_X_CLAMP: usize = 0x03FD0; // 22 bytes

pub(crate) const KOOPA_X_CLAMP_CPU: u16 = 0xBFC0; // $A000 + (0x03FD0 - 0x02010)

// Koopaling jump-base table, extended from vanilla's 3 entries (hit counts
// 0-2) to 6 so a Koopaling taking more than 3 stomps stays in bounds. Data
// only; the last 6 bytes of PRG001.
// `prg001.asm` ends "Rest of ROM bank was empty". 6 reserved, 6 used.
pub(crate) const FS_KOOPA_JUMP_BASE: usize = 0x0400A;

pub(crate) const KOOPA_JUMP_BASE_CPU: u16 = 0xBFFA; // $A000 + (0x0400A - 0x02010)

// Poison Mushroom object (ID $0A) — Init + Hit override stubs written over the
// dead vanilla Obj0A handler region ($A703-$A77D, never spawned by any level or
// code; see "Unused Group-0 Objects" in docs/smb3_rom_reference.md). Norm is not
// here: its table slot reuses the 1-Up's ObjNorm_PUp1UpMush ($A77E). Only 17
// bytes used; the rest of the dead region stays free for future group-0 objects.
pub(crate) const FS_POISON_MUSHROOM: usize = 0x02713; // CPU $A703

// Block-spawn hook (`items::block_spawn`) — patched into both block-spawn sites
// (PRG001 $A587 / $AADD) where `STA Level_ObjectID,Y` commits the object a hit
// block hands out. One routine, generated from the flags, serves Suit Blocks
// and Poison Mushroom: it replays the store, hashes the block position + map
// entry + seed salt, and swaps in a suit object or the poison 1-Up. The suit
// objects' Hit stubs and their ID table follow it. Takes the rest of
// the dead vanilla Obj0A code after the poison stubs, $A714..$A77D (the last
// byte is a stray RTS nothing reaches). 106 reserved, 79 used by the largest
// shape (both flags).
pub(crate) const FS_BLOCK_SPAWN: usize = 0x02724; // CPU $A714

pub(crate) const BLOCK_SPAWN_CPU: u16 = 0xA714; // $A000 + (0x02724 - 0x02010)

// Suit-block item handler (`items::block_spawn`) — PRG008 item code B's jump
// target, `LATP_BrickAltClear` ($B90D), rewritten in place. Vanilla only
// reached it from the unused desert pipeworks junction tile; tile $65 and the
// brick, note and wood stars now take code B and get "spawn Bouncer_PUp
// index 8". 10 reserved (the old
// routine), 8 used.
pub(crate) const FS_SUIT_HANDLER: usize = 0x1191D; // CPU $B90D

// Power-up gate (`maze::powerup_gate`) — NOT `$FF` filler (PRG008 has none).
// The bodies of `LATP_Flower` ($B7EC, 14), `LATP_Leaf` ($B7FA, 14) and
// `LATP_Star` ($B808, 8), each reached only from its own `LATP_JumpTable`
// word. Repointing the three words frees all 36 adjacent bytes, which end
// exactly where `LATP_Coin` ($B810) begins — so the gate's locked path is a
// branch onto it rather than a `JMP`. 36 reserved, 36 used: the run is fixed
// by vanilla's layout, so there is no headroom to reserve.
pub(crate) const FS_POWERUP_GATE: usize = 0x117FC; // CPU $B7EC

// Fireball defeat preset — load per-world stomp threshold from table so the
// fireball→stomp handoff always triggers defeat after INC.
pub(crate) const FS_KOOPA_FIRE_PRESET: usize = 0x0385E; // 12 bytes

// PRG001 - the suit-block pick under power-up gates (`items::block_spawn`):
// choose from the unlocked slots of the On or Wild pool. Shares its bytes with
// FS_SHELL_GRANT, one per seed: the gates turn Special Suits off. The
// last 38 bytes of the "Hmm, unused space?" $FF padding before ObjInit_Bowser
// (prg001.asm), after the Koopaling rows above. Same bank as the spawn routine
// that JSRs it.
pub(crate) const FS_SUIT_PICK: usize = 0x0386A; // 38 reserved, 38 used (CPU $B85A)

// PRG001 - under power-up gates, what a Wild suit block gives small Mario: the
// mushroom once the Mushroom key is found, a 1-up before (`items::block_spawn`).
// Shares its bytes with FS_SHELL_FLIP, one per seed, as FS_SUIT_PICK does
// with FS_SHELL_GRANT.
pub(crate) const FS_SMALL_PICK: usize = 0x03FE6; // 20 reserved, 16 used (CPU $BFD6)

// PRG005 - the Big ? box gate (`maze::powerup_gate`): BigQBlock_Open JSRs it
// before the prize emerges. prg005.asm ends "Rest of ROM bank was empty"
// after its last RTS at $BFC5, so the tail is unreferenced filler.
pub(crate) const FS_BIGQ_GATE: usize = 0x0BFD6; // 32 reserved, 29 used (CPU $BFC6)

pub(crate) const KOOPA_FIRE_PRESET_CPU: u16 = 0xB84E; // $A000 + (0x0385E - 0x02010)

// PRG003 (file 0x06010, CPU $A000–$BFFF) — Boom-Boom stomp-count randomization.
// The Boom-Boom boss AI (ObjInit_BoomBoom, BoomBoom_HitTest, the DynJump state
// machine) lives in this bank, so the stomp handler's JMP into these routines is
// bank-local. Both allocations sit in the bank-end filler gap ($BFBF–$BFFF).
//
// Layout: 16-byte threshold table first, then the 44-byte subroutine.
// PRG003 8-byte dead gap between an RTS (file 0x06608) and the routine that
// starts at file 0x06611. MaCobra's "Tail Enemies don't respawn" fix drops an
// 8-byte respawn-suppress routine here, reached by a bank-local `JMP $A5F9`
// (see macobra.rs TAIL_STAY_DEAD_*).
pub(crate) const FS_TAIL_STAY_DEAD: usize = 0x06609; // 8 bytes (CPU $A5F9)

pub(crate) const FS_BOOMBOOM_HITS_TABLE: usize = 0x07FCF; // 16 bytes (CPU $BFBF)

pub(crate) const BOOMBOOM_HITS_TABLE_CPU: u16 = 0xBFBF; // $A000 + (0x07FCF - 0x06010)

pub(crate) const FS_BOOMBOOM_HITS_SUB: usize = 0x07FDF; // 44 bytes (CPU $BFCF)

pub(crate) const BOOMBOOM_HITS_SUB_CPU: u16 = 0xBFCF; // $A000 + (0x07FDF - 0x06010)

// PRG006 — duplicated enemy streams for the W8 Hand sub-areas. Each clone is
// 11 bytes (page byte + 3 enemy entries + 0xFF terminator); two clones give
// the three Hand levels independent OBJ_TREASURESET item bytes.
//
// This starts one byte inside vanilla data, not in pure filler: 0x0DA74 is the
// 0xFF terminator of the object stream southbird labels `_DA60`
// (0x0DA70..0x0DA74). That stream is dead — nothing in the disassembly
// references it and no world pointer-table entry reaches past 0x0D9F6 — so
// overwriting its terminator is safe. It is also why the free-space audit
// reports this allocation as "sparse".
pub(crate) const FS_HAND_ROOMS: usize = 0x0DA74; // 22 bytes (2 × 11)

// PRG006 — piranha-shuffle chest-room clones (7-P1/7-P2), each 11 bytes:
// page byte + OBJ_TREASURESET + treasure box + box-appear trigger + 0xFF.
// Sits right after FS_HAND_ROOMS; the bank-end 0xFF filler runs to 0xE00F.
pub(crate) const FS_PIRANHA_ROOMS: usize = 0x0DA8A; // 22 bytes (2 × 11, CPU $DA7A)

// PRG029 (file 0x3A010, CPU $C000–$DFFF) — Frog-Suit swim-speed boost routine
// reached by a bank-local JSR $C5F0 from the swim-physics code. 24 bytes.
pub(crate) const FS_FASTER_FROG: usize = 0x3A600; // CPU $C5F0

// PRG000 dead code at CPU $C918 (file 0x928 = 0xC000 + (0x928 - 0x10)). The
// vanilla `JMP $C927` at $C915 skips these bytes and nothing else references
// them (verified: no `JSR/JMP $C918` anywhere in the ROM). MaCobra's hold-left
// fix drops a 7-byte scroll-commit helper here, reached by `JSR $C918` from the
// PRG008 in-level scroll tail.
pub(crate) const FS_HOLD_LEFT_HELPER: usize = 0x00928; // 7 bytes (CPU $C918)

// Shell Suit (`items::shell_suit`): one routine per bank it has to run from.
// PRG030 holds the shared "is this a Shell?" test, since its callers sit in
// PRG000 and PRG008, which have no free bytes at all.
pub(crate) const FS_SHELL_TEST: usize = 0x3D35C; // CPU $934C, 72 reserved, 61 used
pub(crate) const FS_SHELL_GRANT: usize = 0x0386A; // CPU $B85A, 38 reserved, 33 used
pub(crate) const FS_SHELL_FLIP: usize = 0x03FE6; // CPU $BFD6, 20 reserved, 16 used
pub(crate) const FS_SHELL_THROW: usize = 0x0FFF5; // CPU $BFE5, 16 reserved, 12 used
pub(crate) const FS_SHELL_INVENTORY: usize = 0x35815; // CPU $B805, 8 reserved, 7 used
pub(crate) const FS_SHELL_MAP_MOVE: usize = 0x14E9A; // CPU $CE8A, 29 reserved, 16 used
pub(crate) const FS_SHELL_MAP_LOAD: usize = 0x37D7F; // CPU $BD6F, 20 reserved, 16 used

// ---------------------------------------------------------------------------
// Auditor — the registry checked against what a run actually wrote
// ---------------------------------------------------------------------------
//
// The overlap and constants tests above check the registry against *itself*.
// This checks it against reality: after a randomization run, every byte the
// write log recorded inside a registered region is matched to the allocation
// that owns it. That catches a patch overrunning its reservation, a module
// writing into space it does not own, and `// N reserved, M used` comments
// that have drifted from the code.
//
// `used` counts bytes *covered by a logged write*, which is what a patch
// occupies — not the narrower "bytes that differ from vanilla". The two come
// apart because `write_range` logs the whole range whenever any byte in it
// differs, so a routine emitted as one range is measured exactly even where its
// bytes happen to match the filler underneath. A patch built byte-at-a-time
// with `write_byte` is the exception: there, no-op bytes are skipped and `used`
// under-counts.
//
// What the audit cannot see is a feature that was off for the run. Flag-gated
// code writes nothing, so an allocation showing 0 bytes means "not exercised",
// not "unused" — never read absence as evidence. (Overrun detection is
// unaffected by any of this: a write past the end that changes nothing changes
// nothing.)

/// Size of one PRG bank, and the file offset the PRG region starts at
/// (after the 16-byte iNES header).
const PRG_BANK_SIZE: usize = 0x2000;
const PRG_START: usize = 0x10;
const PRG_BANKS: usize = 32;

/// PRG bank containing a file offset. Meaningless for CHR offsets.
pub fn prg_bank_of(offset: usize) -> usize {
    (offset - PRG_START) / PRG_BANK_SIZE
}

/// One past the last file offset of the PRG bank containing `offset`.
///
/// A routine that runs past this executes whatever is paged in next, so it is
/// the hard bound on how far an allocation near the end of a bank may grow.
#[cfg(test)]
pub(crate) fn prg_bank_end(offset: usize) -> usize {
    PRG_START + (prg_bank_of(offset) + 1) * PRG_BANK_SIZE
}

/// True when write-log tag `tag` is covered by allocation owner `owner`.
///
/// Matches whole `/`-separated components, so `koopalings` owns
/// `koopalings/random_hits` but not `koopalings_extra`, and a full path like
/// `qol/starting_items` can be used when the short name would be ambiguous.
fn tag_owns(tag: &str, owner: &str) -> bool {
    format!("/{tag}/").contains(&format!("/{owner}/"))
}

/// What one allocation actually received during a run.
pub struct AllocUsage {
    pub(crate) alloc: &'static FreeSpaceAlloc,
    /// Bytes inside the region that the run changed.
    changed: usize,
    /// Region start through the last changed byte — the number that belongs in
    /// a `// N reserved, M used` comment. Zero when nothing was written.
    pub(crate) used: usize,
    /// Tags that wrote here without owning the region, and how many bytes each
    /// wrote. Any entry is a bug: either the owner is wrong or the module is.
    pub(crate) foreign: Vec<(String, usize)>,
    /// Writes crossing the region boundary: (offset, len, tag). A write
    /// starting inside and ending past the end is an overrun; one starting
    /// before is an encroachment from outside.
    pub(crate) overruns: Vec<(usize, usize, String)>,
}

impl AllocUsage {
    /// True when this allocation is in a state the registry does not describe.
    pub(crate) fn is_problem(&self) -> bool {
        !self.foreign.is_empty() || !self.overruns.is_empty()
    }
}

/// Cross-reference [`FREE_SPACE_ALLOCATIONS`] against `rom`'s write log.
/// Returns one entry per allocation, in registry order.
pub fn audit_free_space(rom: &Rom) -> Vec<AllocUsage> {
    use std::collections::BTreeMap;

    FREE_SPACE_ALLOCATIONS
        .iter()
        .map(|alloc| {
            let end = alloc.offset + alloc.size;
            let mut touched = vec![false; alloc.size];
            let mut foreign: BTreeMap<&str, usize> = BTreeMap::new();
            let mut overruns = Vec::new();

            for rec in rom.writes_in_range(alloc.offset, end) {
                if rec.offset < alloc.offset || rec.offset + rec.len > end {
                    overruns.push((rec.offset, rec.len, rec.tag.clone()));
                }
                let lo = rec.offset.max(alloc.offset);
                let hi = (rec.offset + rec.len).min(end);
                for b in lo..hi {
                    touched[b - alloc.offset] = true;
                }
                if !alloc.owners.iter().any(|o| tag_owns(&rec.tag, o)) {
                    *foreign.entry(&rec.tag).or_default() += hi - lo;
                }
            }

            AllocUsage {
                alloc,
                changed: touched.iter().filter(|t| **t).count(),
                used: touched.iter().rposition(|t| *t).map_or(0, |i| i + 1),
                foreign: foreign.into_iter().map(|(t, n)| (t.to_string(), n)).collect(),
                overruns,
            }
        })
        .collect()
}

/// Shortest run of identical filler bytes counted as free space. Small enough
/// to catch the scraps left in the always-mapped banks, large enough that
/// incidental byte pairs inside real data don't register.
const MIN_FILLER_RUN: usize = 8;

/// One unclaimed run of `$FF` filler: a place a patch could go.
#[derive(Clone, Copy)]
pub struct Gap {
    pub(crate) offset: usize,
    pub(crate) len: usize,
}

/// Unclaimed filler in one PRG bank, measured against the vanilla ROM.
///
/// **`gaps` is the field to make decisions from.** A patch needs one run of N
/// contiguous bytes in a bank that is mapped when it runs; no total answers
/// that, and the totals below carry caveats a gap does not (see
/// [`free_space_map`]).
pub struct BankFree {
    bank: usize,
    /// Bytes reserved by [`FREE_SPACE_ALLOCATIONS`] in this bank.
    allocated: usize,
    /// Unclaimed `$FF` runs, largest first. Candidates, not confirmations:
    /// filler that nothing has *claimed* may still be data something *reads*.
    /// Verify a gap against the disassembly once, then record it as a registry
    /// row and it never needs checking again.
    pub(crate) gaps: Vec<Gap>,
    /// `$FF` filler outside every allocation. An aggregate — useful for "is
    /// this bank roomy", never for "does my patch fit".
    free_ff: usize,
    /// `$00` runs outside every allocation. Reported apart from `free_ff`
    /// because zeroed *data* looks identical to zero padding — treat this
    /// column as a candidate list, not as available space.
    free_00: usize,
}

impl BankFree {
    /// Largest single unclaimed `$FF` run, or 0.
    fn largest_gap(&self) -> usize {
        self.gaps.first().map_or(0, |g| g.len)
    }

    /// Where the largest run starts, or 0 when there is none.
    fn largest_gap_at(&self) -> usize {
        self.gaps.first().map_or(0, |g| g.offset)
    }
}

/// Scan the vanilla PRG for filler runs no allocation has claimed.
///
/// Takes the *original* bytes, not the randomized ones: the question is how
/// much room the ROM has, and a run that this build has already written into
/// is still owned by whoever wrote it.
pub fn free_space_map(rom: &Rom) -> Vec<BankFree> {
    let mut claimed = vec![false; PRG_BANKS * PRG_BANK_SIZE];
    for a in FREE_SPACE_ALLOCATIONS {
        for b in a.offset..a.offset + a.size {
            claimed[b - PRG_START] = true;
        }
    }

    let prg = &rom.original[PRG_START..PRG_START + PRG_BANKS * PRG_BANK_SIZE];
    let mut banks: Vec<BankFree> = (0..PRG_BANKS)
        .map(|bank| BankFree { bank, allocated: 0, gaps: Vec::new(), free_ff: 0, free_00: 0 })
        .collect();

    for a in FREE_SPACE_ALLOCATIONS {
        banks[prg_bank_of(a.offset)].allocated += a.size;
    }

    // Walk each bank separately: a filler run spanning a bank boundary is two
    // gaps, not one, since a routine can only live in a bank that is mapped
    // when it runs.
    for (bank, entry) in banks.iter_mut().enumerate() {
        let base = bank * PRG_BANK_SIZE;
        let mut i = 0;
        while i < PRG_BANK_SIZE {
            let val = prg[base + i];
            if val != 0xFF && val != 0x00 {
                i += 1;
                continue;
            }
            let start = i;
            while i < PRG_BANK_SIZE && prg[base + i] == val {
                i += 1;
            }
            if i - start < MIN_FILLER_RUN {
                continue;
            }
            // Subtract the claimed parts, leaving the unclaimed sub-runs.
            let mut sub = start;
            while sub < i {
                if claimed[base + sub] {
                    sub += 1;
                    continue;
                }
                let sub_start = sub;
                while sub < i && !claimed[base + sub] {
                    sub += 1;
                }
                let len = sub - sub_start;
                if val == 0xFF {
                    entry.free_ff += len;
                    entry.gaps.push(Gap { offset: PRG_START + base + sub_start, len });
                } else {
                    entry.free_00 += len;
                }
            }
        }
    }

    for b in banks.iter_mut() {
        b.gaps.sort_by_key(|g| std::cmp::Reverse(g.len));
    }
    banks
}

/// Every unclaimed `$FF` gap of at least `need` bytes, largest first — the
/// query behind `--free-space --fit N`, and the only free-space question that
/// bears on where a new patch goes.
///
/// Ignore the totals when siting a patch: a bank with 200 free bytes in
/// ten scraps holds nothing. These are candidates — confirm the one you pick is
/// unreferenced (the disassembly is the oracle), then record it as a registry
/// row and the checking is done for good.
pub fn gaps_fitting(rom: &Rom, need: usize) -> Vec<(usize, Gap)> {
    let mut out: Vec<(usize, Gap)> = free_space_map(rom)
        .iter()
        .flat_map(|b| b.gaps.iter().filter(|g| g.len >= need).map(|g| (b.bank, *g)))
        .collect();
    out.sort_by_key(|(_, g)| std::cmp::Reverse(g.len));
    out
}

/// Human-readable free-space section for the `--write-log` dump: per-allocation
/// usage first (problems called out), then the per-bank budget.
pub fn format_free_space_report(rom: &Rom) -> String {
    format_alloc_audit(rom) + &format_bank_budget(rom)
}

/// Per-allocation half of the report. Reads the write log, so it describes the
/// run that produced `rom` — an allocation whose feature was off reads 0.
pub fn format_alloc_audit(rom: &Rom) -> String {
    use std::fmt::Write;

    let usage = audit_free_space(rom);
    let mut out = String::new();

    let problems: Vec<&AllocUsage> = usage.iter().filter(|u| u.is_problem()).collect();
    let _ = writeln!(
        out,
        "\n--- Free space: {} allocations, {} problem(s) ---",
        usage.len(),
        problems.len()
    );
    for u in &problems {
        let _ = writeln!(
            out,
            "  !! 0x{:05X} {} (owner {})",
            u.alloc.offset,
            u.alloc.label,
            u.alloc.owners.join(" + "),
        );
        for (tag, n) in &u.foreign {
            let _ = writeln!(out, "     foreign write: {n} byte(s) tagged {tag}");
        }
        for (off, len, tag) in &u.overruns {
            let _ = writeln!(out, "     crosses boundary: 0x{off:05X}+{len} tagged {tag}");
        }
    }

    let _ = writeln!(out, "\n  bank   offset   used/reserved  owner");
    for u in &usage {
        let note = if u.used == 0 {
            "  (not written this run)"
        } else if u.changed != u.used {
            "  (sparse)"
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "  PRG{:03} 0x{:05X}  {:>4}/{:<4}      {}{}",
            prg_bank_of(u.alloc.offset),
            u.alloc.offset,
            u.used,
            u.alloc.size,
            u.alloc.owners.join(" + "),
            note,
        );
    }
    let _ = writeln!(
        out,
        "\n  `used` is bytes covered by a logged write. Exact for a routine written as one\n  \
         write_range; an under-count only where a patch writes byte-at-a-time and some\n  \
         bytes already match. 0 means the feature was off, not that the space is unused."
    );

    out
}

/// Per-bank half of the report: what the ROM has left. Derived from the
/// *vanilla* bytes and the registry only — no write log, so it is identical for
/// every seed and every option set, and needs no randomization run to produce.
pub fn format_bank_budget(rom: &Rom) -> String {
    use std::fmt::Write;

    let mut out = String::new();
    let _ = writeln!(out, "\n  bank   reserved  free($FF)  largest gap        zero runs");
    for b in free_space_map(rom) {
        if b.allocated == 0 && b.free_ff == 0 && b.free_00 == 0 {
            continue;
        }
        let gap = if b.gaps.is_empty() {
            String::from("-")
        } else {
            format!("{:>4} @ 0x{:05X}", b.largest_gap(), b.largest_gap_at())
        };
        let _ = writeln!(
            out,
            "  PRG{:03} {:>9} {:>10}  {:<18} {:>9}",
            b.bank, b.allocated, b.free_ff, gap, b.free_00,
        );
    }
    let _ = writeln!(
        out,
        "\n  Free space is per-bank: a routine must live in a bank mapped when it runs,\n  \
         so the largest-gap column decides what fits — never the free($FF) total, which\n  \
         can be ten unusable scraps. `--fit N` lists every gap that would hold N bytes.\n  \
         Runs shorter than {MIN_FILLER_RUN} bytes are not counted, and the zero-run column may be\n  \
         live data rather than padding."
    );

    out
}

/// Answer to "where can a patch of N bytes go" — the candidate list, printed by
/// `--free-space --fit N`.
pub fn format_gaps_fitting(rom: &Rom, need: usize) -> String {
    use std::fmt::Write;

    let mut out = String::new();
    let fits = gaps_fitting(rom, need);
    if fits.is_empty() {
        let _ = writeln!(out, "\n  No unclaimed gap holds {need} bytes.");
        let _ = writeln!(
            out,
            "  A trampoline into a roomier bank is the usual answer; see the bank budget.",
        );
        return out;
    }

    let _ = writeln!(out, "\n  {} gap(s) hold {need} bytes:\n", fits.len());
    let _ = writeln!(out, "  bank    offset     size");
    for (bank, g) in &fits {
        let _ = writeln!(out, "  PRG{:03}  0x{:05X}  {:>7}", bank, g.offset, g.len);
    }
    let _ = writeln!(
        out,
        "\n  These are candidates, not confirmations. Unclaimed filler can still be data\n  \
         something reads: check the gap you pick against the disassembly\n  \
         (tools/southbird-smb3/PRG/prgNNN.asm) before claiming it, then add a\n  \
         FREE_SPACE_ALLOCATIONS row so it never needs checking again.\n  \
         The bank must also be mapped when your code runs — that is the first filter,\n  \
         not the last."
    );
    out
}

#[cfg(test)]
mod free_space_tests {
    use super::super::*;

    #[test]
    fn test_free_space_no_overlap() {
        for (i, a) in FREE_SPACE_ALLOCATIONS.iter().enumerate() {
            let a_end = a.offset + a.size;
            for b in &FREE_SPACE_ALLOCATIONS[i + 1..] {
                let b_end = b.offset + b.size;
                assert!(
                    a_end <= b.offset || b_end <= a.offset,
                    "free space overlap: '{}' (0x{:05X}..0x{:05X}) vs '{}' (0x{:05X}..0x{:05X})",
                    a.label,
                    a.offset,
                    a_end,
                    b.label,
                    b.offset,
                    b_end,
                );
            }
        }
    }

    #[test]
    fn test_free_space_constants_match_registry() {
        let offsets: Vec<usize> = FREE_SPACE_ALLOCATIONS.iter().map(|a| a.offset).collect();
        // Every FS_* constant that names a whole allocation must be a
        // registry row. This list is exhaustive — add new FS_* consts here.
        for &(off, name) in &[
            (FS_WORLD_ORDER, "FS_WORLD_ORDER"),
            (FS_BIG_Q_SAVE, "FS_BIG_Q_SAVE"),
            (FS_BRO_TIMER, "FS_BRO_TIMER"),
            (FS_SEED_HASH_ROUTINE, "FS_SEED_HASH_ROUTINE"),
            (FS_SEED_HASH_DATA, "FS_SEED_HASH_DATA"),
            (FS_INTRO_SKIP, "FS_INTRO_SKIP"),
            (FS_CARD_CLEAR, "FS_CARD_CLEAR"),
            (FS_TITLE_MUTE, "FS_TITLE_MUTE"),
            (FS_STARTING_ITEMS, "FS_STARTING_ITEMS"),
            (FS_SAS_BLOCK, "FS_SAS_BLOCK"),
            (FS_SAS_GAMEOVER_FINALIZE, "FS_SAS_GAMEOVER_FINALIZE"),
            (FS_BIG_Q_LOOKUP, "FS_BIG_Q_LOOKUP"),
            (FS_WAND_READOUT, "FS_WAND_READOUT"),
            (FS_ON_CLEAR, "FS_ON_CLEAR"),
            (FS_ON_CLEAR_DISPATCH, "FS_ON_CLEAR_DISPATCH"),
            (FS_WORLD_DIGIT_MAP, "FS_WORLD_DIGIT_MAP"),
            (FS_WORLD_DIGIT_BAR, "FS_WORLD_DIGIT_BAR"),
            (FS_POWERUP_ICON, "FS_POWERUP_ICON"),
            (FS_WAND_READOUT_FLIP, "FS_WAND_READOUT_FLIP"),
            (FS_MYSTERY_ANCHOR, "FS_MYSTERY_ANCHOR"),
            (FS_HAMMER_LOCKS, "FS_HAMMER_LOCKS"),
            (FS_ANCHOR_ITEM_GUARD, "FS_ANCHOR_ITEM_GUARD"),
            (FS_KING_QUOTES, "FS_KING_QUOTES"),
            (FS_LOCK_ENTRIES, "FS_LOCK_ENTRIES"),
            (FS_NEW_GAME_INIT, "FS_NEW_GAME_INIT"),
            (FS_SEED_STAMP, "FS_SEED_STAMP"),
            (FS_MAZE_WAND_GATE, "FS_MAZE_WAND_GATE"),
            (FS_MAP_REMOVABLE, "FS_MAP_REMOVABLE"),
            (FS_ML_RANGE, "FS_ML_RANGE"),
            (FS_MAZE_WAND_COUNT, "FS_MAZE_WAND_COUNT"),
            (FS_RESTORE_ARRIVAL, "FS_RESTORE_ARRIVAL"),
            (FS_PORTAL_ARRIVAL, "FS_PORTAL_ARRIVAL"),
            (FS_PAD_ENTER, "FS_PAD_ENTER"),
            (FS_LOCK_MIRROR, "FS_LOCK_MIRROR"),
            (FS_MAZE_VISITED, "FS_MAZE_VISITED"),
            (FS_MAZE_TRAVEL, "FS_MAZE_TRAVEL"),
            (FS_MAZE_OBJ_MARK, "FS_MAZE_OBJ_MARK"),
            (FS_MAZE_OBJ_RESTORE, "FS_MAZE_OBJ_RESTORE"),
            (FS_MASK_BUILD, "FS_MASK_BUILD"),
            (FS_IS_COMPLETABLE, "FS_IS_COMPLETABLE"),
            (FS_WORLD_COLS, "FS_WORLD_COLS"),
            (FS_PACK_PLANE, "FS_PACK_PLANE"),
            (FS_UNPACK_PLANE, "FS_UNPACK_PLANE"),
            (FS_PACK_WORLD, "FS_PACK_WORLD"),
            (FS_COMPLETION_BASES, "FS_COMPLETION_BASES"),
            (FS_UNPACK_WORLD, "FS_UNPACK_WORLD"),
            (FS_WIPE_REPLACEMENT, "FS_WIPE_REPLACEMENT"),
            (FS_SWAP_AT_RELOAD, "FS_SWAP_AT_RELOAD"),
            (FS_CANOE_RESPAWN, "FS_CANOE_RESPAWN"),
            (FS_CANOE_SUMMON, "FS_CANOE_SUMMON"),
            (FS_CANOE_BACKUP, "FS_CANOE_BACKUP"),
            (FS_MARCH_VETO, "FS_MARCH_VETO"),
            (FS_KOOPA_HITS_SUB, "FS_KOOPA_HITS_SUB"),
            (FS_KOOPA_COLLISION_GUARD, "FS_KOOPA_COLLISION_GUARD"),
            (FS_BOWSER_DOOR_BUFFER_CLEAR, "FS_BOWSER_DOOR_BUFFER_CLEAR"),
            (FS_KOOPA_JUMP_BASE, "FS_KOOPA_JUMP_BASE"),
            (FS_KOOPA_FIRE_PRESET, "FS_KOOPA_FIRE_PRESET"),
            (FS_SUIT_PICK, "FS_SUIT_PICK"),
            (FS_SMALL_PICK, "FS_SMALL_PICK"),
            (FS_BIGQ_GATE, "FS_BIGQ_GATE"),
            (FS_KOOPA_X_CLAMP, "FS_KOOPA_X_CLAMP"),
            (FS_POISON_MUSHROOM, "FS_POISON_MUSHROOM"),
            (FS_BLOCK_SPAWN, "FS_BLOCK_SPAWN"),
            (FS_SUIT_HANDLER, "FS_SUIT_HANDLER"),
            (FS_POWERUP_GATE, "FS_POWERUP_GATE"),
            (FS_TAIL_STAY_DEAD, "FS_TAIL_STAY_DEAD"),
            (FS_BOOMBOOM_HITS_TABLE, "FS_BOOMBOOM_HITS_TABLE"),
            (FS_BOOMBOOM_HITS_SUB, "FS_BOOMBOOM_HITS_SUB"),
            (FS_HAND_ROOMS, "FS_HAND_ROOMS"),
            (FS_PIRANHA_ROOMS, "FS_PIRANHA_ROOMS"),
            (FS_FASTER_FROG, "FS_FASTER_FROG"),
            (FS_HOLD_LEFT_HELPER, "FS_HOLD_LEFT_HELPER"),
            (FS_SHELL_TEST, "FS_SHELL_TEST"),
            (FS_SHELL_GRANT, "FS_SHELL_GRANT"),
            (FS_SHELL_FLIP, "FS_SHELL_FLIP"),
            (FS_SHELL_THROW, "FS_SHELL_THROW"),
            (FS_SHELL_INVENTORY, "FS_SHELL_INVENTORY"),
            (FS_SHELL_MAP_MOVE, "FS_SHELL_MAP_MOVE"),
            (FS_SHELL_MAP_LOAD, "FS_SHELL_MAP_LOAD"),
        ] {
            assert!(
                offsets.contains(&off),
                "{name} (0x{off:05X}) missing from FREE_SPACE_ALLOCATIONS"
            );
        }
        // Interior offsets (sub-tables inside a parent allocation) must fall
        // within some registry row.
        let covered = |o: usize| {
            FREE_SPACE_ALLOCATIONS.iter().any(|a| o >= a.offset && o < a.offset + a.size)
        };
        for &(off, name) in &[
            (FS_SAS_X_TABLE, "FS_SAS_X_TABLE"),
            (FS_SAS_XHI_TABLE, "FS_SAS_XHI_TABLE"),
            (FS_SAS_SCRL_TABLE, "FS_SAS_SCRL_TABLE"),
            (FS_SAS_SCRH_TABLE, "FS_SAS_SCRH_TABLE"),
            (FS_SAS_SEED_HELPER, "FS_SAS_SEED_HELPER"),
            (FS_KOOPA_HITS_TABLE, "FS_KOOPA_HITS_TABLE"),
        ] {
            assert!(
                covered(off),
                "{name} (0x{off:05X}) not covered by any FREE_SPACE_ALLOCATIONS row"
            );
        }
    }

    /// CLAUDE.md's per-bank budget table is derived data — the same numbers
    /// `free_space_map` computes — kept in the file because that is what gets
    /// read when a patch is being sized. This fails the moment a row drifts
    /// (adding an allocation shrinks whatever bank it lands in) and prints the
    /// replacement rows, so updating the table is copy-paste rather than
    /// arithmetic.
    ///
    /// Only rows already present are checked: the table lists the banks worth
    /// caring about, not all 32, and requiring every bank with spare filler to
    /// appear would bloat it for no gain.
    ///
    /// The budget must not depend on which revision the player supplied.
    ///
    /// `free_space_map` reads `rom.original`, and for a Rev 0 input that is the
    /// *converted* Rev 1 bytes — deliberately, because this registry is
    /// calibrated against Rev 1 and 312 of the 1,634 revision diffs land on
    /// `$FF`/`$00`. Point the scan at the bytes the user supplied instead and
    /// the measured gaps move. Nothing else notices, which is why this is
    /// pinned here rather than left to the doc-table test: that one loads Rev 1,
    /// where the two baselines are the same bytes and the mistake is invisible.
    ///
    /// Skips without both dumps.
    #[test]
    fn free_space_is_the_same_for_either_revision() {
        let (Ok(rev1), Ok(prg0)) = (
            std::fs::read("roms/Super Mario Bros. 3 (USA) (Rev 1).nes"),
            std::fs::read("roms/Super Mario Bros. 3 (USA).nes"),
        ) else {
            eprintln!("SKIP: requires both USA dumps, which are not included in the repo");
            return;
        };
        let from_rev1 = free_space_map(&crate::rom::Rom::from_bytes(&rev1).expect("Rev 1"));
        let from_prg0 = free_space_map(&crate::rom::Rom::from_bytes(&prg0).expect("Rev 0"));

        assert_eq!(from_rev1.len(), from_prg0.len());
        for (a, b) in from_rev1.iter().zip(from_prg0.iter()) {
            assert_eq!(
                (a.bank, a.allocated, a.free_ff, a.free_00, a.largest_gap(), a.largest_gap_at()),
                (b.bank, b.allocated, b.free_ff, b.free_00, b.largest_gap(), b.largest_gap_at()),
                "PRG{:03} measures differently from a Rev 0 input",
                a.bank
            );
        }
    }

    /// Skips without the ROM, like every other test that needs it.
    #[test]
    fn free_space_doc_table_is_current() {
        let Ok(bytes) = std::fs::read("roms/Super Mario Bros. 3 (USA) (Rev 1).nes") else {
            eprintln!("SKIP: requires the ROM, which is not included in the repo");
            return;
        };
        let rom = crate::rom::Rom::from_bytes(&bytes).expect("valid ROM");
        let doc = std::fs::read_to_string("CLAUDE.md").expect("CLAUDE.md");
        let measured = free_space_map(&rom);

        let mut rows = 0;
        let mut wrong = Vec::new();
        for line in doc.lines() {
            // | PRG010 | `$C000–$DFFF`, map | 896 | 588 |
            let cells: Vec<&str> = line.split('|').map(|c| c.trim()).collect();
            if cells.len() < 5 || !cells[1].starts_with("PRG") {
                continue;
            }
            let strip = |c: &str| c.trim_matches('*').to_string();
            let (Ok(bank), Ok(free), Ok(gap)) = (
                cells[1][3..].parse::<usize>(),
                strip(cells[3]).parse::<usize>(),
                strip(cells[4]).parse::<usize>(),
            ) else {
                continue;
            };
            rows += 1;
            let m = &measured[bank];
            if free != m.free_ff || gap != m.largest_gap() {
                wrong.push(format!(
                    "  PRG{bank:03}: table says {free} free / {gap} gap, measured {} / {}",
                    m.free_ff,
                    m.largest_gap(),
                ));
            }
        }

        assert!(
            rows >= 8,
            "parsed only {rows} bank rows from CLAUDE.md — did the table's shape change?"
        );
        assert!(
            wrong.is_empty(),
            "CLAUDE.md's per-bank free-space table is stale:\n{}\n\n\
             Regenerate with `smb3-rs <rom> --free-space` and replace the rows.",
            wrong.join("\n"),
        );
    }

    // Ground-truth pins for the PRG bank ↔ file-offset mapping. Each pair is a
    // *known-correct* (bank, cpu, file) triple taken from a shipped patch, so
    // these tests catch drift in the mapping itself — including dropping the
    // 0x10 iNES header, the issue #14 root cause. Patch code derives operands
    // from these helpers (e.g. `jsr_into_bank`) rather than transcribing
    // address bytes, so getting the helpers right protects every hook.
    #[test]
    fn test_prg_bank_mapping_known_pairs() {
        // PRG011 canoe backup routine: file 0x17D00 ↔ CPU $BCF0 (JSR $BCF0).
        assert_eq!(prg_bank_cpu_to_file(11, 0xBCF0), 0x17D00);
        assert_eq!(prg_bank_file_to_cpu(11, 0x17D00), 0xBCF0);
        // Bank start maps to the window base, header included.
        assert_eq!(prg_bank_cpu_to_file(11, 0xA000), 0x16010);
        assert_eq!(prg_bank_file_to_cpu(11, 0x16010), 0xA000);
        // Round-trips across banks and the whole window.
        for bank in [9usize, 11, 13, 26] {
            for cpu in [0xA000u16, 0xA001, 0xB425, 0xBD32, 0xBFFF] {
                assert_eq!(prg_bank_file_to_cpu(bank, prg_bank_cpu_to_file(bank, cpu)), cpu);
            }
        }

        // The two fixed banks live outside the $A000 window and need their own
        // converters. These are the values the shipped patches assemble with,
        // so a regression here would silently retarget every PRG030/031 hook.
        assert_eq!(prg030_file_to_cpu(0x3C010), 0x8000);
        assert_eq!(prg030_file_to_cpu(FS_WORLD_ORDER), 0x9F10);
        assert_eq!(prg030_file_to_cpu(FS_BRO_TIMER), 0x9F60);
        assert_eq!(prg030_file_to_cpu(FS_STOMP_RISE), 0x9FB6);
        assert_eq!(prg031_file_to_cpu(0x3E010), 0xE000);

        // The two map banks. PRG010 sits at $C000 and needs its own converter
        // for the same reason; PRG011 is the ordinary $A000 window, and this
        // pins the named form against the generic one it delegates to.
        assert_eq!(prg010_file_to_cpu(0x14010), 0xC000);
        assert_eq!(prg011_file_to_cpu(0x16010), 0xA000);
        for file in [0x16010, 0x17000, 0x17E7B, 0x1800F] {
            assert_eq!(prg011_file_to_cpu(file), prg_bank_file_to_cpu(11, file));
        }
    }

    #[test]
    fn test_jsr_into_bank_builds_correct_operand() {
        // `JSR <file 0x17D00 in bank 11>` must encode as 20 F0 BC (JSR $BCF0).
        assert_eq!(jsr_into_bank(11, 0x17D00), [0x20, 0xF0, 0xBC]);
        // Opcode is always JSR; operand is little-endian CPU address.
        let j = jsr_into_bank(11, FS_MARCH_VETO);
        assert_eq!(j[0], 0x20);
        let cpu = u16::from_le_bytes([j[1], j[2]]);
        assert_eq!(prg_bank_cpu_to_file(11, cpu), FS_MARCH_VETO);
    }

    /// Every bundled visual patch must leave the free-space registry alone.
    ///
    /// The web app applies the player's chosen visual patch *before*
    /// randomization, so a patch and an allocation that want the same bytes do
    /// not collide loudly — the randomizer simply writes last and silently
    /// corrupts the patch's data. That is what happened to Super Princess
    /// Peach: its title logo needs room in PRG025 and, like any hack looking
    /// for space, took it from the first `$FF` run in the bank — the same run
    /// [`FS_TITLE_MUTE`] was sited at. Every Peach seed drew a band of garbage
    /// tiles across the title screen.
    ///
    /// The patch is a third-party artifact and cannot be edited, so the
    /// allocation is what moves. This reads the shipped `.ips` files directly,
    /// needs no ROM, and so runs in CI — a patch dropped into
    /// `web/visual-patches/` is checked the moment it lands.
    #[test]
    fn bundled_visual_patches_clear_the_free_space_registry() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/web/visual-patches");
        let mut checked = 0;
        let mut collisions = Vec::new();

        for entry in std::fs::read_dir(dir).expect("web/visual-patches must exist") {
            let path = entry.expect("readable dir entry").path();
            if path.extension().and_then(|e| e.to_str()) != Some("ips") {
                continue;
            }
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let bytes = std::fs::read(&path).expect("readable patch");
            let records = crate::ips::parse_ips_records(&bytes).expect("valid IPS");
            checked += 1;

            for rec in &records {
                let (rec_start, rec_end) = (rec.offset, rec.offset + rec.payload.len());
                for alloc in FREE_SPACE_ALLOCATIONS {
                    let (a_start, a_end) = (alloc.offset, alloc.offset + alloc.size);
                    let overlap = rec_start.max(a_start)..rec_end.min(a_end);
                    if !overlap.is_empty() {
                        collisions.push(format!(
                            "  {name}: 0x{:05X}..0x{:05X} ({} bytes) lands in {} @ 0x{:05X}+{} ({})",
                            overlap.start,
                            overlap.end,
                            overlap.len(),
                            alloc.owners.join("/"),
                            alloc.offset,
                            alloc.size,
                            alloc.label,
                        ));
                    }
                }
            }
        }

        assert!(checked > 0, "no .ips files found in {dir}");
        assert!(
            collisions.is_empty(),
            "bundled visual patches write into reserved free space — the \
             randomizer would overwrite them. Move the allocation, not the \
             patch:\n{}",
            collisions.join("\n"),
        );
    }
}
