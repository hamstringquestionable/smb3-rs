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
//! - [`island_links`] — useless pipe stops: islands a pipe takes the player to
//!   that give them nothing to do and nothing to choose (W3 player reports,
//!   2026-12).

use super::types::stamp_slots;
use super::*;
use crate::randomize::overworld::map_walker::walk_map_without_canoe;

/// One island's makeup. An island is a component of the walk network with
/// neither pipe nor canoe edges: both are LINKS between islands here, so a
/// dock island is its own island, not part of the mainland.
#[derive(Clone, Debug, Default)]
pub(super) struct IslandInfo {
    /// Every node on it: blanks, slots, pipe mouths, docks.
    pub(super) nodes: usize,
    pub(super) pipe_mouths: usize,
    pub(super) docks: usize,
    /// Things worth a trip (user, 2026-12): fortress, toad house, bonus game,
    /// a Hammer Bro sprite. Levels are not — a level on an island is skipped,
    /// nothing makes the player play it.
    pub(super) useful: usize,
    pub(super) levels: usize,
    /// Distinct other islands it links to by pipe or canoe.
    pub(super) neighbors: Vec<usize>,
}

impl IslandInfo {
    /// 3+ distinct neighbours: arriving here, the player chooses where next.
    pub(super) fn is_fork(&self) -> bool {
        self.neighbors.len() >= 3
    }

    /// Reached by pipe, and worth neither a visit nor a choice: no useful
    /// content, no dock, not a fork.
    pub(super) fn is_useless_stop(&self) -> bool {
        self.pipe_mouths > 0 && self.useful == 0 && self.docks == 0 && !self.is_fork()
    }
}

/// The island-link check for one world. Start's and target's islands are
/// never counted (they have a role whatever is on them).
#[derive(Clone, Debug, Default)]
pub(super) struct IslandLinks {
    /// Islands with a pipe mouth.
    pub(super) pipe_islands: usize,
    /// Islands with a dock and no pipe mouth.
    pub(super) dock_islands: usize,
    /// Pipe islands that are [`IslandInfo::is_useless_stop`].
    pub(super) useless: usize,
    /// Useless stops with 2+ pipe mouths: pipe in, walk to the next pipe,
    /// pipe out — functionally one long pipe. The reported complaint.
    pub(super) useless_pass: usize,
    /// Most useless stops joined to each other in one group: 2+ is a chain.
    pub(super) longest_useless_run: usize,
    /// Pipe islands that are forks.
    pub(super) forks: usize,
    /// Pipe pairs not needed to reach anything: with canoe links taken
    /// first, every pair that joins two already-joined islands closes a
    /// loop. These are the pairs that make route choice; the rest only
    /// connect.
    pub(super) spare_pipes: usize,
    /// Every island in the world, for dumps.
    pub(super) detail: Vec<IslandInfo>,
    pub(super) start_island: Option<usize>,
    pub(super) target_island: Option<usize>,
}

/// Split the world into islands with pipes and canoes as links between them,
/// and measure what each island gives the player.
pub(super) fn island_links(built: &BuiltWorld) -> IslandLinks {
    let wi = built.world_idx;
    let mut stamped = built.grid.clone();
    stamp_slots(&mut stamped, &built.slots);
    let start = rom_data::find_start(&stamped);
    let target = find_target(&stamped, wi);
    let canoes = rom_data::canoe_edges(wi, &built.grid);

    // Every node position, start first so its island is id 0.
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
    seeds.extend(canoes.iter().flat_map(|&(a, b)| [a, b]));
    seeds.extend(target);
    seeds.sort_unstable();
    seeds.dedup();
    if let Some(s) = start {
        seeds.retain(|&p| p != s);
        seeds.insert(0, s);
    }

    let none = HashSet::new();
    let mut island_of: HashMap<Pos, usize> = HashMap::new();
    let mut detail: Vec<IslandInfo> = Vec::new();
    for &seed in &seeds {
        if island_of.contains_key(&seed) {
            continue;
        }
        let id = detail.len();
        let walk = walk_map_without_canoe(&built.grid, &[], Some(seed), wi, &none);
        let mut info = IslandInfo::default();
        for &q in &seeds {
            if !island_of.contains_key(&q) && (q == seed || walk.nodes.contains(&q)) {
                island_of.insert(q, id);
                info.nodes += 1;
            }
        }
        detail.push(info);
    }

    for s in &built.slots {
        let Some(&id) = island_of.get(&s.pos) else { continue };
        match s.kind {
            SlotKind::Fortress | SlotKind::ToadHouse | SlotKind::BonusGame => {
                detail[id].useful += 1
            }
            SlotKind::Level => detail[id].levels += 1,
            _ => {}
        }
    }
    for hb in &built.hb_sprites {
        if let Some(&id) = island_of.get(&hb.grid_pos) {
            detail[id].useful += 1;
        }
    }

    // Links. Union-find over islands: canoes first (free), then pipes, so a
    // pipe that joins two already-joined islands is a spare (loop) pair.
    let mut parent: Vec<usize> = (0..detail.len()).collect();
    fn root(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    let mut link = |detail: &mut Vec<IslandInfo>, a: usize, b: usize| -> bool {
        if a != b {
            if !detail[a].neighbors.contains(&b) {
                detail[a].neighbors.push(b);
            }
            if !detail[b].neighbors.contains(&a) {
                detail[b].neighbors.push(a);
            }
        }
        let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
        parent[ra] = rb;
        ra != rb
    };
    for &(a, b) in &canoes {
        let (Some(&ia), Some(&ib)) = (island_of.get(&a), island_of.get(&b)) else { continue };
        detail[ia].docks += 1;
        detail[ib].docks += 1;
        link(&mut detail, ia, ib);
    }
    let mut spare_pipes = 0;
    for &(a, b) in &built.pipe_pairs {
        let (Some(&ia), Some(&ib)) = (island_of.get(&a), island_of.get(&b)) else { continue };
        detail[ia].pipe_mouths += 1;
        detail[ib].pipe_mouths += 1;
        if !link(&mut detail, ia, ib) {
            spare_pipes += 1;
        }
    }

    let start_island = start.and_then(|p| island_of.get(&p).copied());
    let target_island = target.and_then(|p| island_of.get(&p).copied());
    let counted = |id: usize| Some(id) != start_island && Some(id) != target_island;

    let mut out = IslandLinks { start_island, target_island, spare_pipes, ..Default::default() };
    for isl in detail.iter().enumerate().filter(|&(id, _)| counted(id)).map(|(_, i)| i) {
        if isl.pipe_mouths > 0 {
            out.pipe_islands += 1;
            out.forks += usize::from(isl.is_fork());
            if isl.is_useless_stop() {
                out.useless += 1;
                out.useless_pass += usize::from(isl.pipe_mouths >= 2);
            }
        } else if isl.docks > 0 {
            out.dock_islands += 1;
        }
    }

    // Longest run of useless stops joined directly to one another.
    let useless_here = |id: usize| counted(id) && detail[id].is_useless_stop();
    let mut seen: HashSet<usize> = HashSet::new();
    for id in (0..detail.len()).filter(|&id| useless_here(id)) {
        if !seen.insert(id) {
            continue;
        }
        let mut size = 0;
        let mut stack = vec![id];
        while let Some(cur) = stack.pop() {
            size += 1;
            for &next in &detail[cur].neighbors {
                if useless_here(next) && seen.insert(next) {
                    stack.push(next);
                }
            }
        }
        out.longest_useless_run = out.longest_useless_run.max(size);
    }

    out.detail = detail;
    out
}
