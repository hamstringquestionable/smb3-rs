//! Forts phase — place the world's fortresses.
//!
//! Uniform-random over legal blanks, same shared rules as levels and pipe
//! endpoints, with two preferences: a fort may not take a blank the player
//! cannot walk around, and half the time it goes to an empty pipe island
//! (below). Everything else the shipping builder used to do here (dead-end
//! aesthetics, rescue duty) still does not exist.
//!
//! **Why the off-the-path preference.** A fort the player is forced through is a
//! wasted lock — they play it because it is in the way and its lock opens
//! with no decision made (the charter's cardinal sin, issue #163). The
//! forbidden blanks are exactly the cut vertices between start and goal, so
//! [`WorldState::forced_positions`] answers it directly; it is asked once
//! per phase because the answer depends on terrain and the pipe web alone,
//! never on what has been placed.
//!
//! Argued from the census as this module promised, not assumed
//! (`docs/choice_first_charter.md`, "Forts on the forced path"): uniform
//! placement left 24% of forts forced and the shaping loop could not repair
//! them, while the free pool covered every world's fort budget in 8000 out
//! of 8000 world-builds. With no seed ever short of safe blanks the
//! preference needs no rate and no fallback rule — the guard below fires
//! only if a future map ever runs the pool dry.
//!
//! **Empty pipe islands first.** A pipe island with nothing on it is a trip
//! for nothing; a fort is the best thing such an island can hold (user
//! ranking, 2026-12: fort, then Hammer Bro, then toad house, barely above a
//! level). So while a pipe island — reached by a pipe, not the start's or
//! the goal's — holds no fort, toad house or bonus game, each fort has an
//! [`ISLAND_FIRST`] chance of being placed on one (one fort per island,
//! every other rule here still applied), and otherwise takes the uniform
//! pick. A chance, not a rule: islands holding the forts every time would be
//! a pattern players learn (user, 2026-12). One rule for every world, W7's
//! maze included — there most land is pipe islands, so forts mostly land on
//! one anyway.
//!
//! Measured over 1000 seeds, generated terrain (none / always / half): W3
//! forts on a pipe island 10% / 39% / 32%, W6 1% / 17% / 13%; route-census
//! linearity unchanged within noise (generated overall 8.3% -> 7.9%).
//!
//! Forts carry a plain **fort id** in `SlotAssignment.section`, assigned in
//! placement order. It exists only to pair each fort with its lock (a ROM
//! mechanic: the fort's Boom-Boom ordinal indexes the world FX list — the
//! write phase makes ids and ordinals agree). There is NO ordering
//! semantics: the lock invariants are order-free (beat-what-you-reach
//! fixpoint), unlike the shipping builder's "sections beaten in order"
//! linearization, which is deliberately not carried over.

use super::*;

use rand::seq::IndexedRandom;

/// Chance each fort takes the empty-island preference when one is open.
const ISLAND_FIRST: f64 = 0.5;

pub(crate) struct Forts;

impl Phase for Forts {
    fn name(&self) -> &'static str {
        "forts"
    }

    fn run(&self, state: &mut WorldState, rng: &mut dyn RngCore) -> PhaseReport {
        let mut actions = Vec::new();

        // Asked once: placing content never changes who is a cut vertex.
        let mut candidates = state.legal_blanks();
        let forced: HashSet<Pos> = state.forced_positions(&candidates).into_iter().collect();
        // Forced blanks are held back, not thrown away: when the unforced ones
        // run out before the budget does, the rest go on the path rather than
        // the world shipping a fort short (which every web redeal would repeat,
        // since a redeal keeps the forts).
        let mut on_path: Vec<Pos> = Vec::new();
        if candidates.iter().any(|p| !forced.contains(p)) {
            on_path = candidates.iter().copied().filter(|p| forced.contains(p)).collect();
            candidates.retain(|p| !forced.contains(p));
        } else if !forced.is_empty() {
            actions.push(format!(
                "no unforced blank among {} candidates — placing on the path",
                candidates.len(),
            ));
        }
        let mut placed = 0usize;

        // Empty pipe islands, by island id (see the module doc).
        let (pocket, _) = islands::pocket_map(state);
        let home = |p: Option<Pos>| p.and_then(|p| pocket.get(&p).copied());
        let (start_isl, goal_isl) = (home(state.start), home(state.target));
        let mut empty: HashSet<usize> = state
            .pipe_pairs
            .iter()
            .flat_map(|&(a, b)| [a, b])
            .filter_map(|p| pocket.get(&p).copied())
            .filter(|&i| Some(i) != start_isl && Some(i) != goal_isl)
            .collect();
        for s in &state.slots {
            if matches!(s.kind, SlotKind::Fortress | SlotKind::ToadHouse | SlotKind::BonusGame)
                && let Some(i) = pocket.get(&s.pos)
            {
                empty.remove(i);
            }
        }
        let mut on_islands = 0usize;

        while placed < state.fort_budget {
            if candidates.is_empty() && !on_path.is_empty() {
                actions.push(format!(
                    "only {placed} unforced blanks fit — placing the rest on the path",
                ));
                candidates = std::mem::take(&mut on_path);
            }
            let island: Vec<Pos> = candidates
                .iter()
                .copied()
                .filter(|p| pocket.get(p).is_some_and(|i| empty.contains(i)))
                .collect();
            let prefer = !island.is_empty() && rng.random_bool(ISLAND_FIRST);
            let pool = if prefer { &island } else { &candidates };
            let Some(&pos) = pool.choose(rng) else {
                actions.push(format!(
                    "stuck: {placed}/{} forts placed, no legal blanks left",
                    state.fort_budget,
                ));
                break;
            };
            state.slots.push(SlotAssignment {
                pos,
                kind: SlotKind::Fortress,
                section: placed, // fort id — pairing only, no order semantics
                is_hand_trap: false,
                is_troll_pipe: false,
                is_pyramid: false,
                pin: None,
                lock_hint: LockHint::default(),
            });
            placed += 1;
            if let Some(i) = pocket.get(&pos) {
                on_islands += usize::from(empty.remove(i));
            }
            candidates.retain(|&c| c != pos && Some(c) != row78_partner(pos));
            on_path.retain(|&c| Some(c) != row78_partner(pos));
        }

        actions.push(format!(
            "done: {placed}/{} forts placed ({on_islands} on empty pipe islands), {} forced blanks excluded",
            state.fort_budget,
            forced.len(),
        ));
        PhaseReport { phase: self.name(), actions }
    }
}
