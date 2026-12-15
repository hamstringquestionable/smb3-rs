//! Maze Lite's groups: which worlds a telepad, a lock key or a relocated
//! fortress may join.
//!
//! Lite cuts the maze into small mazes played in sequence. Nothing crosses a
//! group boundary except the airship, so beating the last world of a group is
//! the only way into the next. Full maze is the same code with every world in
//! group 0, which is why every Lite rule is a filter that Full never trips.
//!
//! The rule, in the order the player sees the worlds: World 8 is alone; the
//! six worlds before it that are not Grass Land are paired off; and **Grass
//! Land joins the pair it sits inside or just before**, or the last pair when
//! nothing follows it. See `docs/world_maze_design.md`, "Maze Lite".

/// Grass Land's internal index. `world_order` shuffles internal worlds 0-6, so
/// Grass Land can sit anywhere on the spine before World 8.
const GRASS_LAND: usize = 0;

/// Every world in one group: the Full maze.
pub(crate) const ONE_GROUP: [u8; 8] = [0; 8];

/// Each world's group, indexed by internal world.
///
/// `spine` is the play order (internal indices), last entry the castle world.
/// A world the spine does not name gets a group of its own, so nothing joins
/// it. With an odd number of non-Grass worlds before the last — only a short
/// spine can have that — the odd one joins the group before it.
pub(crate) fn groups(spine: &[usize]) -> [u8; 8] {
    // Off-spine worlds: alone. Ids 8.. can never collide with a spine group.
    let mut group: [u8; 8] = std::array::from_fn(|w| 8 + w as u8);
    let Some((&last, body)) = spine.split_last() else {
        return group;
    };

    // Pair the non-Grass worlds; Grass is placed afterwards.
    let others: Vec<usize> = body.iter().copied().filter(|&w| w != GRASS_LAND).collect();
    let mut next_id = 0u8;
    for (i, pair) in others.chunks(2).enumerate() {
        let id = if pair.len() == 1 && i > 0 { next_id - 1 } else { next_id };
        for &w in pair {
            group[w] = id;
        }
        if id == next_id {
            next_id += 1;
        }
    }

    if let Some(at) = body.iter().position(|&w| w == GRASS_LAND) {
        // The first non-Grass world after it names its group; failing that,
        // the one before it does. A spine of Grass alone gets a group of one.
        let after = body[at + 1..].first();
        let before = at.checked_sub(1).map(|i| &body[i]);
        group[GRASS_LAND] = match after.or(before) {
            Some(&w) => group[w],
            None => next_id,
        };
        if after.is_none() && before.is_none() {
            next_id += 1;
        }
    }

    group[last] = next_id;
    group
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The groups as sets of spine positions (1-based, display numbering), in
    /// play order — the way the design doc's table writes them.
    fn by_position(spine: &[usize]) -> Vec<Vec<usize>> {
        let g = groups(spine);
        let mut out: Vec<Vec<usize>> = Vec::new();
        for (i, &w) in spine.iter().enumerate() {
            match out.last_mut() {
                Some(last) if g[spine[last[0] - 1]] == g[w] => last.push(i + 1),
                _ => out.push(vec![i + 1]),
            }
        }
        out
    }

    /// A spine with Grass Land at display position `at` (1-based) and the
    /// other worlds in index order around it, World 8 last.
    fn spine_with_grass_at(at: usize) -> Vec<usize> {
        let mut s: Vec<usize> = (1..7).collect();
        s.insert(at - 1, GRASS_LAND);
        s.push(7);
        s
    }

    /// The design doc's table, row by row.
    #[test]
    fn grass_land_makes_the_triple_wherever_it_sits() {
        let pairs_first = vec![vec![1, 2], vec![3, 4], vec![5, 6, 7], vec![8]];
        let middle = vec![vec![1, 2], vec![3, 4, 5], vec![6, 7], vec![8]];
        let triple_first = vec![vec![1, 2, 3], vec![4, 5], vec![6, 7], vec![8]];
        let want = [
            (1, &triple_first),
            (2, &triple_first),
            (3, &middle),
            (4, &middle),
            (5, &pairs_first),
            (6, &pairs_first),
            (7, &pairs_first),
        ];
        for (at, groups) in want {
            assert_eq!(&by_position(&spine_with_grass_at(at)), groups, "Grass at spine {at}");
        }
    }

    /// Groups are contiguous runs of the spine, so the airship out of a
    /// group's last world is the only edge into the next.
    #[test]
    fn every_group_is_a_run_of_the_spine() {
        for at in 1..=7 {
            let spine = spine_with_grass_at(at);
            let g = groups(&spine);
            let mut seen = Vec::new();
            for w in spine.windows(2) {
                if g[w[0]] != g[w[1]] {
                    assert!(
                        !seen.contains(&g[w[1]]),
                        "group {} reappears (Grass at {at})",
                        g[w[1]]
                    );
                    seen.push(g[w[0]]);
                }
            }
        }
    }

    /// A world the spine leaves out shares a group with nothing.
    #[test]
    fn an_off_spine_world_is_alone() {
        let g = groups(&[0, 1, 2, 7]);
        for w in [3, 4, 5, 6] {
            assert!((0..8).filter(|&o| o != w).all(|o| g[o] != g[w]), "world {w}");
        }
        // 1 and 2 pair, Grass joins them, World 8 alone.
        assert_eq!(g[0], g[1]);
        assert_eq!(g[1], g[2]);
        assert_ne!(g[2], g[7]);
    }
}
