use super::*;
use crate::randomize::overworld;
use crate::randomize::{
    levels::piranha_rooms, overworld::map_walker, overworld::node_catalog, overworld::troll_pipes,
    qol,
};
use crate::rom::Rom;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

fn load_rom() -> Option<Rom> {
    let data = std::fs::read("roms/Super Mario Bros. 3 (USA) (Rev 1).nes").ok()?;
    Rom::from_bytes(&data).ok()
}

/// The ROM as the builder actually sees it in production.
///
/// `pipeline::stages::map_fixes` runs these QoL patches *before* the overworld builder, and
/// they move map tiles — rocks off the pipe shortcuts, the W3 drawbridges, the
/// always-on W8 screen-3 water page. A builder run against plain vanilla is
/// therefore building a map no player ever gets, and it shows: on the unprepped
/// ROM the builder places **14-17** fortress slots depending on the seed, and on
/// the prepped one it places **17 every time**, which is what
/// `redistribute_fortresses` deals.
///
/// `overworld::build::tests::load_rom` has always done this; this module's
/// `load_rom` above never has. The fortress tests below use this one, because a
/// census taken on a map the game does not produce is worth nothing. Fixing the
/// rest of the module is a separate job — several tests here pin values
/// measured against the unprepped map.
fn load_prepped_rom() -> Option<Rom> {
    let mut out = load_rom()?;
    qol::fix_w3_drawbridges(&mut out);
    crate::randomize::overworld::map_source::vanilla::stamp_fixes(&mut out, false, false);
    qol::fix_big_q_block_rooms(&mut out);
    Some(out)
}

/// Standard test pickup: spade games + toad houses shuffled.
fn standard_pickup(
    rom: &Rom,
    catalog: &node_catalog::NodeCatalog,
) -> overworld::pickup::PickupResult {
    overworld::pickup::pick_up(
        rom,
        catalog,
        overworld::pickup::PickupFlags {
            shuffle_spade_games: true,
            shuffle_toad_houses: true,
            ..Default::default()
        },
    )
}

/// Standard test build flags: toad houses shuffled.
fn standard_build_flags() -> overworld::build::BuildFlags {
    overworld::build::BuildFlags { shuffle_toad_houses: true, ..Default::default() }
}

#[test]
fn test_pool_assignment_exhaustive() {
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let build = overworld::build::build(
        &rom,
        &OverworldData { pickup: &pickup, catalog: &catalog },
        &mut rng,
        standard_build_flags(),
    );

    let mut rng2 = ChaCha8Rng::seed_from_u64(99);
    let assignments = assign_pool(
        &build,
        &OverworldData { pickup: &pickup, catalog: &catalog },
        &mut rng2,
        WriteFlags::default(),
    );

    // Collect all assigned pool indices.
    let mut used: Vec<usize> = Vec::new();
    for wa in &assignments {
        for a in &wa.fortress {
            used.push(a.pool_idx);
        }
        for a in &wa.level {
            used.push(a.pool_idx);
        }
        for pa in &wa.pipes {
            used.push(pa.pool_idx_a);
            used.push(pa.pool_idx_b);
        }
        if let Some(a) = &wa.airship {
            used.push(a.pool_idx);
        }
        if let Some(a) = &wa.bowser {
            used.push(a.pool_idx);
        }
        for a in &wa.bonus {
            used.push(a.pool_idx);
        }
        for a in &wa.toad {
            used.push(a.pool_idx);
        }
    }

    // No pool entry assigned more than once.
    let total_used = used.len();
    used.sort();
    used.dedup();
    assert_eq!(used.len(), total_used, "duplicate pool assignments detected",);

    // Per-world assignment count must not exceed available pointer table slots.
    for (wi, wa) in assignments.iter().enumerate() {
        let level_like = wa.fortress.len()
            + wa.level.len()
            + wa.pipes.len() * 2
            + wa.bonus.len()
            + wa.toad.len();
        let total = level_like + wa.hammer_bro.len();
        let available = pickup.worlds[wi].pool_indices.len();
        assert!(
            total <= available,
            "W{}: {} assignments exceed {} available pointer table slots",
            wi + 1,
            total,
            available,
        );
    }
}

#[test]
fn test_troll_pipes_never_assigned_hand_levels() {
    // Troll pipes don't clear when beaten — a hand level (8-Hnd1/2/3)
    // behind a troll pipe would be infinitely farmable for items. The
    // level-assignment pass must skip hand levels for troll-pipe slots.
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);

    for seed in 0u64..32 {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut build = overworld::build::build(
            &rom,
            &OverworldData { pickup: &pickup, catalog: &catalog },
            &mut rng,
            standard_build_flags(),
        );
        troll_pipes::mark_troll_pipes(&mut build, &mut rng);

        let troll_positions: HashSet<(usize, (usize, usize))> = build
            .worlds
            .iter()
            .flat_map(|w| {
                w.slots.iter().filter(|s| s.is_troll_pipe).map(move |s| (w.world_idx, s.pos))
            })
            .collect();

        let assignments = assign_pool(
            &build,
            &OverworldData { pickup: &pickup, catalog: &catalog },
            &mut rng,
            WriteFlags::default(),
        );

        for (wi, wa) in assignments.iter().enumerate() {
            for a in &wa.level {
                if !troll_positions.contains(&(wi, a.pos)) {
                    continue;
                }
                let ce = &catalog.entries[pickup.pool[a.pool_idx].catalog_idx];
                assert!(
                    !rom_data::is_hand_level(ce.world_idx, ce.entry_idx),
                    "seed {seed}: W{} troll pipe at {:?} got hand level (W{} entry {})",
                    wi + 1,
                    a.pos,
                    ce.world_idx + 1,
                    ce.entry_idx,
                );
            }
        }
    }
}

/// Friendlier Levels must (a) actually keep the blocked levels off the map and
/// (b) leave the deck long enough to deal. The draw is a bare
/// `pop_front().expect(...)` against a fixed `VANILLA_LEVEL_COUNT` of slots, so
/// a short deck panics rather than degrading — which makes the count assertion
/// as load-bearing as the blocklist one.
///
/// Both beta arms are checked because they refill differently: with beta stages
/// on the deck is already oversized and absorbs the removals, so no duplicate
/// is needed; with them off every removal becomes a duplicate.
#[test]
fn test_friendlier_levels_blocks_and_refills() {
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };

    for beta in [false, true] {
        let catalog = node_catalog::NodeCatalog::build(&rom, beta);
        let pickup = standard_pickup(&rom, &catalog);

        for seed in 0u64..16 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            let build = overworld::build::build(
                &rom,
                &OverworldData { pickup: &pickup, catalog: &catalog },
                &mut rng,
                standard_build_flags(),
            );
            let assignments = assign_pool(
                &build,
                &OverworldData { pickup: &pickup, catalog: &catalog },
                &mut rng,
                WriteFlags { friendlier_levels: true, ..Default::default() },
            );

            let placed: Vec<usize> =
                assignments.iter().flat_map(|wa| wa.level.iter().map(|a| a.pool_idx)).collect();

            assert_eq!(
                placed.len(),
                overworld::build::VANILLA_LEVEL_COUNT,
                "beta={beta} seed {seed}: dealt {} levels, expected {}",
                placed.len(),
                overworld::build::VANILLA_LEVEL_COUNT,
            );

            let mut seen: HashMap<usize, usize> = HashMap::new();
            for pi in &placed {
                let ce = &catalog.entries[pickup.pool[*pi].catalog_idx];
                assert!(
                    !rom_data::is_friendlier_blocked(&ce.name),
                    "beta={beta} seed {seed}: blocked level {} was placed",
                    ce.name,
                );
                *seen.entry(*pi).or_insert(0) += 1;
            }

            // Nothing is dealt three times, and nothing holding a one-off item
            // is dealt twice.
            for (&pi, &n) in &seen {
                let ce = &catalog.entries[pickup.pool[pi].catalog_idx];
                assert!(n <= 2, "beta={beta} seed {seed}: {} dealt {n} times", ce.name);
                if n > 1 {
                    assert!(
                        !rom_data::is_chest_level(ce.world_idx, ce.entry_idx)
                            && !rom_data::is_hand_level(ce.world_idx, ce.entry_idx),
                        "beta={beta} seed {seed}: {} holds a one-off item and was dealt twice",
                        ce.name,
                    );
                }
            }

            // Beta stages absorb the removals; without them the shortfall is
            // made up with duplicates, one per blocked level.
            let dupes = placed.len() - seen.len();
            let expected = if beta { 0 } else { rom_data::FRIENDLIER_BLOCKED_LEVELS.len() };
            assert_eq!(dupes, expected, "beta={beta} seed {seed}: {dupes} duplicates");
        }
    }
}

/// Deja Vu deck surgery, both modes and both beta arms.
///
/// Three things the deck has to keep true no matter how it is redealt:
///
///  - The deal still fills every slot. The draw is a bare
///    `pop_front().expect(...)` against a fixed `VANILLA_LEVEL_COUNT`, so a
///    short deck panics rather than degrading.
///  - A level holding a one-off inventory item is dealt exactly once — never
///    twice (the item would be handed out twice) and never zero times (it
///    would be unreachable).
///  - The mode does what it says: `Double` caps a level at two tiles, `Wild`
///    does not.
///
/// Both beta arms are checked because they change the deck length before Deja
/// Vu ever sees it: with beta stages on it starts oversized.
#[test]
fn test_deja_vu_repeats_levels() {
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };

    for beta in [false, true] {
        let catalog = node_catalog::NodeCatalog::build(&rom, beta);
        let pickup = standard_pickup(&rom, &catalog);

        for mode in [DejaVuMode::Double, DejaVuMode::Wild] {
            // Wild only has to *allow* unbounded repeats, so the "it repeats at
            // all" check is over the whole seed range rather than per seed.
            let mut max_copies = 0usize;

            for seed in 0u64..16 {
                let mut rng = ChaCha8Rng::seed_from_u64(seed);
                let build = overworld::build::build(
                    &rom,
                    &OverworldData { pickup: &pickup, catalog: &catalog },
                    &mut rng,
                    standard_build_flags(),
                );
                let assignments = assign_pool(
                    &build,
                    &OverworldData { pickup: &pickup, catalog: &catalog },
                    &mut rng,
                    WriteFlags { deja_vu: mode, ..Default::default() },
                );

                let placed: Vec<usize> =
                    assignments.iter().flat_map(|wa| wa.level.iter().map(|a| a.pool_idx)).collect();

                assert_eq!(
                    placed.len(),
                    overworld::build::VANILLA_LEVEL_COUNT,
                    "beta={beta} {mode:?} seed {seed}: dealt {} levels",
                    placed.len(),
                );

                let mut seen: HashMap<usize, usize> = HashMap::new();
                for &pi in &placed {
                    *seen.entry(pi).or_insert(0) += 1;
                }

                for (&pi, &n) in &seen {
                    let ce = &catalog.entries[pickup.pool[pi].catalog_idx];
                    let unique = rom_data::is_chest_level(ce.world_idx, ce.entry_idx)
                        || rom_data::is_hand_level(ce.world_idx, ce.entry_idx);
                    if unique {
                        assert_eq!(
                            n, 1,
                            "beta={beta} {mode:?} seed {seed}: {} holds a one-off item and was dealt {n} times",
                            ce.name,
                        );
                    }
                    if mode == DejaVuMode::Double {
                        assert!(
                            n <= 2,
                            "beta={beta} {mode:?} seed {seed}: {} dealt {n} times",
                            ce.name,
                        );
                    }
                    max_copies = max_copies.max(n);
                }

                // Every one-off item still reaches the map.
                for &pi in &level_pool_unique_items(&catalog, &pickup) {
                    assert!(
                        seen.contains_key(&pi),
                        "beta={beta} {mode:?} seed {seed}: {} holds a one-off item and was not dealt",
                        catalog.entries[pickup.pool[pi].catalog_idx].name,
                    );
                }
            }

            assert!(
                max_copies >= 2,
                "beta={beta} {mode:?}: no level was ever repeated across 16 seeds",
            );
        }
    }
}

/// The pool index of 1-F, the one fortress that holds a chest item.
fn fort_1f_pool_idx(
    catalog: &node_catalog::NodeCatalog,
    pickup: &overworld::pickup::PickupResult,
) -> usize {
    let found: Vec<usize> = pickup
        .pool
        .iter()
        .enumerate()
        .filter(|(_, pe)| {
            let ce = &catalog.entries[pe.catalog_idx];
            matches!(ce.kind, NodeKind::Fortress)
                && rom_data::is_chest_level(ce.world_idx, ce.entry_idx)
        })
        .map(|(pi, _)| pi)
        .collect();
    assert_eq!(found.len(), 1, "expected exactly one chest-holding fortress (1-F)");
    found[0]
}

/// Deja Vu's fortress half, both modes and both Friendlier arms.
///
/// This is a **redeal**, the same one the level deck gets: the deck is rebuilt
/// to exactly the number of fortress slots on the map, so a fortress the deal
/// misses sits the seed out. Four things have to hold no matter which arm runs:
///
///  - Every fortress slot still gets a fortress. The draw is a bare `expect`,
///    so a short deck is a panic rather than a gap.
///  - 1-F is dealt exactly once — seeded into the deck ahead of the redeal and
///    never a source. A second copy hands the warp whistle over twice, and its
///    secret exit skips Boom-Boom, so a copy could land on a lock it can never
///    open.
///  - With Friendlier Levels on, the blocked pair is gone from every arm.
///  - The mode does what it says: `Double` caps a fortress at two tiles, `Wild`
///    does not.
///
/// The pairing itself is checked elsewhere — `lock_keys::assert_one_key_per_lock`
/// is what says two tiles holding the same fortress still key two locks, and it
/// holds because a key is a map position, not a level.
#[test]
fn test_deja_vu_repeats_fortresses() {
    let rom = match load_prepped_rom() {
        Some(r) => r,
        None => return,
    };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);
    let fort_1f = fort_1f_pool_idx(&catalog, &pickup);

    for mode in [DejaVuMode::Double, DejaVuMode::Wild] {
        for friendlier in [false, true] {
            // Wild only has to *allow* unbounded repeats, and a fort only
            // sometimes sits out, so both are asserted over the seed range
            // rather than per seed.
            let mut max_copies = 0usize;
            let mut ever_sat_out = false;

            for seed in 0u64..16 {
                let mut rng = ChaCha8Rng::seed_from_u64(seed);
                let build = overworld::build::build(
                    &rom,
                    &OverworldData { pickup: &pickup, catalog: &catalog },
                    &mut rng,
                    standard_build_flags(),
                );
                let slots: usize = build
                    .worlds
                    .iter()
                    .map(|w| {
                        w.slots
                            .iter()
                            .filter(|s| s.kind == overworld::build::SlotKind::Fortress)
                            .count()
                    })
                    .sum();

                let assignments = assign_pool(
                    &build,
                    &OverworldData { pickup: &pickup, catalog: &catalog },
                    &mut rng,
                    WriteFlags {
                        deja_vu: mode,
                        deja_vu_forts: true,
                        friendlier_levels: friendlier,
                        ..Default::default()
                    },
                );
                let placed: Vec<usize> = assignments
                    .iter()
                    .flat_map(|wa| wa.fortress.iter().map(|a| a.pool_idx))
                    .collect();

                assert_eq!(
                    placed.len(),
                    slots,
                    "{mode:?} friendlier={friendlier} seed {seed}: {} forts for {slots} slots",
                    placed.len(),
                );
                assert_eq!(
                    slots,
                    rom_data::FORTRESS_ENTRIES.len(),
                    "{mode:?} friendlier={friendlier} seed {seed}: builder placed {slots} \
                     fortress slots, not the full roster",
                );

                let mut seen: HashMap<usize, usize> = HashMap::new();
                for &pi in &placed {
                    *seen.entry(pi).or_insert(0) += 1;
                }

                assert_eq!(
                    seen.get(&fort_1f).copied().unwrap_or(0),
                    1,
                    "{mode:?} friendlier={friendlier} seed {seed}: 1-F dealt {:?} times, not once",
                    seen.get(&fort_1f),
                );

                for (&pi, &n) in &seen {
                    let name = &catalog.entries[pickup.pool[pi].catalog_idx].name;
                    if friendlier {
                        assert!(
                            !rom_data::is_friendlier_blocked_fort(name),
                            "{mode:?} seed {seed}: blocked fort {name} was placed",
                        );
                    }
                    if mode == DejaVuMode::Double {
                        assert!(
                            n <= 2,
                            "{mode:?} friendlier={friendlier} seed {seed}: {name} dealt {n} times",
                        );
                    }
                    max_copies = max_copies.max(n);
                }

                // A redeal deals `slots` cards from a deck of `slots` distinct
                // forts (minus any the removal took), so fewer distinct forts
                // than cards means somebody sat the seed out.
                ever_sat_out |= seen.len() < placed.len();
            }

            assert!(
                max_copies >= 2,
                "{mode:?} friendlier={friendlier}: no fortress repeated across 16 seeds",
            );
            assert!(
                ever_sat_out,
                "{mode:?} friendlier={friendlier}: no fortress ever sat a seed out, \
                 so this is not behaving like a redeal",
            );
        }
    }
}

/// The regular-level pool entries that hand out a one-off inventory item —/// The regular-level pool entries that hand out a one-off inventory item —
/// the chest levels and the W8 hand rooms. (1-F is a chest level too but is a
/// fortress, so it never sits in the level pool.)
fn level_pool_unique_items(
    catalog: &node_catalog::NodeCatalog,
    pickup: &overworld::pickup::PickupResult,
) -> Vec<usize> {
    pickup
        .pool
        .iter()
        .enumerate()
        .filter(|(_, pe)| {
            let ce = &catalog.entries[pe.catalog_idx];
            matches!(ce.kind, NodeKind::Level)
                && (rom_data::is_chest_level(ce.world_idx, ce.entry_idx)
                    || rom_data::is_hand_level(ce.world_idx, ce.entry_idx))
        })
        .map(|(pi, _)| pi)
        .collect()
}

/// Friendlier Levels' fortress half: 7F2 and 8F1 are **not on the map at all**,
/// and the tiles that would have been theirs take a second visit to a fortress
/// that stayed.
///
/// Three things, and the third is the one that used to be impossible:
///
///  - Neither blocked fort is dealt, on any seed.
///  - Every fortress slot still gets a fortress. The deal is a bare `expect`
///    against however many slots the builder placed, so a card removed without
///    a duplicate to replace it is a panic, not a gap.
///  - 1-F is dealt exactly once. It hands over the warp whistle and its secret
///    exit skips Boom-Boom, so it can be neither duplicated nor dropped.
///
/// Deja Vu is off here, so the duplicates come from the mandatory top-up rather
/// than from a redeal — `test_deja_vu_repeats_fortresses` covers that arm.
#[test]
fn test_friendlier_levels_blocks_forts() {
    let rom = match load_prepped_rom() {
        Some(r) => r,
        None => return,
    };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);
    let fort_1f = fort_1f_pool_idx(&catalog, &pickup);

    let mut dupe_hist = [0usize; 3];
    for seed in 0u64..120 {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let build = overworld::build::build(
            &rom,
            &OverworldData { pickup: &pickup, catalog: &catalog },
            &mut rng,
            standard_build_flags(),
        );
        let slots: usize = build
            .worlds
            .iter()
            .map(|w| {
                w.slots.iter().filter(|s| s.kind == overworld::build::SlotKind::Fortress).count()
            })
            .sum();

        let assignments = assign_pool(
            &build,
            &OverworldData { pickup: &pickup, catalog: &catalog },
            &mut rng,
            WriteFlags { friendlier_levels: true, ..Default::default() },
        );
        let placed: Vec<usize> =
            assignments.iter().flat_map(|wa| wa.fortress.iter().map(|a| a.pool_idx)).collect();

        // Two separate claims. Every fortress slot got a fortress — and the
        // builder placed the whole roster in the first place, which is what
        // `redistribute_fortresses` deals (13 + World 8's 4) and what the
        // prepped map reliably yields.
        assert_eq!(placed.len(), slots, "seed {seed}: {} forts for {slots} slots", placed.len());
        assert_eq!(
            slots,
            rom_data::FORTRESS_ENTRIES.len(),
            "seed {seed}: builder placed {slots} fortress slots, not the full roster",
        );

        let mut seen: HashMap<usize, usize> = HashMap::new();
        for &pi in &placed {
            let name = &catalog.entries[pickup.pool[pi].catalog_idx].name;
            assert!(
                !rom_data::is_friendlier_blocked_fort(name),
                "seed {seed}: blocked fort {name} was placed",
            );
            *seen.entry(pi).or_insert(0) += 1;
        }

        assert_eq!(
            seen.get(&fort_1f).copied().unwrap_or(0),
            1,
            "seed {seed}: 1-F was dealt {:?} times, not once",
            seen.get(&fort_1f),
        );

        // The top-up draws without replacement, so nothing reaches a third
        // tile, and it only makes up the shortfall the removal created.
        let dupes = placed.len() - seen.len();
        for (&pi, &n) in &seen {
            assert!(
                n <= 2,
                "seed {seed}: {} dealt {n} times",
                catalog.entries[pickup.pool[pi].catalog_idx].name,
            );
        }
        // Exactly the removal's worth, not merely at most: the roster is full
        // and two cards came out, so two tiles must take a second visit. An
        // inequality here would have hidden the builder dropping a fort.
        assert_eq!(
            dupes,
            rom_data::FRIENDLIER_BLOCKED_FORTS.len(),
            "seed {seed}: {dupes} duplicate forts, expected one per removed fort",
        );
        dupe_hist[dupes] += 1;
    }

    eprintln!(
        "friendlier fort removal over 120 seeds: two second visits {}, one {}, none {}",
        dupe_hist[2], dupe_hist[1], dupe_hist[0],
    );
}

#[test]
fn test_write_deterministic() {
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);

    let mut rom1 = rom.clone();
    let mut rom2 = rom.clone();

    for pass in 0..2 {
        let target = if pass == 0 { &mut rom1 } else { &mut rom2 };
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        let build = overworld::build::build(
            &rom,
            &OverworldData { pickup: &pickup, catalog: &catalog },
            &mut rng,
            standard_build_flags(),
        );
        write_overworld(
            target,
            &build,
            &OverworldData { pickup: &pickup, catalog: &catalog },
            &mut rng,
            WriteFlags::default(),
        );
    }

    assert_eq!(rom1.data, rom2.data, "same seed must produce identical output");
}

#[test]
fn test_w8_sprites_moved() {
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let build = overworld::build::build(
        &rom,
        &OverworldData { pickup: &pickup, catalog: &catalog },
        &mut rng,
        standard_build_flags(),
    );

    let mut test_rom = rom.clone();
    write_overworld(
        &mut test_rom,
        &build,
        &OverworldData { pickup: &pickup, catalog: &catalog },
        &mut rng,
        WriteFlags::default(),
    );

    // Read W8 sprite positions after write.
    let positions = rom_data::read_map_sprite_positions(&test_rom, 7);

    // The army sprites (slots 2-5) should be at slot positions, not vanilla.
    // We can't predict exact positions (random), but they should be valid
    // grid positions within the W8 map.
    for &(row, col) in &positions {
        assert!(row < 9, "W8 sprite row {row} out of range");
        assert!(col < 64, "W8 sprite col {col} out of range");
    }
}

/// Every lock the build placed gets exactly one entry, naming a fortress that
/// really stands where the entry says.
///
/// This replaces `test_fx_slots_valid`, which pinned the byte layout of
/// `FortressFX_W1..W8` — a table the fortress-FX rework deleted, along with the
/// four-locks-per-world ceiling it imposed. What is left to check is the
/// pairing itself, which is the only thing the builder knows and the console
/// cannot derive.
#[test]
fn every_lock_is_paired_with_its_fortress() {
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let data = OverworldData { pickup: &pickup, catalog: &catalog };
    let build = overworld::build::build(&rom, &data, &mut rng, standard_build_flags());

    let mut test_rom = rom.clone();
    let _ = write_overworld(&mut test_rom, &build, &data, &mut rng, WriteFlags::default());
    let entries = lock_entries(&build);

    let placed: usize = build.worlds.iter().map(|w| w.locks.len()).sum();
    assert_eq!(entries.len(), placed, "every placed lock needs a key");

    for e in &entries {
        assert_eq!(e.key_world, e.target_world, "a non-maze run has no cross-world locks");
        let world = &build.worlds[e.key_world];
        assert!(
            world.locks.iter().any(|l| l.pos == e.target_pos),
            "W{} entry targets ({},{}), which holds no lock",
            e.key_world + 1,
            e.target_pos.0,
            e.target_pos.1
        );
        assert!(
            world
                .slots
                .iter()
                .any(|s| s.pos == e.key_pos && s.kind == overworld::build::SlotKind::Fortress),
            "W{} entry is keyed on ({},{}), which holds no fortress",
            e.key_world + 1,
            e.key_pos.0,
            e.key_pos.1
        );
    }
}

#[test]
fn test_hammer_bro_redistribution_written() {
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };
    for seed in 0..16u64 {
        let catalog = node_catalog::NodeCatalog::build(&rom, false);
        let pickup = overworld::pickup::pick_up(
            &rom,
            &catalog,
            overworld::pickup::PickupFlags {
                shuffle_spade_games: true,
                shuffle_toad_houses: true,
                shuffle_hammer_bros: true,
            },
        );
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let data = OverworldData { pickup: &pickup, catalog: &catalog };
        let build = overworld::build::build(
            &rom,
            &data,
            &mut rng,
            overworld::build::BuildFlags {
                shuffle_toad_houses: true,
                shuffle_hammer_bros: true,
                ..Default::default()
            },
        );

        let mut test_rom = rom.clone();
        write_overworld(
            &mut test_rom,
            &build,
            &data,
            &mut rng,
            WriteFlags { shuffle_hammer_bros: true, ..Default::default() },
        );

        // Each world's written HB sprite count matches the build decision,
        // and every sprite landed on the position the builder chose.
        for wi in 0..8 {
            let written: std::collections::HashSet<(usize, usize)> =
                rom_data::read_hb_sprite_positions(&test_rom, wi).into_iter().collect();
            let decided: std::collections::HashSet<(usize, usize)> =
                build.worlds[wi].hb_sprites.iter().map(|s| s.grid_pos).collect();
            assert_eq!(
                written,
                decided,
                "seed {seed} W{}: written HB sprite positions != build decision",
                wi + 1
            );

            // After writing HBs, at least 2 eligible map-object slots remain
            // empty for a runtime white-house spawn. `hb_eligible`
            // counts both placed HBs and still-empty slots, so the empties
            // are the eligible count minus what we wrote.
            let eligible = WorldSprites::read(&test_rom, wi).hb_eligible().len();
            let empty = eligible - written.len();
            assert!(
                empty >= 2,
                "seed {seed} W{}: only {empty} empty map-object slots left",
                wi + 1
            );
        }

        // The 15 encounters' rewards are all present and non-zero (the
        // vanilla rewards are all real items, just redistributed).
        let rewards = rom_data::collect_hb_sprite_rewards(&test_rom);
        assert_eq!(rewards.len(), 15, "seed {seed}: {} HB rewards written != 15", rewards.len());
        assert!(rewards.iter().all(|&r| r != 0), "seed {seed}: a written HB reward is zero");
    }
}

/// Rows 7 and 8 share ONE completion bit per column, and
/// `Map_Reload_with_Completions` reads row 7 FIRST — it only drops to row 8
/// (`PRG012_A55C`) when row 7's tile matched nothing completable. So anything
/// the engine catches at (7,c) swallows the bit, and content at (8,c) is
/// never marked beaten, never crumbled and never removed on reload.
///
/// The builder barred the partner of every placed *slot* and lock, which
/// missed the third claimant: **map terrain**. W2's oasis (`TILE_POOL`, `$BF`)
/// sits at (7,6), is scenery rather than a pointer entry, and lands exactly on
/// the page-2 `Tile_Attributes_TS0` threshold — so seeds put a level or a
/// fortress at (8,6) that could never show beaten, and a lock there would have
/// grown back on every map reload.
///
/// Asserted on the written ROM rather than on `BuildResult`, because that is
/// where a lock is a tile and terrain, content and locks are finally the same
/// kind of thing — exactly the view the engine has.
#[test]
fn row78_completion_bit_is_never_double_claimed() {
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };

    for seed in 0..20u64 {
        let catalog = node_catalog::NodeCatalog::build(&rom, false);
        let pickup = overworld::pickup::pick_up(
            &rom,
            &catalog,
            overworld::pickup::PickupFlags {
                shuffle_spade_games: true,
                shuffle_toad_houses: true,
                shuffle_hammer_bros: true,
            },
        );
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let data = OverworldData { pickup: &pickup, catalog: &catalog };
        let build = overworld::build::build(
            &rom,
            &data,
            &mut rng,
            overworld::build::BuildFlags {
                shuffle_toad_houses: true,
                shuffle_hammer_bros: true,
                ..Default::default()
            },
        );

        let mut test_rom = rom.clone();
        write_overworld(
            &mut test_rom,
            &build,
            &data,
            &mut rng,
            WriteFlags { shuffle_hammer_bros: true, ..Default::default() },
        );

        for wi in 0..8 {
            let grid = rom_data::read_tile_grid(&test_rom, wi);
            let tables = &rom_data::world_tables(&test_rom, wi);
            let entries: std::collections::HashSet<(usize, usize)> = (0..tables.entry_count)
                .map(|i| rom_data::entry_grid_position(&test_rom, tables, i))
                .collect();

            for c in 0..grid.cols {
                let row8 = grid.get(8, c);
                if !overworld::build::is_completion_unsafe(grid.get(7, c))
                    || !overworld::build::is_completion_unsafe(row8)
                {
                    // Either row 7 leaves the bit alone, or row 8 never wanted
                    // it (a Hammer Bro rides a plain path tile the completion
                    // pass does not touch). Two adjacent scenery tiles that
                    // both read as completable — W6's `$EA` band — are the
                    // same harmless case: no entry, no bit, nothing to lose.
                    continue;
                }
                // Row 7 owns the bit. Anything at (8,c) that needs it — a
                // pointer entry, or a lock the reload would redraw — is lost.
                assert!(
                    !entries.contains(&(8, c)) && !rom_data::LOCK_TILES.contains(&row8),
                    "seed {seed} W{}: (7,{c})={:02X} claims the completion bit that \
                     (8,{c})={row8:02X} needs",
                    wi + 1,
                    grid.get(7, c),
                );
            }
        }
    }
}

#[test]
fn test_pointer_table_sorted() {
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let build = overworld::build::build(
        &rom,
        &OverworldData { pickup: &pickup, catalog: &catalog },
        &mut rng,
        standard_build_flags(),
    );

    let mut test_rom = rom.clone();
    write_overworld(
        &mut test_rom,
        &build,
        &OverworldData { pickup: &pickup, catalog: &catalog },
        &mut rng,
        WriteFlags::default(),
    );

    // Verify each world's pointer table is sorted by (screen, row, col).
    for wi in 0..8 {
        let world = rom_data::world_tables(&test_rom, wi);
        let n = world.entry_count;
        let rt = world.rowtype_offset;
        let sc = rt + n;

        let mut prev = (0u8, 0u8, 0u8);
        for i in 0..n {
            let rowtype = test_rom.read_byte(rt + i);
            let scrcol = test_rom.read_byte(sc + i);
            let screen = (scrcol >> 4) & 0x0F;
            let row_nib = (rowtype >> 4) & 0x0F;
            let col = scrcol & 0x0F;
            let key = (screen, row_nib, col);

            assert!(
                key >= prev,
                "W{} entry {i} not sorted: ({},{},{}) < ({},{},{})",
                wi + 1,
                key.0,
                key.1,
                key.2,
                prev.0,
                prev.1,
                prev.2,
            );
            prev = key;
        }
    }
}

/// Every BFS-reachable blank tile must have a pointer table entry after
/// writing. Uncovered blanks crash the game when the player walks onto them.
#[test]
fn test_no_uncovered_blank_nodes() {
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);

    for seed in [42u64, 123, 999, 7777, 31337] {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let build = overworld::build::build(
            &rom,
            &OverworldData { pickup: &pickup, catalog: &catalog },
            &mut rng,
            standard_build_flags(),
        );

        let mut test_rom = rom.clone();
        qol::fix_w3_drawbridges(&mut test_rom);
        qol::fix_big_q_block_rooms(&mut test_rom);
        write_overworld(
            &mut test_rom,
            &build,
            &OverworldData { pickup: &pickup, catalog: &catalog },
            &mut rng,
            WriteFlags::default(),
        );

        let pipes_by_world = rom_data::read_pipe_pairs(&test_rom);

        for wi in 0..8 {
            let world = &rom_data::world_tables(&test_rom, wi);
            let grid = rom_data::read_tile_grid(&test_rom, wi);
            let pipe_pairs = pipes_by_world.get(&wi).cloned().unwrap_or_default();
            let walk = map_walker::walk_map(&grid, &pipe_pairs, None, wi);

            // Collect positions that have pointer table entries.
            let mut covered: HashSet<(usize, usize)> = HashSet::new();
            for i in 0..world.entry_count {
                let pos = rom_data::entry_grid_position(&test_rom, world, i);
                if pos.0 < grid.rows() {
                    covered.insert(pos);
                }
            }

            // Every reachable blank tile must be covered.
            for &node in &walk.nodes {
                let (r, c) = node;
                if r >= grid.rows() || c >= grid.cols {
                    continue;
                }
                let tile = grid.get(r, c);
                if !rom_data::VALID_BLANK_TILES.contains(&tile) {
                    continue;
                }
                assert!(
                    covered.contains(&node),
                    "seed {seed} W{}: uncovered blank tile ${tile:02X} at ({r},{c})",
                    wi + 1,
                );
            }
        }
    }
}

/// Generate a full ROM for manual/emulator testing.
#[test]
#[ignore]
fn test_generate_rom() {
    let rom = match load_rom() {
        Some(r) => r,
        None => {
            eprintln!("ROM not found, skipping");
            return;
        }
    };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);

    for seed in [42u64, 123, 999] {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let build = overworld::build::build(
            &rom,
            &OverworldData { pickup: &pickup, catalog: &catalog },
            &mut rng,
            standard_build_flags(),
        );

        let mut out = rom.clone();

        // Apply QoL patches that the builder expects.
        qol::fix_w3_drawbridges(&mut out);
        qol::fix_big_q_block_rooms(&mut out);

        write_overworld(
            &mut out,
            &build,
            &OverworldData { pickup: &pickup, catalog: &catalog },
            &mut rng,
            WriteFlags::default(),
        );

        let filename = format!("writer_test_seed{seed}.nes");
        std::fs::write(&filename, &out.data).unwrap();
        eprintln!("Wrote {filename}");
    }
}

/// Piranha shuffle end-to-end: run the full randomizer in On and Wild
/// modes and check the ROM-side invariants — plants written with no
/// reward byte, sitting on path-node tiles over real pointer entries,
/// and every world keeping enough empty map-object slots for runtime
/// bonus spawns. Off mode must keep the vanilla W7 plants.
#[test]
fn test_piranha_shuffle_plants_written() {
    use crate::{Options, PiranhaMode};

    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };

    let plant_slots = |out: &Rom, wi: usize| -> Vec<(usize, (usize, usize))> {
        (0..9)
            .filter(|&slot| {
                out.read_byte(rom_data::map_obj_slot_offset(
                    out,
                    rom_data::MAP_OBJ_IDS_MASTER,
                    wi,
                    slot,
                )) == 0x07
            })
            .map(|slot| {
                let y = out.read_byte(rom_data::map_obj_slot_offset(
                    out,
                    rom_data::MAP_OBJ_YS_MASTER,
                    wi,
                    slot,
                )) as usize;
                let xhi = out.read_byte(rom_data::map_obj_slot_offset(
                    out,
                    rom_data::MAP_OBJ_XHIS_MASTER,
                    wi,
                    slot,
                )) as usize;
                let xlo = out.read_byte(rom_data::map_obj_slot_offset(
                    out,
                    rom_data::MAP_OBJ_XLOS_MASTER,
                    wi,
                    slot,
                )) as usize;
                (slot, (y / 16 - 2, xhi * 16 + xlo / 16))
            })
            .collect()
    };

    // Per-seed skips are legal (a released plant level can land on a
    // hand-trap slot, a covered tile, or a budget-0 world), so the count
    // thresholds are asserted over a small seed scan — a systematic no-op
    // still fails every seed, while a single unlucky topology doesn't
    // break the suite. The ROM invariants are checked on every plant of
    // every scanned seed.
    for mode in [PiranhaMode::On, PiranhaMode::Wild] {
        let mut met = false;
        for seed in 42..47u64 {
            let mut out = rom.clone();
            let options = Options { piranha_shuffle: mode, palettes: false, ..Default::default() };
            crate::pipeline::randomize(&mut out, seed, &options);

            let mut total_plants = 0;
            for wi in 0..8 {
                let empty = (0..9)
                    .filter(|&slot| {
                        out.read_byte(rom_data::map_obj_slot_offset(
                            &out,
                            rom_data::MAP_OBJ_IDS_MASTER,
                            wi,
                            slot,
                        )) == 0x00
                    })
                    .count();
                assert!(
                    empty >= overworld::build::RESERVED_DYNAMIC_SLOTS,
                    "{mode:?}: W{} has only {empty} empty map-object slots",
                    wi + 1,
                );

                for (slot, (row, col)) in plant_slots(&out, wi) {
                    total_plants += 1;
                    assert_eq!(
                        out.read_byte(rom_data::map_obj_reward_offset(wi, slot)),
                        0,
                        "{mode:?}: relocated plant carries a reward byte",
                    );
                    // Under-tile is a path node, not a numbered level tile.
                    let tile = out.read_byte(rom_data::map_tile_offset(wi, row, col));
                    assert!(
                        !(0x03..=0x15).contains(&tile),
                        "{mode:?}: W{} plant at ({row},{col}) sits on level tile {tile:#04x}",
                        wi + 1,
                    );
                    // A pointer entry (the level the plant fronts) exists there.
                    let world = &rom_data::world_tables(&out, wi);
                    let found = (0..world.entry_count)
                        .any(|i| rom_data::entry_grid_position(&out, world, i) == (row, col));
                    assert!(
                        found,
                        "{mode:?}: W{} plant at ({row},{col}) has no pointer entry",
                        wi + 1,
                    );
                }
            }
            met = match mode {
                PiranhaMode::On => (1..=2).contains(&total_plants),
                PiranhaMode::Wild => total_plants >= 6,
                PiranhaMode::Off => unreachable!(),
            };
            if met {
                break;
            }
        }
        assert!(
            met,
            "{mode:?}: no seed in the scan produced the expected plant count — feature no-opped",
        );
    }

    // Off: vanilla plants stay at their linked slots with a reward.
    let mut out = rom.clone();
    let options = Options { palettes: false, ..Default::default() };
    crate::pipeline::randomize(&mut out, 42, &options);
    for &(wi, slot, _) in rom_data::MAP_OBJ_ENTRY_LINKS {
        let id = out.read_byte(rom_data::map_obj_slot_offset(
            &out,
            rom_data::MAP_OBJ_IDS_MASTER,
            wi,
            slot,
        ));
        assert_eq!(id, 0x07, "Off: vanilla plant missing at W{} slot {slot}", wi + 1);
        assert_ne!(
            out.read_byte(rom_data::map_obj_reward_offset(wi, slot)),
            0,
            "Off: vanilla plant reward cleared",
        );
    }
}

/// With piranha shuffle active the two plant levels enter the regular
/// level pool — and they end in a treasure chest, so a troll pipe must
/// never disguise them (CHEST_LEVELS membership drives the exclusion,
/// same as 3-7 / 5-1 / 8-Tank).
#[test]
fn test_troll_pipes_never_assigned_piranha_levels() {
    use crate::PiranhaMode;

    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };
    // Piranha-active pipeline: sprites cleared, catalog entries released.
    let mut prepped = rom.clone();
    piranha_rooms::clear_vanilla_plants(&mut prepped);
    let mut catalog = node_catalog::NodeCatalog::build(&prepped, false);
    catalog.release_map_objects();
    let pickup = standard_pickup(&prepped, &catalog);

    // Both released plant levels must be in the pool at all.
    let pooled_piranhas = pickup
        .pool
        .iter()
        .filter(|pe| {
            rom_data::MAP_OBJ_ENTRY_LINKS
                .iter()
                .any(|&(w, _, e)| pe.world_idx == w && pe.entry_idx == e)
        })
        .count();
    assert_eq!(pooled_piranhas, 2, "released plant levels missing from pool");

    for seed in 0u64..32 {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut build = overworld::build::build(
            &prepped,
            &OverworldData { pickup: &pickup, catalog: &catalog },
            &mut rng,
            standard_build_flags(),
        );
        troll_pipes::mark_troll_pipes(&mut build, &mut rng);

        let troll_positions: HashSet<(usize, (usize, usize))> = build
            .worlds
            .iter()
            .flat_map(|w| {
                w.slots.iter().filter(|s| s.is_troll_pipe).map(move |s| (w.world_idx, s.pos))
            })
            .collect();

        let flags = WriteFlags { piranha: PiranhaMode::Wild, ..Default::default() };
        let assignments = assign_pool(
            &build,
            &OverworldData { pickup: &pickup, catalog: &catalog },
            &mut rng,
            flags,
        );

        for (wi, wa) in assignments.iter().enumerate() {
            for a in &wa.level {
                if !troll_positions.contains(&(wi, a.pos))
                    || wa.demoted_troll_pipes.contains(&a.pos)
                {
                    continue;
                }
                let ce = &catalog.entries[pickup.pool[a.pool_idx].catalog_idx];
                assert!(
                    !rom_data::is_chest_level(ce.world_idx, ce.entry_idx),
                    "seed {seed}: W{} troll pipe at {:?} got chest level (W{} entry {})",
                    wi + 1,
                    a.pos,
                    ce.world_idx + 1,
                    ce.entry_idx,
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// March veto (keep wandering bros off plant/army nodes + hand traps)
// ---------------------------------------------------------------------------

/// Parse the written registry back out of the ROM: per-world address lists.
fn read_veto_registry(rom: &Rom) -> Vec<Vec<u16>> {
    let offs = rom
        .read_range(rom_data::FS_MARCH_VETO + march_veto::ROUTINE_LEN, march_veto::OFFSETS_LEN)
        .to_vec();
    let list = rom
        .read_range(
            rom_data::FS_MARCH_VETO + march_veto::ROUTINE_LEN + march_veto::OFFSETS_LEN,
            march_veto::LIST_LEN,
        )
        .to_vec();
    offs.iter()
        .map(|&o| {
            let mut v = Vec::new();
            let mut i = o as usize;
            while list[i] != 0 {
                v.push(u16::from_be_bytes([list[i], list[i + 1]]));
                i += 2;
            }
            v
        })
        .collect()
}

/// Semantic hook check: the bytes at the hook site must be a JSR whose
/// operand resolves (via the bank mapping, not recomputed arithmetic) to the
/// FS_MARCH_VETO block, and the block must start with the displaced vanilla
/// instruction.
fn assert_veto_hook_installed(rom: &Rom) {
    let hook = rom.read_range(march_veto::MARCH_VETO_HOOK, 3);
    assert_eq!(hook[0], 0x20, "hook must be a JSR");
    let cpu = u16::from_le_bytes([hook[1], hook[2]]);
    assert_eq!(
        rom_data::prg_bank_cpu_to_file(11, cpu),
        rom_data::FS_MARCH_VETO,
        "hook JSR must land on the veto trampoline"
    );
    assert_eq!(
        rom.read_range(rom_data::FS_MARCH_VETO, 3),
        march_veto::DISPLACED_JSR,
        "trampoline must start with the displaced PickTravel JSR"
    );
}

#[test]
fn test_march_veto_registry_roundtrip() {
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };
    let mut test_rom = rom.clone();
    // W8 armies (world 7 implied) + plants; (7, (4, 6)) duplicates an army.
    let w8 = vec![(2usize, (4usize, 6usize)), (3, (2, 20))];
    let plants = vec![(0usize, (2usize, 3usize)), (7, (4, 6))];
    march_veto::write_march_veto(&mut test_rom, &w8, &plants);

    assert_veto_hook_installed(&test_rom);

    let registry = read_veto_registry(&test_rom);
    assert_eq!(registry[0], vec![march_veto::veto_addr(2, 3)]);
    let w7 = &registry[7];
    assert!(w7.contains(&march_veto::veto_addr(4, 6)));
    assert!(w7.contains(&march_veto::veto_addr(2, 20)));
    assert_eq!(w7.len(), 2, "duplicate army/plant coordinate must dedup");
    for (wi, list) in registry.iter().enumerate().take(7).skip(1) {
        assert!(list.is_empty(), "world {} should have no entries", wi + 1);
    }
    for addr in registry.iter().flatten() {
        assert!(
            (0x6110..=0x66AF).contains(addr),
            "veto address {addr:#06X} outside the map tile SRAM window"
        );
    }
}

/// veto_addr must reproduce the engine's own address computation: the real
/// Tile_Mem_Addr word table (PRG030, file 0x3C010) + $F0 + Temp_Var3.
#[test]
fn test_march_veto_addr_matches_engine_tile_mem_table() {
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };
    for &(row, col) in &[(0usize, 0usize), (2, 3), (4, 19), (7, 35), (8, 63)] {
        let word_off = 0x3C010 + 2 * (col / 16);
        let screen_base =
            u16::from_le_bytes([rom.read_byte(word_off), rom.read_byte(word_off + 1)]);
        let expected = screen_base + 0xF0 + ((((row as u16) + 2) * 16) | (col as u16 % 16));
        assert_eq!(
            march_veto::veto_addr(row, col),
            expected,
            "veto_addr({row}, {col}) diverges from the engine formula"
        );
    }
}

/// Full pipeline: piranha Wild + HB shuffle -> the hook is installed and the
/// registry is well-formed with W8's army nodes present.
#[test]
fn test_march_veto_pipeline_writes_registry() {
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };
    let mut prepped = rom.clone();
    piranha_rooms::clear_vanilla_plants(&mut prepped);
    let mut catalog = node_catalog::NodeCatalog::build(&prepped, false);
    catalog.release_map_objects();
    let pickup = overworld::pickup::pick_up(
        &prepped,
        &catalog,
        overworld::pickup::PickupFlags {
            shuffle_spade_games: true,
            shuffle_toad_houses: true,
            shuffle_hammer_bros: true,
        },
    );
    let data = OverworldData { pickup: &pickup, catalog: &catalog };
    let mut rng = ChaCha8Rng::seed_from_u64(7);
    let build = overworld::build::build(
        &prepped,
        &data,
        &mut rng,
        overworld::build::BuildFlags {
            shuffle_toad_houses: true,
            shuffle_hammer_bros: true,
            ..Default::default()
        },
    );
    let mut out = prepped.clone();
    write_overworld(
        &mut out,
        &build,
        &data,
        &mut rng,
        WriteFlags {
            hints: crate::HintMode::Off,
            piranha: PiranhaMode::Wild,
            shuffle_hammer_bros: true,
            friendlier_levels: false,
            deja_vu: DejaVuMode::Off,
            deja_vu_forts: false,
        },
    );

    assert_veto_hook_installed(&out);
    let registry = read_veto_registry(&out);
    let total: usize = registry.iter().map(Vec::len).sum();
    assert!(total <= 16, "registry overflow: {total} entries");
    assert!(
        !registry[7].is_empty(),
        "W8 army nodes must always be vetoed (tank sprite at minimum)"
    );
    for addr in registry.iter().flatten() {
        assert!(
            (0x6110..=0x66AF).contains(addr),
            "veto address {addr:#06X} outside the map tile SRAM window"
        );
    }
}

/// Piranha shuffle off: vanilla's W7 plants stay put, and they must be vetoed
/// too. They used to be missed — the registry was fed only the plants
/// `pick_plant_positions` placed, which is none in this mode — so a shuffled
/// Hammer Bro beside a beaten plant walked onto it and replayed the level.
#[test]
fn test_march_veto_covers_vanilla_plants() {
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };
    let vanilla_plants = WorldSprites::read(&rom, 6).positions(SpriteKind::Plant);
    assert_eq!(vanilla_plants.len(), 2, "vanilla W7 has two plant sprites");

    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = overworld::pickup::pick_up(
        &rom,
        &catalog,
        overworld::pickup::PickupFlags {
            shuffle_spade_games: true,
            shuffle_toad_houses: true,
            shuffle_hammer_bros: true,
        },
    );
    let data = OverworldData { pickup: &pickup, catalog: &catalog };
    let mut rng = ChaCha8Rng::seed_from_u64(7);
    let build = overworld::build::build(
        &rom,
        &data,
        &mut rng,
        overworld::build::BuildFlags {
            shuffle_toad_houses: true,
            shuffle_hammer_bros: true,
            ..Default::default()
        },
    );
    let mut out = rom.clone();
    write_overworld(
        &mut out,
        &build,
        &data,
        &mut rng,
        WriteFlags {
            hints: crate::HintMode::Off,
            piranha: PiranhaMode::Off,
            shuffle_hammer_bros: true,
            friendlier_levels: false,
            deja_vu: DejaVuMode::Off,
            deja_vu_forts: false,
        },
    );

    let registry = read_veto_registry(&out);
    for (row, col) in vanilla_plants {
        assert!(
            registry[6].contains(&march_veto::veto_addr(row, col)),
            "vanilla W7 plant at ({row}, {col}) is not vetoed"
        );
    }
}

/// The veto must compose with MaCobra's opt-in limit_bro_movement rewrite in
/// either application order — the two touch disjoint byte ranges.
#[test]
fn test_march_veto_composes_with_limit_bro_movement() {
    let rom = match load_rom() {
        Some(r) => r,
        None => return,
    };
    let w8 = vec![(2usize, (4usize, 6usize))];
    let plants = vec![(3usize, (2usize, 9usize))];

    let mut veto_first = rom.clone();
    march_veto::write_march_veto(&mut veto_first, &w8, &plants);
    qol::apply_limit_bro_movement(&mut veto_first);

    let mut limit_first = rom.clone();
    qol::apply_limit_bro_movement(&mut limit_first);
    march_veto::write_march_veto(&mut limit_first, &w8, &plants);

    // Identical output either way: no overlap between the two patches.
    for (range_start, range_len, what) in [
        (0x17398usize, 0x15usize, "limit-bro whitelist table + fill"),
        (0x17419, 8, "limit-bro rewritten scan code"),
        (march_veto::MARCH_VETO_HOOK, 3, "veto hook"),
        (rom_data::FS_MARCH_VETO, 107, "veto trampoline + registry"),
    ] {
        assert_eq!(
            veto_first.read_range(range_start, range_len),
            limit_first.read_range(range_start, range_len),
            "{what} differs between application orders"
        );
    }
    assert_veto_hook_installed(&veto_first);
    assert_veto_hook_installed(&limit_first);

    // Fold-in regression: the old bros_no_hands hook site ($B425) must stay
    // vanilla — hand-trap avoidance now lives in the veto trampoline.
    assert_eq!(veto_first.read_range(0x17435, 3), &[0xD9, 0x98, 0x7E]);
}

/// **The map the writer hands over is the map on the cartridge.**
///
/// `WrittenOverworld::grids` exists so `completion_bits`, `world_travel` and
/// `lock_keys` stop reading the finished map back out of the ROM. That trades
/// a round trip for a second copy, and the copy is only worth having while it
/// agrees with the first — a world's packed-store slice is sized from it, so a
/// single stale cell shifts every world after it and completion marks land in
/// the wrong one. Silent, and several worlds into a playthrough.
///
/// `grids()` debug-asserts this on every call; this runs it as a test over a
/// real build, and the mutation below proves the check can fail.
#[test]
fn grids_match_the_rom() {
    let Some(rom) = load_rom() else { return };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);

    for seed in 0..4u64 {
        let mut out = rom.clone();
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let data = OverworldData { pickup: &pickup, catalog: &catalog };
        let build = overworld::build::build(&rom, &data, &mut rng, standard_build_flags());
        let written = write_overworld(&mut out, &build, &data, &mut rng, WriteFlags::default());

        if let Err(why) = grids_agree_with_rom(&written.grids, &out) {
            panic!("seed {seed}: {why}");
        }

        // The check is only worth having if it can fail. Write one map cell
        // straight to the ROM — exactly the mistake it exists to catch — and
        // it must notice.
        let (row, col) = (4usize, 4usize);
        let off = rom_data::map_tile_offset(0, row, col);
        let was = out.read_byte(off);
        out.write_byte(off, was ^ 0xFF);
        assert!(
            grids_agree_with_rom(&written.grids, &out).is_err(),
            "seed {seed}: a map cell was changed behind the writer's back and the guard \
             did not notice — it would not catch the bug it exists for"
        );
        out.write_byte(off, was);
    }
}

// ---------------------------------------------------------------------------
// Vanilla's fortress-FX tables
// ---------------------------------------------------------------------------
//
// These moved here when `fortress_fx.rs` was retired — the module was named for
// a subsystem `lock_keys` replaced, and its last live function is now
// `lock_entries` above. The tests stayed because they describe a ROM the
// randomizer still *reads*: `overworld::pickup::open_fx_gaps` opens vanilla's
// lock gaps out of these same bytes before placement.

#[cfg(test)]
mod derivation {
    use crate::randomize::rom_data::{
        self, FX_MAP_COMP_IDX, FX_PATTERNS, FX_VADDR_H, FX_VADDR_L, MAP_COMPLETE_BITS,
        PRG012_FILE_BASE,
    };
    use crate::rom::Rom;

    /// `Map_Removable_Tiles` / `Map_RemoveTo_Tiles`, CPU `$A437`/`$A43F` in
    /// PRG012 (mapped at `$A000`), 8 parallel entries each. These are the
    /// engine's own answer to "what does this obstacle become", used by
    /// `Map_Reload_with_Completions` on every map load — and, since stage 1,
    /// mirrored into PRG010 so the effect can reach them too.
    const MAP_REMOVABLE_TILES: usize = PRG012_FILE_BASE + 0x437;
    const MAP_REMOVE_TO_TILES: usize = PRG012_FILE_BASE + 0x43F;
    const REMOVABLE_COUNT: usize = 8;

    /// The metatile quadrant tables are stored UL, LL, UR, LR — four 256-byte
    /// planes from [`PRG012_FILE_BASE`]. `FortressFX_Patterns` stored the same
    /// four bytes in *row* order (UL, UR, LL, LR), which is the order the
    /// effect queues them into `Graphics_Buffer`.
    const PATTERN_QUADRANT_ORDER: [usize; 4] = [0, 2, 1, 3];

    /// What the engine turns `tile` into when its obstacle is cleared, or
    /// `None` if the engine does not consider it removable.
    fn remove_to(rom: &Rom, tile: u8) -> Option<u8> {
        (0..REMOVABLE_COUNT)
            .find(|&i| rom.read_byte(MAP_REMOVABLE_TILES + i) == tile)
            .map(|i| rom.read_byte(MAP_REMOVE_TO_TILES + i))
    }

    /// The four CHR patterns that draw `tile`, read from the metatile quadrant
    /// tables in `FortressFX_Patterns` order.
    fn metatile_patterns(rom: &Rom, tile: u8) -> [u8; 4] {
        PATTERN_QUADRANT_ORDER.map(|q| rom.read_byte(PRG012_FILE_BASE + q * 256 + tile as usize))
    }

    /// The `(row, col)` a slot points at, decoded from
    /// `FortressFX_MapLocationRow`/`MapLocation`.
    fn target_cell(rom: &Rom, slot: usize) -> (usize, usize) {
        let loc_row = rom.read_byte(rom_data::FX_MAP_LOC_ROW + slot);
        let loc = rom.read_byte(rom_data::FX_MAP_LOC + slot);
        let row = (loc_row >> 4) as usize - 2;
        let col = (loc & 0x0F) as usize * 16 + (loc >> 4) as usize;
        (row, col)
    }

    /// Every stored byte of `slot` that does not equal the value derived from
    /// the slot's own target cell, as `(field, detail)` pairs.
    fn mismatches(rom: &Rom, slot: usize, world_idx: usize) -> Vec<(&'static str, String)> {
        let loc_row = rom.read_byte(rom_data::FX_MAP_LOC_ROW + slot);
        let (row, col) = target_cell(rom, slot);
        let col_in_screen = col % 16;

        let mut out = Vec::new();

        // The key itself: the engine ORed this low nibble into the map-data
        // write column at $C99B, so it had to be zero. Under position keying
        // the byte is ours and the nibble carries the completion row.
        if loc_row & 0x0F != 0 {
            out.push(("map_loc_row", format!("low nibble {:#04X} is not 0", loc_row & 0x0F)));
        }

        // VRAM address — no screen term; screens alias onto one nametable
        // window (docs/fx_table_redesign.md).
        let vram = 0x2880 + row * 64 + col_in_screen * 2;
        let (want_h, want_l) = ((vram >> 8) as u8, (vram & 0xFF) as u8);
        let (got_h, got_l) = (rom.read_byte(FX_VADDR_H + slot), rom.read_byte(FX_VADDR_L + slot));
        if (got_h, got_l) != (want_h, want_l) {
            out.push((
                "vaddr",
                format!("stored {got_h:02X}{got_l:02X}, derived {want_h:02X}{want_l:02X}"),
            ));
        }

        // Map_Completions index — the column is the map column and the bit is
        // Map_CompleteBit[row.min(7)], the table the engine already indexes in
        // Map_MarkLevelComplete. Rows 7 and 8 share bit $01 (#212).
        let (want_col, want_bit) = (col as u8, MAP_COMPLETE_BITS[row.min(7)]);
        let (got_col, got_bit) = (
            rom.read_byte(FX_MAP_COMP_IDX + slot * 2),
            rom.read_byte(FX_MAP_COMP_IDX + slot * 2 + 1),
        );
        if (got_col, got_bit) != (want_col, want_bit) {
            out.push((
                "map_comp_idx",
                format!(
                    "stored ({got_col:#04X}, {got_bit:#04X}), derived ({want_col:#04X}, {want_bit:#04X})"
                ),
            ));
        }

        // Replacement tile — the engine's removable-tile mapping applied to
        // the tile currently sitting at the target cell.
        let replace = rom.read_byte(rom_data::FX_MAP_TILE_REPLACE + slot);
        let current = rom.read_byte(rom_data::map_tile_offset(world_idx, row, col));
        match remove_to(rom, current) {
            Some(derived) if derived == replace => {}
            Some(derived) => out.push((
                "map_tile_replace",
                format!("cell holds {current:#04X}, stored {replace:#04X}, derived {derived:#04X}"),
            )),
            None => out.push((
                "map_tile_replace",
                format!("cell holds {current:#04X}, which is not in Map_Removable_Tiles"),
            )),
        }

        // Patterns — the metatile quadrants of the replacement tile. Checked
        // against the *stored* replacement so a tile mismatch above does not
        // also show up here as a second, derived failure.
        let want_pat = metatile_patterns(rom, replace);
        let got_pat: [u8; 4] = core::array::from_fn(|j| rom.read_byte(FX_PATTERNS + slot * 4 + j));
        if got_pat != want_pat {
            out.push((
                "patterns",
                format!("tile {replace:#04X}: stored {got_pat:02X?}, derived {want_pat:02X?}"),
            ));
        }

        out
    }

    fn load_rom() -> Option<Rom> {
        let data = std::fs::read("roms/Super Mario Bros. 3 (USA) (Rev 1).nes").ok()?;
        Rom::from_bytes(&data).ok()
    }

    /// Vanilla's 17 slots, in the order `FortressFX_W1..W8` hands them out.
    fn vanilla_slots_by_world() -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for wi in 0..8 {
            let n = rom_data::FORTRESS_ENTRIES.iter().filter(|&&(w, _)| w == wi).count();
            for _ in 0..n {
                out.push((out.len(), wi));
            }
        }
        out
    }

    /// Vanilla derives cleanly except in two places.
    ///
    /// * **Slot `$0F` patterns.** W8's dark screen. Vanilla stores
    ///   `FF FF FF FF` — the disassembly's own comment says "Makes an all
    ///   black square in the dark" — instead of the quadrants of the tile it
    ///   writes into map RAM (`$46`). This is the one slot whose patterns
    ///   carry information the target cell does not. The rework does not
    ///   reproduce it and does not need to: the `World_8_Dark` gate in the
    ///   effect's own visibility check suppresses the VRAM write on that page
    ///   entirely and replays the arrival reveal instead.
    /// * **Slot `$08` replacement tile.** The removable table pairs each
    ///   obstacle with the path its terrain wants — `$56 -> $45` on the
    ///   ground, `$E4 -> $DA` in the sky — so a cloud lock reveals a cloud
    ///   path. W6 `(row 4, col 13)` is plain ground: it holds `$56`, its
    ///   corridor is `$42/$45/$47`, and `$DA` appears nowhere on that screen.
    ///   The slot nevertheless stores `$DA`, the sky answer, which is what the
    ///   *preceding* slot `$07` legitimately stores for the game's one real
    ///   sky lock (W5, cell `$E4`, cloud neighbours) — the value looks carried
    ///   down a row when the table was authored. It stayed invisible because
    ///   `$45` and `$DA` share CHR quadrants and the effect writes no
    ///   attribute byte, so the frame was correct either way, and the reload
    ///   mapped `$56` back to `$45` regardless. Deriving fixes it.
    const VANILLA_EXCEPTIONS: &[&str] = &[
        "slot 0x08 (map_tile_replace): cell holds 0x56, stored 0xDA, derived 0x45",
        "slot 0x0F (patterns): tile 0x46: stored [FF, FF, FF, FF], derived [FE, C0, FE, C0]",
    ];

    #[test]
    fn vanilla_fx_slot_data_is_derivable_from_its_target_cell() {
        let Some(rom) = load_rom() else { return };
        let slots = vanilla_slots_by_world();

        // The slot-to-world mapping is reconstructed from FORTRESS_ENTRIES;
        // check it against the ROM's own FortressFX_W1..W8 before trusting it.
        let from_rom: Vec<u8> =
            rom_data::read_world_fx_assignments(&rom).into_iter().flatten().collect();
        let derived: Vec<u8> = slots.iter().map(|&(slot, _)| slot as u8).collect();
        assert_eq!(from_rom, derived, "FortressFX_W1..W8 does not hand out slots 0..16 in order");

        let mut found = Vec::new();
        for &(slot, world_idx) in &slots {
            for (field, detail) in mismatches(&rom, slot, world_idx) {
                found.push(format!("slot {slot:#04X} ({field}): {detail}"));
            }
        }
        assert_eq!(
            found, VANILLA_EXCEPTIONS,
            "vanilla FX slots derive from their target cell except for the pinned exceptions"
        );
    }
}

// --- Slot pins -------------------------------------------------------------

/// A level entry that is in the deck, taken from the *first* world that has
/// one — so pinning it onto a late world forces the deal to reach across the
/// whole drain order.
fn a_pooled_level_identity(
    catalog: &node_catalog::NodeCatalog,
    pickup: &overworld::pickup::PickupResult,
) -> (usize, usize) {
    pickup
        .pool
        .iter()
        .map(|pe| &catalog.entries[pe.catalog_idx])
        .filter(|ce| matches!(ce.kind, node_catalog::NodeKind::Level))
        .map(|ce| (ce.world_idx, ce.entry_idx))
        .min()
        .expect("the pool holds levels")
}

/// Pin `pin` to one `SlotKind::Level` slot in the last world that has one.
/// Returns its `(world, pos)`.
///
/// Late on purpose: the level deck is one global deque drained in world order,
/// so a pin in an early world is satisfied from a full deck and proves
/// nothing.
fn pin_last_world_level_slot(
    build: &mut overworld::build::BuildResult,
    pin: (usize, usize),
) -> Option<(usize, (usize, usize))> {
    for wi in (0..build.worlds.len()).rev() {
        if let Some(slot) =
            build.worlds[wi].slots.iter_mut().find(|s| s.kind == overworld::build::SlotKind::Level)
        {
            slot.pin = Some(pin);
            return Some((wi, slot.pos));
        }
    }
    None
}

/// **A pinned slot receives the entry it names — in the LAST world.**
///
/// The world matters. The level deck is one global deque drained in world
/// order, so a pin in W1 is satisfied from a full deck and can never fail — it
/// is the one case that proves nothing. A pin in the last world asks after
/// every earlier world has taken its fill, which is exactly what the global
/// pre-deal exists for, and exactly where a per-world implementation breaks.
#[test]
fn a_pinned_level_lands_on_its_slot() {
    let Some(rom) = load_rom() else { return };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let mut build = overworld::build::build(
        &rom,
        &OverworldData { pickup: &pickup, catalog: &catalog },
        &mut rng,
        standard_build_flags(),
    );

    let pin = a_pooled_level_identity(&catalog, &pickup);
    let (world, pos) = pin_last_world_level_slot(&mut build, pin).expect("a level slot");
    assert!(world >= 6, "the pin must sit late in the deal to be worth testing (got W{world})");

    let mut rng2 = ChaCha8Rng::seed_from_u64(99);
    let data = OverworldData { pickup: &pickup, catalog: &catalog };
    let assignments = assign_pool(&build, &data, &mut rng2, WriteFlags::default());

    let dealt = assignments[world]
        .level
        .iter()
        .find(|a| a.pos == pos)
        .expect("the pinned slot should have been dealt a level");
    let entry = &catalog.entries[pickup.pool[dealt.pool_idx].catalog_idx];
    assert_eq!(
        (entry.world_idx, entry.entry_idx),
        pin,
        "the pinned slot got some other entry, so the pin bought nothing"
    );
    assert!(
        assignments[world].unmet_pins.is_empty(),
        "the deck held the entry, so nothing should be reported unmet"
    );
}

/// **A pinned entry is never dealt twice, and only pinned entries are
/// protected.**
///
/// Deja Vu redeals the level deck into copies, so a pinned entry could land on
/// two tiles — the one the model chose and one it never saw. Whatever the pin
/// meant on the chosen cell, the copy carries it somewhere unmodelled.
///
/// The protection is derived from the pins present rather than from a mode
/// flag, which is what keeps it inert: a build with no pins computes an empty
/// set and `holds_unique_item` is exactly what it always was. Both halves are
/// checked.
#[test]
fn deja_vu_never_duplicates_a_pinned_level() {
    let Some(rom) = load_rom() else { return };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);

    let deal = |build: &overworld::build::BuildResult, seed: u64| {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        assign_pool(
            build,
            &OverworldData { pickup: &pickup, catalog: &catalog },
            &mut rng,
            WriteFlags { deja_vu: DejaVuMode::Double, ..WriteFlags::default() },
        )
    };
    let count_of = |assignments: &[WorldAssignments], id: (usize, usize)| {
        assignments
            .iter()
            .flat_map(|wa| wa.level.iter())
            .filter(|a| {
                let ce = &catalog.entries[pickup.pool[a.pool_idx].catalog_idx];
                (ce.world_idx, ce.entry_idx) == id
            })
            .count()
    };

    let mut rng = ChaCha8Rng::seed_from_u64(11);
    let mut build = overworld::build::build(
        &rom,
        &OverworldData { pickup: &pickup, catalog: &catalog },
        &mut rng,
        standard_build_flags(),
    );

    // Unpinned: the protection must not apply, or every seed in every mode
    // would have its Deja Vu deal changed.
    let before = deal(&build, 5);

    let pin = a_pooled_level_identity(&catalog, &pickup);
    let (world, _) = pin_last_world_level_slot(&mut build, pin).expect("a level slot");
    let after = deal(&build, 5);
    assert_eq!(
        count_of(&after, pin),
        1,
        "a pinned entry must be dealt exactly once — zero means the pin was \
         dropped, two means the copy went somewhere the model never chose"
    );
    assert!(
        after[world].unmet_pins.is_empty(),
        "the deck held the entry, so nothing should be reported unmet"
    );
    assert_eq!(before.len(), after.len(), "world count should not change");
}

/// **An unsatisfiable pin is reported, not swallowed.**
///
/// Naming an entry that is not in the deck is the shape the deck surgery
/// produces on a real seed, and the slot has to fall back to an ordinary draw
/// rather than panicking — but silently is the one thing it must not do, since
/// the caller cannot otherwise tell a honoured pin from a lost one.
#[test]
fn an_unsatisfiable_pin_is_reported() {
    let Some(rom) = load_rom() else { return };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);
    let mut rng = ChaCha8Rng::seed_from_u64(7);
    let mut build = overworld::build::build(
        &rom,
        &OverworldData { pickup: &pickup, catalog: &catalog },
        &mut rng,
        standard_build_flags(),
    );

    // No catalog entry has this identity, so no pool entry can satisfy it.
    let bogus = (0usize, 9999usize);
    let (world, pos) = pin_last_world_level_slot(&mut build, bogus).expect("a level slot");

    let mut rng2 = ChaCha8Rng::seed_from_u64(99);
    let data = OverworldData { pickup: &pickup, catalog: &catalog };
    let assignments = assign_pool(&build, &data, &mut rng2, WriteFlags::default());

    assert_eq!(
        assignments[world].unmet_pins,
        vec![(pos, bogus)],
        "an unsatisfiable pin must be reported against its own world and slot"
    );
    assert!(
        assignments[world].level.iter().any(|a| a.pos == pos),
        "the slot should still have been dealt an ordinary level"
    );
}

/// **With forts moved out of World 8, which looks keep a fortress cell is
/// random.** Maze Lite can leave World 8 two or three fortress cells for its
/// four fortress looks: the plain fortress tile and three fort sprites. Each
/// look must sometimes lose its cell, the plain fortress included, or a moved
/// fort always reads as World 8's own. With all four cells home, the three
/// sprites cover three of them and the plain fortress shows on the fourth.
#[test]
fn w8_fortress_looks_lose_their_cells_at_random() {
    let Some(rom) = load_rom() else { return };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);
    let data = OverworldData { pickup: &pickup, catalog: &catalog };
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let build = overworld::build::build(&rom, &data, &mut rng, standard_build_flags());
    let mut assignments = assign_pool(&build, &data, &mut rng, WriteFlags::default());
    let mut wa = assignments.swap_remove(7);
    assert_eq!(wa.fortress.len(), 4, "vanilla World 8 has four fortress cells");
    let fort_sprites: Vec<usize> =
        sprites::W8_ARMY_SPRITES.iter().filter(|s| s.1).map(|s| s.0).collect();

    // Descending, so each pass truncates what the last one kept.
    for cells in [4, 3, 2] {
        wa.fortress.truncate(cells);
        let forts: HashSet<(usize, usize)> = wa.fortress.iter().map(|a| a.pos).collect();
        // Index 0..3: a fort sprite lost its cell; index 3: the plain fortress did.
        let mut lost = [0usize; 4];
        for seed in 0..200 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            let placed = pick_w8_sprite_positions(&wa, &build.worlds[7], &mut rng);
            let on_fort: Vec<usize> =
                placed.iter().filter(|(_, p)| forts.contains(p)).map(|&(s, _)| s).collect();
            assert!(on_fort.len() <= cells, "{cells} cells: two sprites share a fortress");
            for (i, s) in fort_sprites.iter().enumerate() {
                lost[i] += usize::from(!on_fort.contains(s));
            }
            // The plain fortress lost out when sprites fill every cell.
            lost[3] += usize::from(on_fort.len() == cells);
        }
        if cells == 4 {
            assert_eq!(lost, [0; 4], "four cells: every look keeps one");
        } else {
            assert!(
                lost.iter().all(|&n| n > 0),
                "{cells} cells: some look never lost out: {lost:?}"
            );
        }
    }
}

// --- Withheld entries ------------------------------------------------------

/// **A withheld entry is dealt only where a pin names it.** The power-up gates'
/// rule: a gate level is withheld, pinned onto the cell the model gated, and
/// must appear nowhere else — not as a Deja Vu copy, not as an ordinary draw.
/// A withheld entry with no pin (a gate the model dropped) is not dealt at
/// all. The level and fortress decks still fill every slot.
/// `(world, cell, (world_idx, entry_idx))`: where an entry was dealt.
type Dealt = (usize, (usize, usize), (usize, usize));

#[test]
fn withheld_entries_are_dealt_only_at_their_pins() {
    let Some(rom) = load_rom() else { return };
    let catalog = node_catalog::NodeCatalog::build(&rom, false);
    let pickup = standard_pickup(&rom, &catalog);
    let entry = |name: &str| {
        let ce = catalog.entries.iter().find(|e| e.name == name).expect("a catalog name");
        (ce.world_idx, ce.entry_idx)
    };
    let (seven7, six5, fort) = (entry("7-7"), entry("6-5"), entry("7F1"));

    for mode in [DejaVuMode::Off, DejaVuMode::Double, DejaVuMode::Wild] {
        for seed in 0u64..6 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            let mut build = overworld::build::build(
                &rom,
                &OverworldData { pickup: &pickup, catalog: &catalog },
                &mut rng,
                standard_build_flags(),
            );
            let (lw, lpos) = pin_last_world_level_slot(&mut build, seven7).expect("a level slot");
            let (fw, fslot) = (0..8)
                .rev()
                .find_map(|wi| {
                    let i = build.worlds[wi]
                        .slots
                        .iter()
                        .position(|s| s.kind == overworld::build::SlotKind::Fortress)?;
                    Some((wi, i))
                })
                .expect("a fortress slot");
            build.worlds[fw].slots[fslot].pin = Some(fort);
            let fpos = build.worlds[fw].slots[fslot].pos;
            build.withheld = vec![seven7, six5, fort];

            let assignments = assign_pool(
                &build,
                &OverworldData { pickup: &pickup, catalog: &catalog },
                &mut rng,
                WriteFlags { deja_vu: mode, deja_vu_forts: true, ..Default::default() },
            );
            let ident = |pi: usize| {
                let ce = &catalog.entries[pickup.pool[pi].catalog_idx];
                (ce.world_idx, ce.entry_idx)
            };
            let levels: Vec<Dealt> = assignments
                .iter()
                .enumerate()
                .flat_map(|(wi, wa)| wa.level.iter().map(move |a| (wi, a.pos, a.pool_idx)))
                .map(|(wi, pos, pi)| (wi, pos, ident(pi)))
                .collect();
            let forts: Vec<Dealt> = assignments
                .iter()
                .enumerate()
                .flat_map(|(wi, wa)| wa.fortress.iter().map(move |a| (wi, a.pos, a.pool_idx)))
                .map(|(wi, pos, pi)| (wi, pos, ident(pi)))
                .collect();

            let at = |e| levels.iter().filter(|l| l.2 == e).map(|l| (l.0, l.1)).collect::<Vec<_>>();
            assert_eq!(at(seven7), [(lw, lpos)], "{mode:?} seed {seed}: 7-7 dealt off its pin");
            assert!(at(six5).is_empty(), "{mode:?} seed {seed}: an unpinned withheld level dealt");
            let fat: Vec<_> = forts.iter().filter(|f| f.2 == fort).map(|f| (f.0, f.1)).collect();
            assert_eq!(fat, [(fw, fpos)], "{mode:?} seed {seed}: 7F1 dealt off its pin");

            let level_slots: usize = build
                .worlds
                .iter()
                .map(|w| {
                    w.slots.iter().filter(|s| s.kind == overworld::build::SlotKind::Level).count()
                })
                .sum();
            assert_eq!(levels.len(), level_slots, "{mode:?} seed {seed}: a level slot went empty");

            // Every level holding a one-off item is still dealt: a pin served
            // from the withheld list must not leave the deck a card over, or
            // under Deja Vu that card can be a chest level's only copy.
            for ce in pickup.pool.iter().map(|pe| &catalog.entries[pe.catalog_idx]) {
                let (w, e) = (ce.world_idx, ce.entry_idx);
                let unique = matches!(ce.kind, node_catalog::NodeKind::Level)
                    && (rom_data::is_chest_level(w, e) || rom_data::is_hand_level(w, e));
                if unique {
                    assert!(
                        levels.iter().any(|l| l.2 == (w, e)),
                        "{mode:?} seed {seed}: {} was not dealt",
                        ce.name
                    );
                }
            }
        }
    }
}
