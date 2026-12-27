//! The maze generator's own tests, and its censuses.
//!
//! Two kinds of thing live here and they are not the same kind. The `#[test]`s
//! assert properties a failure of which is a bug — the maze is finishable, no
//! world can strand a player, every pad is half of a pair. The `#[ignore]`d
//! censuses measure shape, have no target numbers, and exist so a knob can be
//! argued as a delta against something.
//!
//! The null-model census that opened this file is gone with the uniform placer
//! it measured; see the note in the parent module.

use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;

use super::graph::{Knobs, PAD_BUDGET};
use super::routes::{CensusParams, RouteModel, StageKind, census};
use super::{GenReport, GlobalState, IDENTITY_SPINE, MazeEdge};

use crate::randomize::maze::item_keys::Key;
use crate::randomize::maze::walk::{MazePos, MazeWorld, walk_maze};
use crate::randomize::overworld;
/// Every census and property test asks for the same secret-exit slot count the
/// pipeline does — the writer needs one, so the maze must leave one.
use crate::randomize::overworld::build::SECRET_EXIT_SLOTS_NEEDED as SEALABLE_NEEDED;
use crate::randomize::overworld::build::{
    BuildFlags, BuildResult, OverworldData, SlotKind, build, stamp_slots,
};
use crate::randomize::overworld::map_walker::walk_reachable;
use crate::randomize::overworld::node_catalog::NodeCatalog;
use crate::randomize::overworld::pickup::{PickupFlags, pick_up};
use crate::randomize::rom_data::{self, Grid};
use crate::randomize::{overworld::start_airship_swap, qol};
use crate::rom::Rom;

fn load_rom() -> Option<Rom> {
    let bytes = std::fs::read("roms/Super Mario Bros. 3 (USA) (Rev 1).nes").ok()?;
    Rom::from_bytes(&bytes).ok()
}

fn census_seeds(default: u64) -> u64 {
    std::env::var("CENSUS_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(default)
}

/// Map QOL in production order, per census arm — a copy of the overworld
/// census's `apply_qol_variant`, which is private to that test module.
fn qol_variant(rom: &Rom, hammer_rocks: bool, eights_wild: bool) -> Rom {
    let mut out = rom.clone();
    qol::fix_w3_drawbridges(&mut out);
    if eights_wild {
        qol::place_w8_canoe(&mut out);
    }
    crate::randomize::overworld::map_source::vanilla::stamp_fixes(
        &mut out,
        hammer_rocks,
        eights_wild,
    );
    qol::fix_big_q_block_rooms(&mut out);
    out
}

/// One seed's eight-world build, over the same flag arms the overworld census
/// uses: 50% base / 25% more-hammer-rocks / 25% 8s-are-wild, with start↔airship
/// swap rolled per world. The maze must hold on every map the builder can
/// produce, not on one arm of it.
fn census_build(raw: &Rom, seed: u64) -> (Rom, BuildResult) {
    census_build_swaps(raw, seed).0
}

/// The same, also reporting which worlds start↔airship swap took — so a test
/// can see how much of that arm a seed actually exercised instead of assuming.
fn census_build_swaps(raw: &Rom, seed: u64) -> ((Rom, BuildResult), [bool; 8]) {
    census_build_arm(raw, seed, false)
}

/// The same again with the hammer-bro shuffle chosen rather than defaulted.
/// The two arms park map sprites in different places — vanilla homes when it
/// is off, redistributed ones when it is on — and #274 showed on both, by
/// different routes. A test that wants to cover the sprite rules has to build
/// each arm; every other census stays on the `false` default.
///
/// `MAZE_GENERATE=1` builds over Generated Overworld maps instead, as the
/// pipeline does with that option: all eight worlds generated (Start <->
/// Airship on, each from its own RNG so the seed's other draws are
/// unchanged), Hammer Bro shuffle on, and the More Hammer Rocks and 8s are
/// Wild arms off, since Generated Overworld forces both off.
fn census_build_arm(
    raw: &Rom,
    seed: u64,
    shuffle_hammer_bros: bool,
) -> ((Rom, BuildResult), [bool; 8]) {
    let generate = std::env::var("MAZE_GENERATE").is_ok();
    let shuffle_hammer_bros = shuffle_hammer_bros || generate;
    let (hammer_rocks, eights_wild) = match seed % 4 {
        _ if generate => (false, false),
        2 => (true, false),
        3 => (false, true),
        _ => (false, false),
    };
    let rom = qol_variant(raw, hammer_rocks, eights_wild);
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut catalog = NodeCatalog::build(&rom, false);
    if generate {
        use crate::randomize::overworld::map_source::generated::world_map;
        let mut maps = catalog.maps.clone();
        for (wi, map) in maps.iter_mut().enumerate() {
            let mut gen_rng = ChaCha8Rng::seed_from_u64(seed ^ 0x6E6E_5741 ^ wi as u64);
            if let Some(generated) = world_map(map, wi, true, 0, &mut gen_rng) {
                *map = generated;
            }
        }
        catalog = NodeCatalog::from_maps(&rom, maps, false);
    }
    let mut swap_rng = ChaCha8Rng::seed_from_u64(seed);
    start_airship_swap::pick_swaps(&mut catalog, &mut swap_rng);
    let pickup = pick_up(
        &rom,
        &catalog,
        // The pickup lifts the bros only on generated maps, as the pipeline
        // does there; the other arms keep what they always measured.
        PickupFlags {
            shuffle_spade_games: true,
            shuffle_toad_houses: true,
            shuffle_hammer_bros: generate,
        },
    );
    let result = build(
        &rom,
        &OverworldData { pickup: &pickup, catalog: &catalog },
        &mut rng,
        BuildFlags {
            shuffle_toad_houses: true,
            eights_are_wild: eights_wild,
            shuffle_hammer_bros,
            ..Default::default()
        },
    );
    let swaps = catalog.start_airship_swapped;
    ((rom, result), swaps)
}

/// One generated maze, and the ROM its eight worlds were built from — which
/// the tests that read a stamped map back need beside the state.
///
/// This is the shape everything below measures: the identity spine, the real
/// pad placer, the real key fill. There is no second placer to compare it to
/// any more (see the parent module's note on the null model).
fn generated(raw: &Rom, seed: u64, knobs: &Knobs, k: u8) -> (Rom, GlobalState, GenReport) {
    let (rom, result) = census_build(raw, seed);
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
    let (state, report) =
        super::generate(&result, &IDENTITY_SPINE, k, knobs, SEALABLE_NEEDED, &mut rng);
    (rom, state, report)
}

// ---------------------------------------------------------------------------
// The walker
// ---------------------------------------------------------------------------

/// The maze walker is a COPY of `reach_from`'s 2-tile move expansion (see the
/// note above it), and this is what stops the copy drifting: given the eight
/// worlds and no links, walking from one world's start must reproduce
/// `walk_reachable` for that world cell for cell — and reach nothing at all in
/// the other seven, since without a link there is no way across.
///
/// The oracle is the shipping walker rather than a hand-written expectation,
/// which is the point: a fixture that shares the code's assumption cannot test
/// that assumption.
#[test]
fn maze_walk_matches_the_per_world_walker() {
    let Some(raw) = load_rom() else { return };
    for seed in 0..census_seeds(4) {
        let (_, result) = census_build(&raw, seed);
        let state = GlobalState::from_build(&result, &IDENTITY_SPINE, 0);

        // Locks closed, slots stamped — the fixpoint's round-zero grids.
        let grids: Vec<Grid> = state
            .worlds
            .iter()
            .map(|w| {
                let mut g = w.grid.clone();
                stamp_slots(&mut g, &w.slots);
                g
            })
            .collect();
        // Locks open: the walker's blocked set is empty, matching the
        // per-world oracle below, which walks the same grids.
        let no_locks: std::collections::HashSet<(usize, usize)> = Default::default();
        let view: Vec<MazeWorld> = grids
            .iter()
            .zip(&state.worlds)
            .map(|(grid, w)| MazeWorld {
                grid,
                pipe_pairs: &w.pipe_pairs,
                blocked: &no_locks,
                canoe_locked: false,
            })
            .collect();

        for (wi, grid) in grids.iter().enumerate() {
            let w = &state.worlds[wi];
            let want = walk_reachable(grid, &w.pipe_pairs, w.start, wi);
            let got = walk_maze(&view, &[], (wi, w.start.expect("every world has a START")));
            for r in 0..grid.rows() {
                for c in 0..grid.cols {
                    assert_eq!(
                        want.contains((r, c)),
                        got.contains((wi, (r, c))),
                        "seed {seed} W{} ({r},{c}): maze walker disagrees with walk_reachable",
                        wi + 1
                    );
                }
            }
            for other in (0..8).filter(|&o| o != wi) {
                assert_eq!(
                    got.world_len(other),
                    0,
                    "seed {seed}: walking W{} with no links reached W{}",
                    wi + 1,
                    other + 1
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Acceptance
// ---------------------------------------------------------------------------

/// The spine alone must reach every world and finish the game. This is the
/// instrument's own calibration as much as a property: the per-world builder
/// already guarantees each world is completable from its own start, and the
/// spine deposits the player on exactly that start — so a failure here means
/// the maze walker or the global fixpoint is wrong, not the map.
///
/// Run with no pads, because a pad can only ADD edges: if the spine-only maze
/// is solvable, every padded one built on it is too.
#[test]
fn the_spine_alone_completes_the_maze() {
    let Some(raw) = load_rom() else { return };
    for seed in 0..census_seeds(8) {
        let (_, result) = census_build(&raw, seed);
        let state = GlobalState::from_build(&result, &IDENTITY_SPINE, 0);
        let s = state.spheres();
        assert!(s.solvable, "seed {seed}: spine-only maze unsolvable\n{}", s.spoiler());
        assert_eq!(
            s.wands_at_goal,
            7,
            "seed {seed}: the spine passes all 7 airships before the castle\n{}",
            s.spoiler()
        );
        // `wands_are_collectable`, at the hardest setting the dial reaches.
        // The spine visits all seven airships on the way, so K = 7 holds; the
        // number only becomes interesting once pads let the player skip ahead.
        let hardest = GlobalState::from_build(&result, &IDENTITY_SPINE, 7);
        assert!(
            hardest.wands_are_collectable(&hardest.spheres()),
            "seed {seed}: K=7 unsatisfiable on a spine-only maze"
        );
    }
}

/// Invariant 3, both readings, measured side by side — and the gap between them
/// is the point.
///
/// The charter asked for an exit reachable with **zero keys**. That is stricter
/// than safety needs: a fortress inside the start region is a key the player
/// can go and get, and what actually soft-locks is a start region with no
/// ungated exit AND no fortress that opens one. The strict form was measured at
/// ~56% on the null model against 100% for the correct one, which is what made
/// the start-region rule a cheap guard rather than a placement phase — and why
/// the 16-pad budget is free for maze shaping.
#[test]
fn start_region_exit_rate() {
    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(8);
    let mut strict = 0usize;
    let mut escapable = 0usize;
    let mut total = 0usize;
    let mut trapped = Vec::new();
    for seed in 0..seeds {
        let (_, state, _) = generated(&raw, seed, &Knobs::default(), 0);
        for wi in 0..8 {
            total += 1;
            strict += usize::from(state.start_region_has_exit(wi));
            if state.start_region_escapable(wi) {
                escapable += 1;
            } else {
                trapped.push(format!("seed {seed} W{}", wi + 1));
            }
        }
    }
    let pct = |n: usize| 100.0 * n as f64 / total as f64;
    eprintln!(
        "  strict  (ungated exit, the charter's wording): {strict}/{total} = {:.1}%",
        pct(strict)
    );
    eprintln!(
        "  correct (ungated exit OR a fort that opens one): {escapable}/{total} = {:.1}%",
        pct(escapable)
    );
    if !trapped.is_empty() {
        eprintln!("  worlds that could strand a player: {}", trapped.join(", "));
    }
    // The correct form is a safety property, not a preference: a world that
    // fails it can strand a player who arrives with nothing. The generator
    // spends a hub pad on any that do, so this is measuring how often that
    // rescue is even needed — and the answer decides whether the start-region
    // rule is a placement phase or a cheap guard.
    assert!(
        escapable >= strict,
        "the weaker form must hold wherever the stricter one does: {escapable} < {strict}"
    );
}

/// Content the maze holds, as the verifier sees it — a sanity read on the
/// wrapper rather than on the maze: every level, fort and pad the build placed
/// has to appear in the spoiler log's reached set of a solvable seed, or the
/// log is lying about coverage.
#[test]
fn every_placed_slot_is_reached() {
    let Some(raw) = load_rom() else { return };
    for seed in 0..census_seeds(4) {
        let (_, state, _) = generated(&raw, seed, &Knobs::default(), 0);
        let s = state.spheres();
        assert!(s.solvable, "seed {seed}: unsolvable\n{}", s.spoiler());

        let reached: std::collections::HashSet<_> =
            s.spheres.iter().flat_map(|x| x.reached.iter().copied()).collect();
        for w in state.worlds.iter().filter(|w| state.in_maze[w.world_idx]) {
            for slot in w.slots.iter().filter(|s| s.kind != SlotKind::HammerBro) {
                assert!(
                    reached.contains(&(w.world_idx, slot.pos)),
                    "seed {seed} W{} {:?} at {:?} never became reachable\n{}",
                    w.world_idx + 1,
                    slot.kind,
                    slot.pos,
                    s.spoiler()
                );
            }
        }
    }
}

/// What terrain the roles actually have to work with — measured before any role
/// placer existed, because a role whose pool is empty is a design that cannot
/// be built.
///
/// `island_sites` is the pool the charter's headline shape needed: a cell no
/// walk reaches, which only a pad can put a player on. It was measured **empty
/// over 800 world-seeds**, which is why there is no `Island` pad role — see
/// `docs/world_maze_design.md`, "The island pad, and why v1 does not have one".
///
/// **It is no longer empty**, and this census is where that shows: 26 sites in
/// 160 world-seeds at the time of writing, concentrated in a couple of worlds.
/// The placer still never draws from the pool (`WorldTerrain::all_sites` offers
/// hub and gated only), so nothing is broken by it — but the measurement the
/// role was declined on has moved, and whether to build the role is a design
/// call, not a cleanup. Printed rather than asserted for that reason.
#[test]
#[ignore]
fn maze_terrain_pools_census() {
    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(50);
    let mut hub = 0usize;
    let mut gated = 0usize;
    let mut island = 0usize;
    let mut ungated_target = 0usize;
    let mut worlds_without_hub = 0usize;
    let mut per_world_island = [0usize; 8];

    for seed in 0..seeds {
        let (_, result) = census_build(&raw, seed);
        let state = GlobalState::from_build(&result, &IDENTITY_SPINE, 0);
        for w in &state.worlds {
            let t = super::roles::classify(w, &state.locks, &state.reserved_in(w.world_idx));
            hub += t.hub_sites.len();
            gated += t.gated_sites.len();
            island += t.island_sites.len();
            per_world_island[w.world_idx] += t.island_sites.len();
            ungated_target += t.target_ungated as usize;
            if t.hub_sites.is_empty() {
                worlds_without_hub += 1;
            }
        }
    }

    let n = (seeds * 8) as f64;
    eprintln!("\n=== maze terrain pools, {seeds} seeds ({} world-seeds) ===", seeds * 8);
    eprintln!("  hub sites      mean {:.1} per world", hub as f64 / n);
    eprintln!("  gated sites    mean {:.1}", gated as f64 / n);
    eprintln!(
        "  island sites   {island} total, mean {:.2}, by world {per_world_island:?}",
        island as f64 / n
    );
    eprintln!(
        "  worlds with NO hub site        {worlds_without_hub}/{} = {:.1}%",
        seeds * 8,
        100.0 * worlds_without_hub as f64 / n
    );
    eprintln!(
        "  target ungated (invariant 3 by terrain alone) {ungated_target}/{} = {:.1}%",
        seeds * 8,
        100.0 * ungated_target as f64 / n
    );
}

// ---------------------------------------------------------------------------
// The generator
// ---------------------------------------------------------------------------

/// The generator's two hard guarantees, at every knob setting: the maze is
/// finishable and no world can strand a player who arrives in it.
///
/// This is not a measurement — a failure is a bug, not a number. It runs the
/// knobs at both extremes and the null because the guarantee has to survive the
/// whole dial, not just the default.
#[test]
fn the_generator_never_ships_an_unwinnable_maze() {
    let Some(raw) = load_rom() else { return };
    let arms: [(&str, Knobs); 3] = [
        ("null", Knobs::default()),
        ("local keys", Knobs { fort_distance_bias: -1.0, ..Default::default() }),
        (
            "far keys, all pads cross",
            Knobs { fort_distance_bias: 1.0, foreign_landing_bias: 1.0, ..Default::default() },
        ),
    ];
    for seed in 0..census_seeds(4) {
        for (name, knobs) in &arms {
            // K at both ends: the wand gate is the only thing that can make a
            // reachable castle unenterable, so the guarantee has to hold with
            // it wide open and with it demanding every wand in the game.
            for k in [0u8, super::DEFAULT_WANDS_REQUIRED, 7] {
                let (_, state, report) = generated(&raw, seed, knobs, k);
                let name = &format!("{name}, K={k}");
                assert!(
                    report.spheres.solvable,
                    "seed {seed} [{name}]: unwinnable\n{}",
                    report.spheres.spoiler()
                );
                // **Sphere 0 must beat a fortress.** This replaces the
                // start-region rule, which was retired when the constructive
                // fill landed: that rule asked whether each world could be
                // walked out of using only its OWN fortresses, which rejects
                // the mode's own formula (pad out, beat a fortress, come back)
                // and is not what strands anyone. The whistle is never
                // consumed and always reaches the spine's first world, so a
                // stranded start region costs a hop.
                //
                // What WOULD strand a player is the first tile of the game
                // offering nothing at all: no fortress reachable means no gate
                // can open and the run cannot begin. That is the real property,
                // and it is the one the fill guarantees by construction.
                assert!(
                    report.spheres.goal_sphere == Some(0)
                        || report.spheres.spheres.first().is_some_and(|s0| !s0.beaten.is_empty()),
                    "seed {seed} [{name}]: sphere 0 beats no fortress — nothing to do from the \
                     start tile\n{}",
                    report.spheres.spoiler()
                );
                // Every fortress keeps exactly one lock — the charter's
                // map-legibility rule, and what lets a world's lock count tell the
                // player its fort count before the forts are found.
                let forts: usize = state
                    .worlds
                    .iter()
                    .map(|w| w.slots.iter().filter(|s| s.kind == SlotKind::Fortress).count())
                    .sum();
                let keyed: std::collections::HashSet<_> =
                    state.locks.iter().filter_map(|l| l.fort).collect();
                assert_eq!(
                    keyed.len(),
                    forts,
                    "seed {seed} [{name}]: {} forts but {} of them key a lock",
                    forts,
                    keyed.len()
                );
                assert!(
                    state.pad_edges().len() <= super::graph::PAD_BUDGET,
                    "seed {seed} [{name}]: pad budget blown"
                );
                // The run has to be playable, not merely reachable: the lazy
                // player must actually be able to collect K wands and finish.
                let cost = super::metrics::completion_cost(&state);
                assert!(cost.reached, "seed {seed} [{name}]: no completion path");
                assert_eq!(
                    cost.wand_detours, k as usize,
                    "seed {seed} [{name}]: collected {} wands, gate wants {k}",
                    cost.wand_detours
                );
            }
        }
    }
}

/// **Every pad is half of a pair, and no same-world pair is a stroll.**
///
/// A telepad pair is one link the player can walk both ways: two pad tiles,
/// each pointing at the other. This asserts the whole of that shape, over both
/// extremes of the crossing knob:
///
/// * a pad's destination is another pad's **tile** — never a level, a pipe, a
///   toad house or a bare cell. The playtest report that opened this was a pad
///   that landed on a blank, and the deeper rule it exposed is that a landing
///   the player cannot recognise is a landing they cannot use: arriving on a
///   pad means you can always see you arrived, and can always go on;
/// * that pad points **back**, so no half of a pair is one-way;
/// * no pad points at itself, and no two pads claim the same cell;
/// * a same-world link spans at least [`MIN_SPAN`] grid cells. The census
///   before the rule had a same-world hop of span 0 — a pad that teleported to
///   the tile you stood on;
/// * the total is even and inside the arrival-row budget, because a pair costs
///   two of the sixteen rows.
///
/// **Landing on a pad tile cannot loop.** The enter hook replaces
/// `PRG010_CEA7`, and all three branches that reach it sit downstream of an
/// A-button EDGE test (`Controller1Press`/`Controller2Press` for the 2P path,
/// `Pad_Input AND #PAD_A` for the special-tile and attribute-table paths). It
/// fires when the player COMMITS to the tile they stand on, never on arriving
/// at one — which is what makes a pad-to-pad graph possible at all.
#[test]
fn every_pad_is_half_of_a_pair() {
    // Spelled out rather than read off `graph::SAME_WORLD_MIN_SPAN`, and the
    // difference is not cosmetic: the first cut of this test imported the
    // constant, and setting that constant to 0 then left the test PASSING. A
    // check that reads the number it is pinning pins nothing. This is the
    // number the rule IS, so lowering the generator's constant has to fail
    // here rather than quietly redefine the rule.
    const MIN_SPAN: usize = 8;

    let Some(raw) = load_rom() else { return };
    let arms: [(&str, Knobs); 3] = [
        ("null", Knobs::default()),
        (
            "all pads stay home",
            Knobs { foreign_landing_bias: 0.0, fort_distance_bias: 0.0, ..Default::default() },
        ),
        (
            "all pads cross",
            Knobs { foreign_landing_bias: 1.0, fort_distance_bias: 1.0, ..Default::default() },
        ),
    ];
    for seed in 0..census_seeds(4) {
        for (name, knobs) in &arms {
            let (_, state, _) = generated(&raw, seed, knobs, 0);
            let pads = state.pad_edges();
            let tiles: Vec<_> = pads.iter().map(|&(from, _)| from).collect();

            assert!(
                pads.len() <= PAD_BUDGET,
                "seed {seed} [{name}]: {} pads exceeds the {PAD_BUDGET} arrival rows",
                pads.len()
            );
            assert_eq!(
                pads.len() % 2,
                0,
                "seed {seed} [{name}]: {} pads is odd, so one of them is unpaired",
                pads.len()
            );

            let mut unique = tiles.clone();
            unique.sort_unstable();
            unique.dedup();
            assert_eq!(
                unique.len(),
                tiles.len(),
                "seed {seed} [{name}]: two pads claim the same cell"
            );

            // Above the per-world cap a world stops being a place and starts
            // being a switchboard.
            let mut per_world = [0usize; 8];
            for &(world, _) in &tiles {
                per_world[world] += 1;
            }
            for (wi, &n) in per_world.iter().enumerate() {
                assert!(
                    n <= super::graph::PADS_PER_WORLD_MAX,
                    "seed {seed} [{name}] W{}: {n} pads, cap is {}",
                    wi + 1,
                    super::graph::PADS_PER_WORLD_MAX
                );
            }

            for &(from, to) in &pads {
                assert_ne!(
                    from,
                    to,
                    "seed {seed} [{name}]: the pad at W{} {:?} teleports to itself",
                    from.0 + 1,
                    from.1
                );
                assert!(
                    tiles.contains(&to),
                    "seed {seed} [{name}]: the pad at W{} {:?} points at W{} {:?}, where no pad \
                     stands — the player arrives somewhere they cannot leave the same way",
                    from.0 + 1,
                    from.1,
                    to.0 + 1,
                    to.1
                );
                let back = pads.iter().find(|&&(f, _)| f == to).map(|&(_, t)| t);
                assert_eq!(
                    back,
                    Some(from),
                    "seed {seed} [{name}]: W{} {:?} -> W{} {:?} is one-way; its partner points \
                     somewhere else",
                    from.0 + 1,
                    from.1,
                    to.0 + 1,
                    to.1
                );
                if from.0 == to.0 {
                    let d = from.1.0.abs_diff(to.1.0) + from.1.1.abs_diff(to.1.1);
                    assert!(
                        d >= MIN_SPAN,
                        "seed {seed} [{name}]: same-world pair W{} {:?} <-> {:?} spans {d}, under \
                         the {MIN_SPAN} that makes a pad worth its arrival id",
                        from.0 + 1,
                        from.1,
                        to.1,
                    );
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The pad tile
// ---------------------------------------------------------------------------

/// No pad may stand where a map sprite is parked (#274).
///
/// The oracle is deliberately NOT `WorldState::fixed` — that set is the thing
/// under test. It is rebuilt here from the ROM's own map-object tables plus
/// the build's redistribution decision, so a regression that empties `fixed`
/// on the way out of the builder fails this test rather than agreeing with it.
///
/// Both hammer-bro arms run, because the two halves of the bug arrived by
/// different routes and one arm alone leaves the other open:
///
/// - **Shuffle off** — `HammerBroFill` pins a `HammerBro` SLOT onto every
///   vanilla sprite cell (a sprite's tile needs a pointer entry), so those
///   cells reach `pad_sites` through pool 1, which screened only `barred` and
///   `reserved`. 84 of 111 measured collisions.
/// - **Either arm** — the W7 piranha plants and the canoe keep their vanilla
///   homes and reach pool 2, which did screen `fixed` — but `from_built` had
///   dropped it, so the screen was dead. The remaining 27, and all 24 of the
///   collisions still present with the shuffle on.
///
/// Checking `from` alone covers both endpoints: every pad half is one claimed
/// site, and each site ships as the `from` of one half and the `to` of the
/// other.
#[test]
fn no_pad_stands_on_a_map_sprite() {
    let Some(raw) = load_rom() else { return };
    for shuffle_bros in [false, true] {
        for seed in 0..census_seeds(12) {
            let ((rom, result), _) = census_build_arm(&raw, seed, shuffle_bros);
            let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
            let (state, _) = super::generate(
                &result,
                &IDENTITY_SPINE,
                super::DEFAULT_WANDS_REQUIRED,
                &Knobs::default(),
                SEALABLE_NEEDED,
                &mut rng,
            );
            // On Generated Overworld maps no sprite keeps a vanilla home: the
            // bros are redistributed (the shuffle is forced on), the plants
            // are replanted on levels, the canoe moves to its dock's water and
            // HELP and the airship to the castle. Only the build's bros park.
            let generated = std::env::var("MAZE_GENERATE").is_ok();
            for wi in 0..8 {
                let mut parked: std::collections::HashSet<(usize, usize)> = if generated {
                    std::collections::HashSet::new()
                } else if shuffle_bros {
                    rom_data::read_non_hb_sprite_positions(&rom, wi).into_iter().collect()
                } else {
                    rom_data::read_parked_sprite_positions(&rom, wi).into_iter().collect()
                };
                parked.extend(result.worlds[wi].hb_sprites.iter().map(|s| s.grid_pos));
                for edge in &state.edges {
                    let MazeEdge::Pad { from, .. } = edge else { continue };
                    if from.0 != wi {
                        continue;
                    }
                    assert!(
                        !parked.contains(&from.1),
                        "seed {seed} (bros shuffled: {shuffle_bros}) W{}: pad at {:?} \
                         stands on a parked map sprite",
                        wi + 1,
                        from.1,
                    );
                }
            }
        }
    }
}

/// Engine byte tables [`TILE_TELEPAD`] must be **absent** from, as
/// `(name, file offset, length)`.
///
/// Two tables it must be PRESENT in are checked separately below, because
/// membership is what makes the byte work rather than what would break it.
#[rustfmt::skip]
const FORBIDDEN_TILE_TABLES: [(&str, usize, usize); 9] = [
    // PRG012 — the map reload's own vocabulary.
    ("Map_Removable_Tiles",            0x18447, 8),
    ("Map_RemoveTo_Tiles",             0x1844F, 8),
    ("Map_Completable_Tiles",          0x18457, 5),
    ("Map_CompleteByML_Tiles",         0x1845C, 8),
    ("Map_Bottom_Tiles",               0x18464, 9),
    // PRG011 — completion FX and the marching map objects.
    ("Map_ForcePoofTiles",             0x169E5, 5),
    ("Map_MarchXtraForbidTiles",       0x173A9, 4),
    // PRG010 — what the player may walk OVER. A pad sits on the node lattice,
    // never on a path cell between two nodes, so it needs no membership here;
    // `Map_CheckDoMove` validates only the tile being crossed and then moves a
    // hardcoded two tiles, which is why every panel on the map is absent too.
    ("Map_Object_Valid_Left/Right",    0x15258, 18),
    ("Map_Object_Valid_Down/Up",       0x1526A, 18),
];

/// **The pad's byte is the pad's alone**, and this is the check that says so.
///
/// The playtest: 28 spade panels on the map, nine of them pads, so two thirds
/// of everything that looked like a telepad was an N-Spade card game. The fix
/// is a byte no other system claims — and "no other system" has to be checked
/// against the engine's tables, not assumed, because a map tile's entire
/// behaviour is table membership.
#[test]
fn the_pad_tile_is_in_no_registry() {
    use crate::randomize::rom_data::{
        BACKGROUND_TILES, FORTRESS_TILES, LOCK_TILES, TILE_AIRSHIP, TILE_BONUS_GAME, TILE_BOWSER,
        TILE_NODE, TILE_PIPE, TILE_START, TILE_TELEPAD, TILE_TOAD_HOUSE, VALID_BLANK_TILES,
        VALID_HORZ, VALID_VERT, WAND_GATE_TILE, WATER_GAP_TILE,
    };

    // Our own vocabulary first — these need no ROM.
    assert!(!VALID_HORZ.contains(&TILE_TELEPAD), "the walker would treat a pad as a path cell");
    assert!(!VALID_VERT.contains(&TILE_TELEPAD));
    assert!(!VALID_BLANK_TILES.contains(&TILE_TELEPAD), "a slot could be placed on a pad");
    assert!(!BACKGROUND_TILES.contains(&TILE_TELEPAD), "the walker would read a pad as a wall");
    assert!(!FORTRESS_TILES.contains(&TILE_TELEPAD));
    assert!(!LOCK_TILES.contains(&TILE_TELEPAD));
    for (name, tile) in [
        ("bonus game", TILE_BONUS_GAME),
        ("pipe", TILE_PIPE),
        ("toad house", TILE_TOAD_HOUSE),
        ("airship", TILE_AIRSHIP),
        ("bowser", TILE_BOWSER),
        ("start", TILE_START),
        ("wand gate", WAND_GATE_TILE),
        ("water gap", WATER_GAP_TILE),
        ("bfs node placeholder", TILE_NODE),
    ] {
        assert_ne!(TILE_TELEPAD, tile, "the pad byte is also the {name} byte");
    }

    let Some(rom) = load_rom() else { return };
    for (name, off, len) in FORBIDDEN_TILE_TABLES {
        for i in 0..len {
            assert_ne!(rom.read_byte(off + i), TILE_TELEPAD, "the pad byte is in {name}");
        }
    }

    // No world's vanilla grid uses it, so a pad can never be stamped over
    // something that was already there and mean two things at once.
    for world in 0..8 {
        let grid = crate::randomize::rom_data::read_tile_grid(&rom, world);
        for r in 0..grid.rows() {
            for c in 0..grid.cols {
                assert_ne!(grid.get(r, c), TILE_TELEPAD, "W{} uses the pad byte", world + 1);
            }
        }
    }

    // --- and the two memberships the pad NEEDS ---------------------------

    // `Map_EnterSpecialTiles` (11 entries at 0x14DBF) is how the tile reaches
    // `PRG010_CEA7`, which is where `PAD_ENTER` hangs. Without this the hook
    // never fires and stepping on a pad does nothing at all.
    let enter: Vec<u8> = (0..11).map(|i| rom.read_byte(0x14DBF + i)).collect();
    assert!(enter.contains(&TILE_TELEPAD), "the pad byte is not enterable");

    // `Map_Object_Forbid_LandingTiles` (17 entries at 0x17398) keeps a marching
    // Hammer Bro off the tile. `TILE_BONUS_GAME` is in it too; this is the one
    // registry the pad wants to be in.
    let forbid: Vec<u8> = (0..17).map(|i| rom.read_byte(0x17398 + i)).collect();
    assert!(forbid.contains(&TILE_TELEPAD), "a Hammer Bro could march onto a pad");

    // --- and the threshold, which is a rule and not a table --------------

    // `Tile_Attributes_TS0` (0x18410, four bytes indexed by `tile >> 6`) is the
    // level gate: `MO_NormalMoveEnter` will not let the player walk OFF a tile
    // at or above its page's threshold until it is completed. A pad can never
    // be completed, so a pad byte at or above the threshold would sever every
    // path it stood on.
    let threshold = rom.read_byte(0x18410 + (TILE_TELEPAD >> 6) as usize);
    assert!(
        TILE_TELEPAD < threshold,
        "the pad byte {TILE_TELEPAD:#04X} is at or above its page's enterability threshold \
         {threshold:#04X}, so a player who walks onto a pad could never walk off it"
    );
}

/// **Stamping pads writes no CHR**, and the four patterns it points at are the
/// ones it means to point at.
///
/// The sibling of `wand_gate::the_gate_writes_no_chr`, and it exists for the
/// same shipped bug: an earlier cut drew art into map CHR `$80`-`$83` on a
/// three-legged argument that nothing referenced them, and they turned out to
/// be the corners of the map's window boxes, drawn by a routine that *computes*
/// the index. The pad wears those same four patterns — **by pointing at them**,
/// which is free, rather than by overwriting them, which shredded the map.
#[test]
fn stamping_pads_writes_no_chr() {
    use crate::randomize::rom_data::{PRG012_FILE_BASE, TELEPAD_QUADRANTS, TILE_TELEPAD};

    let Some(raw) = load_rom() else { return };
    let (rom, state, _) = generated(&raw, 1, &Knobs::default(), super::DEFAULT_WANDS_REQUIRED);
    let mut after = rom.clone();
    super::writer::install_pad_metatile(&mut after, &state);

    const CHR: usize = 0x40010;
    assert_eq!(after.data[CHR..], rom.data[CHR..], "the maze wrote into CHR");

    for (plane, &pattern) in TELEPAD_QUADRANTS.iter().enumerate() {
        let off = PRG012_FILE_BASE + plane * 256 + TILE_TELEPAD as usize;
        assert_eq!(after.read_byte(off), pattern, "quadrant {plane} of the pad tile");
    }
    // The composition is the only metatile row the maze touches: no other
    // tile's quadrants move, so nothing already on the map changes shape.
    for tile in 0..256usize {
        if tile == TILE_TELEPAD as usize {
            continue;
        }
        for plane in 0..4 {
            let off = PRG012_FILE_BASE + plane * 256 + tile;
            assert_eq!(
                after.read_byte(off),
                rom.read_byte(off),
                "the maze repointed quadrant {plane} of tile {tile:#04X}"
            );
        }
    }
}

/// **No pad shares a tile value with a card game.** The regression test for the
/// report.
///
/// "i played and beat world7 entered a spade which was in w2 and it was the
/// spade game" — measured on that ROM, 28 spade panels and only 9 pads. The pad
/// and the card game were the same byte, so the map could not tell the player
/// which was which and two out of three were a disappointment.
///
/// This runs the **whole randomizer** and reads the finished map back, because
/// the two tiles are stamped by different modules — the overworld writer puts
/// down the card games, `writer::stamp_pad_tiles` puts down the pads — and a
/// disagreement between them is exactly the failure being guarded. The pads are
/// located the way the ROM locates them, by decoding `PAD_ENTER`'s own key
/// rows, so a pad the tables cannot find is not a pad this test believes in
/// either.
///
/// The card-game count is asserted non-zero on purpose: with `keep_n_cards`
/// false the roaming N-Spade object is suppressed, but the 19 fixed panels stay
/// on the map, and a run with no card games left would make this test pass
/// vacuously.
#[test]
fn no_pad_shares_a_tile_with_a_card_game() {
    use crate::pipeline::{Options, randomize};
    use crate::randomize::maze::world_persist::{PAD_TABLE_OFF, PORTAL_MAX};
    use crate::randomize::rom_data::{self, TILE_BONUS_GAME, TILE_TELEPAD};

    let Some(raw) = load_rom() else { return };
    let mut total_pads = 0usize;
    let mut total_spades = 0usize;
    for seed in 0..census_seeds(3) {
        let mut rom = raw.clone();
        randomize(
            &mut rom,
            seed,
            &Options { world_maze: true, palettes: false, ..Default::default() },
        );

        // Where the ROM itself thinks the pads are.
        let table = rom_data::FS_PAD_ENTER + PAD_TABLE_OFF;
        let mut pad_cells = Vec::new();
        for id in 0..PORTAL_MAX {
            let world = rom.read_byte(table + id);
            if world == 0xFF {
                continue; // unclaimed arrival row
            }
            // The engine's own encoding: Y = (grid_row + 2) << 4, and the X
            // byte packs the column within its screen high and the screen low.
            let y = rom.read_byte(table + PORTAL_MAX + id);
            let x = rom.read_byte(table + 2 * PORTAL_MAX + id);
            let row = (y >> 4) as usize - 2;
            let col = (x & 0x0F) as usize * 16 + (x >> 4) as usize;
            pad_cells.push((world as usize, row, col));
        }
        assert!(!pad_cells.is_empty(), "seed {seed}: a maze ROM with no telepads at all");

        for &(world, row, col) in &pad_cells {
            let tile = rom.read_byte(rom_data::map_tile_offset(world, row, col));
            assert_eq!(
                tile,
                TILE_TELEPAD,
                "seed {seed}: the pad keyed at W{} ({row},{col}) holds {tile:#04X}",
                world + 1
            );
        }

        // Now the other direction: every telepad tile on the map is a pad the
        // tables know about, and every spade panel is a card game.
        let mut telepads = 0usize;
        let mut spades = 0usize;
        for world in 0..8 {
            let grid = rom_data::read_tile_grid(&rom, world);
            for row in 0..grid.rows() {
                for col in 0..grid.cols {
                    match grid.get(row, col) {
                        TILE_TELEPAD => {
                            assert!(
                                pad_cells.contains(&(world, row, col)),
                                "seed {seed}: W{} ({row},{col}) wears the telepad tile but no \
                                 arrival row keys it — stepping on it would do nothing",
                                world + 1
                            );
                            telepads += 1;
                        }
                        TILE_BONUS_GAME => {
                            assert!(
                                !pad_cells.contains(&(world, row, col)),
                                "seed {seed}: the pad at W{} ({row},{col}) is still a spade \
                                 panel — the player cannot tell it from a card game",
                                world + 1
                            );
                            spades += 1;
                        }
                        _ => {}
                    }
                }
            }
        }
        assert_eq!(
            telepads,
            pad_cells.len(),
            "seed {seed}: {} arrival rows but {telepads} telepad tiles on the map",
            pad_cells.len()
        );
        assert!(spades > 0, "seed {seed}: no card games left, so this test proved nothing");
        total_pads += telepads;
        total_spades += spades;
    }
    eprintln!("  {total_pads} pads and {total_spades} card games over the census, no tile shared");
}

/// The generator census, and the one that answers "how long is this game".
///
/// ```sh
/// CENSUS_SEEDS=100 cargo test --release --lib maze_generator_census \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn maze_generator_census() {
    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(50);
    let arms: [(&str, Knobs); 4] = [
        ("null (bias 0)", Knobs::default()),
        ("local keys (-1)", Knobs { fort_distance_bias: -1.0, ..Default::default() }),
        ("far keys (+1)", Knobs { fort_distance_bias: 1.0, ..Default::default() }),
        (
            "far keys + all pads cross",
            Knobs { fort_distance_bias: 1.0, foreign_landing_bias: 1.0, ..Default::default() },
        ),
    ];

    eprintln!("\n=== world-maze generator, {seeds} seeds per arm ===");
    eprintln!(
        "{:<28} {:>7} {:>7} {:>7} {:>8} {:>8} {:>7} {:>7}",
        "arm", "spheres", "width", "foreign", "levels", "forts", "pads", "cross"
    );
    for (name, knobs) in &arms {
        let mut spheres = Vec::new();
        let mut widths = Vec::new();
        let mut foreign = Vec::new();
        let mut content = Vec::new();
        let mut forts = Vec::new();
        let mut pads = Vec::new();
        let mut cross = Vec::new();
        let mut unreached = 0usize;
        // The charter asks for the granted-vs-requested role distribution as a
        // census output, because a role is a request and not a contract: some
        // terrain cannot host what was asked for.
        let mut asked = [0usize; 3];
        let mut got = [0usize; 3];
        let mut denied = 0usize;
        // Pads are paired, and every landing is another pad tile, so the
        // only things left to measure are how many pairs there are, how many
        // of them cross, and how far a same-world pair reaches.
        let mut pairs = 0usize;
        let mut crossings = 0usize;
        let mut hops: Vec<usize> = Vec::new();
        let idx = |r: super::roles::PadRole| match r {
            super::roles::PadRole::Hub => 0,
            super::roles::PadRole::Shortcut => 1,
            super::roles::PadRole::Free => 2,
        };

        for seed in 0..seeds {
            let (_, state, report) = generated(&raw, seed, knobs, 0);
            for pad in &report.pads {
                asked[idx(pad.requested)] += 1;
                got[idx(pad.granted)] += 1;
                if pad.requested != pad.granted && pad.requested != super::roles::PadRole::Free {
                    denied += 1;
                }
                let MazeEdge::Pad { from, to } = pad.edge else { unreachable!() };
                assert_eq!(
                    pad.foreign,
                    from.0 != to.0,
                    "PlacedPad::foreign disagrees with its own edge"
                );
            }
            spheres.push(report.spheres.spheres.len());
            widths.extend(report.spheres.spheres.iter().map(|s| s.width));
            foreign.push(report.fill.foreign_locks);
            let cost = super::metrics::completion_cost(&state);
            if !cost.reached {
                unreached += 1;
            }
            content.push(cost.content);
            forts.push(cost.forts);
            let p = state.pad_edges();
            // One entry per PAIR: take the half whose tile sorts first, so a
            // link is counted once rather than from both ends.
            for &(from, to) in p.iter().filter(|(from, to)| from < to) {
                pairs += 1;
                if from.0 != to.0 {
                    crossings += 1;
                } else {
                    hops.push(from.1.0.abs_diff(to.1.0) + from.1.1.abs_diff(to.1.1));
                }
            }
            pads.push(p.len());
            cross.push(p.iter().filter(|((a, _), (b, _))| a != b).count());
        }
        let mean = |v: &[usize]| v.iter().sum::<usize>() as f64 / v.len().max(1) as f64;
        eprintln!(
            "{name:<28} {:>7.2} {:>7.2} {:>7.2} {:>8.1} {:>8.1} {:>7.2} {:>7.2}",
            mean(&spheres),
            mean(&widths),
            mean(&foreign),
            mean(&content),
            mean(&forts),
            mean(&pads),
            mean(&cross),
        );
        eprintln!("    roles asked hub/shortcut/free {asked:?}  granted {got:?}  denied {denied}");
        eprintln!(
            "    pairs: {pairs} ({:.2}/seed), {crossings} span two worlds ({:.0}%), \
             {} stay home",
            pairs as f64 / seeds as f64,
            100.0 * crossings as f64 / pairs.max(1) as f64,
            hops.len(),
        );
        hops.sort_unstable();
        eprintln!(
            "    same-world pairs: span min {:?} median {:?} mean {:.1}",
            hops.first(),
            hops.get(hops.len() / 2),
            hops.iter().sum::<usize>() as f64 / hops.len().max(1) as f64,
        );
        assert_eq!(unreached, 0, "[{name}]: {unreached} seeds never reached the castle");
    }
    eprintln!("  levels = levels+forts a play-through beats; forts = how many of those were keys");
}

/// How many levels the game actually asks of a player, and how many it forces.
/// The gap between the two is the size of the choice the maze offers.
///
/// ```sh
/// CENSUS_SEEDS=25 cargo test --release --lib maze_game_length_census \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn maze_game_length_census() {
    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(20);
    let knobs = Knobs::default();
    let mut played = Vec::new();
    let mut required = Vec::new();
    let mut total_levels = Vec::new();
    let mut unwinnable = 0usize;
    let mut detours = Vec::new();

    for seed in 0..seeds {
        // At the SHIPPING wand requirement, not K=0. K=0 is a legal setting but
        // it is the one where a pad chain can finish a seed in a single level,
        // so measuring the game's length there answers a question nobody asked.
        let (_, state, report) = generated(&raw, seed, &knobs, super::DEFAULT_WANDS_REQUIRED);
        let cost = super::metrics::completion_cost(&state);
        // **A maze nobody can finish is not a game, and averaging it in makes
        // the table lie.** It used to record `content` for a run that never
        // reached the castle and take `required_levels` at its word on the
        // same seed, where the honest answer is "every level" — which is how a
        // required-count of 62 of 62 got into this census. Count them and say
        // so instead.
        let Some(req) = super::metrics::required_levels(&state) else {
            unwinnable += 1;
            continue;
        };
        assert!(cost.reached, "solvable but the castle was never reached, seed {seed}");
        assert!(report.spheres.solvable);
        played.push(cost.content);
        detours.push(cost.detours);
        required.push(req);
        total_levels.push(
            state
                .worlds
                .iter()
                .map(|w| w.slots.iter().filter(|s| s.kind == SlotKind::Level).count())
                .sum::<usize>(),
        );
    }

    let mean = |v: &[usize]| v.iter().sum::<usize>() as f64 / v.len().max(1) as f64;
    let stat = |v: &[usize]| {
        let mut s = v.to_vec();
        s.sort_unstable();
        (s[0], s[s.len() / 2], s[s.len() - 1])
    };
    let (pl, pm, ph) = stat(&played);
    let (rl, rm, rh) = stat(&required);
    eprintln!(
        "\n=== how long is a maze game, {seeds} seeds, K={} ===",
        super::DEFAULT_WANDS_REQUIRED
    );
    eprintln!("  UNWINNABLE, excluded      {unwinnable}  (must be 0)");
    eprintln!("  levels in the game        {:.0}", mean(&total_levels));
    eprintln!(
        "  BEATEN on a completion    mean {:.1}  min {pl}  median {pm}  max {ph}",
        mean(&played)
    );
    eprintln!(
        "  strictly REQUIRED         mean {:.1}  min {rl}  median {rm}  max {rh}",
        mean(&required)
    );
    eprintln!("  fort detours              mean {:.1}", mean(&detours));
    eprintln!(
        "  so a run plays {:.0}% of the game, and {:.0}% of it is unavoidable",
        100.0 * mean(&played) / mean(&total_levels),
        100.0 * mean(&required) / mean(&total_levels),
    );
}

/// **The K sweep** — what the wand gate is worth, and what it costs.
///
/// K is the mode's difficulty dial: the castle will not open until the player
/// holds K of the 7 wands, and a wand is an airship clear. Without it a pad
/// chain can drop the player next to the castle almost immediately — measured,
/// some seeds finish in ONE level. This is the table that says what each K buys.
///
/// ```sh
/// CENSUS_SEEDS=40 cargo test --release --lib maze_wand_gate_sweep \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn maze_wand_gate_sweep() {
    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(30);
    let knobs = Knobs::default();

    eprintln!("\n=== the wand gate, {seeds} seeds per K ===");
    eprintln!(
        "{:>2}  {:>7} {:>7} {:>7} {:>7}  {:>7} {:>7} {:>9}",
        "K", "levels", "min", "median", "max", "unwin", "nopath", "wand trips"
    );
    for k in 0..=7u8 {
        let mut played = Vec::new();
        let mut wand_trips = Vec::new();
        let mut unwinnable = 0usize;
        let mut no_path = 0usize;
        for seed in 0..seeds {
            let (_, state, report) = generated(&raw, seed, &knobs, k);
            if !report.spheres.solvable {
                unwinnable += 1;
                continue;
            }
            let cost = super::metrics::completion_cost(&state);
            if !cost.reached {
                no_path += 1;
                continue;
            }
            played.push(cost.content);
            wand_trips.push(cost.wand_detours);
        }
        played.sort_unstable();
        let mean = |v: &[usize]| v.iter().sum::<usize>() as f64 / v.len().max(1) as f64;
        eprintln!(
            "{k:>2}  {:>7.1} {:>7} {:>7} {:>7}  {:>7} {:>7} {:>9.1}",
            mean(&played),
            played.first().copied().unwrap_or(0),
            played.get(played.len() / 2).copied().unwrap_or(0),
            played.last().copied().unwrap_or(0),
            unwinnable,
            no_path,
            mean(&wand_trips),
        );
    }
    eprintln!("  levels = levels+forts a play-through beats, of 62 levels + 17 forts");
}

/// `the_maze_leaves_every_pipe_alone`, for a **generated** maze rather than a
/// hand-specified one.
///
/// The property the whole telepad choice rests on: a pad is a tile, so it
/// spends no transit room and no destination-table slot, and the four pipe
/// destination tables plus every world pointer table come out byte-identical
/// to what the overworld writer left. The existing test in `world_persist`
/// asserts this for a POC ROM; this asserts it for what the generator actually
/// emits, which is where a stray write would come from.
#[test]
fn a_generated_maze_writes_only_pad_tiles_and_free_space() {
    use crate::randomize::rom_data;

    let Some(raw) = load_rom() else { return };
    for seed in 0..census_seeds(3) {
        let (rom, state, _) =
            generated(&raw, seed, &Knobs::default(), super::DEFAULT_WANDS_REQUIRED);

        let mut after = rom.clone();
        super::writer::install_pad_metatile(&mut after, &state);
        let grids = crate::randomize::rom_data::read_all_tile_grids(&after);
        crate::randomize::maze::world_persist::apply(
            &mut after,
            &super::writer::telepad_specs(&state),
            &grids,
            true,
        );

        // **The maze's ROM side touches no map grid at all.** Every map edit it
        // makes — pad tiles, uninstalled locks, the fortress hint tiles — is a
        // model edit applied by `stamp_into` before the overworld writer runs,
        // so the writer emits them in its own pass and nothing paints over a
        // committed grid afterwards. A byte changing here means a map write
        // crept back into the ROM side, which is what made the ordering in
        // `randomize_inner` load-bearing in the first place.
        for wi in 0..8 {
            let grid = rom_data::read_tile_grid(&rom, wi);
            for r in 0..grid.rows() {
                for c in 0..grid.cols {
                    let off = rom_data::map_tile_offset(wi, r, c);
                    assert_eq!(
                        rom.read_byte(off),
                        after.read_byte(off),
                        "seed {seed}: the maze's ROM side changed W{} ({r},{c}) — map edits \
                         belong in `stamp_into`, not here",
                        wi + 1
                    );
                }
            }
        }

        // And the pads really are model edits: stamping the build puts the pad
        // tile on the grid the writer will emit.
        let mut build = census_build(&raw, seed).1;
        super::stamp_into(&mut build, &state);
        for ((wi, (r, c)), _) in state.pad_edges() {
            assert_eq!(
                build.worlds[wi].grid.get(r, c),
                rom_data::TILE_TELEPAD,
                "seed {seed}: pad at W{} ({r},{c}) is not a telepad tile on the build grid",
                wi + 1
            );
        }
    }
}

/// A short spine — `world_count < 7` — still makes a winnable maze, and the
/// worlds it leaves out are reachable only by pad.
///
/// This is `world_count` keeping its meaning under the mode rather than being
/// forced to 7. The off-spine worlds have no airship edge into them, so the
/// only way in is a telepad; the guarantee that has to survive is that nothing
/// required is stranded behind one.
#[test]
fn a_short_spine_still_finishes() {
    let Some(raw) = load_rom() else { return };
    for seed in 0..census_seeds(4) {
        let (_, result) = census_build(&raw, seed);
        // World order's own shape: a shuffled prefix, Dark Land always last.
        for count in [3usize, 5] {
            let mut pool: Vec<usize> = (0..7).collect();
            let mut rng = ChaCha8Rng::seed_from_u64(seed ^ count as u64);
            pool.shuffle(&mut rng);
            let mut spine: Vec<usize> = pool[..count].to_vec();
            spine.push(7);

            // K cannot exceed the airships the spine actually offers.
            let k = (super::DEFAULT_WANDS_REQUIRED as usize).min(count) as u8;
            let (state, report) =
                super::generate(&result, &spine, k, &Knobs::default(), SEALABLE_NEEDED, &mut rng);
            assert!(
                report.spheres.solvable,
                "seed {seed} spine {spine:?}: unwinnable\n{}",
                report.spheres.spoiler()
            );
            assert!(
                report.spheres.goal_sphere == Some(0)
                    || report.spheres.spheres.first().is_some_and(|s0| !s0.beaten.is_empty()),
                "seed {seed} spine {spine:?}: sphere 0 beats no fortress"
            );
            let cost = super::metrics::completion_cost(&state);
            assert!(cost.reached, "seed {seed} spine {spine:?}: no completion path");
        }
    }
}

/// **The rows the ROM side is handed are the maze's whole assignment**, not the
/// cross-world half of it.
///
/// The failure this guards is silent and expensive, and it shipped: the ROM used
/// to take only `is_foreign()` locks from here and let the *overworld builder's*
/// original pairing stand for the rest. `fill` starts from that pairing and
/// moves by swapping two locks' forts, so every swap that left both locks in
/// their own worlds was discarded on the way to the cartridge — and a fortress
/// whose lock had been swapped away kept emitting the stale local key, so it
/// opened two. Measured before the fix: 33.1% of same-world locks were opened
/// by the wrong fortress, in 59 of 60 seeds.
///
/// So this checks the assignment as a whole: one row per lock, each naming the
/// fortress `fill` actually chose, and the fort/lock bijection intact.
#[test]
fn lock_key_rows_match_the_whole_assignment() {
    let Some(raw) = load_rom() else { return };
    let (mut foreign, mut seeds_with_any) = (0u64, 0u64);
    let seeds = census_seeds(4);
    for seed in 0..seeds {
        let (_, mut build) = census_build(&raw, seed);
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
        let (state, _) = super::generate(
            &build,
            &IDENTITY_SPINE,
            super::DEFAULT_WANDS_REQUIRED,
            &Knobs::default(),
            SEALABLE_NEEDED,
            &mut rng,
        );
        super::stamp_into(&mut build, &state);
        let rows = overworld::writer::lock_entries(&build);

        assert_eq!(
            rows.len(),
            state.locks.iter().filter(|l| l.fort.is_some()).count(),
            "seed {seed}: a lock was dropped on the way to the ROM"
        );

        // The bijection `fill` maintains has to survive the trip: one fortress
        // opens one lock, one lock has one fortress.
        let mut keys: Vec<_> = rows.iter().map(|r| (r.key_world, r.key_pos)).collect();
        let mut targets: Vec<_> = rows.iter().map(|r| (r.target_world, r.target_pos)).collect();
        keys.sort_unstable();
        targets.sort_unstable();
        let (before_k, before_t) = (keys.len(), targets.len());
        keys.dedup();
        targets.dedup();
        assert_eq!(keys.len(), before_k, "seed {seed}: a fortress opens two locks");
        assert_eq!(targets.len(), before_t, "seed {seed}: a lock has two fortresses");

        foreign += rows.iter().filter(|r| r.key_world != r.target_world).count() as u64;
        seeds_with_any += u64::from(rows.iter().any(|r| r.key_world != r.target_world));
        for row in &rows {
            // The named cell really holds that fortress, and the lock really
            // sits where the row says.
            let fort = state.worlds[row.key_world]
                .slots
                .iter()
                .find(|s| s.pos == row.key_pos)
                .expect("fort row names a cell with no slot");
            assert_eq!(fort.kind, SlotKind::Fortress, "seed {seed}: fort row names a non-fortress");
            let lock = state
                .locks
                .iter()
                .find(|l| l.world == row.target_world && l.pos == row.target_pos)
                .expect("lock row names a cell with no lock");
            assert_eq!(
                lock.fort.map(|f| (f.world, f.section)),
                Some((row.key_world, fort.section)),
                "seed {seed}: the row pairs a lock with a fortress that does not open it"
            );
        }
    }
    // **The cross-world checks pass vacuously at zero foreign rows**, which is
    // how the old version of this test sat green while nobody could confirm the
    // mode's headline feature existed. Measured over 200 seeds when that was
    // added: every seed had at least one, 51.5% of all locks were foreign,
    // median 9 per seed. The floor is set far below that — this guards "the
    // feature is switched on", not the distribution, which
    // `maze_null_model_baselines` owns.
    assert_eq!(
        seeds_with_any, seeds,
        "only {seeds_with_any} of {seeds} seeds have a cross-world lock — the mode's \
         headline shape is not being generated"
    );
    assert!(
        foreign >= seeds * 2,
        "{foreign} cross-world locks over {seeds} seeds is below the floor of 2/seed"
    );
}

/// **The pads must not overflow the packed completion store.**
///
/// `TILE_TELEPAD` (`$DF`) is in neither `Map_Completable_Tiles` nor
/// `Map_Removable_Tiles`, so a pad claims no stencil cell and no plane bit —
/// one of the reasons that byte was chosen over the spade panel it replaced.
/// When a pad WAS a spade panel every one of them grew both planes and the
/// worst measured case sat at 43 of `PLANE_RESERVE`'s 48 bytes; it is 41 now.
/// This runs the knobs that place the most pads, so if the property ever
/// quietly stops holding the count moves here first.
///
/// The failure mode is not a crash: the planes would silently run past their
/// reserve into the arrival variables that live immediately after them, and the
/// symptom would be a corrupted teleport several worlds later. That is why this
/// is an assert and not a census.
#[test]
fn the_pads_still_fit_the_packed_store() {
    use crate::randomize::maze::completion_bits::{CompletionMap, PLANE_RESERVE};

    let Some(raw) = load_rom() else { return };
    let mut worst = 0usize;
    let mut worst_seed = 0;
    for seed in 0..census_seeds(12) {
        // The knobs that place the most pads: every id spent, all crossing.
        let knobs =
            Knobs { foreign_landing_bias: 1.0, fort_distance_bias: 1.0, ..Default::default() };
        let (rom, state, _) = generated(&raw, seed, &knobs, super::DEFAULT_WANDS_REQUIRED);
        let mut after = rom.clone();
        super::writer::install_pad_metatile(&mut after, &state);
        let used = CompletionMap::from_rom(&after).mirror_offset();
        if used > worst {
            worst = used;
            worst_seed = seed;
        }
        assert!(
            used <= PLANE_RESERVE,
            "seed {seed}: {} pads pushed the packed plane to {used} bytes, past PLANE_RESERVE {PLANE_RESERVE}",
            state.pad_edges().len()
        );
    }
    eprintln!("  worst packed plane with pads: {worst} of {PLANE_RESERVE} (seed {worst_seed})");
}

/// **The wand gate's masonry reaches the map as a model edit.**
///
/// The other half of `wand_gate::tests::apply_touches_no_map_grid_and_repoints
/// _no_metatile`: that one pins that the ROM-side install writes no tile, this
/// one pins that the tile still gets there. `wand_gate::apply` installs the
/// opener; `stamp_into` puts the wall on World 8's grid for the overworld
/// writer to emit.
///
/// K = 0 is a pure maze with no gate at all, so nothing is stamped.
#[test]
fn the_wand_gate_is_stamped_onto_the_build() {
    use crate::randomize::rom_data::{W8_IDX, W8_WAND_GATE_POS, WAND_GATE_TILE};

    let Some(raw) = load_rom() else { return };
    let (row, col) = W8_WAND_GATE_POS;

    for k in [0u8, super::DEFAULT_WANDS_REQUIRED] {
        let (_, mut build) = census_build(&raw, 1);
        let was = build.worlds[W8_IDX].grid.get(row, col);
        assert_ne!(was, WAND_GATE_TILE, "the builder must not place the gate itself");

        let mut rng = ChaCha8Rng::seed_from_u64(0x5EED_1234);
        let (state, _) = super::generate(
            &build,
            &IDENTITY_SPINE,
            k,
            &Knobs::default(),
            SEALABLE_NEEDED,
            &mut rng,
        );
        super::stamp_into(&mut build, &state);

        let got = build.worlds[W8_IDX].grid.get(row, col);
        if k == 0 {
            assert_eq!(got, was, "K=0 is a pure maze — no gate, so nothing to stamp");
        } else {
            assert_eq!(got, WAND_GATE_TILE, "K={k}: the gate never reached the grid");
        }
    }
}

/// **The maze holds under start↔airship swap**, including on seeds where every
/// eligible world is swapped.
///
/// SAS moves both anchors the maze is built on: the spine edge leaves the
/// airship tile and lands on the destination's start tile, and both of those
/// move. It has already produced one maze bug — the visited marker assumed
/// every world starts at column 2 of screen 0, which SAS falsifies for up to
/// five worlds in eight, silently dropping them out of the whistle cycle.
///
/// The censuses roll SAS per world at 50/50, so they cover it on average and
/// never at the extreme. This walks up the seeds until it has seen a fully
/// swapped seed and asserts the guarantees on every one along the way — and
/// fails if it never found one, so it cannot quietly stop testing the thing it
/// is named after.
#[test]
fn the_maze_holds_under_start_airship_swap() {
    let Some(raw) = load_rom() else { return };
    let mut swapped_worlds = 0usize;
    let mut total_worlds = 0usize;

    // A fully swapped seed is a 1-in-128 event, so finding one by building
    // mazes until it turns up would cost a hundred builds for one data point.
    // `pick_swaps` needs only a catalog, so scan for the seed cheaply and then
    // pay for that one build.
    let full_seed = (0u64..4096)
        .find(|&seed| {
            let mut catalog = NodeCatalog::build(&raw, false);
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            start_airship_swap::pick_swaps(&mut catalog, &mut rng);
            catalog.start_airship_swapped.iter().filter(|&&b| b).count() == 7
        })
        .expect("no seed in 4096 swaps all seven worlds — pick_swaps has changed");

    for seed in (0..census_seeds(24)).chain(std::iter::once(full_seed)) {
        let ((_, result), swaps) = census_build_swaps(&raw, seed);
        let n = swaps.iter().filter(|&&b| b).count();
        swapped_worlds += n;
        total_worlds += 7; // pick_swaps covers W1-W7; W8 keeps Bowser's castle

        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5A5A_5A5A);
        let (state, report) = super::generate(
            &result,
            &IDENTITY_SPINE,
            super::DEFAULT_WANDS_REQUIRED,
            &Knobs::default(),
            SEALABLE_NEEDED,
            &mut rng,
        );
        assert!(
            report.spheres.solvable,
            "seed {seed} ({n} worlds swapped): unwinnable\n{}",
            report.spheres.spoiler()
        );
        assert!(
            report.spheres.goal_sphere == Some(0)
                || report.spheres.spheres.first().is_some_and(|s0| !s0.beaten.is_empty()),
            "seed {seed} ({n} swapped): sphere 0 beats no fortress — nothing to do from the \
             start tile"
        );
        let cost = super::metrics::completion_cost(&state);
        assert!(cost.reached, "seed {seed} ({n} swapped): no completion path");

        // W8 is never swapped, so the wand gate's chokepoint argument is
        // untouched — assert it rather than leave it implied.
        assert!(!swaps[7], "seed {seed}: W8 was swapped; the wand gate assumes it is not");
    }

    eprintln!(
        "  start↔airship swap: {swapped_worlds}/{total_worlds} eligible worlds swapped \
         ({:.0}%), plus seed {full_seed} with all seven",
        100.0 * swapped_worlds as f64 / total_worlds as f64
    );
}

/// **Every world has a fortress reachable with every lock closed.**
///
/// This is the fact [`super::fill`] was written against the negation of. Its
/// header justified the swap search by claiming the charter's constructive fill
/// "needs a fortress inside the start region with every lock closed — and the
/// per-world builder deliberately puts forts *off* the forced path, so the
/// start region frequently holds none."
///
/// It cannot hold none. A lock is opened by beating its fortress, and reaching
/// that fortress cannot require opening the lock it opens — so the chain has to
/// bottom out at a fortress reachable with everything shut. Measured when this
/// was written: **480 of 480 worlds over 60 seeds**, never fewer than one, and
/// up to four.
///
/// The builder does put forts off the *forced path*, which is a different
/// property — `forced_fort_metric` measures it and it is working as designed.
/// The doc slid from "off the forced path" to "behind a lock" and a whole
/// algorithm was chosen on the difference.
#[test]
fn every_world_has_a_fortress_in_its_start_region() {
    use crate::randomize::overworld::build::{SlotKind, from_built, stamp_slots};
    use crate::randomize::overworld::map_walker::walk_reachable;

    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(8);
    let mut hist = [0usize; 8];
    for seed in 0..seeds {
        let (_, result) = census_build(&raw, seed);
        for w in &result.worlds {
            let mut g = w.grid.clone();
            stamp_slots(&mut g, &w.slots);
            for lock in &w.locks {
                let _ = lock;
            }
            let ws = from_built(w);
            let reach = walk_reachable(&g, &w.pipe_pairs, ws.start, w.world_idx);
            let n = w
                .slots
                .iter()
                .filter(|s| s.kind == SlotKind::Fortress)
                .filter(|s| reach.contains(s.pos))
                .count();
            assert!(
                n > 0,
                "seed {seed} W{}: no fortress is reachable with every lock closed, so no lock \
                 could ever be opened",
                w.world_idx + 1
            );
            hist[n.min(7)] += 1;
        }
    }
    eprintln!("  forts reachable with all locks closed: {hist:?} (index = count)");
}

/// **A fortress opens exactly one lock, and a lock has exactly one fortress.**
///
/// The charter's map-legibility rule — a lock breaking is the only feedback that
/// says which fortress did it — and the reason a world's lock count tells the
/// player its fort count. The builder gets it by construction (no two locks in a
/// world share a fort section) and `maze::fill` preserves it (a swap trades
/// two forts rather than handing one out), but neither states it, and the ROM
/// broke it once by splicing the two halves together.
#[test]
fn fort_and_lock_are_one_to_one() {
    use crate::randomize::overworld::build::SlotKind;

    let Some(raw) = load_rom() else { return };
    for seed in 0..census_seeds(8) {
        let (_, result) = census_build(&raw, seed);
        for w in &result.worlds {
            let forts = w.slots.iter().filter(|s| s.kind == SlotKind::Fortress).count();
            assert_eq!(
                w.locks.len(),
                forts,
                "seed {seed} W{}: {} locks against {forts} fortresses",
                w.world_idx + 1,
                w.locks.len()
            );
            let mut sections: Vec<usize> = w.locks.iter().map(|l| l.fort.section).collect();
            sections.sort_unstable();
            let before = sections.len();
            sections.dedup();
            assert_eq!(
                sections.len(),
                before,
                "seed {seed} W{}: two locks share a fortress",
                w.world_idx + 1
            );
        }
    }
}

/// **The charter's constructive fill does not stall — the swap search works
/// around a problem that is not there.**
///
/// [`super::fill`] chose a swap search because a forward fill "can stall, and on
/// this map it stalls often". Measured, with the frontier taken in arbitrary
/// order it stalls on 28% of seeds; ordering the frontier by how much territory
/// opening a gate reveals takes that to **zero**, and improves everything else
/// at the same time:
///
/// | | first-frontier | territory-ordered |
/// |---|---|---|
/// | stalled | 17/60 | **0/60** |
/// | mean keys to choose from | 4.17 | **6.04** |
/// | a cross-world key was available | 74% | **87%** |
///
/// The second column is the mode's own formula — a lock whose key is in another
/// world, so the player must follow a telepad — available at 87% of steps and
/// aimed at by nothing today: `Knobs::fort_distance_bias` defaults to `0.0`,
/// which the code itself calls a random walk.
///
/// ```sh
/// CENSUS_SEEDS=200 cargo test --release --lib forward_fill -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn forward_fill_terminates_when_ordered_by_territory() {
    use super::super::rom_data::Pos;
    use super::walk::walk_maze;
    use super::{FortRef, GlobalState};
    use std::collections::HashSet;

    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(60);
    // Never beaten, so an unassigned lock stays shut.
    let placeholder = FortRef { world: 0, section: 255 };

    for smart in [false, true] {
        let (mut ok, mut stalled) = (0usize, 0usize);
        let (mut steps, mut choice_sum, mut had_cross, mut chose_cross) =
            (0usize, 0usize, 0usize, 0usize);

        for seed in 0..seeds {
            let (_, result) = census_build(&raw, seed);
            let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
            let mut state =
                GlobalState::from_build(&result, &IDENTITY_SPINE, super::DEFAULT_WANDS_REQUIRED);
            let pads = super::graph::plan_pads(&state, &Knobs::default(), &mut rng);
            state.add_pads(pads.iter().map(|p| p.edge).collect());

            for l in state.locks.iter_mut() {
                l.fort = Some(placeholder);
            }
            let forts: Vec<(FortRef, Pos)> = state
                .worlds
                .iter()
                .flat_map(|w| {
                    w.slots
                        .iter()
                        .filter(|s| s.kind == SlotKind::Fortress)
                        .map(|s| (FortRef { world: w.world_idx, section: s.section }, s.pos))
                })
                .collect();

            let links = state.links();
            let mut open: HashSet<FortRef> = HashSet::new();
            let mut used: HashSet<FortRef> = HashSet::new();
            let mut assigned = vec![false; state.locks.len()];
            let stall;

            loop {
                let bases = state.base_grids(&HashSet::new());
                let shut = state.shut_locks(&open);
                let reach =
                    walk_maze(&state.view(&bases, &shut, &HashSet::new()), &links, state.start);

                for (f, pos) in &forts {
                    if !open.contains(f) && reach.contains((f.world, *pos)) {
                        open.insert(*f);
                    }
                }
                let available: Vec<FortRef> = forts
                    .iter()
                    .map(|(f, _)| *f)
                    .filter(|f| open.contains(f) && !used.contains(f))
                    .collect();

                let frontier: Vec<usize> = (0..state.locks.len())
                    .filter(|&i| !assigned[i])
                    .filter(|&i| {
                        let l = &state.locks[i];
                        let (r, c) = l.pos;
                        let g = &bases[l.world];
                        let mut n: Vec<(usize, usize)> = vec![];
                        if r > 0 {
                            n.push((r - 1, c));
                        }
                        if c > 0 {
                            n.push((r, c - 1));
                        }
                        if r + 1 < g.rows() {
                            n.push((r + 1, c));
                        }
                        if c + 1 < g.cols {
                            n.push((r, c + 1));
                        }
                        n.into_iter().any(|p| reach.contains((l.world, p)))
                    })
                    .collect();

                if frontier.is_empty() {
                    stall = !assigned.iter().all(|&a| a);
                    break;
                }
                if available.is_empty() {
                    stall = true;
                    break;
                }

                // Which frontier gate to open next.
                let li = if smart {
                    let base: usize = (0..state.worlds.len()).map(|w| reach.world_len(w)).sum();
                    let probe = *open.iter().next().expect("a fort is always beatable first");
                    let mut best = (usize::MIN, frontier[0]);
                    for &i in &frontier {
                        let saved = state.locks[i].fort;
                        state.locks[i].fort = Some(probe);
                        let s2 = state.shut_locks(&open);
                        let r2 = walk_maze(
                            &state.view(&bases, &s2, &HashSet::new()),
                            &links,
                            state.start,
                        );
                        state.locks[i].fort = saved;
                        let gain: usize =
                            (0..state.worlds.len()).map(|w| r2.world_len(w)).sum::<usize>() - base;
                        if gain > best.0 {
                            best = (gain, i);
                        }
                    }
                    best.1
                } else {
                    frontier[0]
                };

                let lw = state.locks[li].world;
                let cross: Vec<FortRef> =
                    available.iter().copied().filter(|f| f.world != lw).collect();
                steps += 1;
                choice_sum += available.len();
                had_cross += usize::from(!cross.is_empty());
                let pick = if cross.is_empty() { available[0] } else { cross[0] };
                chose_cross += usize::from(pick.world != lw);

                state.locks[li].fort = Some(pick);
                used.insert(pick);
                assigned[li] = true;
            }
            if stall {
                stalled += 1;
            } else {
                ok += 1;
            }
        }

        let policy = if smart { "territory-ordered" } else { "first-frontier" };
        println!("\n{policy} forward fill over {seeds} seeds:");
        println!(
            "   completed  {ok}   STALLED {stalled}  ({:.0}% stall)",
            100.0 * stalled as f64 / seeds as f64
        );
        println!(
            "   {steps} steps, mean {:.2} keys to choose from; cross-world available {:.0}%, taken {:.0}%",
            choice_sum as f64 / steps as f64,
            100.0 * had_cross as f64 / steps as f64,
            100.0 * chose_cross as f64 / steps as f64
        );
    }
}

/// **A lock the per-world builder calls sealable is sealable for the whole
/// maze — and how many locks are sealable at all depends on K.**
///
/// `secret_exit_safe` is computed by the per-world builder as "this world stays
/// completable with that lock sealed forever", *before any telepad exists*. The
/// worry was that a pad could land behind such a lock and make it load-bearing
/// after all. It cannot: pads are emitted as two directed halves, so a pad
/// behind a sealed lock still works as an *entrance*, and extra connectivity
/// only ever adds reachability. Measured: **0 over-promises at every K**.
///
/// What does move is the size of the sealable pool, because the counterfactual
/// asks "castle reachable AND at least K airship docks reachable". A stranded
/// *fortress* is fine — the player chose not to open that lock and can go back —
/// but a stranded *airship* is only affordable while wands are spare:
///
/// | K | globally sealable, of 680 |
/// |---|---|
/// | 0 | 554 (81%) |
/// | 3 (default) | 551 (81%) |
/// | 7 | **389 (57%)** |
///
/// So 1-F's lock needs checking at the shipping K, not at any K — and nothing
/// asks today.
#[test]
#[ignore]
fn per_world_sealable_locks_are_sealable_for_the_maze() {
    use super::GlobalState;

    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(40);
    for k in [0u8, 3, 7] {
        let (mut locks, mut per_world, mut global, mut both, mut lost) = (0usize, 0, 0, 0, 0);

        for seed in 0..seeds {
            let (_, result) = census_build(&raw, seed);
            let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
            let mut state = GlobalState::from_build(&result, &IDENTITY_SPINE, k);
            // Pads first, exactly as `generate` does.
            let pads = super::graph::plan_pads(&state, &Knobs::default(), &mut rng);
            state.add_pads(pads.iter().map(|p| p.edge).collect());

            for (li, l) in state.locks.iter().enumerate() {
                let pw = result.worlds[l.world]
                    .locks
                    .iter()
                    .find(|b| b.pos == l.pos)
                    .is_some_and(|b| b.secret_exit_safe);
                let gl = state.winnable_with_lock_sealed(li);
                locks += 1;
                per_world += usize::from(pw);
                global += usize::from(gl);
                both += usize::from(pw && gl);
                lost += usize::from(pw && !gl);
            }
        }
        println!("\n{locks} locks over {seeds} seeds, pads placed:");
        println!("   per-world secret_exit_safe   {per_world}");
        println!("   globally sealed-safe         {global}");
        println!("   both                         {both}");
        println!("   per-world says safe, maze says NOT: {lost}  <-- the over-promise");
    }
}

/// **Does a foreign lock ever force the player to cross worlds?**
///
/// The mode's formula is *a lock in one world, no reachable fortress to open
/// it, a telepad to another world, beat a fortress there, come back.*
/// `FillReport` counts `foreign_locks` and how far the key sits, and neither
/// answers it: a lock whose fortress happens to live in a world the spine
/// visits anyway gates nothing, and is counted as a success.
///
/// A lock **forces a crossing** when its fortress is unreachable with every
/// pad deleted — the player had no route to that key except a telepad.
/// `Spheres::unbeaten` is exactly that set, so the whole measurement is one
/// extra fixpoint per seed plus one per pad pair.
///
/// The counterfactual drops the *edge*, never the tile: `links()` is built
/// from `edges` alone and never consults the blocked set, so
/// `spheres_with_blocked` cannot express "this pad is gone".
///
/// ```sh
/// CENSUS_SEEDS=60 cargo test --release --lib forced_crossing_census \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn forced_crossing_census() {
    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(60);
    let k = super::DEFAULT_WANDS_REQUIRED;
    let knobs = Knobs::default();

    let (mut locks, mut foreign, mut forced, mut forced_foreign) = (0usize, 0usize, 0usize, 0usize);
    let (mut reaches_goal, mut fully_solves) = (0usize, 0usize);
    let (mut pairs, mut required, mut deepens) = (0usize, 0usize, 0usize);
    let (mut depth_full, mut depth_free) = (Vec::new(), Vec::new());

    for seed in 0..seeds {
        let (_, mut state, _) = generated(&raw, seed, &knobs, k);
        let all_edges = state.edges.clone();
        let full = state.spheres();
        depth_full.push(full.spheres.len());

        // The whole pad web deleted: what the spine alone can still do.
        state.edges.retain(|e| matches!(e, MazeEdge::Airship { .. }));
        let spine_only = state.spheres();
        depth_free.push(spine_only.spheres.len());
        reaches_goal += usize::from(spine_only.goal_sphere.is_some());
        fully_solves += usize::from(spine_only.solvable);
        // Which fortresses the spine can deliver AT ALL. Asked with every
        // lock held open (`fort: None` is an uninstalled lock) so the answer
        // is terrain and the spine, nothing else. Asking it of the finished
        // maze instead would count a cascade: one broken link strands every
        // fortress downstream of it, and none of those were "forced" by a
        // key placement.
        let installed: Vec<Option<super::FortRef>> = state.locks.iter().map(|l| l.fort).collect();
        for l in state.locks.iter_mut() {
            l.fort = None;
        }
        let open_no_pads = state.spheres();
        for (l, f) in state.locks.iter_mut().zip(&installed) {
            l.fort = *f;
        }
        state.edges.clone_from(&all_edges);

        for l in &state.locks {
            locks += 1;
            let Some(f) = l.fort else { continue };
            let is_foreign = f.world != l.world;
            foreign += usize::from(is_foreign);
            if open_no_pads.unbeaten.contains(&f) {
                forced += 1;
                forced_foreign += usize::from(is_foreign);
            }
        }

        // One pair at a time: is this link load-bearing, a shortcut past a
        // gate, or inert?
        let web: Vec<_> = state.pad_edges().into_iter().filter(|(a, b)| a < b).collect();
        for &(a, b) in &web {
            pairs += 1;
            state.edges.retain(|e| match *e {
                MazeEdge::Pad { from, to } => (from, to) != (a, b) && (from, to) != (b, a),
                MazeEdge::Airship { .. } => true,
            });
            let cut = state.spheres();
            if cut.goal_sphere.is_none() {
                required += 1;
            } else if cut.goal_sphere > full.goal_sphere {
                deepens += 1;
            }
            state.edges.clone_from(&all_edges);
        }
    }

    let mean = |v: &[usize]| v.iter().sum::<usize>() as f64 / v.len().max(1) as f64;
    println!("\n=== forced crossings, {seeds} seeds, K={k}, default knobs ===");
    println!("locks {locks}, of which {foreign} take their key from another world");
    println!(
        "  key behind a pad (fortress unreachable by terrain+spine): {forced}, {forced_foreign} of them foreign"
    );
    println!(
        "spine alone: reaches the castle in {reaches_goal}/{seeds}, fully solves {fully_solves}/{seeds}"
    );
    println!(
        "sphere depth: with pads {:.2}, spine only {:.2}",
        mean(&depth_full),
        mean(&depth_free)
    );
    println!("pad pairs {pairs}: {required} required, {deepens} were shortcuts past a gate");
}

/// **What restoring the sealable invariant costs, per seed.**
///
/// The maze re-pairs every fortress with a different lock, which invalidates
/// the builder's `secret_exit_safe` verdict wholesale.
/// [`fill::keep_n_sealable`](super::fill::keep_n_sealable) restores it, by
/// swapping forts where it can and by opening a gate where it cannot. Opening
/// one costs the map-legibility rule — a fortress whose beat says nothing — so
/// how often it happens is worth knowing.
///
/// This replaced a census of the *old* design's failure mode, where the maze
/// ran after the writer and had to rescue one already-committed pairing: the
/// lock moved in 55 of 60 seeds and in 7 of 60 the secret exit ended the run.
/// Neither number can recur — nothing is committed when the fill runs, and the
/// maze now chooses which locks stay sealable rather than being told.
///
/// ```sh
/// CENSUS_SEEDS=60 cargo test --release --lib sealable_repair_census \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn sealable_repair_census() {
    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(60);

    for k in [super::DEFAULT_WANDS_REQUIRED, 7] {
        let (mut met, mut free, mut opened_any, mut opened_total) =
            (0usize, 0usize, 0usize, 0usize);
        let mut kept_total = 0usize;
        for seed in 0..seeds {
            let (_, result) = census_build(&raw, seed);
            let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
            let (_, report) = super::generate(
                &result,
                &IDENTITY_SPINE,
                k,
                &Knobs::default(),
                SEALABLE_NEEDED,
                &mut rng,
            );
            let s = report.sealable;
            if s.met() {
                met += 1;
            }
            if s.opened == 0 {
                free += 1;
            } else {
                opened_any += 1;
                opened_total += s.opened;
            }
            kept_total += s.kept;
        }
        let pct = |n: usize| 100.0 * n as f64 / seeds as f64;
        println!("\n=== sealable repair, {seeds} seeds, K={k}, need {SEALABLE_NEEDED} ===");
        println!("  invariant met            : {met:>4}  ({:.0}%)", pct(met));
        println!("  needed no gate opened    : {free:>4}  ({:.0}%)", pct(free));
        println!(
            "  opened at least one gate : {opened_any:>4}  ({:.0}%), {opened_total} in total",
            pct(opened_any)
        );
        println!("  mean sealable locks kept : {:.2}", kept_total as f64 / seeds as f64);
    }
}

/// **A secret-exit fortress can always decline its lock, in maze mode too.**
///
/// The standard-mode half of this is
/// `pipeline::tests::one_f_lands_on_a_lock_that_can_stay_shut`, which checks
/// the builder's per-world `secret_exit_safe` flag. That flag is not enough
/// here for two independent reasons, and both were measured before this test
/// was written:
///
/// * `maze::fill` re-pairs every fortress with a different lock, so the
///   builder's verdict ends up describing a lock that fortress no longer
///   opens.
/// * `secret_exit_safe` is a *per-world* verdict, and the maze asks a bigger
///   question. It over-promises on 19% of locks at K=3 and 43% at K=7.
///
/// So the property is asserted of the safe slots as the writer
/// will read it — after `stamp_into`, on the shipping graph, at the shipping
/// wand count. Every slot the writer is offered must genuinely be one whose
/// lock can stay shut, and at least [`SEALABLE_NEEDED`] must be offered at all,
/// or `assign_pool` puts 1-F back in the deck and it lands anywhere.
///
/// K=7 is in the arm list deliberately: it is where sealability is scarcest and
/// where a regression would show first.
#[test]
fn one_f_can_always_decline_its_lock() {
    let Some(raw) = load_rom() else { return };
    let mut checked = 0usize;
    for seed in 0..census_seeds(8) {
        for k in [super::DEFAULT_WANDS_REQUIRED, 7] {
            let (_, mut build) = census_build(&raw, seed);
            let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
            let (state, report) = super::generate(
                &build,
                &IDENTITY_SPINE,
                k,
                &Knobs::default(),
                SEALABLE_NEEDED,
                &mut rng,
            );
            super::stamp_into(&mut build, &state);

            let safe: Vec<super::FortRef> = build
                .worlds
                .iter()
                .flat_map(|w| w.locks.iter())
                .filter(|l| l.secret_exit_safe)
                .map(|l| l.fort)
                .collect();
            let offered = safe.len();
            assert!(
                offered >= SEALABLE_NEEDED,
                "seed {seed} K={k}: the writer is offered {offered} secret-exit slots, needs \
                 {SEALABLE_NEEDED} — 1-F goes back in the deck and lands anywhere ({:?})",
                report.sealable,
            );

            // Every slot offered must survive its lock being shut forever.
            {
                for &fort in &safe {
                    let (wi, section) = (fort.world, fort.section);
                    let li = state.locks.iter().position(|l| l.fort == Some(fort)).unwrap_or_else(
                        || {
                            panic!(
                                "seed {seed} K={k}: W{} section {section} is offered as a \
                                 secret-exit slot but opens no lock",
                                wi + 1
                            )
                        },
                    );
                    assert!(
                        state.winnable_with_lock_sealed(li),
                        "seed {seed} K={k}: W{} section {section} is offered to 1-F but the lock \
                         it opens (W{} {:?}) cannot be left shut — taking the secret exit ends \
                         the run",
                        wi + 1,
                        state.locks[li].world + 1,
                        state.locks[li].pos,
                    );
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 0, "no secret-exit slot was ever offered; the check is vacuous");
}

/// **An uninstalled lock leaves a lockless fortress, which panics.**
///
/// `MazeLock::fort = None` keeps a half-finished fill from shipping a gate
/// nothing opens, but the fortress that was its key is left opening nothing,
/// and its hint tile would then lie. Forts and locks are 1:1, so
/// `stamp_into` refuses it. The fill's fallbacks never did this in 1000
/// seeds (2026-10), so the case is constructed rather than searched for.
#[test]
fn an_uninstalled_lock_panics() {
    let Some(raw) = load_rom() else { return };
    let (_, mut build) = census_build(&raw, 1);
    let mut rng = ChaCha8Rng::seed_from_u64(1 ^ 0x5EED_1234);
    let (mut state, _) = super::generate(
        &build,
        &IDENTITY_SPINE,
        super::DEFAULT_WANDS_REQUIRED,
        &Knobs::default(),
        SEALABLE_NEEDED,
        &mut rng,
    );
    assert!(!state.locks.is_empty(), "seed 1 placed no locks; the check would be vacuous");

    let lock = state.locks[0].clone();
    assert!(
        build.worlds[lock.world].locks.iter().any(|l| l.pos == lock.pos),
        "the builder must have placed this lock, or the check is vacuous"
    );
    state.locks[0].fort = None;
    let stamped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        super::stamp_into(&mut build, &state);
    }));
    assert!(stamped.is_err(), "a lockless fortress was stamped");
}

/// **Where does the World 8 bridge lock get its key, and would a constructive
/// fill change that?**
///
/// The bridge is the final approach to Bowser's castle, and its locks are the
/// most interesting ones to key from somewhere else: World 8 is last on the
/// spine, so a key in *any* other world is a forward key and always safe.
///
/// The hypothesis this measures is that the swap search cannot take that trade
/// even though it is free. Its only move is a **swap**, so making a bridge lock
/// foreign necessarily makes some other lock foreign *in the opposite
/// direction* — an early-world lock keyed to a World 8 fortress, which is a
/// backward lock and frequently unsolvable. The pair is accepted or rejected as
/// a unit, so the safe half is lost with the unsafe one.
///
/// A constructive fill has no such coupling: it hands each lock a key from
/// whatever is reachable when it is assigned, with no second lock involved.
///
/// Both arms run on the same seeds and the same pads, so the only difference is
/// the assignment policy.
///
/// **The numbers above are history.** `generate` now ships the constructive
/// fill, so arm 1 no longer measures the swap search — the recorded
/// swap-search figures are 37% bridge / 51% overall, and what killed them was
/// not the search but the start-region rule it was made to satisfy. Retiring
/// that rule (see `fill::assign_keys`) is what moved the bridge to 73%.
///
/// ```sh
/// CENSUS_SEEDS=60 cargo test --release --lib w8_bridge_keys \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn w8_bridge_keys() {
    use super::super::rom_data::{Pos, W8_IDX};
    use super::walk::walk_maze;
    use crate::randomize::overworld::map_source::vanilla::{W8_BRIDGE_COLS, W8_BRIDGE_ROW};
    use std::collections::HashSet;

    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(60);
    let k = super::DEFAULT_WANDS_REQUIRED;
    let is_bridge = |world: usize, pos: Pos| {
        world == W8_IDX && pos.0 == W8_BRIDGE_ROW && W8_BRIDGE_COLS.contains(&pos.1)
    };

    // (bridge locks, of those foreign) and (all locks, of those foreign)
    let mut swap = (0usize, 0usize, 0usize, 0usize);
    let mut ctor = (0usize, 0usize, 0usize, 0usize);
    let mut ctor_neutral = (0usize, 0usize, 0usize, 0usize);
    let mut ctor_stalled = 0usize;

    for seed in 0..seeds {
        let (_, result) = census_build(&raw, seed);

        // --- arm 1: whatever `generate` ships today ---
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
        let (state, _) = super::generate(
            &result,
            &IDENTITY_SPINE,
            k,
            &Knobs::default(),
            SEALABLE_NEEDED,
            &mut rng,
        );
        for l in &state.locks {
            let foreign = l.fort.is_some_and(|f| f.world != l.world);
            swap.2 += 1;
            swap.3 += usize::from(foreign);
            if is_bridge(l.world, l.pos) {
                swap.0 += 1;
                swap.1 += usize::from(foreign);
            }
        }

        // --- arms 2 and 3: the constructive fill, same seed, same pads.
        // `prefer_cross` is the POLICY; running it both ways is what separates
        // "the algorithm can aim" from "we told it where to aim".
        for (prefer_cross, tally) in [(true, &mut ctor), (false, &mut ctor_neutral)] {
            let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
            let mut st = GlobalState::from_build(&result, &IDENTITY_SPINE, k);
            let pads = super::graph::plan_pads(&st, &Knobs::default(), &mut rng);
            st.add_pads(pads.iter().map(|p| p.edge).collect());

            // A fortress that is never beaten, so an unassigned lock stays shut.
            let placeholder = super::FortRef { world: 0, section: 255 };
            for l in st.locks.iter_mut() {
                l.fort = Some(placeholder);
            }
            let forts: Vec<(super::FortRef, Pos)> =
                st.worlds
                    .iter()
                    .flat_map(|w| {
                        w.slots.iter().filter(|s| s.kind == SlotKind::Fortress).map(|s| {
                            (super::FortRef { world: w.world_idx, section: s.section }, s.pos)
                        })
                    })
                    .collect();
            let links = st.links();
            let (mut open, mut used) = (HashSet::new(), HashSet::new());
            let mut assigned = vec![false; st.locks.len()];

            loop {
                let bases = st.base_grids(&HashSet::new());
                let shut = st.shut_locks(&open);
                let reach = walk_maze(&st.view(&bases, &shut, &HashSet::new()), &links, st.start);
                for (f, pos) in &forts {
                    if !open.contains(f) && reach.contains((f.world, *pos)) {
                        open.insert(*f);
                    }
                }
                let available: Vec<super::FortRef> = forts
                    .iter()
                    .map(|(f, _)| *f)
                    .filter(|f| open.contains(f) && !used.contains(f))
                    .collect();
                let frontier: Vec<usize> = (0..st.locks.len())
                    .filter(|&i| !assigned[i])
                    .filter(|&i| {
                        let l = &st.locks[i];
                        let (r, c) = l.pos;
                        let g = &bases[l.world];
                        let mut n = Vec::new();
                        if r > 0 {
                            n.push((r - 1, c));
                        }
                        if c > 0 {
                            n.push((r, c - 1));
                        }
                        if r + 1 < g.rows() {
                            n.push((r + 1, c));
                        }
                        if c + 1 < g.cols {
                            n.push((r, c + 1));
                        }
                        n.into_iter().any(|p| reach.contains((l.world, p)))
                    })
                    .collect();
                if frontier.is_empty() || available.is_empty() {
                    if !assigned.iter().all(|&a| a) {
                        ctor_stalled += 1;
                    }
                    break;
                }
                // Territory-ordered: open the gate that reveals the most.
                let base: usize = (0..st.worlds.len()).map(|w| reach.world_len(w)).sum();
                let probe = *open.iter().next().expect("a fort is always beatable first");
                let mut best = (usize::MIN, frontier[0]);
                for &i in &frontier {
                    let saved = st.locks[i].fort;
                    st.locks[i].fort = Some(probe);
                    let s2 = st.shut_locks(&open);
                    let r2 = walk_maze(&st.view(&bases, &s2, &HashSet::new()), &links, st.start);
                    st.locks[i].fort = saved;
                    let gain: usize =
                        (0..st.worlds.len()).map(|w| r2.world_len(w)).sum::<usize>() - base;
                    if gain > best.0 {
                        best = (gain, i);
                    }
                }
                let li = best.1;
                let lw = st.locks[li].world;
                let cross: Vec<super::FortRef> =
                    available.iter().copied().filter(|f| f.world != lw).collect();
                let pick = if !prefer_cross || cross.is_empty() { available[0] } else { cross[0] };
                st.locks[li].fort = Some(pick);
                used.insert(pick);
                assigned[li] = true;
            }

            for (i, l) in st.locks.iter().enumerate() {
                if !assigned[i] {
                    continue; // never assigned; would ship uninstalled
                }
                let foreign = l.fort.is_some_and(|f| f.world != l.world);
                tally.2 += 1;
                tally.3 += usize::from(foreign);
                if is_bridge(l.world, l.pos) {
                    tally.0 += 1;
                    tally.1 += usize::from(foreign);
                }
            }
        }
    }

    let pct = |n: usize, d: usize| 100.0 * n as f64 / d.max(1) as f64;
    println!("\n=== W8 bridge keys, {seeds} seeds, K={k} ===");
    for (name, m) in [
        ("shipped generator", swap),
        ("constructive (neutral)", ctor_neutral),
        ("constructive (prefer cross)", ctor),
    ] {
        println!(
            "{name:<24} bridge locks {:>3}, foreign {:>3} ({:>4.0}%)   |   all locks {:>4}, foreign {:>4} ({:>4.0}%)",
            m.0,
            m.1,
            pct(m.1, m.0),
            m.2,
            m.3,
            pct(m.3, m.2),
        );
    }
    println!("constructive fill stalled on {ctor_stalled}/{seeds} seeds (both policies counted)");
}

/// **What a three-way fortress tile would actually say.**
///
/// The proposal: a fortress's own tile tells you where the lock it opens is —
/// `$67` in this world, `$EB` in another, `$6A` in World 8 (the ones that open
/// the way to the castle). Own-world wins, then W8, then elsewhere.
///
/// All three already exist and `overworld::writer::grid` picks among them at
/// random, so the encoding is free; the question is whether the three buckets
/// are populated enough to mean anything.
///
/// ```sh
/// CENSUS_SEEDS=60 cargo test --release --lib fort_tile_encoding_census \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn fort_tile_encoding_census() {
    use super::super::rom_data::W8_IDX;

    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(60);
    let k = super::DEFAULT_WANDS_REQUIRED;

    let (mut home, mut w8, mut away, mut none) = (0usize, 0usize, 0usize, 0usize);
    let mut per_world = [[0usize; 3]; 8];

    for seed in 0..seeds {
        let (_, state, _) = generated(&raw, seed, &Knobs::default(), k);
        for world in &state.worlds {
            for slot in world.slots.iter().filter(|s| s.kind == SlotKind::Fortress) {
                let me = super::FortRef { world: world.world_idx, section: slot.section };
                let Some(lock) = state.locks.iter().find(|l| l.fort == Some(me)) else {
                    none += 1;
                    continue;
                };
                let bucket = if lock.world == world.world_idx {
                    0 // $67 — the lock is here
                } else if lock.world == W8_IDX {
                    2 // $6A — it opens the way to the castle
                } else {
                    1 // $EB — somewhere else
                };
                per_world[world.world_idx][bucket] += 1;
                match bucket {
                    0 => home += 1,
                    1 => away += 1,
                    _ => w8 += 1,
                }
            }
        }
    }
    let total = home + away + w8;
    println!("\n=== fortress tile encoding, {seeds} seeds ===");
    println!("{total} fortresses with a lock ({none} with none)");
    let pct = |n: usize| 100.0 * n as f64 / total.max(1) as f64;
    println!("  $67 lock is in this world : {home:>4}  ({:.0}%)", pct(home));
    println!("  $EB lock is elsewhere     : {away:>4}  ({:.0}%)", pct(away));
    println!("  $6A lock is in World 8    : {w8:>4}  ({:.0}%)", pct(w8));
    println!("\n{:<6}{:>8}{:>8}{:>8}", "world", "$67", "$EB", "$6A");
    for (wi, counts) in per_world.iter().enumerate() {
        println!(
            "W{:<5}{:>8.2}{:>8.2}{:>8.2}",
            wi + 1,
            counts[0] as f64 / seeds as f64,
            counts[1] as f64 / seeds as f64,
            counts[2] as f64 / seeds as f64,
        );
    }
}

/// **A fortress's hint says where its lock is, and never lies.**
///
/// `OwnWorld` the lock is in this world, `Elsewhere` it is in another,
/// `World8` it is in World 8. Own world wins over World 8, so a World 8
/// fortress opening a World 8 lock reads `OwnWorld`.
///
/// This asserts the *fact*, which is the maze's half. Which tile byte says it
/// is the writer's half — `overworld::writer::grid` maps these onto
/// `rom_data::FORTRESS_TILES`, and picks among them at random when the player
/// turned hints off.
///
/// The army-sprite case that used to live here is gone with the pass that
/// needed it. World 8's sprites sit on fortress cells and the writer blanks
/// what is under them; when the maze stamped tiles over a finished ROM it had
/// to recolour-never-create to avoid putting a fortress back under a tank.
/// Now the hint is chosen before the writer runs and the writer's own sprite
/// pass blanks the cell afterwards, so the hazard cannot arise.
#[test]
fn a_fortress_tile_says_where_its_lock_is() {
    use super::super::rom_data::W8_IDX;
    use crate::randomize::overworld::build::LockHint;

    let Some(raw) = load_rom() else { return };
    let mut checked = 0usize;
    let mut relocated_checked = 0usize;
    let mut seen = [0usize; 3];

    for seed in 0..census_seeds(8) {
        let (_, mut build) = census_build(&raw, seed);
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
        let (state, report) = super::generate(
            &build,
            &IDENTITY_SPINE,
            super::DEFAULT_WANDS_REQUIRED,
            &Knobs::default(),
            SEALABLE_NEEDED,
            &mut rng,
        );
        super::stamp_into(&mut build, &state);

        // **A relocated fortress is the case this test exists for.** Its hint is
        // computed from the world it is in, and relocation is the only thing
        // that changes that world after the builder has spoken — so if the hint
        // were read before the move, or from the old world, this is where it
        // would show. Assert the moved ones are actually in the sample below
        // rather than trusting that they turned up.
        for m in &report.relocated.moves {
            let (nw, npos) = m.to;
            assert!(
                build.worlds[nw]
                    .slots
                    .iter()
                    .any(|s| s.kind == SlotKind::Fortress && s.pos == npos),
                "seed {seed}: the fortress relocated to W{} {npos:?} is not there after \
                 stamp_into — the move never reached the build",
                nw + 1
            );
            assert!(
                !build.worlds[m.from.0]
                    .slots
                    .iter()
                    .any(|s| s.kind == SlotKind::Fortress && s.pos == m.from.1),
                "seed {seed}: a fortress is still at its old cell W{} {:?}",
                m.from.0 + 1,
                m.from.1
            );
            relocated_checked += 1;
        }

        for (wi, built) in build.worlds.iter().enumerate() {
            for slot in built.slots.iter().filter(|s| s.kind == SlotKind::Fortress) {
                let fort = super::FortRef { world: wi, section: slot.section };
                let Some(lock) = state.locks.iter().find(|l| l.fort == Some(fort)) else {
                    // A fortress that opens nothing has nothing to say.
                    assert_eq!(
                        slot.lock_hint,
                        LockHint::Unhinted,
                        "seed {seed}: W{} {:?} opens no lock but claims {:?}",
                        wi + 1,
                        slot.pos,
                        slot.lock_hint,
                    );
                    continue;
                };
                let (want, why, bucket) = if lock.world == wi {
                    (LockHint::OwnWorld, "its lock is in this world", 0)
                } else if lock.world == W8_IDX {
                    (LockHint::World8, "its lock is in World 8", 2)
                } else {
                    (LockHint::Elsewhere, "its lock is in another world", 1)
                };
                assert_eq!(
                    slot.lock_hint,
                    want,
                    "seed {seed}: the fortress at W{} {:?} claims {:?} but {why}, which is \
                     {want:?} — the hint is a claim, not decoration",
                    wi + 1,
                    slot.pos,
                    slot.lock_hint,
                );
                seen[bucket] += 1;
                checked += 1;
            }
        }
    }
    assert!(checked > 0, "no fortresses checked; the test is vacuous");
    assert!(
        relocated_checked > 0,
        "no relocated fortress was checked — this test no longer covers the case where a \
         fortress changed worlds after the builder set its hint"
    );
    for (bucket, name) in [(0, "local"), (1, "elsewhere"), (2, "World 8")] {
        assert!(seen[bucket] > 0, "no fortress exercised {name}; that state is unchecked");
    }
    println!("{checked} fortresses: {} local, {} elsewhere, {} World 8", seen[0], seen[1], seen[2],);
}

// ---------------------------------------------------------------------------
// The content floor
// ---------------------------------------------------------------------------

/// **A maze that ships is either long enough or was dealt the maximum number
/// of times.** That is the whole contract of [`super::CONTENT_FLOOR`], and it
/// is stated as a disjunction on purpose: the loop keeps the longest deal it
/// saw rather than failing, so an under-floor maze is legal *only* when the
/// budget ran out.
///
/// K=0 is the arm that matters. It is the setting with no wand gate to lift
/// the bottom of the distribution, so it is where short mazes come from — and
/// it is a setting players ask for.
#[test]
fn a_shipped_maze_clears_the_content_floor() {
    let Some(raw) = load_rom() else { return };
    let knobs = Knobs::default();
    let mut exhausted = 0usize;
    let mut shortest = usize::MAX;
    let seeds = census_seeds(30);

    for seed in 0..seeds {
        for k in [0u8, super::DEFAULT_WANDS_REQUIRED] {
            let (_, state, report) = generated(&raw, seed, &knobs, k);
            assert!(
                report.content >= super::CONTENT_FLOOR || report.deals == super::MAX_DEALS,
                "seed {seed} K={k} shipped a shortest-route bound of {} after only {} deals\n{}",
                report.content,
                report.deals,
                report.spheres.spoiler()
            );
            assert!(report.deals >= 1 && report.deals <= super::MAX_DEALS);
            // The report must describe the maze that ships, not a deal that
            // lost — the sealable repair can open a lock after the loop.
            let cost = super::metrics::completion_cost(&state);
            assert!(cost.reached, "seed {seed} K={k}: castle unreachable");
            // The strong property, and the one the deal loop's `(solvable,
            // content)` ranking exists to guarantee: not merely that the castle
            // can be entered, but that no fortress is sealed out of the game.
            // `reached` alone would pass a maze that strands content.
            assert!(
                report.spheres.solvable,
                "seed {seed} K={k}: reachable but not solvable\n{}",
                report.spheres.spoiler()
            );
            if report.deals < super::MAX_DEALS {
                let bound = super::metrics::shortest_lower_bound(&state).unwrap_or(0);
                assert_eq!(
                    bound, report.content,
                    "seed {seed} K={k}: report says {} but the shipped maze prices at {bound}",
                    report.content
                );
            }
            if report.deals == super::MAX_DEALS && report.content < super::CONTENT_FLOOR {
                exhausted += 1;
            }
            shortest = shortest.min(report.content);
        }
    }
    eprintln!(
        "  shortest maze {shortest} (floor {}); budget exhausted on {exhausted} of {} arms",
        super::CONTENT_FLOOR,
        seeds * 2
    );
}

/// **What the floor costs and what it buys.** The table in
/// [`super::CONTENT_FLOOR`]'s docs comes from here.
///
/// ```sh
/// CENSUS_SEEDS=300 cargo test --release --lib maze_content_floor_census \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn maze_content_floor_census() {
    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(100);
    let knobs = Knobs::default();

    eprintln!(
        "\n=== the content floor ({}), {seeds} seeds, max {} deals ===",
        super::CONTENT_FLOOR,
        super::MAX_DEALS
    );
    eprintln!(
        "  {:>3} {:>8} {:>8} {:>7} {:>7} {:>7} {:>7} {:>7}",
        "K", "redeal%", "meandeal", "worst", "min", "median", "mean", "under"
    );
    for k in [0u8, 3, 7] {
        let mut content = Vec::new();
        let mut deals = Vec::new();
        let mut under = 0usize;
        for seed in 0..seeds {
            let (_, _, report) = generated(&raw, seed, &knobs, k);
            content.push(report.content);
            deals.push(report.deals);
            if report.content < super::CONTENT_FLOOR {
                under += 1;
            }
        }
        content.sort_unstable();
        eprintln!(
            "  {k:>3} {:>7.0}% {:>8.2} {:>7} {:>7} {:>7} {:>7.1} {:>7}",
            100.0 * deals.iter().filter(|&&d| d > 1).count() as f64 / deals.len() as f64,
            deals.iter().sum::<usize>() as f64 / deals.len() as f64,
            deals.iter().max().unwrap(),
            content[0],
            content[content.len() / 2],
            content.iter().sum::<usize>() as f64 / content.len() as f64,
            under,
        );
    }
    eprintln!("  under = mazes shipped below the floor because the deal budget ran out");
}

// ---------------------------------------------------------------------------
// Short spines
// ---------------------------------------------------------------------------

/// Build the spine `world_order` would hand the maze for a given `world_count`.
///
/// Mirrors `world_order::randomize`: shuffle worlds 0-6, take `world_count` of
/// them, append World 8. So the spine is 2 to 8 worlds long, its last entry is
/// always the castle, and the worlds it leaves out are in the game but off the
/// required path.
fn spine_for(world_count: usize, rng: &mut ChaCha8Rng) -> Vec<usize> {
    let mut pool: Vec<usize> = (0..7).collect();
    pool.shuffle(rng);
    let mut spine: Vec<usize> = pool[..world_count.clamp(1, 7)].to_vec();
    spine.push(7);
    spine
}

/// **A maze on a short spine is still finishable.**
///
/// `world_count` is a player-facing setting and it makes the spine shorter than
/// eight — a two-world maze is a legal configuration. Every other test in this
/// file uses [`IDENTITY_SPINE`], so until this existed **no test covered a
/// spine shorter than 8 at all**, and the shorter ones are exactly where the
/// mode has least to work with: fewer worlds means fewer fortresses, so fewer
/// keys, and `K` is clamped to the airships the spine offers.
///
/// Deliberately asserts the strong property. `Spheres::solvable` demands the
/// castle be reachable *and* every fortress on the spine be beatable, which is
/// what `completion_cost().reached` alone would miss.
#[test]
fn a_short_spine_is_still_winnable() {
    let Some(raw) = load_rom() else { return };
    let knobs = Knobs::default();
    for seed in 0..census_seeds(4) {
        let (_, result) = census_build(&raw, seed);
        // 1 and 6 are the interesting ends: the smallest maze the mode can
        // make, and one world short of the full spine.
        for world_count in [1usize, 3, 6] {
            let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0xABCD);
            let spine = spine_for(world_count, &mut rng);
            for k in [0u8, super::DEFAULT_WANDS_REQUIRED] {
                let wands = k.min(spine.len().saturating_sub(1) as u8);
                let mut grng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
                let (state, report) =
                    super::generate(&result, &spine, wands, &knobs, SEALABLE_NEEDED, &mut grng);
                assert!(
                    report.spheres.solvable,
                    "seed {seed}, spine {spine:?}, K={wands}: unwinnable\n{}",
                    report.spheres.spoiler()
                );
                assert!(
                    super::metrics::completion_cost(&state).reached,
                    "seed {seed}, spine {spine:?}, K={wands}: castle never reached"
                );
            }
        }
    }
}

/// The whole spine-length x K grid, for when the cheap test above is not
/// enough — a stranding bug on a rare short spine passes at 4 seeds.
///
/// ```sh
/// CENSUS_SEEDS=60 cargo test --release --lib maze_spine_length_census \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn maze_spine_length_census() {
    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(30);
    let knobs = Knobs::default();

    eprintln!("\n=== unwinnable mazes by spine length and K, {seeds} seeds each ===");
    eprintln!("  {:>5} {:>6}  K=0   1   2   3   4   5   6   7", "count", "spine");
    let mut worst = 0usize;
    for world_count in 1..=7usize {
        let mut row = Vec::new();
        for k in 0..=7u8 {
            let mut bad = 0usize;
            for seed in 0..seeds {
                let (_, result) = census_build(&raw, seed);
                let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0xABCD);
                let spine = spine_for(world_count, &mut rng);
                let wands = k.min(spine.len().saturating_sub(1) as u8);
                let mut grng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
                let (state, report) =
                    super::generate(&result, &spine, wands, &knobs, SEALABLE_NEEDED, &mut grng);
                if !report.spheres.solvable || !super::metrics::completion_cost(&state).reached {
                    bad += 1;
                }
            }
            worst = worst.max(bad);
            row.push(bad);
        }
        eprintln!(
            "  {world_count:>5} {:>6}  {}",
            world_count + 1,
            row.iter().map(|n| format!("{n:>3}")).collect::<Vec<_>>().join(" ")
        );
    }
    eprintln!("  cells are seeds where the castle is unreachable or a spine fortress unbeatable");
    assert_eq!(worst, 0, "a spine length shipped an unwinnable maze");
}

// ---------------------------------------------------------------------------
// Fortress relocation
// ---------------------------------------------------------------------------

/// The fixpoint as a relocation must leave it: per round, the cells first
/// reached and the locks that open.
type SphereShape = (bool, Option<usize>, Vec<(Vec<MazePos>, Vec<usize>)>);

/// The fixpoint, read so that a moved fortress cannot hide inside it.
///
/// Neither `FortRef` identities nor the cells fortresses are beaten on survive a
/// relocation — those are the move itself, and comparing them reports a
/// difference on every seed the pass touches. What has to be identical is the
/// causal chain: **which cells become reachable in which round, and which locks
/// open in which round**. Lock indices are stable (no lock moves), so they say
/// it exactly.
fn sphere_shape(state: &GlobalState) -> SphereShape {
    let s = state.spheres();
    let rounds = s
        .spheres
        .iter()
        .map(|round| {
            let mut reached = round.reached.clone();
            reached.sort_unstable();
            let mut opened = round.opened.clone();
            opened.sort_unstable();
            (reached, opened)
        })
        .collect();
    (s.solvable, s.goal_sphere, rounds)
}

/// The first place two fixpoint shapes disagree, in one line.
///
/// A whole-shape `assert_eq!` prints two thousand-cell dumps and hides the one
/// cell that moved, which is the only thing worth knowing.
fn first_difference(a: &SphereShape, b: &SphereShape) -> Option<String> {
    if a.0 != b.0 {
        return Some(format!("solvable {} -> {}", a.0, b.0));
    }
    if a.1 != b.1 {
        return Some(format!("goal sphere {:?} -> {:?}", a.1, b.1));
    }
    if a.2.len() != b.2.len() {
        return Some(format!("{} spheres -> {}", a.2.len(), b.2.len()));
    }
    fn gone<T: PartialEq + Copy + std::fmt::Debug>(x: &[T], y: &[T]) -> Vec<T> {
        x.iter().filter(|p| !y.contains(p)).copied().collect()
    }
    for (i, (ra, rb)) in a.2.iter().zip(b.2.iter()).enumerate() {
        let (lost, gained) = (gone(&ra.0, &rb.0), gone(&rb.0, &ra.0));
        if !lost.is_empty() || !gained.is_empty() {
            return Some(format!("sphere {i} reached: lost {lost:?}, gained {gained:?}"));
        }
        let (lost, gained) = (gone(&ra.1, &rb.1), gone(&rb.1, &ra.1));
        if !lost.is_empty() || !gained.is_empty() {
            return Some(format!("sphere {i} locks opened: lost {lost:?}, gained {gained:?}"));
        }
    }
    None
}

/// **A same-sphere exchange cannot move the fixpoint**, and this is what says
/// so rather than the argument in `relocate`'s module docs.
///
/// The pass has no accept test — it is safe by construction — so if the
/// construction is wrong there is nothing downstream to catch it except a
/// player walking into a gate whose key moved somewhere unreachable. That makes
/// this the load-bearing test for the feature: every round of the fixpoint, the
/// cells reached and the cells a fortress falls on, before and after.
#[test]
fn relocation_leaves_the_fixpoint_identical() {
    let Some(raw) = load_rom() else { return };
    let mut moves = 0usize;
    let mut seeds_that_moved = 0usize;
    let seeds = census_seeds(12);
    for seed in 0..seeds {
        let (_, result) = census_build(&raw, seed);
        let mut state = GlobalState::from_build(&result, &IDENTITY_SPINE, 0);

        // Pads first, exactly as `generate` orders it — a pad changes what is
        // reachable, so a sphere index read without them is not the one the
        // shipped maze has.
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
        let pads = super::graph::plan_pads(&state, &Knobs::default(), &mut rng);
        state.add_pads(pads.iter().map(|p| p.edge).collect());

        let before = sphere_shape(&state);
        let report = super::relocate::relocate_forts(&mut state, &mut rng);
        let after = sphere_shape(&state);

        if let Some(why) = first_difference(&before, &after) {
            panic!(
                "seed {seed}: {} relocation(s) moved the fixpoint — the same-sphere \
                 construction is wrong\n  {why}\n  moves: {:?}\n{}",
                report.done(),
                report.moves,
                state.spheres().spoiler()
            );
        }
        for m in &report.moves {
            assert_ne!(m.from.0, m.to.0, "seed {seed}: a relocation stayed inside one world");
            // W8 is held out on both sides — its locks are the castle approach,
            // where a moved fortress changes the endgame rather than how the
            // map reads. See the exclusion note in `relocate::relocate_forts`.
            assert!(
                m.from.0 != crate::randomize::rom_data::W8_IDX
                    && m.to.0 != crate::randomize::rom_data::W8_IDX,
                "seed {seed}: a relocation touched World 8 ({m:?})"
            );
        }
        // Fortress ids stay unique within a world; the writer looks a fortress
        // up by (world, id) and a collision would silently drop one.
        for wi in 0..8 {
            let ids = super::relocate::fort_ids(&state, wi);
            let mut uniq = ids.clone();
            uniq.dedup();
            assert_eq!(ids, uniq, "seed {seed} W{}: duplicate fortress id in {ids:?}", wi + 1);
        }

        moves += report.done();
        seeds_that_moved += usize::from(report.done() > 0);
    }
    eprintln!(
        "  relocation: {moves} fortresses moved over {seeds} seeds, \
         {seeds_that_moved} seeds touched"
    );
    assert!(
        seeds_that_moved > 0,
        "no seed relocated anything — the pass is inert and the test above proves nothing"
    );
}

/// **What the player sees**: how often a world's lock count stops matching its
/// fortress count, which is the entire point of the pass.
///
/// Reported rather than asserted at a number. The one assertion is that the
/// mechanism fires at all — a supply that dries up would make this a no-op
/// feature that still looks present in the code.
#[test]
fn relocation_decouples_lock_and_fort_counts() {
    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(12);
    let mut supply = Vec::new();
    let mut spheres: Vec<usize> = Vec::new();
    let mut mismatched = 0usize;
    let mut worlds = 0usize;
    let mut fortless = 0usize;
    let mut lockless = 0usize;
    let mut empty = 0usize;
    let mut max_forts = 0usize;
    let mut max_locks = 0usize;
    let mut roaming_seen: Vec<usize> = Vec::new();
    for seed in 0..seeds {
        let (_, result) = census_build(&raw, seed);
        let mut build = result.clone();
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
        let (state, report) = super::generate(
            &result,
            &IDENTITY_SPINE,
            super::DEFAULT_WANDS_REQUIRED,
            &Knobs::default(),
            SEALABLE_NEEDED,
            &mut rng,
        );
        supply.push(report.relocated.pairs);
        spheres.extend(report.relocated.moves.iter().map(|m| m.sphere));
        super::stamp_into(&mut build, &state);

        // After `stamp_into`, because that is the shape the writer sees. It
        // panics on a lock naming a fortress that is not on the map, which is
        // exactly the failure a mis-keyed relocation would produce.
        //
        // **And the entries are checked, not merely produced.** `key_world` is
        // what colours the lock tile (`away = lock.fort.world != wi`) and what
        // the world number on a `HintMode::Full` lock reads, so a key pointing
        // at the fortress's OLD world would mislabel the lock rather than
        // crash. Assert every key lands on a cell a fortress actually occupies.
        for e in overworld::writer::lock_entries(&build) {
            assert!(
                build.worlds[e.key_world]
                    .slots
                    .iter()
                    .any(|s| s.kind == SlotKind::Fortress && s.pos == e.key_pos),
                "seed {seed}: the lock at W{} {:?} names a key at W{} {:?}, where no \
                 fortress stands",
                e.target_world + 1,
                e.target_pos,
                e.key_world + 1,
                e.key_pos
            );
        }

        let mut roaming = 0usize;
        for (wi, built) in build.worlds.iter().enumerate() {
            let forts = built.slots.iter().filter(|s| s.kind == SlotKind::Fortress).count();
            worlds += 1;
            mismatched += usize::from(forts != built.locks.len());
            fortless += usize::from(forts == 0 && !built.locks.is_empty());
            if wi != crate::randomize::rom_data::W8_IDX {
                max_forts = max_forts.max(forts);
                roaming += forts;
            } else {
                assert_eq!(forts, 4, "seed {seed}: W8 must keep its four fortresses");
            }
            max_locks = max_locks.max(built.locks.len());
            lockless += usize::from(forts > 0 && built.locks.is_empty());
            empty += usize::from(forts == 0 && built.locks.is_empty());
            assert!(
                built.section_count
                    > built
                        .slots
                        .iter()
                        .filter(|s| s.kind == SlotKind::Fortress)
                        .map(|s| s.section)
                        .max()
                        .unwrap_or(0)
                    || forts == 0,
                "seed {seed} W{}: section_count {} does not cover the fortress ids",
                wi + 1,
                built.section_count
            );
        }
        roaming_seen.push(roaming);
    }
    let mean = |v: &[usize]| v.iter().sum::<usize>() as f64 / v.len() as f64;
    eprintln!(
        "  eligible (fort, level) pairs per seed: mean {:.1}, min {}",
        mean(&supply),
        supply.iter().min().copied().unwrap_or(0)
    );
    eprintln!(
        "  worlds whose lock count != fort count: {mismatched}/{worlds} = {:.1}%",
        100.0 * mismatched as f64 / worlds as f64
    );
    eprintln!("  worlds with locks but NO fortress: {fortless}/{worlds}");
    eprintln!("  worlds with a fortress but NO lock: {lockless}/{worlds}");
    eprintln!("  worlds with neither: {empty}/{worlds}");
    let mut hist = [0usize; 8];
    for s in &spheres {
        hist[(*s).min(7)] += 1;
    }
    eprintln!("  relocations by sphere (0..=7+): {hist:?}");
    eprintln!("  most fortresses in one W1-W7 world: {max_forts}  (the tracker's per-world cap)");
    eprintln!("  most locks in one world: {max_locks}");
    eprintln!(
        "  fortresses across W1-W7: min {}, max {}  (W8 keeps 4, asserted above)",
        roaming_seen.iter().min().copied().unwrap_or(0),
        roaming_seen.iter().max().copied().unwrap_or(0)
    );
    assert!(
        mismatched > 0,
        "no world came out with a lock count that differs from its fortress count — \
         the pass did nothing a player could see"
    );
}

// ---------------------------------------------------------------------------
// The valley
// ---------------------------------------------------------------------------

/// W8's screen 3 — the bridge approach to Bowser's castle.
fn in_valley((world, pos): super::MazePos) -> bool {
    world == crate::randomize::rom_data::W8_IDX && pos.1 / 16 == 3
}

/// **A valley pad stands before the bridges.** `graph::VALLEY_PAD_LAST_COL`
/// keeps a pad tile on the valley's first two nodes, (5,50) and (5,52), so a
/// pad there still leaves the dealt bridge spans between the player and
/// Bowser — never on the three nodes beside the castle.
///
/// Two assertions, and the second is the one that matters. "Every valley pad
/// is on the first two nodes" passes vacuously if the filter bans valley pads
/// outright, which is the other failure. So the sample must also contain
/// valley pads at all. Same shape, same reason, as
/// `a_fortress_tile_says_where_its_lock_is`.
///
/// Reads the shipped maze rather than the report, so a pad placed by any pass
/// is held to it.
#[test]
fn a_valley_pad_stands_before_the_bridges() {
    let Some(raw) = load_rom() else { return };
    let knobs = Knobs::default();
    let mut seen = 0usize;

    for seed in 0..census_seeds(60) {
        let (_, state, _) = generated(&raw, seed, &knobs, 3);
        for (_, to) in state.pad_edges() {
            if !in_valley(to) {
                continue;
            }
            seen += 1;
            assert!(
                to.1.1 <= 52,
                "seed {seed}: the valley pad at {to:?} is past the first two nodes"
            );
        }
    }

    assert!(
        seen > 0,
        "no valley pad in the whole sample: the filter is banning them outright \
         rather than placing them early",
    );
}

/// **How often is the boat required with no Anchor reachable in front of it?**
///
/// The rejection rate for the canoe gate, measured on the flow the gate would
/// actually run: place four Anchors (letter, Hammer Bro, in-level chest, Toad
/// House), ask the fixpoint one question, then either move the boats offshore
/// or leave them where they are.
///
/// **One canoe-free fixpoint answers both halves.** If it still reports
/// `solvable`, the boat is optional on this seed and gating it strands nobody
/// whatever the Anchors do. If it does not, the boat is on the required route,
/// and the reach it stopped at is exactly the set an Anchor has to lie inside
/// — anything outside is behind the very water the Anchor opens, which is the
/// circularity the gate must not walk into.
///
/// Sites are counted by *kind of slot*, not by a written byte: a slot of that
/// kind inside the canoe-free reach is somewhere the item could go. So this is
/// the ceiling — the rate at which a keyable seed exists at all — and a real
/// placement pass can only do worse.
///
/// **Only a source the player cannot miss counts.** Reaching a cell has to
/// mean holding the item, or the model is looser than the game and the
/// difference strands somebody:
///
/// - **Princess letter** — finishing the world hands it over. Counts.
/// - **Hammer Bro** — beating it hands the reward over. Counts.
/// - **Toad House** — counts *only* if the pass pins a fixed-reward house
///   there (treasure types 3/4/5, five of the twenty-two). The other
///   seventeen roll the item from a 3-wide window when the box is opened, so
///   the player gets the right item one time in three and the house is one
///   visit. See `rom_data::toad_house_reward_is_fixed`.
/// - **In-level chest** — does **not** count. A level can be beaten without
///   ever opening its chest, so reaching it proves nothing. Extra Anchors
///   dealt into chests are a kindness the model must not lean on.
///
/// The headline is therefore split two ways: what the two *stamped* sources
/// reach on their own (no pin plumbing needed), and what they reach once a
/// pinned fixed house is allowed. The chest column is still reported, marked
/// excluded, because it is how much an earlier reading of this census was
/// inflated by counting it.
///
/// Runs with `shuffle_hammer_bros` **on**, because the default census arm has
/// it off and the builder then populates no Hammer Bro slots at all: that
/// source would read a flat zero and the reading would mean nothing.
///
/// ```sh
/// CENSUS_SEEDS=200 cargo test --release --lib anchor_keyability_census \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn anchor_keyability_census() {
    use crate::randomize::overworld::build::SlotKind;

    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(100);
    let knobs = Knobs::default();
    let k = super::DEFAULT_WANDS_REQUIRED;

    // [standard, 8s are Wild]
    let mut generated_n = [0usize; 2];
    let mut boat_optional = [0usize; 2];
    let mut boat_required = [0usize; 2];
    let mut keyable = [0usize; 2];
    let mut stamp_only = [0usize; 2];
    let mut rejected = [0usize; 2];
    let mut by_kind = [[0usize; 4]; 2];

    for seed in 0..seeds {
        // The harness rolls the map arm off the seed; `8s are Wild` is arm 3.
        let arm = usize::from(seed % 4 == 3);
        let ((_rom, result), _swaps) = census_build_arm(&raw, seed, true);
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
        let (mut state, _report) =
            super::generate(&result, &IDENTITY_SPINE, k, &knobs, SEALABLE_NEEDED, &mut rng);
        generated_n[arm] += 1;

        if !state.spheres().solvable {
            // Not this census's business — the generator guarantees it.
            continue;
        }

        // Beach every boat until an Anchor turns up, and hand none out.
        state.gate_every_canoe(Key::Anchor);
        let (without, reach) = state.spheres_and_reach();
        if without.solvable {
            boat_optional[arm] += 1;
            continue;
        }
        boat_required[arm] += 1;

        // The letter is granted by finishing a world, so its site is that
        // world/s target rather than a slot — and only W1-W7 have one.
        let letter = state
            .worlds
            .iter()
            .filter(|w| state.in_maze[w.world_idx] && w.world_idx < 7)
            .any(|w| w.target.is_some_and(|p| reach.contains((w.world_idx, p))));
        let slot_kind = |kind: SlotKind| {
            state
                .worlds
                .iter()
                .filter(|w| state.in_maze[w.world_idx])
                .flat_map(|w| w.slots.iter().map(move |s| (w.world_idx, s)))
                .any(|(wi, s)| s.kind == kind && reach.contains((wi, s.pos)))
        };
        let found = [
            letter,
            slot_kind(SlotKind::HammerBro),
            slot_kind(SlotKind::ToadHouse),
            slot_kind(SlotKind::Level),
        ];
        for (i, &f) in found.iter().enumerate() {
            if f {
                by_kind[arm][i] += 1;
            }
        }
        // The chest column (index 3) is reported but never counted: a level
        // can be beaten without opening its chest.
        let stamped = found[0] || found[1];
        let any = stamped || found[2];
        if stamped {
            stamp_only[arm] += 1;
        }
        if any {
            keyable[arm] += 1;
        } else {
            rejected[arm] += 1;
        }
    }

    let pct = |n: usize, d: usize| if d == 0 { 0.0 } else { 100.0 * n as f64 / d as f64 };
    for (arm, name) in ["standard", "8s are Wild"].iter().enumerate() {
        let gen_n = generated_n[arm];
        let req = boat_required[arm];
        eprintln!("\n=== can the canoe gate be keyed? — {name}, {gen_n} seeds ===");
        eprintln!(
            "  boat optional (gate is free)   {}  ({:.1}%)",
            boat_optional[arm],
            pct(boat_optional[arm], gen_n)
        );
        eprintln!("  boat REQUIRED                  {req}  ({:.1}%)", pct(req, gen_n));
        eprintln!(
            "     keyable, stamped only        {}  ({:.1}%)   <- no pin needed",
            stamp_only[arm],
            pct(stamp_only[arm], req)
        );
        eprintln!(
            "     keyable, + pinned fixed TH   {}  ({:.1}%)",
            keyable[arm],
            pct(keyable[arm], req)
        );
        eprintln!(
            "     REJECTED (no gate)           {}  ({:.1}%)",
            rejected[arm],
            pct(rejected[arm], req)
        );
        for (i, kind) in ["letter (airship)", "hammer bro", "toad house", "level (chest) EXCL"]
            .iter()
            .enumerate()
        {
            eprintln!(
                "       source in front: {kind:<19} {}/{req}  ({:.1}%)",
                by_kind[arm][i],
                pct(by_kind[arm][i], req)
            );
        }
    }
}

/// **If the boats went offshore today, with no placement pass, how often
/// would the player be stranded?**
///
/// The question the guards exist to answer, asked of the seeds the randomizer
/// already produces. Anchors are dealt into Hammer Bro rewards, Princess
/// letters and chests as of 2.2.2, so a seed may key its own canoe gate by
/// luck. This counts how often luck is enough.
///
/// Mirrors the shipping order — QoL, then `items::randomize` off its own
/// substream, then pickup, build, maze — because the reward a Hammer Bro holds
/// is only knowable from the model *because* the item tables now roll first.
///
/// **Conservative on purpose.** Only the two sources whose position is known
/// at maze time are counted: a Hammer Bro's `grid_pos`, and a world's target
/// for its Princess letter. An anchor in an in-level chest is real supply the
/// player can reach, but which cell that chest lands on is `assign_pool`'s
/// call, downstream of here — so this under-counts anchors and therefore
/// over-counts strandings. The true stranding rate is no worse than reported.
///
/// ```sh
/// CENSUS_SEEDS=400 cargo test --release --lib anchor_softlock_census \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn anchor_softlock_census() {
    /// `PRINCESS_REWARDS_OFFSET` — one item byte per world, W1-W7.
    const LETTERS: usize = 0x360DE;
    let anchor = Key::Anchor.item_byte().unwrap();

    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(200);
    let knobs = Knobs::default();
    let k = super::DEFAULT_WANDS_REQUIRED;

    // [standard, 8s are Wild]
    let mut generated_n = [0usize; 2];
    let mut boat_required = [0usize; 2];
    let mut keyed_by_luck = [0usize; 2];
    let mut stranded = [0usize; 2];
    let mut any_anchor = [0usize; 2];
    let mut by_src = [[0usize; 2]; 2]; // [arm][0=hammer bro, 1=letter]

    for seed in 0..seeds {
        let arm = usize::from(seed % 4 == 3);
        let wild = arm == 1;

        // Shipping order: the item tables roll before the overworld reads them.
        let mut rom = qol_variant(&raw, false, wild);
        let mut item_rng = ChaCha8Rng::seed_from_u64(seed ^ 0x4954_454D_535F_5631);
        crate::randomize::items::randomize(&mut rom, &mut item_rng, false, false, true);

        let mut catalog = NodeCatalog::build(&rom, false);
        let mut swap_rng = ChaCha8Rng::seed_from_u64(seed);
        start_airship_swap::pick_swaps(&mut catalog, &mut swap_rng);
        let pickup = pick_up(
            &rom,
            &catalog,
            PickupFlags {
                shuffle_spade_games: true,
                shuffle_toad_houses: true,
                shuffle_hammer_bros: true,
            },
        );
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let result = build(
            &rom,
            &OverworldData { pickup: &pickup, catalog: &catalog },
            &mut rng,
            BuildFlags {
                shuffle_toad_houses: true,
                shuffle_hammer_bros: true,
                eights_are_wild: wild,
                ..Default::default()
            },
        );
        let mut mrng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
        let (mut state, _report) =
            super::generate(&result, &IDENTITY_SPINE, k, &knobs, SEALABLE_NEEDED, &mut mrng);
        generated_n[arm] += 1;

        // Does this seed hold an anchor anywhere the model can see?
        let hb_anywhere =
            result.worlds.iter().any(|w| w.hb_sprites.iter().any(|h| h.reward == anchor));
        let letter_anywhere = (0..7).any(|wi| rom.read_byte(LETTERS + wi) == anchor);
        if hb_anywhere || letter_anywhere {
            any_anchor[arm] += 1;
        }

        if !state.spheres().solvable {
            continue;
        }
        state.gate_every_canoe(Key::Anchor);
        let (without, reach) = state.spheres_and_reach();
        if without.solvable {
            continue; // boat optional — gating it stands nobody up
        }
        boat_required[arm] += 1;

        // An anchor the player can reach WITHOUT the boat.
        let hb_ok = result.worlds.iter().any(|w| {
            state.in_maze[w.world_idx]
                && w.hb_sprites
                    .iter()
                    .any(|h| h.reward == anchor && reach.contains((w.world_idx, h.grid_pos)))
        });
        let letter_ok = state.worlds.iter().any(|w| {
            w.world_idx < 7
                && state.in_maze[w.world_idx]
                && rom.read_byte(LETTERS + w.world_idx) == anchor
                && w.target.is_some_and(|p| reach.contains((w.world_idx, p)))
        });
        if hb_ok {
            by_src[arm][0] += 1;
        }
        if letter_ok {
            by_src[arm][1] += 1;
        }
        if hb_ok || letter_ok {
            keyed_by_luck[arm] += 1;
        } else {
            stranded[arm] += 1;
        }
    }

    let pct = |n: usize, d: usize| if d == 0 { 0.0 } else { 100.0 * n as f64 / d as f64 };
    for (arm, name) in ["standard", "8s are Wild"].iter().enumerate() {
        let gen_n = generated_n[arm];
        let req = boat_required[arm];
        eprintln!("\n=== boats offshore with NO placement pass — {name}, {gen_n} seeds ===");
        eprintln!(
            "  seeds holding an anchor at all  {}  ({:.1}%)",
            any_anchor[arm],
            pct(any_anchor[arm], gen_n)
        );
        eprintln!("  boat REQUIRED                   {req}  ({:.1}%)", pct(req, gen_n));
        eprintln!(
            "     keyed by luck                 {}  ({:.1}%)",
            keyed_by_luck[arm],
            pct(keyed_by_luck[arm], req)
        );
        eprintln!(
            "     STRANDED                      {}  ({:.1}%)  <- softlocks",
            stranded[arm],
            pct(stranded[arm], req)
        );
        eprintln!("       via hammer bro {}   via letter {}", by_src[arm][0], by_src[arm][1]);
    }
}

/// **A gate shuts the water; a key inside the reach opens it again.**
///
/// The guard for the solver's inventory. `anchor_keyability_census` exercises
/// the gate half — install a canoe gate with no source and watch the maze stop
/// being solvable — but nothing exercised the *source* half, so deleting the
/// key accumulator outright would have left every test green.
///
/// Three legs, on a seed the boat is genuinely required on:
///
/// 1. gate installed, no source -> not solvable (the counterfactual)
/// 2. a source **inside** the canoe-free reach -> solvable again
/// 3. a source **outside** it -> still not solvable
///
/// Leg 3 is the one worth having. It is the circularity the placement pass
/// must never walk into: an Anchor sitting behind the very water it opens is
/// not a key, and a model that counted it would strand a player. Drawing the
/// site from the reach makes that unrepresentable, and this is what says so.
#[test]
fn a_key_inside_the_reach_opens_the_canoe_gate() {
    let Some(raw) = load_rom() else { return };
    let knobs = Knobs::default();
    let k = super::DEFAULT_WANDS_REQUIRED;

    for seed in 0..60u64 {
        let ((_rom, result), _swaps) = census_build_arm(&raw, seed, true);
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
        let (mut state, _report) =
            super::generate(&result, &IDENTITY_SPINE, k, &knobs, SEALABLE_NEEDED, &mut rng);
        if !state.spheres().solvable {
            continue;
        }

        state.gate_every_canoe(Key::Anchor);
        let (without, reach) = state.spheres_and_reach();
        if without.solvable {
            continue; // boat optional on this seed — no gate to open
        }

        // Leg 1 held to get here: gated, unsourced, unsolvable.

        // Leg 2 — the start cell is reachable by definition.
        state.sources = vec![super::KeySource { pos: state.start, key: Key::Anchor }];
        assert!(
            state.spheres().solvable,
            "seed {seed}: an Anchor at the start should free every boat"
        );

        // Leg 3 — a cell the canoe-free walk never got to.
        let stranded = state
            .forts()
            .into_iter()
            .find(|(f, pos)| !reach.contains((f.world, *pos)))
            .map(|(f, pos)| (f.world, pos));
        if let Some(pos) = stranded {
            state.sources = vec![super::KeySource { pos, key: Key::Anchor }];
            assert!(
                !state.spheres().solvable,
                "seed {seed}: an Anchor behind the water it opens is not a key"
            );
        }
        return;
    }
    panic!("no seed in 0..60 required the boat — the census says ~18% should");
}

// ---------------------------------------------------------------------------
// Route census — the model lives in `super::routes`
// ---------------------------------------------------------------------------

/// **How long, and how varied, are a maze's routes?** One seed per run, one
/// `ROUTECSV` line out, so a batch runs seeds in parallel processes.
///
/// A route is a minimal set of levels, forts and airships that finishes the
/// game; its size is how many of those it plays (airships included — they
/// take time and have to be played).
///
/// * **Shortest, exactly.** Guided players find a short route; then
///   `RouteModel::shortest_within` searches for anything smaller, with the
///   budget one under the best found, so the estimate has almost no slack to
///   waste. "proven" says the search finished.
/// * **Spread, by random play.** `ROUTE_SAMPLES` uniformly random players,
///   each shrunk to a minimal route: what routes a player stumbles into, how
///   long the typical one is, and what share sit within 10% of the shortest.
///   Exhaustive enumeration is not possible here — the partial sets on the way
///   to a route outnumber the routes by orders of magnitude — so the route
///   count is a lower bound.
///
/// Env: `ROUTE_SEED` (1), `ROUTE_WANDS` (shipped K), `ROUTE_HAMMERS` (0),
/// `ROUTE_SAMPLES` (1000), `ROUTE_GUIDED` (20), `ROUTE_EXACT_CAP` (200,000
/// sets), `ROUTE_EXACT_SECS` (60), `ROUTE_THREADS` (1; 0 = every core — the
/// figures do not change with it, only the time).
///
/// CSV: `seed,k,lazy_lf,est0,guided_best,shortest,shortest_lf,proven,typical,
/// within10,distinct,samples,stuck,secs,deals`. `deals` is how many deals the
/// generator paid for (harness builds only). `typical` is the median size over
/// the random samples; `within10` the share of them within 10% of `shortest`.
#[test]
#[ignore]
fn maze_route_census() {
    use std::time::Duration;

    let Some(raw) = load_rom() else { return };
    let env = |k: &str, d: u64| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let seed = env("ROUTE_SEED", 1);
    let k = env("ROUTE_WANDS", u64::from(crate::Options::default().maze_wands)) as u8;
    let hammers = env("ROUTE_HAMMERS", 0) as usize;
    let samples = env("ROUTE_SAMPLES", 1000) as usize;
    let guided = env("ROUTE_GUIDED", 20) as usize;
    let cap = env("ROUTE_EXACT_CAP", 200_000) as usize;
    let limit = Duration::from_secs(env("ROUTE_EXACT_SECS", 60));

    // `ROUTE_FLAGS` measures the maze a real seed + flag key produces, through
    // the shipping pipeline (K comes from the key). Without it, the census
    // harness builds one from its own rolled flag arms.
    let flags = std::env::var("ROUTE_FLAGS").ok();
    let (state, k, deals) = match &flags {
        Some(key) => {
            let options = crate::Options::from_flag_key(key).expect("ROUTE_FLAGS decodes");
            assert!(options.world_maze, "ROUTE_FLAGS is not a world-maze key");
            let bytes = std::fs::read("roms/Super Mario Bros. 3 (USA) (Rev 1).nes").unwrap();
            crate::randomize_rom_with_overworld_capture(&bytes, seed, &options, None)
                .expect("the pipeline runs");
            let state = super::LAST_MAZE
                .with(|slot| slot.borrow_mut().take())
                .expect("the pipeline generated a maze");
            let k = state.wands_required;
            (state, k, None)
        }
        None => {
            let (_, state, report) = generated(&raw, seed, &Knobs::default(), k);
            (state, k, Some(report.deals))
        }
    };
    let lazy = super::metrics::completion_cost(&state);
    // One thread by default: batches run seeds in parallel processes already.
    let threads = env("ROUTE_THREADS", 1) as usize;
    let params =
        CensusParams { samples, guided, hammers, exact_cap: cap, exact_limit: limit, threads };
    let c = census(&state, &params, seed ^ 0x2007_00E5);

    let mut sizes: Vec<usize> =
        c.routes.iter().flat_map(|(r, n)| std::iter::repeat_n(c.played(r), *n)).collect();
    sizes.sort_unstable();
    let short = c.shortest.as_ref().map(|s| c.played(s));
    let short_lf = c.shortest.as_ref().map(|s| {
        s.iter().filter(|&&i| matches!(c.stages[i].0, StageKind::Level | StageKind::Fort)).count()
    });
    let typical = sizes.get(sizes.len() / 2).copied();
    let within10 = short.map_or(0.0, |s| {
        sizes.iter().filter(|&&z| z * 10 <= s * 11).count() as f64 / sizes.len().max(1) as f64
    });
    let show = |v: Option<usize>| v.map_or(String::from("-"), |v| v.to_string());
    eprintln!(
        "ROUTECSV,{seed},{k},{},{},{},{},{},{},{},{:.3},{},{samples},{},{:.1},{}",
        lazy.content,
        show(c.lower_bound),
        show(c.guided_best),
        show(short),
        show(short_lf),
        u8::from(c.proven),
        show(typical),
        within10,
        c.routes.len(),
        c.stuck,
        c.secs,
        show(deals)
    );
}

/// **What the content floor would cost per deal**: the lazy score
/// (`metrics::completion_cost`, today's floor) against the lock-aware
/// lower bound on the shortest route (building [`RouteModel`]'s move graph
/// plus one `estimate`), on the same mazes. Native timing; the browser runs
/// the maze layer ~1.3x slower. `ROUTE_WANDS` sets K.
#[test]
#[ignore]
fn floor_cost_census() {
    use std::time::Instant;
    let Some(raw) = load_rom() else { return };
    let k = std::env::var("ROUTE_WANDS").ok().and_then(|s| s.parse().ok()).unwrap_or(3u8);
    let seeds = census_seeds(200);
    let mut states = Vec::new();
    for seed in 0..seeds {
        states.push(generated(&raw, seed, &Knobs::default(), k).1);
    }
    let reps = 5;
    let clock = Instant::now();
    let mut sink = 0usize;
    for _ in 0..reps {
        for s in &states {
            sink += super::metrics::completion_cost(s).content;
        }
    }
    let lazy = clock.elapsed().as_secs_f64() * 1000.0 / (reps * states.len()) as f64;
    let clock = Instant::now();
    for _ in 0..reps {
        for s in &states {
            sink += RouteModel::new(s, k, 0).estimate(0).unwrap_or(0);
        }
    }
    let est = clock.elapsed().as_secs_f64() * 1000.0 / (reps * states.len()) as f64;
    let clock = Instant::now();
    for _ in 0..reps {
        for s in &states {
            sink += s.spheres().spheres.len();
        }
    }
    let fix = clock.elapsed().as_secs_f64() * 1000.0 / (reps * states.len()) as f64;
    eprintln!(
        "K={k}, {} mazes x {reps}: lazy {lazy:.3} ms, estimate {est:.3} ms ({:.2}x), \
         one global fixpoint {fix:.3} ms  [{sink}]",
        states.len(),
        est / lazy
    );
}

/// **Which pad patterns a player meets, and what the deal loop paid for
/// them**, per K: pad tiles, redeals, a pad from the opening (start world or
/// the one its airship leads to) into W8 or the valley, any valley pad, a pad
/// on the three valley nodes past the first bridge span (always 0 since
/// `graph::VALLEY_PAD_LAST_COL`), worlds left with no pad at all, and how
/// varied the links are: the share of pairs inside one world or between
/// worlds one airship apart, and distinct world pairs a seed. The yardstick
/// for changes to pad planning; `MAZE_GENERATE=1` runs it over generated maps.
/// `PAD_UNCAPPED=1` lifts the jump cap, as the `uncapped_pad_jumps` option does.
///
/// Each seed's worlds are built once and dealt at every K. `CENSUS_FROM`
/// starts the seed range there, so a batch can split it across processes;
/// the `PADSUM` lines are the raw counts to add back up.
///
/// ```sh
/// CENSUS_SEEDS=2000 cargo test --release --lib pad_pattern_census \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn pad_pattern_census() {
    const KS: [u8; 3] = [0, 4, 7];
    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(100);
    let from: u64 = std::env::var("CENSUS_FROM").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let uncapped = std::env::var("PAD_UNCAPPED").is_ok_and(|v| v == "1");
    let knobs = Knobs {
        pad_jump_cap: if uncapped { u32::MAX } else { super::graph::PAD_JUMP_CAP },
        ..Default::default()
    };
    let w8 = crate::randomize::rom_data::W8_IDX;
    let maps = if std::env::var("MAZE_GENERATE").is_ok() { "generated" } else { "vanilla" };

    // Per K: pads, redeals, opening->W8, opening->valley, valley, far valley
    // nodes, deals, content, worlds with no pad, start world with no pad,
    // pairs, same-world pairs, neighbour pairs, distinct world pairs.
    let mut n = [[0usize; 14]; KS.len()];
    // Per K: pad tiles in world a whose partner is in world b.
    let mut dest = [[[0usize; 8]; 8]; KS.len()];
    for seed in from..from + seeds {
        let (_, result) = census_build(&raw, seed);
        for (ki, &k) in KS.iter().enumerate() {
            let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_1234);
            let (state, report) =
                super::generate(&result, &IDENTITY_SPINE, k, &knobs, SEALABLE_NEEDED, &mut rng);
            let start = IDENTITY_SPINE[0];
            let next = state.edges.iter().find_map(|e| match *e {
                MazeEdge::Airship { from_world, to_world } if from_world == start => Some(to_world),
                _ => None,
            });
            let opening = |w: usize| w == start || Some(w) == next;
            let pads = state.pad_edges();
            let any = |f: &dyn Fn(MazePos, MazePos) -> bool| pads.iter().any(|&(a, b)| f(a, b));
            let has_pad = |w: usize| pads.iter().any(|&(a, _)| a.0 == w);
            for &(a, b) in &pads {
                dest[ki][a.0][b.0] += 1;
            }
            let c = &mut n[ki];
            c[0] += pads.len();
            c[1] += (report.deals > 1) as usize;
            c[2] += any(&|a, b| opening(a.0) && b.0 == w8) as usize;
            c[3] += any(&|a, b| opening(a.0) && in_valley(b)) as usize;
            c[4] += any(&|_, b| in_valley(b)) as usize;
            c[5] += any(&|_, b| b.0 == w8 && b.1.0 == 5 && [54, 56, 58].contains(&b.1.1)) as usize;
            c[6] += report.deals;
            c[7] += report.content;
            c[8] += (0..state.worlds.len()).filter(|&w| !has_pad(w)).count();
            c[9] += !has_pad(start) as usize;
            // Variety: pairs, same-world pairs, pairs one airship apart (the
            // census walks `IDENTITY_SPINE`, so that is adjacent indices),
            // and distinct world pairs.
            let pairs: Vec<(usize, usize)> = pads
                .iter()
                .filter(|&&(a, b)| (a.0, a.1) < (b.0, b.1))
                .map(|&(a, b)| (a.0.min(b.0), a.0.max(b.0)))
                .collect();
            c[10] += pairs.len();
            c[11] += pairs.iter().filter(|&&(x, y)| x == y).count();
            c[12] += pairs.iter().filter(|&&(x, y)| y == x + 1).count();
            let mut distinct = pairs.clone();
            distinct.sort_unstable();
            distinct.dedup();
            c[13] += distinct.len();
        }
    }

    eprintln!("\n=== pad patterns, {maps} maps, {seeds} seeds ===");
    eprintln!(
        "  {:>2} {:>5} {:>7} {:>5} {:>8} {:>10} {:>7} {:>11} {:>7} {:>8} {:>9} {:>6} {:>6} {:>8}",
        "K",
        "pads",
        "redeal",
        "deals",
        "W1/2>W8",
        "W1/2>vall",
        "valley",
        "W8 54/56/58",
        "content",
        "no-pad/s",
        "start bare",
        "same",
        "neigh",
        "distinct"
    );
    for (ki, &k) in KS.iter().enumerate() {
        let c = n[ki];
        let sums: Vec<String> = c.iter().map(|x| x.to_string()).collect();
        println!("PADSUM,{maps},{k},{seeds},{}", sums.join(","));
        for (w, row) in dest[ki].iter().enumerate() {
            let row: Vec<String> = row.iter().map(|x| x.to_string()).collect();
            println!("PADDEST,{maps},{k},{w},{}", row.join(","));
        }
        let pct = |x: usize| 100.0 * x as f64 / seeds as f64;
        let per = |x: usize| x as f64 / seeds as f64;
        eprintln!(
            "  {k:>2} {:>5.1} {:>6.1}% {:>5.2} {:>7.1}% {:>9.1}% {:>6.1}% {:>10.1}% {:>7.1} {:>8.2} {:>8.1}% {:>5.1}% {:>5.1}% {:>8.2}",
            per(c[0]),
            pct(c[1]),
            per(c[6]),
            pct(c[2]),
            pct(c[3]),
            pct(c[4]),
            pct(c[5]),
            per(c[7]),
            per(c[8]),
            pct(c[9]),
            100.0 * c[11] as f64 / c[10].max(1) as f64,
            100.0 * c[12] as f64 / c[10].max(1) as f64,
            per(c[13]),
        );
    }
}

/// **What the anchor pair and the uncapped option do**, one arm per process
/// (`RULE`): `default` (cap plus [`super::graph::Knobs::anchor_span`]),
/// `noanchor` (the cap alone, the shape before the anchor) or `uncapped`
/// (the Uncapped Pad Jumps option). Every seed reports the required count,
/// the deals the content floor paid for, the content it kept, pad pairs and
/// whether a pad joins the first two chain worlds to the last; the first
/// `RULE_FAMILY_SEEDS` also get a census for route families.
/// `MAZE_GENERATE=1` builds generated maps.
///
/// Output: `RULE,arm,seed,required,deals,content,pairs,opening_w8,families`
/// (`-` for families past the census seeds).
///
/// ```sh
/// RULE=noanchor CENSUS_SEEDS=500 cargo test --release --lib pad_rule_census \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn pad_rule_census() {
    use super::routes::{families, pad_features, required_count};
    use std::time::Duration;
    let Some(raw) = load_rom() else { return };
    let env = |k: &str, d: u64| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let arm = std::env::var("RULE").unwrap_or_else(|_| "default".into());
    let knobs = match arm.as_str() {
        "default" => Knobs::default(),
        "noanchor" => Knobs { anchor_span: None, ..Default::default() },
        "uncapped" => Knobs { pad_jump_cap: u32::MAX, ..Default::default() },
        other => panic!("unknown RULE {other}"),
    };
    let k = env("RULE_K", 3) as u8;
    let family_seeds = env("RULE_FAMILY_SEEDS", 60);
    let params = CensusParams {
        samples: 500,
        guided: 20,
        hammers: 0,
        exact_cap: 20_000,
        exact_limit: Duration::from_secs(1),
        threads: env("RULE_THREADS", 0) as usize,
    };
    for seed in 0..census_seeds(100) {
        let (_, state, report) = generated(&raw, seed, &knobs, k);
        let required = required_count(&state).map_or(-1, |r| r as i64);
        let [pairs, _, opening, _] = pad_features(&state);
        let fams = if seed < family_seeds {
            families(&census(&state, &params, seed ^ 0x2007_00E5)).0.to_string()
        } else {
            "-".into()
        };
        println!(
            "RULE,{arm},{seed},{required},{},{},{pairs},{},{fams}",
            report.deals,
            report.content,
            u8::from(opening == 7),
        );
    }
}

// ---------------------------------------------------------------------------
// Maze Lite
// ---------------------------------------------------------------------------

/// **Under Maze Lite nothing crosses a group but the airship.** Every pad joins
/// two worlds of one group, and every lock is opened by a fortress of its own
/// group — read off the finished state, after relocation and the fill, so a
/// fortress that moved is judged where it ended up. The maze must still be
/// finishable.
///
/// Spines are shuffled the way `world_order` shuffles them, so Grass Land
/// lands at every spine position across the seeds and each grouping shape is
/// exercised.
#[test]
fn maze_lite_never_crosses_a_group() {
    let Some(raw) = load_rom() else { return };
    // As the pipeline deals it: Lite, at Telepad Reach's Standard.
    let knobs =
        Knobs { lite: true, pad_jump_cap: super::graph::LITE_PAD_JUMP_CAP, ..Knobs::default() };
    let mut exiled = 0usize;
    for seed in 0..census_seeds(8) {
        let (_, result) = census_build(&raw, seed);
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x117E);
        let mut spine: Vec<usize> = (0..7).collect();
        spine.shuffle(&mut rng);
        spine.push(7);
        let group = super::lite::groups(&spine);

        let (state, report) = super::generate(
            &result,
            &spine,
            super::DEFAULT_WANDS_REQUIRED,
            &knobs,
            SEALABLE_NEEDED,
            &mut rng,
        );
        assert!(
            report.spheres.solvable,
            "seed {seed} spine {spine:?}: unwinnable\n{}",
            report.spheres.spoiler()
        );
        for (from, to) in state.pad_edges() {
            assert_eq!(
                group[from.0], group[to.0],
                "seed {seed} spine {spine:?}: pad {from:?} -> {to:?} crosses a group"
            );
        }
        // World 8 keeps at least two fortresses however many moved out.
        let w8_forts = state.worlds[rom_data::W8_IDX]
            .slots
            .iter()
            .filter(|s| s.kind == SlotKind::Fortress)
            .count();
        assert!(w8_forts >= 2, "seed {seed}: World 8 kept only {w8_forts} fortresses");
        assert_eq!(state.exiles.len(), report.relocated.w8_out.len(), "seed {seed}");
        exiled += state.exiles.len();
        for lock in &state.locks {
            if let Some(f) = lock.fort {
                // A World 8 fortress moved out opens a World 8 lock, and its
                // group says so: `fort_group`, not the world it now sits in.
                if state.exiles.contains(&f) {
                    assert_eq!(
                        lock.world,
                        rom_data::W8_IDX,
                        "seed {seed}: an exile opens W{}",
                        lock.world + 1
                    );
                }
                assert_eq!(
                    state.fort_group(f),
                    group[lock.world],
                    "seed {seed} spine {spine:?}: lock in W{} opened by a fort in W{}",
                    lock.world + 1,
                    f.world + 1
                );
            }
        }
    }
    eprintln!("  {exiled} World 8 fortresses moved out over the run");
    assert!(exiled > 0, "no World 8 fortress ever moved out, so this proved nothing about exiles");
}

/// **Maze Lite against Full, over the same seeds and spines**, at both
/// Telepad Reach settings.
///
/// Per arm: how often the floors redealt, how often the key fill fell back to
/// the swap search, how often every deal was unsolvable (the spine-alone
/// fallback), the shortest-route bound the kept deal priced at, the time a
/// seed, and — for Lite — how often a group before World 8 shipped at 3 levels
/// or fewer, or at only its airship. No target numbers: it is read as deltas
/// against the Full arm. `MAZE_GENERATE=1` runs it on generated maps.
///
/// The figures that chose the Lite rules (cap 5, the per-group floor, the
/// entry-pad rule) are in `docs/world_maze_design.md`, "Maze Lite"; the arms
/// that lost were removed with their knobs.
///
/// ```sh
/// CENSUS_SEEDS=200 cargo test --release --lib maze_lite_census \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn maze_lite_census() {
    use super::graph::LITE_PAD_JUMP_CAP;
    use super::metrics::{ShortestBound, group_costs};
    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(50);
    let lite = |cap| Knobs { lite: true, pad_jump_cap: cap, ..Knobs::default() };
    let arms: Vec<(String, Knobs)> = vec![
        ("Full, standard".into(), Knobs::default()),
        ("Full, uncapped".into(), Knobs { pad_jump_cap: u32::MAX, ..Knobs::default() }),
        ("Lite, standard".into(), lite(LITE_PAD_JUMP_CAP)),
        ("Lite, uncapped".into(), lite(u32::MAX)),
    ];
    // Builds are the slow part and do not depend on the arm, so build once.
    let builds: Vec<(BuildResult, Vec<usize>)> = (0..seeds)
        .map(|seed| {
            let (_, result) = census_build(&raw, seed);
            let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x117E);
            let mut spine: Vec<usize> = (0..7).collect();
            spine.shuffle(&mut rng);
            spine.push(7);
            (result, spine)
        })
        .collect();

    eprintln!("\n=== Maze Lite census, {seeds} seeds, K=3, shuffled spines ===");
    eprintln!(
        "{:<22} {:>8} {:>7} {:>8} {:>8} {:>6} {:>6} {:>6} {:>6} {:>6}",
        "arm", "redealt", "deals", "fill-fb", "spine-fb", "min", "p10", "med", "mean", "pairs"
    );
    for (name, knobs) in &arms {
        let (mut redealt, mut deals, mut fill_fb, mut spine_fb, mut pairs) = (0, 0, 0, 0, 0);
        // Deals that ran out (all eight dealt, group floor still unmet), and time.
        let (mut ran_out, mut short_group) = (0usize, 0usize);
        // Shipped groups before World 8, measured whatever the floor asked:
        // seeds with one at 3 levels or fewer, and with one at just its airship.
        let (mut any_le3, mut any_le1) = (0usize, 0usize);
        let started = std::time::Instant::now();
        // Locks opened from another world, split by whether the fill fell back.
        let (mut cross_built, mut cross_fb) = (Vec::new(), Vec::new());
        let mut content: Vec<usize> = Vec::new();
        for (seed, (result, spine)) in builds.iter().enumerate() {
            let mut rng = ChaCha8Rng::seed_from_u64(seed as u64 ^ 0x5EED_1234);
            let (state, report) =
                super::generate(result, spine, 3, knobs, SEALABLE_NEEDED, &mut rng);
            redealt += usize::from(report.deals > 1);
            ran_out += usize::from(report.deals == super::MAX_DEALS);
            short_group += usize::from(report.group_shortfall > 0);
            deals += report.deals;
            fill_fb += usize::from(report.fill.fell_back);
            if report.fill.fell_back { &mut cross_fb } else { &mut cross_built }
                .push(report.fill.foreign_locks);
            // The spine-alone fallback ships no pads at all.
            spine_fb += usize::from(state.pad_edges().is_empty());
            pairs += state.pad_edges().len() / 2;
            if knobs.lite {
                let costs = group_costs(&state, &ShortestBound::new(&state));
                let before_w8 = &costs[..costs.len().saturating_sub(1)];
                any_le3 += usize::from(before_w8.iter().any(|&(c, _)| c <= 3));
                any_le1 += usize::from(before_w8.iter().any(|&(c, _)| c <= 1));
            }
            content.push(report.content);
        }
        content.sort_unstable();
        let n = content.len().max(1);
        let pct = |x: usize| 100.0 * x as f64 / n as f64;
        eprintln!(
            "{name:<22} {:>7.0}% {:>7.2} {:>7.0}% {:>7.0}% {:>6} {:>6} {:>6} {:>6.1} {:>6.2}",
            pct(redealt),
            deals as f64 / n as f64,
            pct(fill_fb),
            pct(spine_fb),
            content[0],
            content[n / 10],
            content[n / 2],
            content.iter().sum::<usize>() as f64 / n as f64,
            pairs as f64 / n as f64,
        );
        let avg = |v: &[usize]| v.iter().sum::<usize>() as f64 / v.len().max(1) as f64;
        eprintln!(
            "    all {} deals used: {:.0}%; shipped short of the group floor: {:.0}%; {:.1} ms a seed",
            super::MAX_DEALS,
            pct(ran_out),
            pct(short_group),
            started.elapsed().as_secs_f64() * 1000.0 / n as f64,
        );
        if knobs.lite {
            eprintln!(
                "    seeds with a group before W8 at <=3 levels: {:.0}%; at only its airship: {:.0}%",
                pct(any_le3),
                pct(any_le1)
            );
        }
        eprintln!(
            "    cross-world locks: {:.1} when the fill built it, {:.1} when it fell back",
            avg(&cross_built),
            avg(&cross_fb)
        );
    }
    eprintln!("  min/p10/med/mean = shortest-route bound of the kept deal, in levels");
}

/// **How many levels each Maze Lite group asks for**, by itself: the shortest
/// route's cost from the group's entry to its exit airship (the airship
/// counted), as [`super::metrics::ShortestBound::depths`] prices it. The
/// content floor only bounds the whole run, so this is where a group that is
/// nearly free (pad, pipe, airship) shows up.
///
/// ```sh
/// CENSUS_SEEDS=200 cargo test --release --lib maze_lite_group_census \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn maze_lite_group_census() {
    use super::graph::LITE_PAD_JUMP_CAP;
    use super::metrics::ShortestBound;
    let Some(raw) = load_rom() else { return };
    let seeds = census_seeds(50);
    let knobs = Knobs { lite: true, pad_jump_cap: LITE_PAD_JUMP_CAP, ..Knobs::default() };
    // Per group position (1st, 2nd, 3rd, then World 8): every seed's cost.
    let mut costs: Vec<Vec<u32>> = vec![Vec::new(); 4];
    for seed in 0..seeds {
        let (_, result) = census_build(&raw, seed);
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x117E);
        let mut spine: Vec<usize> = (0..7).collect();
        spine.shuffle(&mut rng);
        spine.push(7);
        let group = super::lite::groups(&spine);
        let (state, _) = super::generate(&result, &spine, 3, &knobs, SEALABLE_NEEDED, &mut rng);
        let bound = ShortestBound::new(&state);
        let depth = bound.depths();
        // Each group's exit: the airship of its last spine world, or the
        // castle for World 8.
        let mut exits: Vec<MazePos> = Vec::new();
        for (i, &w) in spine.iter().enumerate() {
            let last_of_group = spine.get(i + 1).is_none_or(|&n| group[n] != group[w]);
            if last_of_group {
                let target = state.worlds[w].target.expect("a spine world has a target");
                exits.push((w, target));
            }
        }
        let mut before = 0u32;
        for (g, exit) in exits.iter().enumerate() {
            let d = depth[bound.cell(*exit)];
            costs[g.min(3)].push(d.saturating_sub(before));
            before = d;
        }
    }
    eprintln!("\n=== Maze Lite, levels per group (airship counted), {seeds} seeds, K=3 ===");
    eprintln!(
        "{:<10} {:>5} {:>5} {:>5} {:>6} {:>8} {:>8}",
        "group", "min", "p10", "med", "mean", "<=1", "<=3"
    );
    for (g, v) in costs.iter_mut().enumerate() {
        v.sort_unstable();
        let n = v.len().max(1);
        let share = |k: u32| 100.0 * v.iter().filter(|&&c| c <= k).count() as f64 / n as f64;
        eprintln!(
            "{:<10} {:>5} {:>5} {:>5} {:>6.1} {:>7.0}% {:>7.0}%",
            ["1st", "2nd", "3rd", "World 8"][g],
            v[0],
            v[n / 10],
            v[n / 2],
            v.iter().map(|&c| c as f64).sum::<f64>() / n as f64,
            share(1),
            share(3),
        );
    }
    eprintln!("  <=1 = the group's airship and nothing else");
}

/// One real seed's per-group costs, through the shipping pipeline: the
/// [`maze_lite_group_census`] figure for a seed a player reported.
///
/// ```sh
/// LITE_FLAGS=SMB3R-... LITE_SEED=4242 cargo test --release --lib \
///     maze_lite_seed_groups -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn maze_lite_seed_groups() {
    use super::metrics::ShortestBound;
    let Ok(key) = std::env::var("LITE_FLAGS") else { return };
    let seed: u64 = std::env::var("LITE_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let options = crate::Options::from_flag_key(&key).expect("LITE_FLAGS decodes");
    let bytes = std::fs::read("roms/Super Mario Bros. 3 (USA) (Rev 1).nes").unwrap();
    crate::randomize_rom_with_overworld_capture(&bytes, seed, &options, None)
        .expect("the pipeline runs");
    let state = super::LAST_MAZE.with(|s| s.borrow_mut().take()).expect("a maze ran");
    // The spine, followed from the start along the airship edges.
    let mut spine = vec![state.start.0];
    while let Some(next) = state.edges.iter().find_map(|e| match *e {
        MazeEdge::Airship { from_world, to_world } if from_world == *spine.last()? => {
            Some(to_world)
        }
        _ => None,
    }) {
        spine.push(next);
    }
    let bound = ShortestBound::new(&state);
    let depth = bound.depths();
    let mut before = 0u32;
    for (i, &w) in spine.iter().enumerate() {
        let d = depth[bound.cell((w, state.worlds[w].target.expect("target")))];
        let last = spine.get(i + 1).is_none_or(|&n| state.group[n] != state.group[w]);
        eprintln!(
            "  spine {} = internal W{} group {}: depth at its airship/castle {d}{}",
            i + 1,
            w + 1,
            state.group[w],
            if last {
                format!("   <- group exit, cost {}", d.saturating_sub(before))
            } else {
                String::new()
            }
        );
        if last {
            before = d;
        }
    }
    for (from, to) in state.pad_edges().iter().filter(|(a, b)| a < b) {
        eprintln!("  pad W{} {:?} <-> W{} {:?}", from.0 + 1, from.1, to.0 + 1, to.1);
    }
    for f in &state.exiles {
        let pos = state.worlds[f.world]
            .slots
            .iter()
            .find(|s| s.kind == SlotKind::Fortress && s.section == f.section)
            .map(|s| s.pos);
        eprintln!("  World 8 fortress moved to internal W{} at {pos:?}", f.world + 1);
    }
}

/// [`maze_lite_group_census`] through the shipping pipeline: `LITE_FLAGS` over
/// `CENSUS_SEEDS` seeds, so a difference from the harness's maps shows.
#[test]
#[ignore]
fn maze_lite_pipeline_group_census() {
    use super::metrics::ShortestBound;
    let Ok(key) = std::env::var("LITE_FLAGS") else { return };
    let options = crate::Options::from_flag_key(&key).expect("LITE_FLAGS decodes");
    let bytes = std::fs::read("roms/Super Mario Bros. 3 (USA) (Rev 1).nes").unwrap();
    let seeds = census_seeds(50);
    let mut costs: Vec<Vec<u32>> = vec![Vec::new(); 4];
    let mut cheap: Vec<u64> = Vec::new();
    for seed in 0..seeds {
        crate::randomize_rom_with_overworld_capture(&bytes, seed, &options, None)
            .expect("the pipeline runs");
        let state = super::LAST_MAZE.with(|s| s.borrow_mut().take()).expect("a maze ran");
        let mut spine = vec![state.start.0];
        while let Some(next) = state.edges.iter().find_map(|e| match *e {
            MazeEdge::Airship { from_world, to_world } if from_world == *spine.last()? => {
                Some(to_world)
            }
            _ => None,
        }) {
            spine.push(next);
        }
        let bound = ShortestBound::new(&state);
        let depth = bound.depths();
        let (mut before, mut g) = (0u32, 0usize);
        for (i, &w) in spine.iter().enumerate() {
            if spine.get(i + 1).is_none_or(|&n| state.group[n] != state.group[w]) {
                let d = depth[bound.cell((w, state.worlds[w].target.expect("target")))];
                let cost = d.saturating_sub(before);
                if g < 3 && cost <= 1 {
                    cheap.push(seed);
                }
                costs[g.min(3)].push(cost);
                before = d;
                g += 1;
            }
        }
    }
    eprintln!("\n=== Maze Lite through the pipeline, {seeds} seeds, {key} ===");
    eprintln!(
        "{:<10} {:>5} {:>5} {:>5} {:>6} {:>8} {:>8}",
        "group", "min", "p10", "med", "mean", "<=1", "<=3"
    );
    for (g, v) in costs.iter_mut().enumerate() {
        v.sort_unstable();
        let n = v.len().max(1);
        let share = |k: u32| 100.0 * v.iter().filter(|&&c| c <= k).count() as f64 / n as f64;
        eprintln!(
            "{:<10} {:>5} {:>5} {:>5} {:>6.1} {:>7.0}% {:>7.0}%",
            ["1st", "2nd", "3rd", "World 8"][g],
            v[0],
            v[n / 10],
            v[n / 2],
            v.iter().map(|&c| c as f64).sum::<f64>() / n as f64,
            share(1),
            share(3),
        );
    }
    eprintln!("  seeds with a group 1-3 costing only its airship: {cheap:?}");
}

/// **Item gates and group costs through the pipeline**, Full against Lite, on
/// vanilla and generated maps. Per arm: how many item gates a seed installs,
/// how many key placement had to drop (no reachable site), and how cheap
/// each Lite group comes out. Starts from `LITE_FLAGS` (default: a plain maze
/// key) with Item Gates forced on.
///
/// ```sh
/// CENSUS_SEEDS=100 cargo test --release --lib maze_item_gate_census \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn maze_item_gate_census() {
    use super::metrics::{ShortestBound, group_costs};
    let Some(_) = load_rom() else { return };
    let bytes = std::fs::read("roms/Super Mario Bros. 3 (USA) (Rev 1).nes").unwrap();
    let key = std::env::var("LITE_FLAGS")
        .unwrap_or_else(|_| "SMB3R-3QQFQHRF000525AG00X000200R080".to_string());
    let mut base = crate::Options::from_flag_key(&key).expect("LITE_FLAGS decodes");
    base.item_gates = true;
    let seeds = census_seeds(50);
    eprintln!("\n=== item gates + group costs through the pipeline, {seeds} seeds ===");
    eprintln!(
        "{:<20} {:>9} {:>9} {:>13} {:>10} {:>10} {:>10} {:>10}",
        "arm", "gates", "dropped", "seeds w/drop", "g1<=3", "g2<=3", "g3<=3", "W8<=3"
    );
    for (name, lite, generated) in [
        ("Full, vanilla", false, false),
        ("Lite, vanilla", true, false),
        ("Full, generated", false, true),
        ("Lite, generated", true, true),
    ] {
        let mut options = base.clone();
        options.maze_lite = lite;
        options.generated_overworld = generated;
        let (mut installed, mut dropped, mut with_drop) = (0usize, 0usize, 0usize);
        let mut short = [0usize; 4];
        for seed in 0..seeds {
            crate::randomize_rom_with_overworld_capture(&bytes, seed, &options, None)
                .expect("the pipeline runs");
            let (i, d) = super::LAST_GATES.take().expect("item gates ran");
            installed += i;
            dropped += d;
            with_drop += usize::from(d > 0);
            let state = super::LAST_MAZE.with(|s| s.borrow_mut().take()).expect("a maze ran");
            if lite {
                let bound = ShortestBound::new(&state);
                for (g, (c, _)) in group_costs(&state, &bound).into_iter().enumerate() {
                    short[g.min(3)] += usize::from(c <= 3);
                }
            }
        }
        let pct = |x: usize| 100.0 * x as f64 / seeds.max(1) as f64;
        let groups = |g: usize| if lite { format!("{:.0}%", pct(short[g])) } else { "-".into() };
        eprintln!(
            "{name:<20} {:>9.2} {:>9.2} {:>12.0}% {:>10} {:>10} {:>10} {:>10}",
            installed as f64 / seeds as f64,
            dropped as f64 / seeds as f64,
            pct(with_drop),
            groups(0),
            groups(1),
            groups(2),
            groups(3),
        );
    }
    eprintln!("  gates/dropped = per seed; gN<=3 = seeds whose Nth group costs 3 levels or fewer");
}

/// Power-up gates in the model: a gated cell is a wall until every key in its
/// `needs` is held, a key level is a source at its cell, and a key placed
/// behind its own gate does not count.
mod powerup_gate_model {
    use super::super::{Gate, GateTarget, KeySource};
    use super::*;
    use crate::randomize::maze::key_sites::test_support::{load_rom, one_maze};
    use crate::randomize::maze::powerup_gate::PowerUp;
    use std::collections::HashSet;

    const LEAF: Key = Key::PowerUp(PowerUp::Leaf);
    const MUSHROOM: Key = Key::PowerUp(PowerUp::Mushroom);

    /// Every level and fortress cell in the maze, and which of them the
    /// castle cannot be reached without.
    fn required(
        state: &GlobalState,
        kind: overworld::build::SlotKind,
    ) -> (Vec<MazePos>, Vec<MazePos>) {
        let kind = &kind;
        let cells: Vec<MazePos> = state
            .worlds
            .iter()
            .filter(|w| state.in_maze[w.world_idx])
            .flat_map(|w| {
                w.slots.iter().filter(move |s| s.kind == *kind).map(move |s| (w.world_idx, s.pos))
            })
            .collect();
        let required = cells
            .iter()
            .copied()
            .filter(|&c| !state.spheres_with_blocked(&HashSet::from([c])).solvable)
            .collect();
        (cells, required)
    }

    #[test]
    fn a_gated_required_cell_needs_every_key_reached_before_it() {
        let Some(raw) = load_rom() else {
            eprintln!("SKIP: requires the ROM");
            return;
        };
        let mut tried = 0;
        for seed in 1..40u64 {
            let (_, _, mut state) = one_maze(&raw, seed);
            assert!(state.spheres().solvable, "seed {seed} is not solvable to begin with");
            let (levels, req) = required(&state, overworld::build::SlotKind::Level);
            // A required level with a level before it to hold the keys. The
            // first required level is sometimes the first level of all, and
            // then nothing is: the placement pass has to gate another one.
            let mut chosen = None;
            for &gate in &req {
                state.gates =
                    vec![Gate { target: GateTarget::Cell(gate), needs: vec![LEAF, MUSHROOM] }];
                assert!(
                    !state.spheres().solvable,
                    "seed {seed}: a keyless gate on {gate:?} let the run through"
                );
                // Where the player gets to with the gate shut: keys go there.
                let (_, reach) = state.spheres_and_reach();
                let before: Vec<MazePos> =
                    levels.iter().copied().filter(|&c| c != gate && reach.contains(c)).collect();
                if !before.is_empty() {
                    let behind: Vec<MazePos> =
                        levels.iter().copied().filter(|&c| !reach.contains(c)).collect();
                    chosen = Some((gate, before, behind));
                    break;
                }
            }
            let Some((gate, before, behind)) = chosen else { continue };
            state.gates =
                vec![Gate { target: GateTarget::Cell(gate), needs: vec![LEAF, MUSHROOM] }];
            tried += 1;

            // One key is not enough: the gate needs both.
            state.sources = vec![KeySource { pos: before[0], key: LEAF }];
            assert!(!state.spheres().solvable, "seed {seed}: half the keys opened the gate");

            state.sources.push(KeySource { pos: *before.last().unwrap(), key: MUSHROOM });
            assert!(
                state.spheres().solvable,
                "seed {seed}: both keys before the gate did not open it"
            );

            // A key behind its own gate is never collected.
            if let Some(&b) = behind.first() {
                state.sources = vec![
                    KeySource { pos: before[0], key: LEAF },
                    KeySource { pos: b, key: MUSHROOM },
                ];
                assert!(!state.spheres().solvable, "seed {seed}: a key behind its gate opened it");
            }
        }
        assert!(tried >= 10, "only {tried} seeds had a required level");
    }

    #[test]
    fn a_gated_fortress_is_not_beaten_until_its_keys_are_held() {
        let Some(raw) = load_rom() else {
            eprintln!("SKIP: requires the ROM");
            return;
        };
        let (_, _, mut state) = one_maze(&raw, 7);
        let (forts, _) = required(&state, overworld::build::SlotKind::Fortress);
        let fort = forts[0];
        state.gates = vec![Gate { target: GateTarget::Cell(fort), needs: vec![LEAF] }];
        let s = state.spheres();
        assert!(!s.solvable, "a gated fortress counted as beaten");
        assert!(!s.unbeaten.is_empty());

        let (_, reach) = state.spheres_and_reach();
        let (levels, _) = required(&state, overworld::build::SlotKind::Level);
        let key_at = levels.into_iter().find(|&c| reach.contains(c)).expect("a level before it");
        state.sources = vec![KeySource { pos: key_at, key: LEAF }];
        assert!(state.spheres().solvable, "its key did not let the fortress be beaten");
    }
}
