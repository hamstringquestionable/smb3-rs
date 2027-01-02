use rand::Rng;
use rand::seq::SliceRandom;

use crate::randomize::rom_data::{FS_WORLD_ORDER, WORLD_ORDER_CPU};
use crate::rom::Rom;

/// File offset of the `INC World_Num; JMP $84A0` instruction (6 bytes).
/// Original bytes: EE 27 07 4C A0 84
///
/// Exposed because it is vanilla's airship-cleared world transition, and
/// [`crate::randomize::maze::completion_bits`] tests its persistence hooks against the engine's
/// own bytes rather than a transcription of them.
pub(crate) const WORLD_INC_OFFSET: usize = 0x3D0A1;

/// File offset of the `LDA #$00` operand that initializes World_Num at game start.
/// Original: `LDA #$00; STA $0727; STA $0160`. We patch the #$00 to the starting world
/// and NOP out the `STA $0160` so the debug flag isn't set to the world number.
pub(crate) const WORLD_INIT_OPERAND: usize = 0x30CC3;

/// File offset of the `STA $0160` (Debug_Flag) instruction (3 bytes).
/// We NOP this out because patching the LDA operand above would otherwise
/// set the debug flag to the starting world number.  The reset handler
/// clears $0160 to zero on power-on, so it's safe to skip this write.
///
/// **Shared with [`crate::randomize::maze::completion_bits`]**, which puts a three-byte `JSR`
/// here instead — the world maze's new-game signal, and the only three-byte
/// instruction that fits (the `RTS` at `+3` is the live branch target
/// `PRG024_ACBA`). The two writes collide by construction, so the ordering is
/// part of the contract: **`world_order::randomize` runs first and
/// `completion_bits::apply` overwrites it.** That direction is the safe one —
/// the `JSR`'s routine stores 0 to `Debug_Flag` itself, so it does the job the
/// `NOP`s were there to protect, while the reverse would silently disable the
/// signal.
pub(crate) const DEBUG_FLAG_STA_OFFSET: usize = 0x30CC7;

/// CPU address of the lookup table (routine + 12 bytes).
const TABLE_CPU: u16 = WORLD_ORDER_CPU + 12;

/// File offset of the display-number table (8 bytes, right after next-world table).
/// PRG030 is always mapped at $8000–$9FFF (MMC3 fixed bank in mode 1), so CPU $9F24
/// is accessible from any bank configuration.
/// File offset of the display-number table (8 bytes, right after next-world table).
///
/// `pub(crate)` because `lock_keys` reads it: a numbered lock has to show the
/// world the *player* sees, not the internal index, and world order makes those
/// two different facts.
pub(crate) const DISPLAY_TABLE_OFFSET: usize = FS_WORLD_ORDER + 20; // 12 routine + 8 next-world
pub(crate) const DISPLAY_TABLE_CPU: u16 = TABLE_CPU + 8; // $9F24

/// Map screen "WORLD X" display site (PRG010).
/// Original: LDY $0727; INY; TYA; ORA #$F0; STA $0304 (10 bytes at 0x14372).
pub(crate) const MAP_DISPLAY_OFFSET: usize = 0x14372;

/// Status bar "WORLD X" display site (PRG026).
/// Original: LDX $0727; INX; TXA; ORA #$F0; STA $0304,Y (10 bytes at 0x350D7).
pub(crate) const STATUS_DISPLAY_OFFSET: usize = 0x350D7;

/// The two vanilla sites this module overwrites, and what must still be there.
///
/// **These turn an ordering rule into a panic.** Both bytes are shared with the
/// world maze: `wand_gate` chains its wand counter through the `JMP` written at
/// [`WORLD_INC_OFFSET`], and `completion_bits` puts its new-game signal over the
/// three bytes at [`DEBUG_FLAG_STA_OFFSET`]. Both of those must run AFTER this
/// module, and until now nothing said so except a comment in each of them.
/// Last-writer-wins is silent in the wrong order: the maze's hooks would simply
/// be overwritten and the mode would half-work.
const VANILLA_SITES: [(usize, &[u8], &str); 2] = [
    (WORLD_INC_OFFSET, &[0xEE, 0x27, 0x07], "INC World_Num (the airship transition)"),
    (DEBUG_FLAG_STA_OFFSET, &[0x8D, 0x60, 0x01], "STA Debug_Flag (the title-screen init)"),
];

/// The 12-byte lookup routine written to [`FS_WORLD_ORDER`], replacing
/// `INC World_Num` with a table-driven next-world jump. `LDA table,X` reads
/// the next-world table that [`randomize`] writes at [`TABLE_CPU`], the
/// bytes right after the routine — so the operand is derived from the
/// routine's fixed origin and the allocation is origin-locked.
fn lookup_routine() -> Vec<u8> {
    let table_lo = (TABLE_CPU & 0xFF) as u8;
    let table_hi = ((TABLE_CPU >> 8) & 0xFF) as u8;
    #[rustfmt::skip]
    let routine = vec![
        0xAE, 0x27, 0x07,             // LDX World_Num ($0727)
        0xBD, table_lo, table_hi,     // LDA table,X
        0x8D, 0x27, 0x07,             // STA World_Num ($0727)
        0x4C, 0xA0, 0x84,             // JMP $84A0 (map init)
    ];
    routine
}

/// The six bytes written to [`WORLD_INC_OFFSET`]: a `JMP` to
/// [`lookup_routine`] plus three NOPs padding the displaced
/// `INC World_Num; JMP $84A0`.
fn world_inc_hook() -> Vec<u8> {
    let routine_lo = (WORLD_ORDER_CPU & 0xFF) as u8;
    let routine_hi = ((WORLD_ORDER_CPU >> 8) & 0xFF) as u8;
    #[rustfmt::skip]
    let patch = vec![
        0x4C, routine_lo, routine_hi, // JMP to the lookup routine
        0xEA, 0xEA, 0xEA,             // NOP NOP NOP (pad)
    ];
    patch
}

/// The 10 bytes written to [`MAP_DISPLAY_OFFSET`], replacing vanilla's
/// `LDY $0727; INY; TYA; ORA #$F0; STA $0304` with a display-table lookup.
fn map_display_patch() -> Vec<u8> {
    let disp_lo = (DISPLAY_TABLE_CPU & 0xFF) as u8;
    let disp_hi = ((DISPLAY_TABLE_CPU >> 8) & 0xFF) as u8;
    #[rustfmt::skip]
    let patch = vec![
        0xAE, 0x27, 0x07,             // LDX $0727  (World_Num)
        0xBD, disp_lo, disp_hi,       // LDA $9F24,X (display tile)
        0x8D, 0x04, 0x03,             // STA $0304
        0xEA,                         // NOP (pad)
    ];
    patch
}

/// The 10 bytes written to [`STATUS_DISPLAY_OFFSET`], replacing vanilla's
/// `LDX $0727; INX; TXA; ORA #$F0; STA $0304,Y` with a display-table lookup.
fn status_display_patch() -> Vec<u8> {
    let disp_lo = (DISPLAY_TABLE_CPU & 0xFF) as u8;
    let disp_hi = ((DISPLAY_TABLE_CPU >> 8) & 0xFF) as u8;
    #[rustfmt::skip]
    let patch = vec![
        0xAE, 0x27, 0x07,             // LDX $0727  (World_Num)
        0xBD, disp_lo, disp_hi,       // LDA $9F24,X (display tile)
        0x99, 0x04, 0x03,             // STA $0304,Y
        0xEA,                         // NOP (pad)
    ];
    patch
}

/// Randomize the world progression order.
///
/// Patches the `INC World_Num` instruction to instead use a lookup table
/// that maps current world -> next world. The table is written into free
/// space at the end of PRG030.
///
/// The 8 worlds (0-7) are shuffled, but world 7 (Dark Land) is always last
/// since it contains Bowser and the game ending.
///
/// Returns the shuffled progression as internal world numbers, in play order
/// (first entry is the starting world, last is always 7/Dark Land). With
/// `world_count` < 7 this is shorter than 8 (unvisited worlds are omitted).
/// Callers such as [`crate::randomize::cosmetic::credits`] use it to align the ending montage.
///
/// **`world_count` 0 is the degenerate end of that range, not a special case.**
/// The prefix is simply empty, so the progression is `[7]` alone: the player
/// starts *in* Dark Land and it displays as "WORLD 1". Nothing below branches on
/// it, but two consequences are worth naming. No airship stands before Bowser's
/// castle, so no wand exists in the game at all — which is why the world maze
/// pins this to 7 rather than exposing it (see `pipeline::stages::world_order_and_shuffles`).
/// And the seven unvisited worlds keep display tile `$00`, exactly as any
/// `world_count` < 7 already leaves them; it is invisible because they cannot be
/// reached.
pub(crate) fn randomize<R: Rng>(rom: &mut Rom, rng: &mut R, world_count: u8) -> Vec<u8> {
    for (offset, want, what) in VANILLA_SITES {
        assert_eq!(
            rom.read_range(offset, want.len()),
            want,
            "0x{offset:05X} no longer holds vanilla's {what}, so something has already \
             patched it. `world_order::randomize` must run BEFORE `wand_gate` and \
             `completion_bits`, which both chain through bytes it writes — see \
             `pipeline::randomize_inner` for the order."
        );
    }

    let world_count = world_count.min(7) as usize;

    // Build shuffled world order: shuffle worlds 0-6, take first world_count, append world 7
    let mut pool: Vec<u8> = (0..7).collect();
    pool.as_mut_slice().shuffle(rng);
    let mut worlds: Vec<u8> = pool[..world_count].to_vec();
    worlds.push(7);

    // Patch the starting world: change `LDA #$00` operand to starting world.
    rom.write_byte(WORLD_INIT_OPERAND, worlds[0]);
    // NOP out `STA $0160` (Debug_Flag) so it doesn't get the world number.
    // The reset handler clears $0160 to zero, so skipping this write is safe.
    rom.write_range(DEBUG_FLAG_STA_OFFSET, &[0xEA, 0xEA, 0xEA]);

    // Build the "next world" lookup table.
    // For each position i in the shuffled order, the next world is worlds[i+1].
    // We index by the *current* World_Num value.
    // If current world is worlds[i], next world should be worlds[i+1].
    let mut next_world = [0u8; 8];
    for i in 0..world_count {
        next_world[worlds[i] as usize] = worlds[i + 1];
    }
    // World 7 (last) -> 7 (stays, game ends before this matters)
    next_world[7] = 7;

    // Patch the original INC World_Num site to JMP to our routine
    rom.write_range(WORLD_INC_OFFSET, &world_inc_hook());

    // Write the lookup routine into free space
    let routine = lookup_routine();
    rom.write_range(FS_WORLD_ORDER, &routine);

    // Write the lookup table immediately after the routine
    rom.write_range(FS_WORLD_ORDER + routine.len(), &next_world);

    // Build the display-number table: internal world -> display tile ($F1–$F8).
    // worlds[i] is the internal world at shuffled position i, so position i
    // should display as "WORLD (i+1)". With fewer worlds, Dark Land displays
    // as world_count+1 (e.g. world_count=3 → Dark Land is "WORLD 4").
    let mut display_tile = [0u8; 8];
    for (position, &internal) in worlds.iter().enumerate() {
        display_tile[internal as usize] = 0xF0 | (position as u8 + 1);
    }
    rom.write_range(DISPLAY_TABLE_OFFSET, &display_tile);

    // Patch map screen display (PRG010) and the status bar (PRG026): both
    // replace their world-number arithmetic with a display-table lookup.
    rom.write_range(MAP_DISPLAY_OFFSET, &map_display_patch());
    rom.write_range(STATUS_DISPLAY_OFFSET, &status_display_patch());

    worlds
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    fn make_test_rom() -> Rom {
        let mut data = vec![0u8; 393232];
        data[0..4].copy_from_slice(&[0x4E, 0x45, 0x53, 0x1A]);
        data[4] = 16;
        data[5] = 16;
        data[6] = 0x40;
        // Write original world-init: LDA #$00 operand and STA $0160
        data[WORLD_INIT_OPERAND] = 0x00;
        data[DEBUG_FLAG_STA_OFFSET..DEBUG_FLAG_STA_OFFSET + 3].copy_from_slice(&[0x8D, 0x60, 0x01]);
        // Write original INC World_Num bytes
        data[WORLD_INC_OFFSET..WORLD_INC_OFFSET + 6]
            .copy_from_slice(&[0xEE, 0x27, 0x07, 0x4C, 0xA0, 0x84]);
        // Fill free space with FF
        data[FS_WORLD_ORDER..FS_WORLD_ORDER + 32].fill(0xFF);
        Rom::from_bytes_lax(&data, true).unwrap()
    }

    #[test]
    fn test_world_order_patches_inc() {
        let mut rom = make_test_rom();
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        randomize(&mut rom, &mut rng, 7);

        // Original INC site should now be JMP + NOPs
        assert_eq!(rom.read_byte(WORLD_INC_OFFSET), 0x4C); // JMP
        assert_eq!(rom.read_byte(WORLD_INC_OFFSET + 3), 0xEA); // NOP
    }

    #[test]
    fn test_world_order_table_valid() {
        let mut rom = make_test_rom();
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        randomize(&mut rom, &mut rng, 7);

        // Read the lookup table and check three things: world 7 maps to
        // itself, every entry is a valid world number, and following the
        // next-world chain from any start visits all 8 worlds.
        let table = rom.read_range(FS_WORLD_ORDER + 12, 8);

        assert_eq!(table[7], 7, "World 7 (Dark Land) should map to itself");

        // All table values should be valid world numbers
        for &next in table.iter() {
            assert!(next <= 7, "Invalid world number in table: {next}");
        }

        // Following next pointers from every start should cover all 8 worlds.
        let mut visited = [false; 8];
        for start in 0..8u8 {
            let mut current = start;
            visited[current as usize] = true;
            for _ in 0..8 {
                current = table[current as usize];
                visited[current as usize] = true;
            }
        }
        assert!(visited.iter().all(|&v| v), "Not all worlds reachable");
    }

    #[test]
    fn test_starting_world_patched() {
        let mut rom = make_test_rom();
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        randomize(&mut rom, &mut rng, 7);

        // Starting world is the operand of `LDA #XX` at WORLD_INIT_OPERAND
        let start_world = rom.read_byte(WORLD_INIT_OPERAND);
        assert_ne!(start_world, 0, "Starting world should usually not be 0 after shuffle");
        assert!(start_world <= 6, "Starting world should be 0-6 (not Dark Land)");

        // The starting world should match the first entry in the chain
        // Follow the chain from start_world and verify we visit all 8 worlds
        let table = rom.read_range(FS_WORLD_ORDER + 12, 8);
        let mut visited = [false; 8];
        let mut current = start_world;
        for _ in 0..8 {
            visited[current as usize] = true;
            current = table[current as usize];
        }
        assert!(visited.iter().all(|&v| v), "Chain from starting world should visit all worlds");
    }

    #[test]
    fn test_debug_flag_nopped() {
        let mut rom = make_test_rom();
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        randomize(&mut rom, &mut rng, 7);

        // STA $0160 (Debug_Flag) should be NOPed out
        assert_eq!(
            rom.read_range(DEBUG_FLAG_STA_OFFSET, 3),
            &[0xEA, 0xEA, 0xEA],
            "STA Debug_Flag should be NOPed out"
        );
    }

    #[test]
    fn test_world_order_deterministic() {
        let mut rom1 = make_test_rom();
        let mut rom2 = make_test_rom();
        let mut rng1 = ChaCha8Rng::seed_from_u64(99);
        let mut rng2 = ChaCha8Rng::seed_from_u64(99);

        randomize(&mut rom1, &mut rng1, 7);
        randomize(&mut rom2, &mut rng2, 7);

        assert_eq!(rom1.read_range(FS_WORLD_ORDER, 20), rom2.read_range(FS_WORLD_ORDER, 20),);
    }

    #[test]
    fn test_routine_structure() {
        let mut rom = make_test_rom();
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        randomize(&mut rom, &mut rng, 7);

        let routine = rom.read_range(FS_WORLD_ORDER, 12);
        // LDX $0727
        assert_eq!(&routine[0..3], &[0xAE, 0x27, 0x07]);
        // LDA table,X (BD xx xx)
        assert_eq!(routine[3], 0xBD);
        // STA $0727
        assert_eq!(&routine[6..9], &[0x8D, 0x27, 0x07]);
        // JMP $84A0
        assert_eq!(&routine[9..12], &[0x4C, 0xA0, 0x84]);
    }

    #[test]
    fn test_display_table_covers_all_worlds() {
        let mut rom = make_test_rom();
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        randomize(&mut rom, &mut rng, 7);

        let display = rom.read_range(DISPLAY_TABLE_OFFSET, 8);

        // Each entry should be a valid tile $F1–$F8
        for &tile in display.iter() {
            assert!((0xF1..=0xF8).contains(&tile), "Bad display tile: {tile:#04X}");
        }

        // Every display number 1–8 should appear exactly once
        let mut seen = [false; 9];
        for &tile in display.iter() {
            let num = (tile & 0x0F) as usize;
            assert!(!seen[num], "Duplicate display number {num}");
            seen[num] = true;
        }

        // World 7 (Dark Land, always last) should display as "8"
        assert_eq!(display[7], 0xF8, "Dark Land should display as World 8");
    }

    #[test]
    fn test_display_patches_applied() {
        let mut rom = make_test_rom();
        // Write original bytes at display sites so we can verify they get patched
        rom.write_range(
            MAP_DISPLAY_OFFSET,
            &[0xAC, 0x27, 0x07, 0xC8, 0x98, 0x09, 0xF0, 0x8D, 0x04, 0x03],
        );
        rom.write_range(
            STATUS_DISPLAY_OFFSET,
            &[0xAE, 0x27, 0x07, 0xE8, 0x8A, 0x09, 0xF0, 0x99, 0x04, 0x03],
        );

        let mut rng = ChaCha8Rng::seed_from_u64(42);
        randomize(&mut rom, &mut rng, 7);

        // Map display: should now use LDX $0727; LDA $9F24,X; STA $0304; NOP
        let map_patch = rom.read_range(MAP_DISPLAY_OFFSET, 10);
        assert_eq!(&map_patch[0..3], &[0xAE, 0x27, 0x07]); // LDX $0727
        assert_eq!(map_patch[3], 0xBD); // LDA abs,X
        assert_eq!(&map_patch[6..9], &[0x8D, 0x04, 0x03]); // STA $0304
        assert_eq!(map_patch[9], 0xEA); // NOP

        // Status bar: should now use LDX $0727; LDA $9F24,X; STA $0304,Y; NOP
        let status_patch = rom.read_range(STATUS_DISPLAY_OFFSET, 10);
        assert_eq!(&status_patch[0..3], &[0xAE, 0x27, 0x07]); // LDX $0727
        assert_eq!(status_patch[3], 0xBD); // LDA abs,X
        assert_eq!(&status_patch[6..9], &[0x99, 0x04, 0x03]); // STA $0304,Y
        assert_eq!(status_patch[9], 0xEA); // NOP
    }

    #[test]
    fn test_world_count_3() {
        let mut rom = make_test_rom();
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        randomize(&mut rom, &mut rng, 3);

        let table = rom.read_range(FS_WORLD_ORDER + 12, 8);

        // Follow chain from starting world: should visit exactly 4 worlds (3 + Dark Land)
        let start_world = rom.read_byte(WORLD_INIT_OPERAND);
        assert!(start_world <= 6, "Starting world should be 0-6");

        let mut visited = [false; 8];
        let mut current = start_world;
        for _ in 0..4 {
            visited[current as usize] = true;
            current = table[current as usize];
        }
        let count = visited.iter().filter(|&&v| v).count();
        assert_eq!(count, 4, "Chain should visit exactly 4 worlds (3 + Dark Land), got {count}");
        assert!(visited[7], "Dark Land (world 7) must be in the chain");

        // Display table: Dark Land should show as "WORLD 4" ($F4)
        let display = rom.read_range(DISPLAY_TABLE_OFFSET, 8);
        assert_eq!(display[7], 0xF4, "Dark Land should display as World 4 with world_count=3");
    }

    /// `world_count` 0: the whole game is Dark Land, entered from the title
    /// screen. The old `clamp(1, 7)` silently turned this into a one-world
    /// prefix plus Dark Land, so the option would have looked like it worked
    /// while giving two worlds.
    #[test]
    fn test_world_count_0_starts_in_dark_land() {
        let mut rom = make_test_rom();
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        let order = randomize(&mut rom, &mut rng, 0);

        assert_eq!(order, vec![7], "world_count=0 is Dark Land alone");
        assert_eq!(rom.read_byte(WORLD_INIT_OPERAND), 7, "the game must start in Dark Land");

        // Nothing leads into Dark Land, and Dark Land leads to itself — so the
        // airship transition can never walk out of the one world that exists.
        let table = rom.read_range(FS_WORLD_ORDER + 12, 8);
        assert_eq!(table, vec![0, 0, 0, 0, 0, 0, 0, 7]);

        // And it is "WORLD 1", not "WORLD 8": the display table is keyed by
        // position in the progression, and Dark Land is now position 0.
        let display = rom.read_range(DISPLAY_TABLE_OFFSET, 8);
        assert_eq!(display[7], 0xF1, "Dark Land should display as World 1 with world_count=0");
    }
}

#[cfg(test)]
mod asm_checks {
    //! Decode each assembled routine and check the structural properties no
    //! assembler was around to enforce. See [`crate::randomize::rom_data::asm`].
    use super::*;
    use crate::randomize::rom_data::asm;

    /// The full 28-byte allocation: the 12-byte routine, the 8-byte
    /// next-world table, the 8-byte display table. The tables are placeholder
    /// bytes — only the routine's code is decoded; `data_from(12)` tells the
    /// check the tail is data, so the `LDA table,X` reference into it counts
    /// as a table read rather than a mid-instruction jump.
    fn full_allocation() -> Vec<u8> {
        let mut block = lookup_routine();
        block.extend_from_slice(&[0u8; 8]); // next-world table
        block.extend_from_slice(&[0u8; 8]); // display table
        block
    }

    #[test]
    fn lookup_routine_is_well_formed() {
        asm::check(&full_allocation())
            .allocation(FS_WORLD_ORDER)
            .origin(WORLD_ORDER_CPU)
            .data_from(12)
            .assert_ok();
    }

    #[test]
    fn world_inc_hook_is_well_formed() {
        // Vanilla at WORLD_INC_OFFSET: INC $0727 (3) + JMP $84A0 (3).
        // The hook's JMP must target the routine's origin.
        asm::check(&world_inc_hook())
            .origin(WORLD_ORDER_CPU)
            .hook(&[0xEE, 0x27, 0x07, 0x4C, 0xA0, 0x84], 0, &world_inc_hook())
            .assert_ok();
    }

    #[test]
    fn map_display_hook_is_well_formed() {
        // Vanilla at MAP_DISPLAY_OFFSET: LDY $0727; INY; TYA; ORA #$F0;
        // STA $0304 (10 bytes). The patch is spliced in place and falls
        // through into the preserved vanilla, so it is a fragment.
        asm::check(&map_display_patch())
            .fragment()
            .hook(
                &[0xAC, 0x27, 0x07, 0xC8, 0x98, 0x09, 0xF0, 0x8D, 0x04, 0x03],
                0,
                &map_display_patch(),
            )
            .assert_ok();
    }

    #[test]
    fn status_display_hook_is_well_formed() {
        // Vanilla at STATUS_DISPLAY_OFFSET: LDX $0727; INX; TXA; ORA #$F0;
        // STA $0304,Y (10 bytes). Same fragment shape as the map site.
        asm::check(&status_display_patch())
            .fragment()
            .hook(
                &[0xAE, 0x27, 0x07, 0xE8, 0x8A, 0x09, 0xF0, 0x99, 0x04, 0x03],
                0,
                &status_display_patch(),
            )
            .assert_ok();
    }
}
