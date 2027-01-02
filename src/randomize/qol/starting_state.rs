//! Starting lives and inventory.

use crate::randomize::rom_data::FS_STARTING_ITEMS;
use crate::rom::Rom;

/// Starting lives value byte (LDA #imm operand).
/// Both Mario and Luigi are initialized from this single byte.
const STARTING_LIVES_OFFSET: usize = 0x308E1;

/// Base of the 8-byte lives init code: LDA #lives; STA $0736; STA $0737.
const LIVES_INIT_BASE: usize = 0x308E0;

/// Set starting lives for both Mario and Luigi (0–99). The count is extra
/// lives: Game Over comes when a death takes it below zero, so 0 is one try.
pub(crate) fn set_starting_lives(rom: &mut Rom, lives: u8) {
    let clamped = lives.min(99);
    rom.write_byte(STARTING_LIVES_OFFSET, clamped);
}

/// Write starting items into Mario's inventory via a trampoline in PRG031.
///
/// Replaces the 8-byte lives init at 0x308E0 with `JSR $E250`
/// (FS_STARTING_ITEMS) into a routine that sets lives, does the intro skip,
/// queues the seeded menu music, AND writes up to 3 items to inventory
/// (`Inventory_Items`, `$7D80+`).
///
/// `first_slot` is where those items start. It is 0 normally and **1 in the
/// world maze**, which claims slot 0 for its permanent whistle in
/// [`completion_bits`](crate::randomize::maze::completion_bits)' new-game init.
/// The inventory is a compacted list — the engine's own panel refuses to open
/// for use at all when slot 0 is empty, and using an item memmoves the tail
/// down over it — so the two writers must be contiguous from slot 0, never
/// leave a hole, and the whistle is the one that has to be at the bottom
/// because it is the one the player may hold alone.
///
/// Must run AFTER title_screen: both patch the lives-init region, and this
/// JSR overwrites title_screen's intro-skip hook at 0x308E5. The trampoline
/// replays the identical intro-skip + menu-music bytes (shared
/// `title_screen::intro_skip_music_bytes`), so behavior is preserved;
/// title_screen's FS_INTRO_SKIP routine is left in ROM unreferenced.
pub(crate) fn write_starting_items(
    rom: &mut Rom,
    seed: u64,
    lives: u8,
    items: &[u8],
    first_slot: u8,
) {
    rom.write_range(FS_STARTING_ITEMS, &starting_items_routine(seed, lives, items, first_slot));
    // Patch lives init: JSR $E250 + NOP×5 (overwrites the title_screen
    // intro-skip hook at 0x308E5 — see the doc comment above).
    rom.write_range(LIVES_INIT_BASE, &lives_init_hook());
}

/// The trampoline body written to `FS_STARTING_ITEMS`: lives init + intro
/// skip + menu music + item writes + RTS. Shared with the `asm_checks` below,
/// so the check decodes exactly the bytes the patch writes.
fn starting_items_routine(seed: u64, lives: u8, items: &[u8], first_slot: u8) -> Vec<u8> {
    let lives = lives.min(99);
    // Build trampoline: lives init + intro skip + menu music + item writes + RTS
    let mut buf = Vec::with_capacity(33);
    #[rustfmt::skip]
    buf.extend_from_slice(&[
        0xA9, lives,         // LDA #lives
        0x8D, 0x36, 0x07,    // STA $0736
        0x8D, 0x37, 0x07,    // STA $0737
    ]);
    buf.extend_from_slice(&crate::randomize::cosmetic::title_screen::intro_skip_music_bytes(seed));
    for (i, &item) in items.iter().take(3).enumerate() {
        let slot = first_slot + i as u8;
        #[rustfmt::skip]
        buf.extend_from_slice(&[
            0xA9, item,                      // LDA #item
            0x8D, (0x80 + slot), 0x7D,       // STA $7D80+slot
        ]);
    }
    buf.push(0x60); // RTS
    buf
}

/// The 8-byte hook over the vanilla lives init at `LIVES_INIT_BASE`:
/// `JSR $E250` (FS_STARTING_ITEMS) + NOP×5, displacing the whole of
/// `LDA #4 / STA $0736 / STA $0737` and leaving the `LDA #$FF` the JSR
/// returns to untouched.
#[rustfmt::skip]
fn lives_init_hook() -> [u8; 8] {
    let cpu = crate::randomize::rom_data::prg031_file_to_cpu(FS_STARTING_ITEMS); // $E250
    [
        0x20, cpu as u8, (cpu >> 8) as u8,   // JSR $E250
        0xEA, 0xEA, 0xEA, 0xEA, 0xEA,       // NOP ×5
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::randomize::qol::test_support::make_test_rom;

    #[test]
    fn test_starting_lives() {
        let mut rom = make_test_rom();
        assert_eq!(rom.read_byte(STARTING_LIVES_OFFSET), 0x04);
        set_starting_lives(&mut rom, 99);
        assert_eq!(rom.read_byte(STARTING_LIVES_OFFSET), 99);
    }

    #[test]
    fn test_starting_lives_clamped() {
        let mut rom = make_test_rom();
        set_starting_lives(&mut rom, 255);
        assert_eq!(rom.read_byte(STARTING_LIVES_OFFSET), 99);
        set_starting_lives(&mut rom, 0);
        assert_eq!(rom.read_byte(STARTING_LIVES_OFFSET), 0);
    }
}

#[cfg(test)]
mod asm_checks {
    //! Decode each assembled routine and check the structural properties no
    //! assembler was around to enforce. See [`crate::randomize::rom_data::asm`].
    use super::*;
    use crate::randomize::rom_data::asm;
    use crate::randomize::rom_data::prg031_file_to_cpu;

    /// Vanilla's lives init at 0x308E0: `LDA #4 / STA $0736 / STA $0737`,
    /// then the `LDA #$FF` the JSR returns to. A copy of title_screen's,
    /// which its ROM-gated `the_lives_init_is_where_the_hook_assumes` pins
    /// against the real ROM; inlined here so the check runs in CI, which has
    /// no ROM.
    const VANILLA_LIVES_INIT: [u8; 10] =
        [0xA9, 0x04, 0x8D, 0x36, 0x07, 0x8D, 0x37, 0x07, 0xA9, 0xFF];

    #[test]
    fn starting_items_routine_is_well_formed() {
        // first_slot 1 is the world-maze shape: slot 0 is the permanent
        // whistle, so the items start one slot up. With .origin set, the
        // hook's JSR must target the trampoline's own origin — the
        // relocation guard for the FS_STARTING_ITEMS reservation.
        asm::check(&starting_items_routine(0x1234, 4, &[0x04, 0x05, 0x02], 1))
            .allocation(FS_STARTING_ITEMS)
            .origin(prg031_file_to_cpu(FS_STARTING_ITEMS))
            // STA $DE (Title_State) comes from intro_skip_music_bytes; it is
            // engine state, not a temp the NMI would clobber.
            .zero_page(0x02, &[0xDE])
            .hook(&VANILLA_LIVES_INIT, 0, &lives_init_hook())
            .assert_ok();
    }
}
