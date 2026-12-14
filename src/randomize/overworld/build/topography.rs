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
//! - [`useless_tails`] — dead ends holding levels and nothing worth a trip.
//! - [`forts_on_the_path`] — forts the player must walk through, locks open.

use super::types::stamp_slots;
use super::*;
use crate::randomize::overworld::map_walker::{walk_map_without_canoe, walk_reachable_blocked};

/// One island's makeup. An island is a component of the walk network with
/// neither pipe nor canoe edges: both are LINKS between islands here, so a
/// dock island is its own island, not part of the mainland.
#[derive(Clone, Debug, Default)]
pub(super) struct IslandInfo {
    /// Every node on it: blanks, slots, pipe mouths, docks.
    pub(super) nodes: usize,
    pub(super) pipe_mouths: usize,
    pub(super) docks: usize,
    /// Things worth a trip: see [`worth_a_trip`].
    pub(super) useful: usize,
    pub(super) levels: usize,
    pub(super) forts: usize,
    pub(super) hb_sprites: usize,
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
    /// Forts in the world, and those on a pipe island (start's and goal's
    /// islands excluded).
    pub(super) forts: usize,
    pub(super) island_forts: usize,
    /// Wandering Hammer Bro sprites, and those starting on a pipe island.
    pub(super) hb_sprites: usize,
    pub(super) island_hb: usize,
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

    for s in built.slots.iter().filter(|s| s.kind == SlotKind::Fortress) {
        if let Some(&id) = island_of.get(&s.pos) {
            detail[id].forts += 1;
        }
    }
    for h in &built.hb_sprites {
        if let Some(&id) = island_of.get(&h.grid_pos) {
            detail[id].hb_sprites += 1;
        }
    }
    let useful = worth_a_trip(built);
    for p in &useful {
        if let Some(&id) = island_of.get(p) {
            detail[id].useful += 1;
        }
    }
    for s in built.slots.iter().filter(|s| s.kind == SlotKind::Level && !useful.contains(&s.pos)) {
        if let Some(&id) = island_of.get(&s.pos) {
            detail[id].levels += 1;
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

    let forts = built.slots.iter().filter(|s| s.kind == SlotKind::Fortress).count();
    let mut out =
        IslandLinks { start_island, target_island, spare_pipes, forts, ..Default::default() };
    out.hb_sprites = built.hb_sprites.len();
    for isl in detail.iter().enumerate().filter(|&(id, _)| counted(id)).map(|(_, i)| i) {
        if isl.pipe_mouths > 0 {
            out.pipe_islands += 1;
            out.island_forts += isl.forts;
            out.island_hb += isl.hb_sprites;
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

/// Take node `q` off the map and see what falls away. Returns whether the
/// goal is still reachable from the start, and every DEAD END that hung off
/// `q`: each separate piece of the map the player can no longer reach that
/// does not hold the goal. When `q` is on every way through, the piece beyond
/// it holds the goal and is the rest of the world, not a dead end — but other
/// pieces can still hang off `q` (a branch sprouting from the main path).
/// `q` itself is in no piece. Locks are held open — they are an overlay and
/// never stamped on `grid` — so this asks about the map's shape, not its gating.
///
/// `q` is removed by blocking the four path cells beside it, not by walling
/// the node: a pipe or canoe can still land on `q`, but nothing walks on from
/// it, so the only way past is gone either way.
fn split_at(built: &BuiltWorld, w: &Walkable, q: Pos) -> (bool, Vec<Vec<Pos>>) {
    let mut blocked = HashSet::new();
    for (dr, dc) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
        let (r, c) = (q.0 as i32 + dr, q.1 as i32 + dc);
        if r >= 0 && c >= 0 {
            blocked.insert((r as usize, c as usize));
        }
    }
    let walk = |from: Pos| {
        walk_reachable_blocked(&w.grid, &built.pipe_pairs, Some(from), built.world_idx, &blocked)
    };
    let reach = walk(w.start);
    let mut lost: Vec<Pos> =
        w.nodes.iter().copied().filter(|&p| p != q && !reach.contains(p)).collect();
    let mut pieces = Vec::new();
    while let Some(&seed) = lost.first() {
        let from_seed = walk(seed);
        let (piece, rest): (Vec<Pos>, Vec<Pos>) =
            lost.into_iter().partition(|&p| p == seed || from_seed.contains(p));
        lost = rest;
        if !piece.contains(&w.target) {
            pieces.push(piece);
        }
    }
    (reach.contains(w.target), pieces)
}

/// The stamped grid, start, goal and every node the player can reach, which
/// every cut-off check here starts from.
struct Walkable {
    grid: Grid,
    start: Pos,
    target: Pos,
    nodes: Vec<Pos>,
}

fn walkable(built: &BuiltWorld) -> Option<Walkable> {
    let mut grid = built.grid.clone();
    stamp_slots(&mut grid, &built.slots);
    let start = rom_data::find_start(&grid)?;
    let target = find_target(&grid, built.world_idx)?;
    let reach = walk_reachable_blocked(
        &grid,
        &built.pipe_pairs,
        Some(start),
        built.world_idx,
        &HashSet::new(),
    );
    let mut nodes: Vec<Pos> = Vec::new();
    for r in 0..grid.rows() {
        for c in 0..grid.cols {
            if rom_data::VALID_BLANK_TILES.contains(&built.grid.get(r, c)) {
                nodes.push((r, c));
            }
        }
    }
    nodes.extend(built.slots.iter().map(|s| s.pos));
    nodes.extend(built.pipe_pairs.iter().flat_map(|&(a, b)| [a, b]));
    nodes.extend(
        rom_data::canoe_edges(built.world_idx, &built.grid).iter().flat_map(|&(a, b)| [a, b]),
    );
    nodes.push(target);
    nodes.sort_unstable();
    nodes.dedup();
    nodes.retain(|&p| reach.contains(p));
    Some(Walkable { grid, start, target, nodes })
}

/// A dead end nobody has a reason to enter: part of the map that hangs off the
/// rest through one node, holds at least one level, and nothing worth a trip
/// ([`worth_a_trip`]: a fortress, toad house, bonus game, Hammer Bro, or an
/// item-paying piranha plant). Players skip these every time (user ratings,
/// 2026-12-05: "no value, will ALWAYS be skipped").
#[derive(Clone, Debug)]
pub(super) struct Tail {
    /// The node it hangs off; not part of the tail.
    pub(super) junction: Pos,
    /// Every node in it.
    pub(super) nodes: Vec<Pos>,
    /// The level slots in it.
    pub(super) levels: Vec<Pos>,
}

/// Every useless tail in a world, largest first. A tail inside a bigger one is
/// not listed again.
pub(super) fn useless_tails(built: &BuiltWorld) -> Vec<Tail> {
    let Some(w) = walkable(built) else { return Vec::new() };
    let useful = worth_a_trip(built);
    let levels: HashSet<Pos> = built
        .slots
        .iter()
        .filter(|s| s.kind == SlotKind::Level && !useful.contains(&s.pos))
        .map(|s| s.pos)
        .collect();

    let mut tails: Vec<Tail> = Vec::new();
    for &q in w.nodes.iter().filter(|&&q| q != w.start && q != w.target) {
        for piece in split_at(built, &w, q).1 {
            if piece.iter().any(|p| useful.contains(p)) {
                continue;
            }
            let lv: Vec<Pos> = piece.iter().copied().filter(|p| levels.contains(p)).collect();
            if !lv.is_empty() {
                tails.push(Tail { junction: q, nodes: piece, levels: lv });
            }
        }
    }
    // Largest first, then drop any tail whose nodes all sit in one kept.
    tails.sort_by(|a, b| b.nodes.len().cmp(&a.nodes.len()).then(a.junction.cmp(&b.junction)));
    let mut kept: Vec<Tail> = Vec::new();
    for t in tails {
        if !kept.iter().any(|k| t.nodes.iter().all(|p| k.nodes.contains(p))) {
            kept.push(t);
        }
    }
    kept
}

/// Fortresses on every way through, locks held open: the player walks through
/// them anyway, so playing them is no choice. The builder already refuses to
/// place one (`WorldState::forced_positions`); this reports what got through.
pub(super) fn forts_on_the_path(built: &BuiltWorld) -> Vec<Pos> {
    let Some(w) = walkable(built) else { return Vec::new() };
    built
        .slots
        .iter()
        .filter(|s| s.kind == SlotKind::Fortress)
        .map(|s| s.pos)
        .filter(|&q| !split_at(built, &w, q).0)
        .collect()
}

/// Every spot worth a trip on its own (user, 2026-12): a fortress, toad house,
/// bonus game, Hammer Bro sprite, or a piranha plant level that pays out an
/// item. Plain levels are not — nothing makes the player play one.
///
/// A plant counts only where it is one of the two vanilla plant levels: with
/// Piranha Shuffle Off on a generated map those are pinned to World 7 slots
/// (`piranha_home`), which is what this can see. Under Wild the plants sit on
/// ordinary levels and count as levels, as they should. Under On the plant
/// levels are dealt by the writer, after the build, so they count as levels
/// here too — an undercount of destinations, never an overcount.
fn worth_a_trip(built: &BuiltWorld) -> HashSet<Pos> {
    let plant = |pin: Option<(usize, usize)>| {
        rom_data::MAP_OBJ_ENTRY_LINKS.iter().any(|&(w, _, entry)| pin == Some((w, entry)))
    };
    built
        .slots
        .iter()
        .filter(|s| {
            matches!(s.kind, SlotKind::Fortress | SlotKind::ToadHouse | SlotKind::BonusGame)
                || (s.kind == SlotKind::Level && plant(s.pin))
        })
        .map(|s| s.pos)
        .chain(built.hb_sprites.iter().map(|h| h.grid_pos))
        .collect()
}
