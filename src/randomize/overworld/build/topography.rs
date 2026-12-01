//! Topography census: measurements of a built world's map SHAPE as a player
//! meets it, as opposed to the route-cost numbers in `metrics`/`route_choice`.
//!
//! Each check is one plain function over a finished [`BuiltWorld`], returning
//! a small struct of counts. `test_topography_census` (in `tests.rs`) runs
//! every check over many seeds and prints one table per check. A new kind of
//! "this map looks wrong" complaint becomes a new function here and a new
//! table there — nothing more.
//!
//! Checks so far:
//! - [`island_pipes`] — pipe-only islands: islands with nothing to play on
//!   them, so the player pipes in and straight back out (W3 player reports,
//!   2026-12).

use super::types::stamp_slots;
use super::*;

/// One pipe-reached island's makeup.
#[derive(Clone, Debug)]
pub(super) struct IslandInfo {
    /// Every node on it: blanks, slots, pipe mouths.
    pub(super) nodes: usize,
    /// Pipe mouths on it.
    pub(super) mouths: usize,
    /// Playable stops: level (troll pipes included), fortress, toad house,
    /// bonus game. Hammer Bro slots are NOT counted — they are empty path a
    /// sprite may or may not wander onto.
    pub(super) content: usize,
    /// Islands it shares a pipe with (ids into the same list).
    pub(super) links: Vec<usize>,
}

impl IslandInfo {
    /// Nothing to play: the island is only a pipe stop.
    pub(super) fn is_empty(&self) -> bool {
        self.content == 0
    }
}

/// The pipe-only-island check for one world.
#[derive(Clone, Debug, Default)]
pub(super) struct IslandPipes {
    /// Islands with at least one pipe mouth, other than the start's and the
    /// target's. A world with no water splits has 0 and every other figure
    /// is 0 too.
    pub(super) islands: usize,
    /// Of those, islands with no content at all.
    pub(super) empty: usize,
    /// Empty islands with 2+ mouths: pipe in, walk to the other pipe, pipe
    /// out. The reported W3 complaint.
    pub(super) pass_through: usize,
    /// Empty islands with 1 mouth: a pipe to nowhere and back.
    pub(super) dead_end: usize,
    /// Most empty islands joined to each other by pipes in one group: a
    /// player crossing it takes this many empty stops in a row. 0 = none,
    /// 1 = lone empty islands, 2+ = chains.
    pub(super) longest_empty_run: usize,
    /// Every island in the world, start's and target's included, for dumps.
    pub(super) detail: Vec<IslandInfo>,
    /// Which entry of `detail` is the start's / target's island.
    pub(super) start_island: Option<usize>,
    pub(super) target_island: Option<usize>,
}

/// Split the world into islands — components of the walk network with NO pipe
/// edges (canoe edges count, as the builder's own `pocket_map` does) — and
/// measure what is on each.
pub(super) fn island_pipes(built: &BuiltWorld) -> IslandPipes {
    let wi = built.world_idx;
    let mut stamped = built.grid.clone();
    stamp_slots(&mut stamped, &built.slots);
    let start = rom_data::find_start(&stamped);
    let target = find_target(&stamped, wi);

    // Every node position, start first so the mainland claims its canoe
    // islands before they can seed themselves (same rule as `pocket_map`).
    let mut seeds: Vec<Pos> = Vec::new();
    for r in 0..built.grid.rows() {
        for c in 0..built.grid.cols {
            if rom_data::VALID_BLANK_TILES.contains(&built.grid.get(r, c)) {
                seeds.push((r, c));
            }
        }
    }
    seeds.extend(built.slots.iter().map(|s| s.pos));
    seeds.extend(built.pipe_pairs.iter().flat_map(|&(a, b)| [a, b]));
    seeds.extend(target);
    seeds.sort_unstable();
    seeds.dedup();
    if let Some(s) = start {
        seeds.retain(|&p| p != s);
        seeds.insert(0, s);
    }

    let mut island_of: HashMap<Pos, usize> = HashMap::new();
    let mut detail: Vec<IslandInfo> = Vec::new();
    for &seed in &seeds {
        if island_of.contains_key(&seed) {
            continue;
        }
        let id = detail.len();
        let reach = walk_reachable(&built.grid, &[], Some(seed), wi);
        let mut nodes = 0;
        for &q in &seeds {
            if !island_of.contains_key(&q) && reach.contains(q) {
                island_of.insert(q, id);
                nodes += 1;
            }
        }
        detail.push(IslandInfo { nodes, mouths: 0, content: 0, links: Vec::new() });
    }

    for s in &built.slots {
        let playable = matches!(
            s.kind,
            SlotKind::Level | SlotKind::Fortress | SlotKind::ToadHouse | SlotKind::BonusGame
        );
        if let (true, Some(&id)) = (playable, island_of.get(&s.pos)) {
            detail[id].content += 1;
        }
    }
    for &(a, b) in &built.pipe_pairs {
        let (Some(&ia), Some(&ib)) = (island_of.get(&a), island_of.get(&b)) else { continue };
        detail[ia].mouths += 1;
        detail[ib].mouths += 1;
        if ia != ib {
            detail[ia].links.push(ib);
            detail[ib].links.push(ia);
        }
    }

    let start_island = start.and_then(|p| island_of.get(&p).copied());
    let target_island = target.and_then(|p| island_of.get(&p).copied());
    // Only islands a pipe reaches: a mouthless one is an orphan cell the
    // walker cannot get to (vanilla W3 has one), not a stop on any route.
    let counted =
        |id: usize| Some(id) != start_island && Some(id) != target_island && detail[id].mouths > 0;

    let mut out = IslandPipes { start_island, target_island, ..Default::default() };
    for isl in detail.iter().enumerate().filter(|&(id, _)| counted(id)).map(|(_, isl)| isl) {
        out.islands += 1;
        if isl.is_empty() {
            out.empty += 1;
            match isl.mouths {
                0 => {}
                1 => out.dead_end += 1,
                _ => out.pass_through += 1,
            }
        }
    }

    // Longest run: the biggest group of empty, counted islands joined
    // directly to one another by pipes.
    let empty_here = |id: usize| counted(id) && detail[id].is_empty();
    let mut seen: HashSet<usize> = HashSet::new();
    for id in (0..detail.len()).filter(|&id| empty_here(id)) {
        if !seen.insert(id) {
            continue;
        }
        let mut size = 0;
        let mut stack = vec![id];
        while let Some(cur) = stack.pop() {
            size += 1;
            for &next in &detail[cur].links {
                if empty_here(next) && seen.insert(next) {
                    stack.push(next);
                }
            }
        }
        out.longest_empty_run = out.longest_empty_run.max(size);
    }

    out.detail = detail;
    out
}
