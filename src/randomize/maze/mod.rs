//! World maze — the generator, and the fixpoint that decides whether what it
//! generated is winnable.
//!
//! `docs/world_maze_design.md` is the design record. [`generate`] is the entry
//! point a shipped run calls; everything else here is what it is built out of.
//!
//! ## What it does
//!
//! [`GlobalState`] wraps eight finished [`WorldState`]s plus a directed edge
//! set (telepads, and the airship spine). [`GlobalState::spheres`] runs
//! `WorldState::completable_sealed` one level up — close every lock, walk all
//! eight grids at once, beat every fort the walk reaches, open the locks those
//! forts hold, repeat — and returns the per-sphere spoiler log rather than a
//! bool.
//!
//! Everything the fixpoint rests on is **monotone**: pads are permanent, forts
//! are permanent, and the spine is repeatable because neither `TILE_AIRSHIP`
//! nor `TILE_BOWSER` appears in `Map_Removable_Tiles` or
//! `Map_Completable_Tiles`, so the engine never marks them.
//!
//! The map walker reads rocks as walls, so this **is** the zero-hammer run
//! (invariant 2) and no separate mode is needed for it.
//!
//! ## The null model is history, not code
//!
//! Build-order step 1 shipped a uniform pad placer so the charter's null-model
//! baselines could be measured ("what happens if we connect eight worlds and
//! change nothing else"). Those numbers are in the design doc and the placer is
//! **deleted**: it emitted unpaired one-way pads landing on arbitrary slots, a
//! shape [`graph`] can no longer produce, so a census over it measured a maze
//! this module cannot emit. The baseline every later lever was argued against
//! is the table in the doc, not a second placer kept alive to reproduce it.

use rand::Rng;

use std::collections::{HashMap, HashSet};

use super::rom_data::{self, Grid, Pos};
use crate::randomize::maze::item_keys::Key;
use crate::randomize::overworld::build::{
    BuildResult, FortRef, LockHint, SlotKind, WorldState, from_built, stamp_slots,
};
use crate::randomize::overworld::map_walker::walk_reachable_blocked;
use walk::{MazePos, MazeWorld, walk_maze};

// --- The generator: a model pass over the builder's result, no ROM writes ---
mod fill;
pub(crate) mod graph;
// Maze Lite: which worlds may be joined. Full maze is one group.
mod lite;
// How long a generated maze is, in levels.
//
// It began as a measurement instrument and [`CONTENT_FLOOR`] promoted it:
// [`generate`] now prices every deal with [`metrics::shortest_lower_bound`] and
// redeals the short ones, so this runs on the shipping path. The rest of the
// module is still census-only.
mod metrics;
mod relocate;
mod roles;
#[cfg(test)]
mod routes;
#[cfg(test)]
mod tests;

#[cfg(test)]
thread_local! {
    /// The last maze the pipeline generated on this thread, so a census can
    /// measure the maze a real seed and flag key produce rather than one built
    /// by its own harness. Filled by `pipeline::stages::maze_model`.
    pub(crate) static LAST_MAZE: std::cell::RefCell<Option<GlobalState>> =
        const { std::cell::RefCell::new(None) };
    /// The item gates the last pipeline run installed and how many of them
    /// key placement dropped, for the item-gate census. Filled by
    /// `pipeline::stages::maze_model` when `item_gates` is on.
    pub(crate) static LAST_GATES: std::cell::Cell<Option<(usize, usize)>> =
        const { std::cell::Cell::new(None) };
}
mod walk;
pub(crate) mod writer;

// --- The ROM side: engine patches the mode installs after the writer ---
// World-maze phase 1: the packed per-world completion-bit storage the
// two-world swap in [`world_persist`] has to become. Reached on both targets:
// `randomize_inner` applies it whenever `world_maze` is set, and the web app
// offers that option.
pub(crate) mod completion_bits;
// World-maze: map objects a world has already lost stay lost. `Map_Init`
// rebuilds all nine of a world's object slots from ROM on every entry, so
// without this a beaten Hammer Bro is standing there again when you come back.
mod map_objects;
// The world maze's state map, in the cartridge WRAM SMB3 already carries —
// the one place its SRAM addresses are decided. Not battery-backed: nothing
// sets the iNES battery bit, so this survives a reset, not a power-off.
mod maze_state;
// Two players, two worlds: in the maze each player keeps the world they are
// standing in, and the turn hand-over carries the map with it. One-player mode
// never reaches the new path. Its SRAM byte pair is [`maze_state`]'s.
pub(crate) mod player_worlds;
// The world maze's goal gate: a wall on World 8's bridge that stands until
// the player holds K of the seven wands, plus the counter that the wands are
// counted in. See `docs/world_maze_design.md`, "The wand gate".
pub(crate) mod wand_gate;
pub(crate) mod wand_readout;
// On-clear triggers: "beat the level on this cell, set this flag", one table
// row per trigger, scanned after every ordinary level clear. Reached through
// the hook on map operation 8 (`lock_keys::install_on_clear`).
pub(crate) mod on_clear;
// Wandom: K rolled per seed and hidden behind one optional level drawn as a
// pyramid; beating it reveals the count — an `on_clear` row.
pub(crate) mod wandom;
// Hidden world numbers: every "WORLD n" reads `×` until a second obelisk is
// beaten — another `on_clear` row, placed by Wandom's rule.
pub(crate) mod hidden_worlds;
// World-maze persistence: a world you leave is the world you come back to.
// Applied by `randomize_inner` on both targets whenever `world_maze` is set —
// it was `testrom`-only while the mode was still a POC.
pub(crate) mod world_persist;
// World-maze fast travel: the warp whistle hops between worlds the player has
// already stood on the start tile of. Its SRAM map is [`maze_state`]'s.
pub(crate) mod world_travel;

// --- Item gates: keys, where they go, and the canoe gate they open ---
// Don't hand the player a second Anchor when it is a permanent key.
pub(crate) mod anchor_dedup;
// The canoe as a lock and the Anchor as its key: boats park out of reach and
// only an anchor used from the inventory, while standing on a dock, calls one
// alongside. World-maze only — in a fixed world order the key would have to
// sit in front of its own lock.
pub(crate) mod canoe_gate;
mod item_keys;
pub(crate) mod key_placement;
pub(crate) mod key_sites;
// The power-up gate: `?` blocks pay a coin until that power-up's key level is
// beaten. Its unlock bits are [`maze_state`]'s last byte.
pub(crate) mod powerup_gate;
// Where power-up gates and their key levels go in a finished maze.
pub(crate) mod powerup_placement;

// --- Hints ---
// Under some-hints, every other away fortress and the lock it opens share a
// corner nub, halving the fortresses a stuck player has to try.
pub(crate) mod away_family;

/// A directed edge the engine can traverse repeatedly.
#[derive(Clone, Copy, Debug)]
pub(crate) enum MazeEdge {
    /// A telepad: step on `from`, arrive at `to`. One-way by construction —
    /// a two-way link is two pads and two arrival ids.
    Pad { from: MazePos, to: MazePos },
    /// The spine: clearing `from_world`'s airship deposits the player on
    /// `to_world`'s start tile.
    Airship { from_world: usize, to_world: usize },
}

/// A lock in the maze. Unlike `LockAssignment` its fort may live in any world.
#[derive(Clone, Debug)]
struct MazeLock {
    world: usize,
    pos: Pos,
    /// The fort that opens it.
    ///
    /// `None` means **the lock is not installed** — the tile is left as open
    /// path. It is not "a lock nothing opens": a permanently sealed gate is a
    /// thing the generator must never produce, and making the empty case the
    /// harmless one means a half-finished fill degrades to a more open maze
    /// rather than an unwinnable one. It does leave that lock's fortress
    /// opening nothing, which [`stamp_into`] refuses.
    fort: Option<FortRef>,
}

/// The airship order every null-model measurement uses: worlds in ROM order.
/// The last entry must hold Bowser's castle, which is the goal.
///
/// Test-only. A shipped run takes its spine from `world_order`'s table, which
/// is the whole reason the mode forces that option on; this constant exists so
/// a census can pin the spine and vary one thing at a time.
///
/// The generator does not require a spine that names all eight worlds. A
/// shorter one leaves worlds still built, still full of content, still on the
/// map, and with no airship edge into them, so **the only way in is a telepad**
/// — which is not a degradation of the mode but the mode itself: a world you can
/// only reach by pad is the closest thing the terrain allows to the charter's
/// pad-only island.
///
/// **No shipped run produces one today.** `world_count` used to reach this
/// (`world_order` returns a shorter order below 7), but the mode now pins it to
/// 7 in `pipeline::stages::world_order_and_shuffles`, and the web form greys that control out
/// under the mode. The capability is kept here, and censuses still exercise
/// short spines, so re-exposing it is a UI decision rather than a generator
/// change.
#[cfg(test)]
const IDENTITY_SPINE: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

/// Wands the castle demands by default, of the 7 airships.
///
/// **Measured** (`maze_wand_gate_sweep`, 40 seeds per K). K is not a length
/// dial — it is a **floor** guarantee, and the sweep says so plainly:
///
/// | K | mean levels beaten | min | median |
/// |---|---|---|---|
/// | 0 | 26.6 | **1** | 29 |
/// | 3 | 27.8 | **16** | 28 |
/// | 5 | 29.8 | 16 | 29 |
/// | 7 | 36.4 | 24 | 38 |
///
/// At K=0 a pad chain can drop the player beside the castle and some seeds
/// finish in a **single level**. K=3 raises that floor to 16 while the median
/// run is *unchanged* (29 → 28) — the degenerate tail costs nothing to remove.
/// The floor then plateaus at 16 through K=5 and only moves again at 6-7, by
/// which point the median has climbed to 33 and 38. So 3 is where the dial
/// stops buying and starts charging.
pub(crate) const DEFAULT_WANDS_REQUIRED: u8 = 3;

/// The shortest run the mode will ship: a lower bound on the shortest route,
/// in levels, forts and airships played ([`metrics::shortest_lower_bound`]).
///
/// **Why a redeal.** Redealing the maze on the *same* eight worlds moves a
/// run's length far more than changing worlds does: the between-grid share of
/// the variance is **12%** (sd 2.95 between grids against 8.08 within one). A
/// short deal is an ordinary grid that got a bad deal, so the lever is aimed
/// at the maze layer rather than at the terrain.
///
/// **Why this measure** (2026-10, `maze_route_census`). The floor used to be
/// 14 on a "lazy" play-through that beats the cheapest fort next, needed or
/// not. That number is mostly detours: over 1,000 seeds it tracked the exact
/// shortest route only loosely (r ≈ 0.6), let a third of seeds through with a
/// shortest route under 14 levels + forts, and against 34 real races it
/// predicted the winner's time at r = 0.28. The lower bound tracks the exact
/// shortest at r = 0.78 (K=3) / 0.84 (K=0), the winner's time at r = 0.63,
/// and costs a tenth as much to compute (0.12 ms against 1.2 ms native).
/// Those figures predate the bound counting every wand airship it owes
/// (2026-10-31, see `metrics::ShortestBound::estimate`), which left K=0 alone
/// and took K=4 / K=7 redeals from 7% / 2% to 3% / 0% on vanilla maps.
///
/// **Why 10.** A lower bound makes "at least 10" a guarantee: no seed's
/// shortest route is under 10. The rest is a rate the owner chose — short runs
/// are fun as long as they are not common. Measured on the shipping floor,
/// 1,000 seeds each (`maze_route_census`), against the lazy floor it replaced:
///
/// | | K=0 old | K=0 new | K=3 old | K=3 new |
/// |---|---|---|---|---|
/// | shortest route < 14 | 23.6% | **13.4%** | 5.8% | **3.4%** |
/// | shortest route < 10 | 3.8% | **0%** | 0% | **0%** |
/// | shortest min / median | 4 / 17 | 10 / 18 | 10 / 18 | 11 / 19 |
/// | mean deals | ~1.22 | 1.53 | ~1.1 | 1.39 |
///
/// The redeal draws a fresh deal from the whole distribution, so a kept maze is
/// not biased toward sitting just above the line. The extra deals cost nothing
/// measurable in WASM: the cheaper check pays for them. Fuller account in
/// `docs/world_maze_design.md`, "2026-10: the floor measures the shortest
/// route".
const CONTENT_FLOOR: usize = 10;

/// **Maze Lite's per-group floor**: a group before World 8 must cost at least
/// one level per world it holds, **plus this** — 3 for a pair, 4 for the
/// triple — its exit airship counted, by [`metrics::group_costs`]. One rule for
/// Standard and Uncapped telepads alike (owner's decision, 2026-12-15).
///
/// It answers a playtest seed whose first group was a pad, a pipe and the
/// airship, while the whole run cleared [`CONTENT_FLOOR`] easily. Its partner
/// is the entry-pad rule (`graph::start_side_sites`), which makes that
/// zero-level shape impossible to deal at all; this floor bounds the groups
/// that are merely short. Measured, 200 seeds, vanilla / generated maps:
///
/// | Lite | redealt | ms a seed | a group at <=3 |
/// |---|---|---|---|
/// | Standard | 10% / 6% | 10 / 9 | 14% / 14% (pairs at exactly 3) |
/// | Uncapped | 26% / 19% | 12 / 11 | 22% / 26% |
///
/// Against Full maze at 11-13 ms (Standard) and 13-15 (Uncapped). A flat 4
/// cost Uncapped 17-18 ms, ~50% redeals and still shipped short on 3-8%.
///
/// **World 8 is left out**: a redeal redraws only pads and keys, and World 8's
/// short walk to the castle is its own map's — floored, it burned every deal
/// on a third of seeds and still shipped short. Issue #450.
///
/// It shares [`MAX_DEALS`] with the whole-run floor and the loop keeps the
/// best deal it saw, so a seed that cannot meet it ships the closest one
/// rather than failing.
const GROUP_FLOOR_EXTRA: u32 = 1;

/// How many deals [`generate`] will pay for before keeping the best it saw.
///
/// The cap is a cost bound, not a correctness one — the loop keeps the longest
/// deal it has seen, so a seed that never clears [`CONTENT_FLOOR`] ships the
/// best available rather than failing. At the shipping floor, 1,000 seeds: 8
/// deals on 2 seeds at K=0 and 1 at K=3, every one still clearing the floor; 8
/// leaves that margin without letting a pathological grid
/// spend 100 ms of a WASM budget that is already tight (a deal costs ~9.5 ms in
/// the browser, measured).
const MAX_DEALS: usize = 8;

/// What a gate stands in front of.
///
/// The enum is the point: a gate is **data**, so the solver asks one question
/// however many gates exist. Before this there was a bespoke method per gate
/// (`spheres_without_canoe`) and a bool on the state (`anchor_gated`), which
/// is the one-gate special case wearing two hats.
///
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum GateTarget {
    /// This world's boat, beached until the key is held. The whole world is
    /// still walkable; only the water edges close.
    Canoe(usize),
    /// A level or fortress the player cannot beat until the keys are held —
    /// a power-up gate. Until then the cell is a wall to the walker: nothing
    /// past it is reached through it, and a fortress on it is not beaten.
    Cell(MazePos),
}

/// Something the player cannot pass until they hold **every** key in `needs`.
///
/// A set rather than one key because a demand can be compound — 7-F1 needs
/// the Tanooki and, without Modern Power-ups, the mushroom to break the bricks to it. The
/// canoe needs one.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Gate {
    pub(crate) target: GateTarget,
    needs: Vec<Key>,
}

/// A cell that hands a key over when the player reaches it.
///
/// **Only sources the player cannot miss belong here.** Reaching the cell has
/// to mean holding the item, or the model is looser than the game and the
/// difference strands somebody. A Hammer Bro and a Princess letter qualify; an
/// in-level chest does not (a level can be beaten without opening it) and
/// neither does a rolled Toad House (it re-draws from a 3-wide window when the
/// box is opened — see `rom_data::toad_house_reward_is_fixed`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct KeySource {
    pos: MazePos,
    key: Key,
}

/// Eight worlds and the edges between them. A thin wrapper: the per-world
/// state is the existing [`WorldState`], untouched.
#[cfg_attr(test, derive(Clone))]
pub(crate) struct GlobalState {
    worlds: Vec<WorldState>,
    edges: Vec<MazeEdge>,
    locks: Vec<MazeLock>,
    start: MazePos,
    goal: MazePos,
    /// Which worlds the spine names. **A world off the spine is not part of
    /// the game**, exactly as `world_count` means in standard mode: it is still
    /// built, still on the ROM and still full of content, but nothing requires
    /// it and its fortresses are not counted against solvability. If a telepad
    /// happens to land there, that content is a bonus.
    in_maze: [bool; 8],
    /// Cells no pad may stand on: the home tiles of the wandering Hammer Bros
    /// the build *redistributed*. `TILE_TELEPAD` is in
    /// `Map_Object_Forbid_LandingTiles`, so a marching bro cannot land on a
    /// pad — but its home cell comes from the sprite table rather than from a
    /// march, so a pad stamped there would start the game with a sprite parked
    /// on it.
    ///
    /// This covers only the shuffled case: `BuiltWorld::hb_sprites` is empty
    /// when `shuffle_hammer_bros` is off. Every sprite that keeps its VANILLA
    /// home — the unshuffled bros, the W7 plants, the canoe, the W8 army —
    /// is in `WorldState::fixed` instead, which `pad_sites` screens against
    /// in both of its pools (#274).
    reserved: HashSet<MazePos>,
    /// K of 7 — the difficulty dial, and [`Self::spheres`] gates on it: the
    /// goal does not count as reached until K wands are collectable, which is
    /// exact because the gate cell is the only way into the castle.
    wands_required: u8,
    /// Things sealed until their keys are found. **Empty unless a placement
    /// pass installed some**, and with it empty [`Self::spheres`] takes its old
    /// shape exactly — same walk, same rounds, same answers — so no existing
    /// seed moves.
    /// Each world's group, by internal index: Maze Lite joins worlds only
    /// within one (`lite::groups`). [`lite::ONE_GROUP`] for the Full maze, which
    /// makes every group check a no-op.
    group: [u8; 8],
    /// World 8 fortresses Maze Lite moved into another world
    /// (`relocate::exile_w8_forts`). Each keeps World 8's group, so it opens a
    /// World 8 lock. Empty in the Full maze.
    exiles: Vec<FortRef>,
    pub(crate) gates: Vec<Gate>,
    /// Cells that hand a key over. Empty alongside `gates`: a gate with no
    /// source is a wall, which is only ever what a *counterfactual* wants.
    sources: Vec<KeySource>,
}

impl GlobalState {
    /// Wrap a finished eight-world build as a maze, with no pads yet.
    ///
    /// Locks keep the fort the per-world builder paired them with — that is
    /// the null model: no key-assignment fill, so every lock stays local.
    fn from_build(result: &BuildResult, spine: &[usize], wands_required: u8) -> Self {
        assert!(spine.len() >= 2, "a spine needs a start and a castle");
        let worlds: Vec<WorldState> = result.worlds.iter().map(from_built).collect();
        for (i, w) in worlds.iter().enumerate() {
            assert_eq!(w.world_idx, i, "BuildResult worlds must be in world order");
        }

        let locks = worlds
            .iter()
            .flat_map(|w| {
                w.locks.iter().map(|l| MazeLock {
                    world: w.world_idx,
                    pos: l.pos,
                    fort: Some(l.fort),
                })
            })
            .collect();

        let edges = spine
            .windows(2)
            .map(|p| MazeEdge::Airship { from_world: p[0], to_world: p[1] })
            .collect();

        let first = spine[0];
        let last = *spine.last().expect("checked above");
        let start = (first, worlds[first].start.expect("the spine's first world needs a START"));
        let goal = (last, worlds[last].target.expect("the spine's last world needs a target"));

        let reserved = result
            .worlds
            .iter()
            .flat_map(|b| b.hb_sprites.iter().map(|s| (b.world_idx, s.grid_pos)))
            .collect();

        let mut in_maze = [false; 8];
        for &w in spine {
            in_maze[w] = true;
        }

        GlobalState {
            worlds,
            edges,
            locks,
            start,
            goal,
            in_maze,
            reserved,
            wands_required,
            group: lite::ONE_GROUP,
            exiles: Vec::new(),
            gates: Vec::new(),
            sources: Vec::new(),
        }
    }

    /// The worlds in play order: the start world, then along the airship
    /// edges until they run out or loop.
    pub(crate) fn spine(&self) -> Vec<usize> {
        let mut spine = vec![self.start.0];
        while let Some(next) = self.edges.iter().find_map(|e| match *e {
            MazeEdge::Airship { from_world, to_world } if from_world == *spine.last()? => {
                Some(to_world)
            }
            _ => None,
        }) {
            if spine.contains(&next) {
                break;
            }
            spine.push(next);
        }
        spine
    }

    /// Whether two worlds share a Maze Lite group. Always true in the Full maze.
    pub(crate) fn same_group(&self, a: usize, b: usize) -> bool {
        self.group[a] == self.group[b]
    }

    /// The group a fortress's key belongs to: its world's, except that a World
    /// 8 fortress Maze Lite moved out keeps World 8's.
    pub(crate) fn fort_group(&self, f: FortRef) -> u8 {
        if self.exiles.contains(&f) { self.group[rom_data::W8_IDX] } else { self.group[f.world] }
    }

    /// Add telepads. Each pad tile owns one arrival row, so the count is
    /// bounded by [`graph::PAD_BUDGET`].
    fn add_pads(&mut self, pads: Vec<MazeEdge>) {
        self.edges.extend(pads);
    }

    /// Every pad in the maze, as `(from, to)`.
    fn pad_edges(&self) -> Vec<(MazePos, MazePos)> {
        self.edges
            .iter()
            .filter_map(|e| match *e {
                MazeEdge::Pad { from, to } => Some((from, to)),
                MazeEdge::Airship { .. } => None,
            })
            .collect()
    }

    /// Every edge as a directed teleport the walker understands.
    ///
    /// The spine resolves here rather than at construction because it is
    /// stated in worlds, not cells: it leaves the source world's target tile
    /// and lands on the destination's start tile.
    fn links(&self) -> Vec<(MazePos, MazePos)> {
        let mut out = Vec::new();
        for edge in &self.edges {
            match *edge {
                MazeEdge::Pad { from, to } => out.push((from, to)),
                MazeEdge::Airship { from_world, to_world } => {
                    if let (Some(from), Some(to)) =
                        (self.worlds[from_world].target, self.worlds[to_world].start)
                    {
                        out.push(((from_world, from), (to_world, to)));
                    }
                }
            }
        }
        out
    }

    /// The airship tiles that grant a wand: every spine world except the last,
    /// which holds the castle.
    fn wand_tiles(&self) -> Vec<MazePos> {
        self.edges
            .iter()
            .filter_map(|e| match *e {
                MazeEdge::Airship { from_world, .. } => {
                    self.worlds[from_world].target.map(|p| (from_world, p))
                }
                MazeEdge::Pad { .. } => None,
            })
            .collect()
    }

    /// Every cell a spoiler log cares about: placed content, world targets,
    /// and pad tiles. Plain path tiles are reachability plumbing, not events.
    fn content(&self) -> Vec<MazePos> {
        let mut out: Vec<MazePos> = Vec::new();
        for w in self.worlds.iter().filter(|w| self.in_maze[w.world_idx]) {
            out.extend(w.slots.iter().map(|s| (w.world_idx, s.pos)));
            out.extend(w.target.map(|p| (w.world_idx, p)));
        }
        out.extend(self.pad_edges().into_iter().map(|(from, _)| from));
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Every fortress the game requires, as `(who it is, where it is)`.
    ///
    /// Scoped to the worlds the spine names: a fort in a world nothing requires
    /// is bonus content, and counting it would make every short spine report
    /// itself unwinnable.
    fn forts(&self) -> Vec<(FortRef, Pos)> {
        self.worlds
            .iter()
            .filter(|w| self.in_maze[w.world_idx])
            .flat_map(|w| {
                w.slots
                    .iter()
                    .filter(|s| s.kind == SlotKind::Fortress)
                    .map(|s| (FortRef { world: w.world_idx, section: s.section }, s.pos))
            })
            .collect()
    }

    /// Each world's grid with its slots stamped and no locks — the base every
    /// round of the fixpoint re-stamps its lock state onto.
    ///
    /// `blocked` cells are walled off AFTER stamping, which is what makes
    /// "would the game still be winnable without this level?" a one-line
    /// question (see `metrics::required_levels`). Any `BACKGROUND_TILES`
    /// member reads as a wall to the walker; the value never reaches the ROM.
    fn base_grids(&self, blocked: &HashSet<MazePos>) -> Vec<Grid> {
        self.worlds
            .iter()
            .map(|w| {
                let mut g = w.grid.clone();
                stamp_slots(&mut g, &w.slots);
                for &(_, pos) in blocked.iter().filter(|(wi, _)| *wi == w.world_idx) {
                    g.set(pos.0, pos.1, rom_data::BACKGROUND_TILES[0]);
                }
                g
            })
            .collect()
    }

    /// Which path cells are shut, per world, given the forts beaten so far.
    ///
    /// The fixpoint and `metrics::completion_cost` both step through the same
    /// sequence of these, one per fort set, and they have to agree about what a
    /// given set of beaten forts makes walkable. The constructive fill steps
    /// through the same sequence a third time.
    fn shut_locks(&self, open: &HashSet<FortRef>) -> Vec<HashSet<Pos>> {
        self.shut_locks_sealed(open, None)
    }

    /// [`Self::shut_locks`] with one lock held shut whatever opens it — the
    /// counterfactual [`Self::winnable_with_lock_sealed`] asks.
    fn shut_locks_sealed(
        &self,
        open: &HashSet<FortRef>,
        sealed: Option<usize>,
    ) -> Vec<HashSet<Pos>> {
        (0..self.worlds.len())
            .map(|wi| {
                self.locks
                    .iter()
                    .enumerate()
                    .filter(|(_, l)| l.world == wi)
                    .filter(|(li, lock)| {
                        // An uninstalled lock (`fort: None`) is open path.
                        let opens =
                            Some(*li) != sealed && lock.fort.is_none_or(|f| open.contains(&f));
                        !opens
                    })
                    .map(|(_, lock)| lock.pos)
                    .collect()
            })
            .collect()
    }

    /// The eight worlds as the maze walkers take them: a grid, its pipes, and
    /// which of its path cells are shut.
    /// `found` is what the player is holding. It decides which canoe gates are
    /// still shut; with no gates installed it is consulted for nothing, so
    /// passing an empty set there is exact rather than conservative.
    fn view<'a>(
        &'a self,
        grids: &'a [Grid],
        shut: &'a [HashSet<Pos>],
        found: &HashSet<Key>,
    ) -> Vec<MazeWorld<'a>> {
        grids
            .iter()
            .zip(&self.worlds)
            .zip(shut)
            .enumerate()
            .map(|(wi, ((grid, w), blocked))| MazeWorld {
                grid,
                pipe_pairs: &w.pipe_pairs,
                blocked,
                canoe_locked: self.canoe_locked(wi, found),
            })
            .collect()
    }

    /// The gated cells the player cannot beat yet: every `Cell` gate short of
    /// at least one of its keys.
    fn shut_cells<'a>(&'a self, found: &'a HashSet<Key>) -> impl Iterator<Item = MazePos> + 'a {
        self.gates.iter().filter_map(move |g| match g.target {
            GateTarget::Cell(pos) if !g.needs.iter().all(|k| found.contains(k)) => Some(pos),
            _ => None,
        })
    }

    /// Is world `wi`'s boat still beached?
    ///
    /// True when some installed gate names this canoe and the player is short
    /// of at least one of its keys.
    fn canoe_locked(&self, wi: usize, found: &HashSet<Key>) -> bool {
        self.gates
            .iter()
            .filter(|g| g.target == GateTarget::Canoe(wi))
            .any(|g| !g.needs.iter().all(|k| found.contains(k)))
    }

    /// The global fixpoint, and the mode's solver.
    ///
    /// Close every lock, walk all eight grids at once, beat every fort the
    /// walk reaches, open the locks those forts hold, repeat. Each round is a
    /// sphere. Because reachability is monotone the loop terminates in at most
    /// one round per fortress, and no assumption is made about the order the
    /// player beats forts in.
    ///
    /// A key found in a round opens gates without a fort being beaten, so the
    /// loop carries two accumulators now. Both only ever grow, so the old
    /// termination argument is unchanged.
    fn spheres(&self) -> Spheres {
        self.spheres_with_blocked(&HashSet::new())
    }

    /// The fixpoint with some cells walled off — the counterfactual
    /// `metrics::required_levels` asks 62 times per seed.
    fn spheres_with_blocked(&self, blocked: &HashSet<MazePos>) -> Spheres {
        self.spheres_inner(blocked, None).0
    }

    /// The fixpoint **and the reach it came to rest at** — where the placement
    /// pass puts a key.
    ///
    /// Not solvable means some gate is still shut, and this reach is exactly
    /// the set its key must lie inside: everything outside is behind the very
    /// gate the key opens, which is the circularity to avoid. Placing from
    /// here rather than placing-then-checking is what makes a key unable to
    /// land behind its own gate at all, at any number of gates.
    fn spheres_and_reach(&self) -> (Spheres, walk::MazeReach) {
        self.spheres_inner(&HashSet::new(), None)
    }

    /// Beach every boat until the Anchor is found.
    ///
    /// The counterfactual both Anchor censuses ask, expressed the way a
    /// placement pass will: install gates, then ask the ordinary question.
    /// There is no solver mode to switch on — that is the point of gates
    /// being data.
    fn gate_every_canoe(&mut self, needs: Key) {
        self.gates = (0..self.worlds.len())
            .map(|wi| Gate { target: GateTarget::Canoe(wi), needs: vec![needs] })
            .collect();
    }

    /// Install every gate the `item_gates` option asks for.
    ///
    /// **The one place that decides which gates a run has.** The option is a
    /// single bool for the whole class, so a new gate kind is added here — and
    /// nowhere else on the model side: `key_sites`, `key_placement` and the
    /// walker all read `gates` as data and neither know nor care what is in it.
    /// The ROM side is the half that cannot be generic, since each target needs
    /// its own patch; `pipeline::stages::maze_model` derives those per target, and a new
    /// `GateTarget` variant makes that derivation fail to compile until its
    /// patch is wired.
    ///
    /// Every canoe, keyed on the Anchor. The power-up gates' `Cell` gates are
    /// added later, by [`powerup_placement`].
    pub(crate) fn install_item_gates(&mut self) {
        self.gate_every_canoe(Key::Anchor);
    }

    fn spheres_inner(
        &self,
        blocked: &HashSet<MazePos>,
        sealed: Option<usize>,
    ) -> (Spheres, walk::MazeReach) {
        let bases = self.base_grids(blocked);
        let links = self.links();
        let forts = self.forts();
        let content = self.content();
        let wand_tiles = self.wand_tiles();

        let mut open: HashSet<FortRef> = HashSet::new();
        let mut found: HashSet<Key> = HashSet::new();
        let mut seen: HashSet<MazePos> = HashSet::new();
        let mut spheres: Vec<Sphere> = Vec::new();
        let mut goal_sphere = None;
        let mut wands_at_goal = 0;

        let reach = loop {
            let mut shut = self.shut_locks_sealed(&open, sealed);
            // A gated cell is stood on, not beaten: it holds the walk at it,
            // and counts as neither content reached, a fort beaten nor a key.
            let gated: HashSet<MazePos> = self.shut_cells(&found).collect();
            for &(wi, pos) in &gated {
                shut[wi].insert(pos);
            }
            let view = self.view(&bases, &shut, &found);
            let reach = walk_maze(&view, &links, self.start);

            let reached: Vec<MazePos> = content
                .iter()
                .copied()
                .filter(|&p| !seen.contains(&p) && !gated.contains(&p) && reach.contains(p))
                .collect();
            seen.extend(reached.iter().copied());

            let beaten: Vec<FortRef> = forts
                .iter()
                .filter(|(f, pos)| {
                    !open.contains(f)
                        && !gated.contains(&(f.world, *pos))
                        && reach.contains((f.world, *pos))
                })
                .map(|&(f, _)| f)
                .collect();
            let opened: Vec<usize> = self
                .locks
                .iter()
                .enumerate()
                .filter(|(_, l)| l.fort.is_some_and(|f| beaten.contains(&f)))
                .map(|(i, _)| i)
                .collect();
            open.extend(beaten.iter().copied());

            // Keys are never consumed, so one seen once is held forever.
            let collected: Vec<Key> = self
                .sources
                .iter()
                .filter(|s| {
                    !found.contains(&s.key) && !gated.contains(&s.pos) && reach.contains(s.pos)
                })
                .map(|s| s.key)
                .collect();
            found.extend(collected.iter().copied());

            let wands = wand_tiles.iter().filter(|&&p| reach.contains(p)).count();
            // The wand gate. A cloned wall tile sits on the unique chokepoint
            // of World 8's bridge and lifts when K wands are held, so the
            // castle is *walkable to* long before it is *enterable*. Modelling
            // it as "the goal does not count as reached until K" is exact,
            // because the gate cell is the only way in — nothing else lies
            // beyond it. See `docs/world_maze_design.md`, "The wand gate".
            if goal_sphere.is_none()
                && reach.contains(self.goal)
                && wands >= self.wands_required as usize
            {
                goal_sphere = Some(spheres.len());
                wands_at_goal = wands;
            }

            // Every fort holds exactly one lock (the builder enforces it), so
            // "gates openable on entry" and "forts beatable on entry" are the
            // same number. `opened` is the one that stays right if that ever
            // stops holding.
            spheres.push(Sphere {
                reached,
                beaten: beaten.clone(),
                width: opened.len(),
                opened,
                wands,
            });

            // Neither accumulator grew, and both are monotone, so nothing can
            // grow again. Before gates this was "no new fort" alone; a round
            // that finds a key opens gates without beating anything, and
            // stopping there would report content sealed out that is not.
            if beaten.is_empty() && collected.is_empty() {
                break reach;
            }
        };

        let unbeaten: Vec<FortRef> =
            forts.iter().map(|&(f, _)| f).filter(|f| !open.contains(f)).collect();
        let out = Spheres {
            solvable: goal_sphere.is_some() && unbeaten.is_empty(),
            spheres,
            unbeaten,
            goal_sphere,
            wands_at_goal,
            found,
        };
        (out, reach)
    }

    /// **Can the player still reach the castle if `lock` is never opened?**
    ///
    /// This is the question 1-F's secret exit asks. That exit hands out an item
    /// and skips the crystal ball, so the fortress is beaten but the lock stays
    /// shut — a real choice, and one the mode keeps. What it must never be is a
    /// choice that ends the run.
    ///
    /// **Deliberately weaker than [`Spheres::solvable`]**, and the difference is
    /// the whole point. `solvable` also demands that *every* fortress be
    /// beatable, because content sealed out of the game is a bug. But a fortress
    /// stranded behind a lock the player *chose* not to open is not sealed out —
    /// they can go back and beat it. Using the strict test here would reject
    /// almost every assignment and send the fill thrashing.
    ///
    /// The wand gate is still honoured: `goal_sphere` is only set once `K`
    /// wands are collectable, so this asks "reachable *and* enterable".
    fn winnable_with_lock_sealed(&self, lock: usize) -> bool {
        self.spheres_inner(&HashSet::new(), Some(lock)).0.goal_sphere.is_some()
    }

    /// `wands_are_collectable`: is a K-of-7 gate on the castle satisfiable —
    /// are at least `wands_required` airships clearable before the castle
    /// comes into reach? K = 0 (a pure maze) makes it vacuous, which is the
    /// null model's setting.
    #[cfg(test)]
    fn wands_are_collectable(&self, spheres: &Spheres) -> bool {
        spheres.wands_at_goal >= self.wands_required as usize
    }

    /// This world's reserved cells, as plain positions.
    fn reserved_in(&self, world: usize) -> HashSet<Pos> {
        self.reserved.iter().filter(|(w, _)| *w == world).map(|&(_, p)| p).collect()
    }

    /// **The safety invariant that replaces the charter's invariant 3.**
    ///
    /// Can the player get out of `world`'s start region with nothing but what
    /// they carry on arrival? Airship arrival, game over and whistle travel all
    /// deposit the player on a start tile, so a start region they can leave
    /// certifies all three.
    ///
    /// It is deliberately weaker than `Self::start_region_has_exit`, and the
    /// difference is the point. The charter asked for an exit reachable with
    /// **zero keys**; that is stricter than safety needs, because a fortress
    /// inside the start region is a key the player can go and get. What
    /// actually soft-locks is a start region with no ungated exit AND no
    /// fortress that opens one. Measured, the strict form holds ~56% of the
    /// time and this one far more often, which is the difference between a
    /// placement phase and a cheap guard.
    ///
    /// **Only this world's own forts count**, which is the worst case and so
    /// the safe one: a lock the key-assignment fill paired with a foreign fort
    /// can never be opened from inside, and a player arriving for the first
    /// time has beaten nothing here.
    fn start_region_escapable(&self, world: usize) -> bool {
        let w = &self.worlds[world];
        let mut base = w.grid.clone();
        stamp_slots(&mut base, &w.slots);

        let mut exits: Vec<Pos> = self
            .pad_edges()
            .iter()
            .filter(|((pw, _), _)| *pw == world)
            .map(|&((_, pos), _)| pos)
            .collect();
        exits.extend(w.target);
        if exits.is_empty() {
            return false;
        }

        let forts: Vec<(usize, Pos)> = w
            .slots
            .iter()
            .filter(|s| s.kind == SlotKind::Fortress)
            .map(|s| (s.section, s.pos))
            .collect();
        let mut open: HashSet<usize> = HashSet::new();
        loop {
            let shut: HashSet<Pos> = self
                .locks
                .iter()
                .filter(|l| l.world == world)
                .filter(|lock| {
                    !lock.fort.is_none_or(|f| f.world == world && open.contains(&f.section))
                })
                .map(|lock| lock.pos)
                .collect();
            let reach = walk_reachable_blocked(&base, &w.pipe_pairs, w.start, world, &shut);
            if exits.iter().any(|&e| reach.contains(e)) {
                return true;
            }
            let newly: Vec<usize> = forts
                .iter()
                .filter(|(id, pos)| !open.contains(id) && reach.contains(*pos))
                .map(|&(id, _)| id)
                .collect();
            if newly.is_empty() {
                return false;
            }
            open.extend(newly);
        }
    }

    /// Invariant 3, for one world: with **every lock closed**, does the start
    /// tile's region hold an exit — this world's own target, or a pad out of
    /// it?
    ///
    /// This is the whole of the game-over and whistle safety story. Game over,
    /// airship arrival and whistle travel all deposit the player on a start
    /// tile, so a start region with an ungated exit certifies all three. Dying
    /// on a pad-only island strands nobody: it drops you at the start tile,
    /// and the island is re-enterable by its pad from the other side.
    ///
    /// Deliberately a per-world walk, not a maze walk: what is being asked is
    /// whether the player can get OUT of where they were just deposited, using
    /// nothing they have not already got.
    #[cfg(test)]
    fn start_region_has_exit(&self, world: usize) -> bool {
        let w = &self.worlds[world];
        let mut g = w.grid.clone();
        stamp_slots(&mut g, &w.slots);
        let shut: HashSet<Pos> =
            self.locks.iter().filter(|l| l.world == world).map(|l| l.pos).collect();
        let reach = walk_reachable_blocked(&g, &w.pipe_pairs, w.start, world, &shut);
        if w.target.is_some_and(|t| reach.contains(t)) {
            return true;
        }
        self.pad_edges().iter().any(|&((pw, pos), _)| pw == world && reach.contains(pos))
    }
}

/// One round of the fixpoint.
// Reason: production reads only `Spheres::solvable`, for the fallback guard in
// `generate`. Everything else is the spoiler log and the census surface, whose
// only reader is the test harness — the same shape, and the same reason, as
// `crate::randomize::overworld::build::PhaseReport`.
#[allow(dead_code)]
#[derive(Clone, Debug)]
struct Sphere {
    /// Content that became reachable this round (see [`GlobalState::content`]).
    reached: Vec<MazePos>,
    /// Fortresses beatable on entry to this sphere.
    beaten: Vec<FortRef>,
    /// Indices into `GlobalState::locks` that those fortresses open.
    opened: Vec<usize>,
    /// Gates openable on entry — the global choice metric. Width 1 is a
    /// corridor; width >= 2 is a real decision. The direct analogue, one level
    /// up, of the per-world builder's "at least 2 routes in the choice band".
    width: usize,
    /// Wands collectable by the end of this sphere (cumulative).
    wands: usize,
}

/// The fixpoint's output: a spoiler log, not a bool.
// Reason: see `Sphere` above — `solvable` is the only field a shipped run
// reads, and the rest is what makes a failure diagnosable.
#[allow(dead_code)]
#[derive(Clone, Debug)]
struct Spheres {
    /// The castle is reachable AND every fortress is beatable. A fort the
    /// fixpoint never reaches is content sealed out of the game, which fails
    /// invariant 1 just as squarely as an unreachable castle.
    solvable: bool,
    spheres: Vec<Sphere>,
    unbeaten: Vec<FortRef>,
    /// The sphere in which the castle first became reachable.
    goal_sphere: Option<usize>,
    /// Wands collectable before the castle came into reach — what a K-of-7
    /// gate would have to be satisfied by.
    wands_at_goal: usize,
    /// Every key the player can collect. A gate whose `needs` are not all in
    /// here is one the run came to rest in front of.
    // Reason: the placement pass is the reader, and lands next.
    #[cfg_attr(not(test), allow(dead_code))]
    found: HashSet<Key>,
}

impl Spheres {
    /// The per-sphere spoiler log, the mode's primary debugging instrument.
    ///
    /// Not gated, because [`generate`]'s unwinnable-maze `debug_assert!` prints
    /// it and a `debug_assert!` type-checks its arguments in every profile. In
    /// release the call sits inside `if false` and the whole thing — this
    /// function included — is eliminated, so the binary does not carry it.
    fn spoiler(&self) -> String {
        let mut out = String::new();
        for (i, s) in self.spheres.iter().enumerate() {
            let forts: Vec<String> =
                s.beaten.iter().map(|f| format!("W{}.{}", f.world + 1, f.section)).collect();
            out.push_str(&format!(
                "  sphere {i}: width {:<2} +{:<3} content  {} lock(s) open  wands {}  forts [{}]\n",
                s.width,
                s.reached.len(),
                s.opened.len(),
                s.wands,
                forts.join(" ")
            ));
        }
        match self.goal_sphere {
            Some(g) => out.push_str(&format!(
                "  goal reached in sphere {g} with {} wands\n",
                self.wands_at_goal
            )),
            None => out.push_str("  GOAL UNREACHABLE\n"),
        }
        if !self.unbeaten.is_empty() {
            let names: Vec<String> =
                self.unbeaten.iter().map(|f| format!("W{}.{}", f.world + 1, f.section)).collect();
            out.push_str(&format!("  UNBEATABLE FORTS: {}\n", names.join(" ")));
        }
        out
    }
}

/// What one generated maze came out as — the numbers a census reads and the
/// spoiler log a playtest reads.
// Reason: production reads only `spheres`, for the solvability guard in
// `generate`; the rest is the census and spoiler surface and the test harness
// is its only reader. Same shape, and the same reason, as
// `crate::randomize::overworld::build::PhaseReport`.
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub(crate) struct GenReport {
    spheres: Spheres,
    /// How many locks can be left shut forever, against how many the writer
    /// asked for — see [`fill::keep_n_sealable`].
    sealable: fill::Sealable,
    fill: fill::FillReport,
    pads: Vec<graph::PlacedPad>,
    /// Deals this seed paid for, 1..=[`MAX_DEALS`]. Anything above 1 is the
    /// content floor rejecting a short maze.
    deals: usize,
    /// What the kept deal priced at: [`metrics::shortest_lower_bound`], in
    /// levels, forts and airships. Below
    /// [`CONTENT_FLOOR`] only when [`MAX_DEALS`] ran out.
    content: usize,
    /// Maze Lite: levels the kept deal's groups fall short of their floor,
    /// summed. Non-zero only when [`MAX_DEALS`] ran out.
    group_shortfall: u32,
    /// Fortresses moved into another world — see [`relocate`]. Empty when the
    /// spine-alone fallback fired.
    relocated: relocate::RelocateReport,
}

/// One deal of the maze layer: everything [`generate`] draws in a single
/// attempt, plus what that attempt priced at.
///
/// It exists because the content floor deals more than once and has to choose
/// between attempts. Nothing outside `generate` sees one.
struct Deal {
    /// **The primary sort key, ahead of [`Deal::content`].** A maze nobody can
    /// finish is worse than a short one, so a solvable deal beats an unsolvable
    /// one however long the unsolvable one measures.
    ///
    /// Deliberately [`Spheres::solvable`] and not "the bound found a route",
    /// which is the weaker question: that asks only whether the castle can be
    /// entered; `solvable` also demands every fortress be beatable, because
    /// content sealed out of the game is a bug in its own right. A deal can
    /// satisfy the first and fail the second.
    solvable: bool,
    /// [`metrics::shortest_lower_bound`]: levels, forts and airships on the
    /// shortest route at least, or 0 when the castle was never reached.
    content: usize,
    /// Maze Lite: levels the groups before World 8 fall short of their floor
    /// ([`GROUP_FLOOR_EXTRA`], over [`metrics::group_costs`]), summed. Always 0
    /// in the Full maze, which leaves its ranking unchanged.
    group_shortfall: u32,
    state: GlobalState,
    /// The fixpoint this deal was judged on, kept so the winner does not have
    /// to be re-measured after the loop.
    spheres: Spheres,
    fill: fill::FillReport,
    pads: Vec<graph::PlacedPad>,
    relocated: relocate::RelocateReport,
}

impl Deal {
    /// What the loop maximises: solvable first, then the least shortfall under
    /// the group floor, then long.
    fn rank(&self) -> (bool, std::cmp::Reverse<u32>, usize) {
        (self.solvable, std::cmp::Reverse(self.group_shortfall), self.content)
    }
}

/// Build a maze from eight finished worlds.
///
/// The order is not arbitrary. Pads are planned first, because the key fill
/// draws every key from what is reachable, and a pad changes what is. The
/// fill's swap-search fallback also asks whether a world's start region has
/// an exit, and a pad is one. No pad is added after the fill.
///
/// `sealable_locks` is the writer's invariant, passed in rather than assumed:
/// how many locks must still be ones the player can decline to open, so a
/// secret-exit fortress level has somewhere safe to land. See
/// [`fill::keep_n_sealable`].
///
/// **That whole sequence is one deal, and a short deal is dealt again.** The
/// pads and the key assignment together move a run's length far more than the
/// eight worlds under them do, so a maze that prices below [`CONTENT_FLOOR`]
/// is redrawn rather than shipped. The loop keeps the longest deal it saw, so
/// it cannot fail; see [`CONTENT_FLOOR`] for the measurement that chose 10.
pub(crate) fn generate<R: Rng>(
    result: &BuildResult,
    spine: &[usize],
    wands_required: u8,
    knobs: &graph::Knobs,
    sealable_locks: usize,
    rng: &mut R,
) -> (GlobalState, GenReport) {
    // **One deal**: the pads and the key assignment.
    // Everything that consumes RNG lives in here, which is what makes a redeal
    // a different maze; nothing after the loop draws at all.
    // Maze Lite joins worlds only within a group; the Full maze is one group.
    let group = if knobs.lite { lite::groups(spine) } else { lite::ONE_GROUP };
    let deal = |rng: &mut R| {
        let mut state = GlobalState::from_build(result, spine, wands_required);
        state.group = group;

        let pads = graph::plan_pads(&state, knobs, rng);
        state.add_pads(pads.iter().map(|p| p.edge).collect());

        // **Before the fill, after the pads.** The sphere index it reads has to
        // include the pads, and the fill has to see the fortresses where they
        // finally sit — it draws every key from the fortresses reachable at
        // that moment, so a fortress that moves afterwards invalidates the
        // reasoning that makes the fill safe by construction.
        // Maze Lite moves one or two World 8 fortresses out first, so the
        // in-group pass below sees them where they ended up.
        let w8_out =
            if knobs.lite { relocate::exile_w8_forts(&mut state, rng) } else { Vec::new() };
        let mut relocated = relocate::relocate_forts(&mut state, rng);
        relocated.w8_out = w8_out;

        let fill = fill::assign_keys(&mut state, spine, knobs, rng);

        // **No pad is added after the fill.** A rescue pass used to give a hub
        // pad to every world whose start region `start_region_escapable` called
        // trapped, but that check counts only a world's OWN fortresses, and the
        // fill makes most locks cross-world — so it fired on ~99% of deals and
        // supplied ~40% of every maze's pads as unplanned extras that answered
        // to no pad rule. The safety it stood for is held elsewhere: the fill
        // gives every gate a key reachable from the global start, game over
        // returns there (`world_travel::GAMEOVER_RETURN`), and the whistle is
        // permanent. The planned roll makes up the count instead — see
        // `graph::PAD_WEIGHTS`.

        let spheres = state.spheres();
        Deal {
            solvable: spheres.solvable,
            content: 0,
            group_shortfall: 0,
            state,
            spheres,
            fill,
            pads,
            relocated,
        }
    };

    // **The content floor.** Deal until the maze is long enough, keeping the
    // longest deal seen. See [`CONTENT_FLOOR`] for why a redeal is the right
    // lever (88% of the variance in run length is in this layer, not in the
    // eight worlds) and [`MAX_DEALS`] for why the loop is bounded.
    //
    // Keeping the best rather than the last is what makes this **unable to
    // fail**, the same discipline the fill uses: the worst case is the longest
    // maze of the eight dealt, never a short one shipped because the budget ran
    // out.
    //
    // Deliberately measured on `content` and not on a proxy. A pad landing
    // beside the castle, a lightly-gated goal and a cheap route are three
    // different ways to produce a two-level run, and every proxy for them that
    // was tried moved the *median* without moving the *minimum*.
    let mut best: Option<Deal> = None;
    let mut deals = 0usize;
    while deals < MAX_DEALS {
        deals += 1;
        let mut dealt = deal(rng);
        let bound = metrics::ShortestBound::new(&dealt.state);
        dealt.content = bound.estimate(|_| false).unwrap_or(0);
        if knobs.lite {
            let costs = metrics::group_costs(&dealt.state, &bound);
            // World 8's group is the last, and it is not floored: see
            // GROUP_FLOOR_EXTRA. The rest owe a level per world, plus one.
            let before_w8 = &costs[..costs.len().saturating_sub(1)];
            dealt.group_shortfall = before_w8
                .iter()
                .map(|&(cost, worlds)| (worlds as u32 + GROUP_FLOOR_EXTRA).saturating_sub(cost))
                .sum();
        }
        // Accept only a deal that is BOTH finishable and long enough. Ranking
        // solvability above length is what makes an unsolvable deal impossible
        // to keep while any solvable one has been seen — the fallback below is
        // then a genuine last resort rather than the only guard.
        let accept = dealt.solvable && dealt.content >= CONTENT_FLOOR && dealt.group_shortfall == 0;
        if best.as_ref().is_none_or(|seen| dealt.rank() > seen.rank()) {
            best = Some(dealt);
        }
        if accept {
            break;
        }
    }
    let Deal {
        content, group_shortfall, mut state, mut spheres, fill, pads, mut relocated, ..
    } = best.expect("MAX_DEALS is non-zero, so at least one deal was kept");

    // Defence in depth, and the one guard this mode cannot do without.
    //
    // Every accept test in the fill already checks solvability and start-region
    // safety, so this should be unreachable — measured 0 firings in 8000
    // generations (1000 seeds x K=0..7). But "should be unreachable" is not
    // something a player can cash, and an unwinnable seed is the single failure
    // a maze cannot recover from — there is no way to notice it except by
    // playing to the wall. If it ever fires, fall back to the shape that is
    // solvable BY CONSTRUCTION: the per-world builder's own local locks, no
    // pads, the spine alone. `the_spine_alone_completes_the_maze` is what makes
    // that a guarantee rather than a hope.
    //
    // It outranks the content floor: a long maze nobody can finish is worse
    // than a short one, so this runs after the loop and overrides whatever it
    // kept. The deal loop ranks the same way, so reaching here means EVERY deal
    // was unsolvable, not merely the last one.
    if !spheres.solvable {
        state = GlobalState::from_build(result, spine, wands_required);
        state.group = group;
        spheres = state.spheres();
        // The fallback rebuilds from the BuildResult, so the relocations are
        // gone with everything else. Report none rather than the ones that
        // were dealt and then discarded.
        relocated = relocate::RelocateReport::default();
    }

    // **And the fallback itself is checked, which it never used to be.**
    //
    // It resets to the per-world builder's own local locks with no pads, a
    // shape `the_spine_alone_completes_the_maze` guarantees is solvable — but
    // that guarantee rests on each world being completable, which is the
    // builder's invariant and not this module's. If a world ships
    // uncompletable, the fallback inherits the problem and there is nothing
    // left below it to fall back to.
    //
    // Recomputing without looking was the real gap: an unwinnable maze then
    // shipped in silence, and the only way to find out is to play to the wall.
    // A `debug_assert` is the right weight for it — the censuses run thousands
    // of seeds per arm, so this fires in testing long before it could reach a
    // player, and it costs a shipped run nothing.
    debug_assert!(
        spheres.solvable,
        "the maze is unwinnable and the spine-alone fallback did not save it — \
         a world is uncompletable, which is the builder's invariant, not this \
         module's\n{}",
        spheres.spoiler()
    );

    // Last, and after the fallback above, so it judges the assignment that
    // actually ships. Consumes no RNG.
    //
    // **Outside the deal loop on purpose.** It is a third of the generator's
    // cost (one global fixpoint per lock, ~3.4 ms of 9.7) and a deal that is
    // about to be thrown away does not need repairing. Running it here instead
    // of per-deal is what makes a redeal ~7 ms rather than ~11.
    let sealable = fill::keep_n_sealable(&mut state, sealable_locks);
    // Opening a gate changes reachability, so the log has to describe the map
    // that ships rather than the one measured before the repair.
    if sealable.opened > 0 {
        spheres = state.spheres();
    }

    (state, GenReport { spheres, fill, pads, sealable, deals, content, group_shortfall, relocated })
}

/// Fold the maze's decisions back into the build, for the writer to write.
///
/// **This is why the maze runs before the writer.** Everything here used to be
/// a ROM patch laid over grids the writer had already committed, which is what
/// made the ordering in `randomize_inner` load-bearing and forced later steps
/// to read the cartridge back to discover what had happened. As model edits
/// they are picked up by `crate::randomize::overworld::writer::grid`, which starts from
/// `built.grid.clone()` and stamps on top, so one write pass emits the finished
/// map and nothing has to re-derive it afterwards.
///
/// Three things travel:
///
/// * **Pad tiles.** The cell keeps its pointer-table entry; that entry becomes
///   unreachable, which is why `roles::pad_sites` only ever offers Hammer Bro
///   filler slots and bare blanks.
/// * **Uninstalled locks** ([`MazeLock::fort`] `== None`) are dropped, so the
///   writer never stamps a `gap_tile` there and the path tile underneath
///   stands. Previously the writer stamped the gate from the builder's list and
///   the maze had to paint over it — a gate with no key in the window between.
/// * **`secret_exit_safe`**, restamped with the maze-grade verdict. The
///   builder's is a per-world question and over-promises (19% of locks at K=3,
///   43% at K=7), because sealing a lock can strand an airship the wand count
///   needs.
///
/// Consumes no RNG.
///
/// # Panics
///
/// If a fortress opens no lock: the 1:1 pairing is broken, and its hint
/// tile would say nothing true.
pub(crate) fn stamp_into(build: &mut BuildResult, state: &GlobalState) {
    // The wand gate's masonry. `wand_gate::apply` installs the opener and its
    // hooks; the cell it stands on is a map tile like any other, and `W8`'s
    // builder reserved it (`WorldState::wand_gate_reserved`) so nothing else
    // claimed it.
    if state.wands_required > 0 {
        let (row, col) = rom_data::W8_WAND_GATE_POS;
        build.worlds[rom_data::W8_IDX].grid.set(row, col, rom_data::WAND_GATE_TILE);
    }

    for (world, built) in build.worlds.iter_mut().enumerate() {
        // **Slots, first, because everything below reads them.** `relocate`
        // exchanges a fortress with a level in another world, so a slot can
        // have changed world, position and fortress id since the build handed
        // it over. `section_count` is the writer's loop bound over fortress
        // ids, and a world that lost one leaves a hole in the numbering, so it
        // is the highest id in use rather than the count of them.
        built.slots = state.worlds[world].slots.clone();
        built.section_count = built
            .slots
            .iter()
            .filter(|s| s.kind == SlotKind::Fortress)
            .map(|s| s.section + 1)
            .max()
            .unwrap_or(0);

        for ((pad_world, (row, col)), _) in state.pad_edges() {
            if pad_world == world {
                built.grid.set(row, col, rom_data::TILE_TELEPAD);
            }
        }

        // Uninstalled locks are dropped; the rest take the maze's fortress,
        // which may be in another world. This is the whole of what used to be
        // `maze::writer::lock_keys` — the pairing travels in the model now, so
        // the writer emits the rows for both modes.
        let installed: HashMap<Pos, FortRef> = state
            .locks
            .iter()
            .filter(|l| l.world == world)
            .filter_map(|l| l.fort.map(|f| (l.pos, f)))
            .collect();
        built.locks.retain(|l| installed.contains_key(&l.pos));
        for lock in &mut built.locks {
            lock.fort = installed[&lock.pos];
            // **Restamp the verdict, do not inherit it.** `secret_exit_safe` as
            // the builder left it asks a per-world question, and the maze asks a
            // bigger one: with this lock sealed forever, is the castle still
            // reachable *and* are K airship docks still reachable, across all
            // eight worlds. The per-world flag over-promises on 19% of locks at
            // K=3 and 43% at K=7, so shipping it unchanged hands the writer
            // slots that would strand the player who takes 1-F's secret exit.
            let li = state
                .locks
                .iter()
                .position(|l| l.world == world && l.pos == lock.pos)
                .expect("the lock came from this list");
            lock.secret_exit_safe = state.winnable_with_lock_sealed(li);
        }

        // Say on each fortress where the lock it opens is. Own world wins,
        // then World 8, then elsewhere — so a World 8 fortress opening a World
        // 8 lock reads OwnWorld, not World8. Whether the player is told, and
        // which tile says it, is the writer's call.
        //
        // **Every fortress opens a lock, or the seed panics.** A lockless one
        // would draw a random fortress tile, and with hints on that can be a
        // false hint. Only the fill's fallbacks that uninstall a lock
        // (`fill.rs`) could make one, and none did in 1000 seeds (2026-10).
        for slot in built.slots.iter_mut().filter(|s| s.kind == SlotKind::Fortress) {
            let fort = FortRef { world, section: slot.section };
            let lock = state
                .locks
                .iter()
                .find(|l| l.fort == Some(fort))
                .unwrap_or_else(|| panic!("fortress {fort:?} at {:?} opens no lock", slot.pos));
            slot.lock_hint = if lock.world == world {
                LockHint::OwnWorld
            } else if lock.world == rom_data::W8_IDX {
                LockHint::World8
            } else {
                LockHint::Elsewhere
            };
        }
    }

    // Fortress counts moved with the slots. Only the censuses read this, but a
    // stale count is a lie the next reader would have to catch by hand.
    for wi in 0..build.worlds.len() {
        build.fort_counts[wi] =
            build.worlds[wi].slots.iter().filter(|s| s.kind == SlotKind::Fortress).count();
    }
}
