//! 3-9 as a Frog gate: a downward water current under the exit pipe.
//!
//! 3-9 ends underwater. Its only way to the card room is a pipe hanging from
//! the surface on screen 8, mouth down at columns 140-141, row 19 (`AD AE`),
//! entered by swimming up into it — the land route above ends in a wall. A
//! downward current at that mouth keeps adding to Mario's fall speed. An
//! ordinary swim stroke only subtracts from it, so the current wins; the
//! Frog's swim sets the speed outright each frame, so only the Frog gets in.
//! The Frog comes from the level's own Big [?] room, which the pipeline forces
//! to a Frog box under Power-up Gates (`after_the_map`), and that box is itself
//! gated by the Frog key.
//!
//! Only under Power-up Gates. 3-9 is a row in the gate table there, and every
//! gate entry is withheld from the decks unless the model pins it, so this
//! room reaches a map only as a gate with its key before it.
//!
//! The current takes the place of the early Cheep Cheep on screen 3
//! (`0x0C3B2`, x `$36`): that entry comes out, the current goes in, and
//! [`segment_writer`] re-sorts the list by X — the current lands last, every
//! entry after the Cheep moves up three bytes, and the stream keeps its size.
//! The Cheep beside the pipe stays. The current sits where vanilla puts every
//! downward current: on the mouth's row, at the pipe's left column (3-1, 3-5,
//! 7-2). Runs after the enemy pass, which may have swapped the early Cheep for
//! something else; the entry is found by its X, which the pass never changes.

use crate::randomize::levels::segment_writer::{self, SegmentEntry, SegmentSpec};
use crate::randomize::rom_data::enemy_ptr_to_file_offset;
use crate::randomize::rom_data::level_index::read_objects;
use crate::rom::Rom;

/// 3-9's main area objects pointer (file offset `0x0C39F`), also its Big [?]
/// host key — edited in place, so the key still matches.
const OBJECTS_PTR: u16 = 0xC38F;
const TILESET: u8 = 1;

/// The early Cheep Cheep (`0x0C3B2`, x `$36`, screen 3): the entry the current
/// replaces.
const EARLY_CHEEP_X: u8 = 0x36;

/// `OBJ_WATERCURRENTDOWNARD` at the exit pipe's mouth: column 140, row 19.
const CURRENT: SegmentEntry = SegmentEntry { obj_id: 0x66, x: 0x8C, y: 0x13 };

pub(crate) fn apply(rom: &mut Rom) {
    rom.push_tag("frog_gate");
    let mut entries: Vec<SegmentEntry> = read_objects(rom, OBJECTS_PTR, TILESET)
        .expect("frog_gate: 3-9 has an object list")
        .iter()
        .map(|o| SegmentEntry { obj_id: o.id, x: o.x, y: o.y })
        .collect();
    let early = entries
        .iter()
        .position(|e| e.x == EARLY_CHEEP_X)
        .expect("frog_gate: 3-9's early Cheep Cheep");
    entries.remove(early);
    entries.push(CURRENT);

    segment_writer::write_segment(
        rom,
        &SegmentSpec {
            file_offset: enemy_ptr_to_file_offset(OBJECTS_PTR),
            original_count: entries.len(),
            entries: &entries,
            label: Some("3-9 main area"),
        },
    )
    .expect("frog_gate: segment write failed");
    rom.pop_tag();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vanilla() -> Option<Rom> {
        let bytes = std::fs::read("roms/Super Mario Bros. 3 (USA) (Rev 1).nes").ok()?;
        Rom::from_bytes_lax(&bytes, true).ok()
    }

    /// The early Cheep is gone, the current is last, every other entry is
    /// kept in order, the pipe's Cheep among them, and the stream ends where
    /// it did.
    #[test]
    fn the_early_cheep_becomes_the_current() {
        let Some(mut rom) = vanilla() else {
            eprintln!("SKIP: requires the ROM");
            return;
        };
        let before = read_objects(&rom, OBJECTS_PTR, TILESET).unwrap();
        assert_eq!(before.iter().find(|o| o.x == EARLY_CHEEP_X).unwrap().offset, 0x0C3B2);
        apply(&mut rom);
        let after = read_objects(&rom, OBJECTS_PTR, TILESET).unwrap();

        let key = |o: &crate::randomize::rom_data::level_index::Object| (o.id, o.x, o.y);
        let mut want: Vec<_> = before.iter().filter(|o| o.x != EARLY_CHEEP_X).map(key).collect();
        want.push((CURRENT.obj_id, CURRENT.x, CURRENT.y));
        assert_eq!(after.iter().map(key).collect::<Vec<_>>(), want);
        assert_eq!(after.last().unwrap().offset, before.last().unwrap().offset, "same size");
        assert!(after.iter().any(|o| (o.id, o.x) == (0x77, 0x8A)), "the pipe's Cheep stays");
    }
}
