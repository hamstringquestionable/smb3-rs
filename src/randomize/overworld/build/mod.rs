//! Phase 3 of the overworld pipeline: the overworld builder. Takes the
//! picked-up maps (blank path tiles) and places levels, fortresses, pipes,
//! locks, and hammer-bro fillers, producing the `BuildResult` the writer
//! stamps onto the ROM.
//!
//! ## Design charter (2026-07-30 session; the "choice-first rebuild")
//!
//! - **Tool roles.** The lock is the shaper (a fort on the forced path zeroes
//!   its lock's ROUTING value — the player opens it regardless; the lock still
//!   reports the fort, see "What the map must communicate" below). Forts
//!   belong off the path. Pipes are a primary routing tool, not defensive
//!   filler. Level moves are a final tweak, not an early shaper.
//! - **Reorderable phases.** Every placement pass is a [`Phase`]: take the
//!   [`WorldState`], change it, report what you did. The pipeline is a plain
//!   list, so the schedule is data — reordering it (even per seed) is a
//!   caller decision, not a rewrite.
//! - **Soft preferences over hard rules.** Only true safety is hard
//!   (completability, secret-exit safety). Notable structures — an ungated
//!   shortcut, an open goal, a decoy lock — are measured rates to be tuned
//!   rare, not banned: a rare surprise is a good gameplay moment.
//! - **Knob-free placement, measured judgment.** The placement phases are
//!   uniform-random; all judgment concentrates in the [`shaping`] loop and
//!   is justified by the census tables in the test suite.
//!
//! ## What the map must communicate
//!
//! Rules the route metric cannot score, and must not be optimized against.
//! The scorer measures whether a route is worth walking; nothing in it
//! measures whether the player can READ the map, which is a separate
//! obligation and not a lesser one. Choice is not exclusively a route metric
//! (issue #164).
//!
//! - **Every fort has a lock.** Not an aesthetic preference — it is how the
//!   player reads the map. A lock breaking is the only feedback that says
//!   "that is what the fort did", and a lock that does NOT break says "you
//!   beat a different one". [`Locks`] already enforces this by REMOVING a
//!   fort that can find no lock site rather than shipping a lockless one.
//! - **Fort and lock counts are player-facing information, and the
//!   distribution is conserved.** W8 always holds 4; W1-W7 hold 1-3 each with
//!   the total always 13 ([`capacity::redistribute_fortresses`]). One lock per
//!   fort means a world's lock count reveals its fort count before the forts
//!   are found, and what a player has already seen constrains what remains.
//!   That deduction is gameplay. Anything that breaks the correspondence takes
//!   it away silently — the player has no way to notice the information went
//!   bad.
//! - **A lock that gates nothing is not a defect.**
//!   [`WorldState::zero_gate_locks`] measures ROUTING value only; the count is
//!   a diagnostic, never a score to drive to zero. Such a lock still reports
//!   its fort, and it is a DECOY candidate: a player seeing a fort and a lock
//!   near each other reasonably guesses they are paired and plans to skip
//!   content on that guess. Being wrong and having to circle back is a real
//!   decision, not a bug. It only works while the guess is usually right, so
//!   like the other notable structures above it is a tuned rate, not a
//!   default.
//! - **Forts stay off the path to the goal** for two independent reasons: a
//!   fort on the forced path zeroes its lock's routing value, AND it forfeits
//!   the decoy read — a player cannot be misled about a fort they were always
//!   going to play.
//! - The cost model already encodes the player's own preference: a fort costs
//!   5 against a level's 3 ([`route_choice`]). A player would rather play a
//!   level, and the scorer agrees.
//!
//! **Not a builder goal: the vanilla recovery shortcut.** In vanilla a fort's
//! real payoff is game-over recovery — opened locks persist through a game
//! over while cleared levels reset, so a restart skips the stretch already
//! beaten. Our locks are a deliberate repurposing as route shapers.
//! Choice-shaped layouts are unlikely to also make good recovery shortcuts,
//! and chasing both would trade away the one we can measure. Take it when it
//! falls out for free; do not build for it, and do not add a metric for it —
//! a number nobody acts on is confusion.
//!
//! ## Pipeline
//!
//! Per world: [`Connectivity`] (bridge islands with pipe pairs) →
//! [`Levels`] → [`Forts`] → [`Locks`] → [`Shaping`] (the diagnosis-driven
//! improvement loop) → [`SparePipes`] (the full vanilla pipe budget is
//! always spent; the guard steers where), wrapped in
//! [`run_shaped_with_web_retries`] (a world that finishes below the C1
//! floor redeals its pipe web). Then across worlds: the
//! secret-exit-safety backstop, hammer-bro fill, toad-house / spade
//! promotion, and wandering-sprite redistribution.
//!
//! Module layout: [`state`] holds the core definitions (world state, phase
//! unit); [`sources`] loads worlds (pickup input, vanilla ROM reader,
//! adapter); [`metrics`] is the measuring stick every phase and census
//! reads through; [`route_choice`] is the underlying route scorer;
//! [`capacity`] owns budgets and the cross-world promotion post-passes;
//! [`progression`] is the older required-progression analyzer (censuses).

use std::collections::{HashMap, HashSet};

use rand::Rng;
use rand::RngCore;
use rand::seq::{IndexedRandom, SliceRandom};

use crate::rom::Rom;

use crate::randomize::overworld::helpers::{LOCKABLE_TILES, find_target};
use crate::randomize::overworld::map_walker::{
    Reach, walk_map, walk_reachable, walk_reachable_blocked,
};
use crate::randomize::overworld::node_catalog::{NodeCatalog, NodeKind};
use crate::randomize::overworld::pickup::{PickupResult, blank_tile_for};
use crate::randomize::rom_data::{
    self, BACKGROUND_TILES, Grid, Pos, TILE_BONUS_GAME, TILE_FORTRESS, TILE_NODE, TILE_PIPE,
    TILE_TOAD_HOUSE, TeleportEdge,
};

mod capacity;
mod connectivity;
mod forts;
mod hammer_bros;
mod islands;
mod levels;
mod locks;
mod march;
mod metrics;
mod progression;
mod route_choice;
mod shaping;
mod sources;
mod spare_pipes;
mod state;
mod types;

#[cfg(test)]
mod builder_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod topography;

use capacity::{SPADE_BUDGET, assign_hb_sprites, promote_hb_slots};

// Public API consumed by the randomizer, the writer, and the feature
// modules that post-process the build (hands, troll pipes).
pub(crate) use capacity::{LEVEL_SPREAD_EXPONENT, VANILLA_LEVEL_COUNT};
pub(crate) use capacity::{
    RESERVED_DYNAMIC_SLOTS, VANILLA_PIPE_PAIRS, bfs_ordered, deal_c1_floors, distribute_levels,
    fixed_positions_for_world, prepare_capacities, redistribute_fortresses,
};
// The engine mirror the row-7/8 rule and `completion_bits` both read — see the
// note in `rom_data::tiles` on why a table mirror stays with its reader. Not a
// test-only export any more, and not native-only either: `completion_bits`
// packs against it at build time, in every build, since the world maze became
// a real option rather than a testrom-only experiment.
pub(crate) use capacity::is_completion_unsafe;
use route_choice::{
    C1_FLOOR, COST_LEVEL, DEFAULT_SLACK, RouteChoice, SHAPING_SLACK, analyze_route_choice,
};
pub(crate) use types::{
    BuildFlags, BuildResult, BuiltWorld, CapacityPrep, FortRef, LockAssignment, OverworldData,
    stamp_slots,
};
pub(crate) use {types::LockHint, types::SlotAssignment, types::SlotKind};

// The phase set and its harness surface.
use connectivity::Connectivity;
use forts::Forts;
use hammer_bros::HammerBroFill;
use levels::Levels;
pub(crate) use locks::{Locks, SECRET_EXIT_SLOTS_NEEDED, ensure_secret_exit_safe};
use metrics::measure_world;
use shaping::Shaping;
use sources::{allot_budgets, from_pickup};
use spare_pipes::SparePipes;
pub(crate) use state::{Phase, PhaseReport, WorldState, row78_partner, run_schedule};

// Test-only measurement surface: the census/probe harness in the test
// modules and the diagnostic dumps.
#[cfg(test)]
use capacity::{C1_FLOOR_BAND, roll_bridges_out};
#[cfg(test)]
use progression::{
    PipeClass, analyze_required_progression, classify_pipes, dump_required_progression,
    hammer_skip, island_count, level_adjacency_pairs, start_goal_express_pipe,
};
#[cfg(test)]
pub(crate) use route_choice::BREAKABLE_ROCKS;
#[cfg(test)]
use route_choice::dump_route_choice;
pub(crate) use sources::from_built;
#[cfg(test)]
use sources::from_vanilla;

/// Pipe-web redeals allowed beyond the first attempt when the finished
/// world ends below the C1 floor. Retries fire only on the few percent of
/// worlds that finish sub-floor, so the cost is a handful of extra shaped
/// runs per hundred seeds — census-watched, like everything else.
const WEB_RETRIES: usize = 4;

/// The full shaped pipeline for one world, with pipe-web redeals — the
/// answer to the sub-floor tail (2026-07-31 diagnosis). A world that
/// finishes below the C1 floor is almost always one unlucky connectivity
/// draw: a bridge mouth cheap from the start turns the goal into a 1-2 pipe
/// express, and no shaping move can price a trunk that short (the
/// SAS-swapped W4/W7 goals — a former start pocket, two tiny walk-arms, two
/// mandatory bridges — are where the draw goes bad ~1 seed in 9). No
/// placement bias and no repair move: restore the placement, pick up the
/// pipe web ONLY (levels and forts keep their spots — layout diversity is
/// the scarcest currency), and redeal connectivity + locks + shaping on a
/// fresh uniform web. Screen the outcome, not the proposal. The same
/// screen enforces the full fort roster (a removed fort is deleted
/// content). If every attempt fails, the best by (full forts, C1, routes
/// in band) is kept.
fn run_shaped_with_web_retries(state: &mut WorldState, rng: &mut dyn RngCore) {
    run_schedule(state, &[&Connectivity, &Levels, &Forts], rng);
    let placement = state.snapshot();
    run_schedule(state, &[&Locks, &Shaping, &SparePipes], rng);

    let mut best: Option<((bool, u32, usize), state::WorldSnapshot)> = None;
    let mut redeals = 0usize;
    loop {
        let m = measure_world(state);
        // Full fort roster is an invariant, not a preference: the Locks
        // phase removes a fort only when NO lock placement keeps the world
        // completable, and a removed fort is deleted content (its fortress
        // level leaves the game — measured 2 events per 80k worlds, both on
        // webs that also failed the floor). Such a web redeals like any
        // other degenerate web.
        let full_forts = state.fort_count() == state.fort_budget;
        if (m.c1 >= state.c1_floor && full_forts) || redeals >= WEB_RETRIES {
            if let Some((key, snap)) = &best
                && (full_forts, m.c1, m.routes_in_band) < *key
            {
                state.restore(snap);
            }
            if redeals > 0 {
                let kept = measure_world(state);
                state.log.push(PhaseReport {
                    phase: "web_retry",
                    actions: vec![format!(
                        "{redeals} redeal(s): kept C1 {}, routes {}, forts {}/{}",
                        kept.c1,
                        kept.routes_in_band,
                        state.fort_count(),
                        state.fort_budget,
                    )],
                });
            }
            return;
        }
        let key = (full_forts, m.c1, m.routes_in_band);
        if best.as_ref().is_none_or(|(k, _)| key > *k) {
            best = Some((key, state.snapshot()));
        }
        redeals += 1;
        state.restore(&placement);
        state.pickup_pipes();
        run_schedule(state, &[&Connectivity, &Locks, &Shaping, &SparePipes], rng);
    }
}

/// Execute Phase 3: build slot assignments for all 8 worlds.
pub(crate) fn build<R: Rng>(
    rom: &Rom,
    data: &OverworldData,
    rng: &mut R,
    flags: BuildFlags,
) -> BuildResult {
    // Per-seed budgets: fortresses via redistribute_fortresses (W8 keeps 4;
    // W1-W7 roll 1-3 with the 13-fort total conserved), levels distributed
    // by compressed capacity shares.
    let (level_counts, fort_counts, c1_floors) =
        allot_budgets(data.catalog, data.pickup, &flags, rng);

    // How many of W8's four locks land on the bridge approach to Bowser's
    // castle. Rolled here with the other per-seed budgets, because that is
    // what it is: a lock budget for one row.
    let bridges_out = capacity::roll_bridges_out(rng);

    let mut states: Vec<WorldState> = (0..8)
        .map(|wi| {
            let mut state = from_pickup(data.catalog, data.pickup, wi, &flags);
            state.level_budget = level_counts[wi];
            state.fort_budget = fort_counts[wi];
            state.c1_floor = c1_floors[wi];
            state
        })
        .collect();
    states[rom_data::W8_IDX].bridges_out = bridges_out;

    for state in &mut states {
        run_shaped_with_web_retries(state, rng);
    }

    // Cross-world invariant: at least one lock somewhere must be
    // secret-exit-safe — the writer parks the 1-F fortress level (whose
    // secret exit skips the lock-opening FX) on it.
    let _ = ensure_secret_exit_safe(&mut states, rng);

    // Every leftover reachable blank becomes a HammerBro slot: the pointer
    // table pool the writer fills, and the promotion stock below.
    for state in &mut states {
        run_schedule(state, &[&HammerBroFill], rng);
    }

    let mut worlds: Vec<BuiltWorld> = states.iter().map(|s| s.to_built()).collect();
    // Every world's sprite slots, from the ROM as the map source left it.
    // Slot 1 joins the capacity when autoscroll removal retires the airship;
    // World 7 holds two back for the plants when Piranha Shuffle Off pins
    // them there on generated maps.
    for w in &mut worlds {
        w.sprites = crate::randomize::overworld::sprite_slots::WorldSprites::read(rom, w.world_idx);
        if flags.airship_slot_free {
            w.sprites.open_airship_slot();
        }
        if flags.reserve_plant_slots && w.world_idx == 6 {
            w.sprites.reserve_for_plants(2);
        }
        // World 8's level tank moves into slot 0 (vanilla parks an unused HELP
        // there), freeing slot 2 for the Hammer Bros. The writer positions it
        // there (`writer::sprites::W8_ARMY_SPRITES`).
        if w.world_idx == 7 {
            assert!(
                w.sprites.take_w8_help_slot(2),
                "World 8's slot 0 is not the parked HELP, or slot 2 is not its tank"
            );
        }
    }

    // Toad houses promote first so the smaller, less flexible 22-entry budget
    // lands before spades scramble for the remaining HammerBro slots.
    promote_hb_slots(
        &mut worlds,
        data,
        rng,
        |k| matches!(k, NodeKind::ToadHouse),
        SlotKind::ToadHouse,
        None,
    );
    promote_hb_slots(
        &mut worlds,
        data,
        rng,
        |k| matches!(k, NodeKind::BonusGame),
        SlotKind::BonusGame,
        Some(SPADE_BUDGET),
    );

    // Redistribute the wandering Hammer Bro sprites across all worlds (random
    // 1-3 per world, summing to the vanilla total). Runs last so the HammerBro
    // slots it selects from are final (Toad House / spade promotion already
    // consumed any it needed). Decided here; the writer stamps the ROM tables.
    if flags.shuffle_hammer_bros {
        assign_hb_sprites(data.pickup, &mut worlds, flags.world_maze, rng);
    }

    BuildResult { worlds, fort_counts, withheld: Vec::new() }
}

/// Fort `section` values must be a dense `0..section_count`: the writer pairs
/// each lock to its fortress by index, and the route scorer lays out its
/// cleared-mask bits the same way. Placement assigns them densely, but the
/// Locks phase may remove an unlockable fort (rare), leaving a hole, so it
/// calls this straight after: renumber in placement order and remap the locks.
fn renumber_fort_sections(state: &mut WorldState) {
    let remap: HashMap<usize, usize> = state
        .slots
        .iter()
        .filter(|s| s.kind == SlotKind::Fortress)
        .enumerate()
        .map(|(new, s)| (s.section, new))
        .collect();
    for slot in &mut state.slots {
        if slot.kind == SlotKind::Fortress {
            slot.section = remap[&slot.section];
        }
    }
    for lock in &mut state.locks {
        // Renumbering is this world's business. The guard is honest rather than
        // load-bearing: the maze is the only thing that pairs a lock with a
        // fortress elsewhere, and it runs long after the build.
        debug_assert_eq!(lock.fort.world, state.world_idx, "a foreign fort during the build");
        lock.fort.section = remap[&lock.fort.section];
    }
}
