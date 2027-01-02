//! Hammer item also breaks fortress locks / water-gap bridges.

use crate::randomize::rom_data::{self, FS_HAMMER_LOCKS, FS_HAMMER_TABLES, prg_bank_file_to_cpu};
use crate::rom::Rom;

// Make the hammer item also break fortress lock tiles and/or water-gap
// bridge locks on the overworld map.
//
// The vanilla hammer routine at PRG026 (file 0x346D5, CPU $A6C5) uses a
// range check `SBC #$51; CMP #$02; BCC .found` (6 bytes; the `SEC` before
// it is preserved) which only matches rock tiles $51–$52. We replace this
// with a JSR to a table-driven
// subroutine in PRG026 free space whose tables are built per run: the 2 rock
// tiles are always present, `locks` adds the 3 fortress lock tiles plus every
// lock tile the seed allocated, and `bridges` adds the water gap
// lock (0x9D → 0xB3). A vanilla-shaped map gives 2–6 entries; a world-maze map
// can reach 23, which is why the tables have their own allocation.
//
// Patch site 1 — Range check (file 0x346D5, 6 bytes):
//   `SBC #$51; CMP #$02; BCC .found` →
//   `JSR HammerCheckTile; BCC .found; NOP`
//
// Patch site 2 — Replacement tile load (file 0x346E8, 3 bytes):
//   `LDA $A6B1,X` → `LDA $7EB6` (load from scratch RAM set by subroutine)
//
// New subroutine at FS_HAMMER_LOCKS (0x3557F, CPU $B56F), 32 bytes:
//   Table-driven check of breakable tiles, stores replacement tile in $7EB6,
//   saves/restores X via $7EB7, returns carry clear if breakable.
//   Its three tables live apart, at FS_HAMMER_TABLES.

/// File offset of the 6-byte range check in the hammer routine ($A6C5);
/// the `SEC` at 0x346D4 is left in place.
const HAMMER_RANGE_CHECK: usize = 0x346D5;
/// File offset of `LDA $A6B1,X` (replacement tile load) at CPU $A6D8.
const HAMMER_REPLACE_LOAD: usize = 0x346E8;
/// CPU address of the subroutine in PRG026 ($A000 window): $B56F.
const HAMMER_LOCKS_SUB_CPU: u16 = prg_bank_file_to_cpu(26, FS_HAMMER_LOCKS);
/// Bytes reserved for the three parallel tables; must match the registry row.
const HAMMER_TABLES_RESERVED: usize = 96;

/// Append the seed's allocated lock tiles, of one kind.
///
/// **Or the hammer refuses exactly the locks the allocator made.** Those tiles
/// are `lock_keys`' per-seed invention, so `LOCK_TILES` does not name them;
/// `allocated` is the allocator's own `(tile, revealed path)` record, the same
/// one the removable table is built from.
///
/// Both facts the hammer needs come from the reveal: a lock that opens into a
/// bridge is a water gap, and one that opens into a vertical path takes the
/// vertical animation — the same `1` the plain vertical lock uses.
fn push_allocated(
    allocated: &[(u8, u8)],
    water: bool,
    breakable: &mut Vec<u8>,
    replace: &mut Vec<u8>,
    tilefix: &mut Vec<u8>,
) {
    for &(tile, revealed) in allocated {
        if (revealed == rom_data::BRIDGE_TILE) != water {
            continue;
        }
        breakable.push(tile);
        replace.push(revealed);
        tilefix.push(u8::from(rom_data::VALID_VERT.contains(&revealed)));
    }
}

/// `allocated` is the seed's allocated lock tiles as `(tile, revealed path)`:
/// `LockTiles::pairs` from a run, or `lock_keys::allocated_pairs_on_rom` for a
/// ROM this run did not write.
pub(crate) fn hammer_breaks_tiles(
    rom: &mut Rom,
    locks: bool,
    bridges: bool,
    allocated: &[(u8, u8)],
) {
    // Build tables dynamically based on which flags are set.
    // Always include rocks (2 entries), then conditionally add locks (3) and bridge (1).
    let mut breakable: Vec<u8> = vec![0x51, 0x52]; // rocks
    let mut replace: Vec<u8> = vec![0x45, 0x46];
    let mut tilefix: Vec<u8> = vec![0x00, 0x01];

    // `replace` is derived from `path_for_gap_tile` rather than written out
    // again: it is the same lock→path mapping the FX restore uses, and a third
    // copy of it here could drift from the other two. `tilefix` stays explicit
    // — it is a hammer-specific orientation fixup, not tile classification.
    if locks {
        for &lock in &rom_data::LOCK_TILES {
            breakable.push(lock);
            replace.push(rom_data::path_for_gap_tile(lock).expect("a lock tile always inverts"));
        }
        tilefix.extend_from_slice(&[0x01, 0x00, 0x00]);

        push_allocated(allocated, false, &mut breakable, &mut replace, &mut tilefix);
    }
    if bridges {
        breakable.push(rom_data::WATER_GAP_TILE);
        replace.push(
            rom_data::path_for_gap_tile(rom_data::WATER_GAP_TILE)
                .expect("the water gap always inverts"),
        );
        tilefix.push(0x00);

        // An allocated water gap is still a water gap: it belongs to this switch,
        // not the lock one, or turning locks on would quietly start breaking
        // bridges.
        push_allocated(allocated, true, &mut breakable, &mut replace, &mut tilefix);
    }

    let table_len = breakable.len();
    let ldx_imm = (table_len - 1) as u8;

    // The tables live in their own allocation, not behind the code. They used to
    // follow the 32 code bytes inside `FS_HAMMER_LOCKS`, which capped them at
    // six entries — and the next allocation begins at the byte after, so that
    // block cannot grow. The routine reaches them through absolute operands, so
    // only these three addresses change.
    assert!(
        table_len * 3 <= HAMMER_TABLES_RESERVED,
        "{table_len} breakable tiles need {} bytes of table, and \
         FS_HAMMER_TABLES reserves {HAMMER_TABLES_RESERVED}",
        table_len * 3
    );
    let tbl_base = prg_bank_file_to_cpu(26, FS_HAMMER_TABLES);
    let breakable_cpu = tbl_base;
    let replace_cpu = tbl_base + table_len as u16;
    let tilefix_cpu = tbl_base + (table_len * 2) as u16;

    // Patch site 1: JSR HammerCheckTile; BCC .found; NOP
    //
    // The vanilla bytes at 0x346D5 (CPU $A6C5) are 6:
    //   E9 51     SBC #$51
    //   C9 02     CMP #$02
    //   90 07     BCC .found (+$07) → $A6D2 (file 0x346E2)
    // The `SEC` at 0x346D4 is left in place.
    //
    // .found ($A6D2) does: STX $01; LSR $01; PHA; TAX; LDA $A6B1,X
    // — the STX $01 needs the *original* X, so the subroutine preserves it.
    //
    // New BCC at $A6C8 (0x346D8) targeting $A6D2: offset = $A6D2 - $A6CA = 0x08.
    // Only 6 bytes — must preserve DEC $00 (C6 00) at 0x346DB so the outer
    // loop that checks 4 adjacent tiles still works on no-match fall-through.
    rom.write_range(HAMMER_RANGE_CHECK, &range_check_patch());

    // Patch site 2: LDA $7EB6 (absolute) instead of LDA $A6B1,X (indexed)
    // Original at 0x346E8 (CPU $A6D8): BD B1 A6 (LDA $A6B1,X)
    // New: AD B6 7E (LDA $7EB6)
    rom.write_range(HAMMER_REPLACE_LOAD, &[0xAD, 0xB6, 0x7E]);

    // Subroutine + tables at FS_HAMMER_LOCKS (CPU $B56F), up to 50 bytes.
    //
    // Saves/restores X via $7EB7 so the caller's STX $01 at .found sees the
    // original X register. Returns carry clear with A = tilefix_map (animation
    // index 0 or 1), $7EB6 = replacement tile.
    //
    // Code: 32 bytes, tables: 3 × table_len bytes.
    rom.write_range(
        FS_HAMMER_LOCKS,
        &hammer_check_tile(ldx_imm, breakable_cpu, replace_cpu, tilefix_cpu),
    );

    let mut tables = breakable;
    tables.extend_from_slice(&replace);
    tables.extend_from_slice(&tilefix);
    rom.write_range(FS_HAMMER_TABLES, &tables);
}

/// The 6-byte patch that replaces the vanilla range check at
/// [`HAMMER_RANGE_CHECK`]: `JSR` into the subroutine, a `BCC` to `.found`
/// ($A6D2, whose offset from the branch's next instruction is $08), and one
/// NOP of padding to keep the site 6 bytes wide.
fn range_check_patch() -> [u8; 6] {
    let lo = (HAMMER_LOCKS_SUB_CPU & 0xFF) as u8;
    let hi = (HAMMER_LOCKS_SUB_CPU >> 8) as u8;
    #[rustfmt::skip]
    let patch = [
        0x20, lo, hi,   // JSR HammerCheckTile
        0x90, 0x08,     // BCC .found (targets $A6D2 / file 0x346E2)
        0xEA,           // NOP (1 byte padding)
    ];
    patch
}

/// The `HammerCheckTile` subroutine written to [`FS_HAMMER_LOCKS`].
///
/// The three table operands point into [`FS_HAMMER_TABLES`], a separate
/// allocation, so the routine is parameterized by their CPU addresses;
/// `ldx_imm` is `table_len - 1`, the index it counts down from.
fn hammer_check_tile(
    ldx_imm: u8,
    breakable_cpu: u16,
    replace_cpu: u16,
    tilefix_cpu: u16,
) -> Vec<u8> {
    #[rustfmt::skip]
    let code = vec![
        // HammerCheckTile:
        0x8E, 0xB7, 0x7E,                                      // STX $7EB7         ; save original X
        0xA2, ldx_imm,                                          // LDX #N            ; N entries (index N..0)
        // .loop:
        0xDD, breakable_cpu as u8, (breakable_cpu >> 8) as u8,  // CMP breakable,X
        0xF0, 0x08,                                             // BEQ .found (+8)
        0xCA,                                                   // DEX
        0x10, 0xF8,                                             // BPL .loop (-8)
        0xAE, 0xB7, 0x7E,                                      // LDX $7EB7         ; restore X (not found)
        0x38,                                                   // SEC
        0x60,                                                   // RTS
        // .found:
        0xBD, replace_cpu as u8, (replace_cpu >> 8) as u8,      // LDA replace,X
        0x8D, 0xB6, 0x7E,                                      // STA $7EB6         ; scratch RAM for replacement
        0xBD, tilefix_cpu as u8, (tilefix_cpu >> 8) as u8,      // LDA tilefix,X    ; tilefix_map (animation idx)
        0xAE, 0xB7, 0x7E,                                      // LDX $7EB7         ; restore original X
        0x18,                                                   // CLC               ; found
        0x60,                                                   // RTS
    ];
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pins the generated tables byte-for-byte.
    ///
    /// `hammer_breaks_locks` is off by default, so the overworld baseline sweep
    /// never reaches this code — it would pass vacuously and prove nothing about
    /// deriving `replace` from `path_for_gap_tile`. The expected bytes below are
    /// the literals this function used before that change.
    fn tables(locks: bool, bridges: bool) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let Ok(bytes) = std::fs::read("roms/Super Mario Bros. 3 (USA) (Rev 1).nes") else {
            eprintln!("SKIP: requires the ROM, which is not included in the repo");
            return (vec![], vec![], vec![]);
        };
        let mut rom = crate::rom::Rom::from_bytes_lax(&bytes, true).unwrap();
        hammer_breaks_tiles(&mut rom, locks, bridges, &[]);

        // A vanilla ROM carries no allocated locks, so the table is the classic
        // rocks/locks/bridge shape — which is exactly what makes it a fair pin
        // for the literals these replaced.
        let n = 2 + if locks { 3 } else { 0 } + usize::from(bridges);
        let base = FS_HAMMER_TABLES;
        let read = |i: usize| rom.read_range(base + i * n, n).to_vec();
        (read(0), read(1), read(2))
    }

    #[test]
    fn rocks_only_tables_are_unchanged() {
        let (breakable, replace, tilefix) = tables(false, false);
        if breakable.is_empty() {
            return; // no ROM available
        }
        assert_eq!(breakable, vec![0x51, 0x52]);
        assert_eq!(replace, vec![0x45, 0x46]);
        assert_eq!(tilefix, vec![0x00, 0x01]);
    }

    #[test]
    fn lock_tables_match_the_literals_they_replaced() {
        let (breakable, replace, tilefix) = tables(true, false);
        if breakable.is_empty() {
            return;
        }
        assert_eq!(breakable, vec![0x51, 0x52, 0x54, 0x56, 0xE4]);
        assert_eq!(replace, vec![0x45, 0x46, 0x46, 0x45, 0xDA]);
        assert_eq!(tilefix, vec![0x00, 0x01, 0x01, 0x00, 0x00]);
    }

    #[test]
    fn bridge_entry_appends_after_locks() {
        let (breakable, replace, tilefix) = tables(true, true);
        if breakable.is_empty() {
            return;
        }
        assert_eq!(breakable, vec![0x51, 0x52, 0x54, 0x56, 0xE4, 0x9D]);
        assert_eq!(replace, vec![0x45, 0x46, 0x46, 0x45, 0xDA, 0xB3]);
        assert_eq!(tilefix, vec![0x00, 0x01, 0x01, 0x00, 0x00, 0x00]);
    }

    /// **Every allocated lock on the map is breakable, under the right switch.**
    ///
    /// The regression this exists for: allocated tiles are `lock_keys`'
    /// per-seed invention, so `rom_data::LOCK_TILES` does not name them, and a
    /// table built only from that list left the hammer refusing precisely the
    /// locks that carry a hint. Nothing else would have caught it — the
    /// plain-lock tests above pass on a vanilla ROM, which has none.
    #[test]
    fn the_hammer_breaks_allocated_locks_too() {
        let Ok(bytes) = std::fs::read("roms/Super Mario Bros. 3 (USA) (Rev 1).nes") else {
            eprintln!("SKIP: requires the ROM");
            return;
        };

        let build = |locks: crate::Tri, bridges: crate::Tri, hints: crate::HintMode| {
            let options = crate::Options {
                world_maze: true,
                hints,
                hammer_breaks_locks: locks,
                hammer_breaks_bridges: bridges,
                palettes: false,
                palette_themed: false,
                ..Default::default()
            };
            crate::randomize_rom_with_overworld_capture(&bytes, 5, &options, None)
                .expect("a maze seed must build")
                .0
        };
        let breakable = |rom: &crate::rom::Rom| {
            let n = rom.read_byte(FS_HAMMER_LOCKS + 4) as usize + 1; // the LDX # immediate
            rom.read_range(FS_HAMMER_TABLES, n).to_vec()
        };

        // Every hint mode, because they allocate different tiles and the hammer
        // has to know both. It knew only one family once already.
        for hints in [crate::HintMode::Full, crate::HintMode::Most, crate::HintMode::Partial] {
            let rom = build(crate::Tri::On, crate::Tri::Off, hints);
            let allocated = crate::randomize::overworld::lock_keys::allocated_pairs_on_rom(&rom);
            let water = |revealed: u8| revealed == rom_data::BRIDGE_TILE;
            assert!(
                !allocated.is_empty(),
                "{hints:?}: seed 5 has no allocated locks, so this proves nothing"
            );
            assert!(
                allocated.iter().any(|&(_, r)| water(r)),
                "{hints:?}: seed 5 has no allocated water gap, so the split below proves nothing"
            );

            // Locks on, bridges off: the path locks break, the water gaps do not.
            // Giving a bridge gap a digit must not move it onto the other switch.
            let table = breakable(&rom);
            for &(tile, revealed) in &allocated {
                assert_eq!(
                    table.contains(&tile),
                    !water(revealed),
                    "allocated {tile:#04X} -> {revealed:#04X}: breakable={}",
                    table.contains(&tile),
                );
            }

            // Both on: everything allocated breaks.
            let table = breakable(&build(crate::Tri::On, crate::Tri::On, hints));
            for &(tile, _) in &allocated {
                assert!(table.contains(&tile), "{tile:#04X} unbreakable with both switches on");
            }
        }
    }

    /// Bridges without locks must not shift the lock entries in — the tables are
    /// parallel arrays indexed together, so order is load-bearing.
    #[test]
    fn bridges_without_locks() {
        let (breakable, replace, tilefix) = tables(false, true);
        if breakable.is_empty() {
            return;
        }
        assert_eq!(breakable, vec![0x51, 0x52, 0x9D]);
        assert_eq!(replace, vec![0x45, 0x46, 0xB3]);
        assert_eq!(tilefix, vec![0x00, 0x01, 0x00]);
    }
}

#[cfg(test)]
mod asm_checks {
    //! Decode each assembled routine and check the structural properties no
    //! assembler was around to enforce. See [`crate::randomize::rom_data::asm`].
    use super::*;
    use crate::randomize::rom_data::asm;

    #[test]
    fn hammer_check_tile_is_well_formed() {
        // Representative tables: 6 entries, laid out the way
        // `hammer_breaks_tiles` lays them out (breakable, replace, tilefix,
        // one byte each), in FS_HAMMER_TABLES. The table operands point
        // outside the routine, which the origin check ignores.
        let tbl_base = prg_bank_file_to_cpu(26, FS_HAMMER_TABLES);
        asm::check(&hammer_check_tile(5, tbl_base, tbl_base + 6, tbl_base + 12))
            .allocation(FS_HAMMER_LOCKS)
            .origin(HAMMER_LOCKS_SUB_CPU)
            .assert_ok();
    }

    #[test]
    fn hammer_range_check_hook_is_well_formed() {
        // The 6 vanilla bytes the patch overwrites at CPU $A6C5. The `SEC`
        // before them and the `DEC $00` after are left in place, so the patch
        // is a fragment: its BCC targets $A6D2, outside the six bytes.
        asm::check(&range_check_patch())
            .fragment()
            .hook(&[0xE9, 0x51, 0xC9, 0x02, 0x90, 0x07], 0, &range_check_patch())
            .assert_ok();
    }

    #[test]
    fn hammer_replace_load_hook_is_well_formed() {
        // LDA $A6B1,X at CPU $A6D8, replaced by a 3-byte LDA $7EB6. The
        // load is not a routine either — execution continues into vanilla.
        asm::check(&[0xAD, 0xB6, 0x7E])
            .fragment()
            .hook(&[0xBD, 0xB1, 0xA6], 0, &[0xAD, 0xB6, 0x7E])
            .assert_ok();
    }
}
