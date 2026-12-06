//! Ends the warp whistle's gust when the player stands on a screen edge — the
//! vanilla bug that loops the tornado forever.
//!
//! `WWFX_WarpDoWind` (PRG011) moves the gust across the screen each frame and
//! asks two questions in turn: has it reached the player (hide their sprite),
//! and has it reached its target edge (240 travelling right, 0 travelling
//! left — switch worlds, next state). But the first answer skips the second:
//! on the hit frame it `JMP`s straight to the draw code at `PRG011_A3D9`.
//!
//! The map scrolls a whole screen at a time, so a stationary player's screen X
//! is just their column times 16. Standing in column 15 the gust comes from
//! the left, and its target, 240, is the player's own X; standing in column 0
//! it comes from the right and the target, 0, is again the player's X. The
//! gust "hits" the player on exactly the frame it should have stopped, steps
//! past, wraps through 255 to 0, and comes round to hit them again — forever.
//! Vanilla W7 has a fortress and levels in those columns; the randomizer's
//! canoe reaches them on any map.
//!
//! The fix retargets that `JMP` to `PRG011_A3BA`, the target check right after
//! it. On every frame where the player is not at the gust's target the check
//! fails and falls to `PRG011_A3D9` as before, so only the edge columns change.
//! Two bytes in place, no free space.

use crate::rom::Rom;

/// `JMP PRG011_A3D9` in `WWFX_WarpDoWind`, after the player is hit (CPU `$A3B7`).
const HIT_EXIT: usize = 0x163C7;
/// `PRG011_A3BA`: compare the gust's X against `Map_WW_TargetX`.
const TARGET_CHECK_CPU: u16 = 0xA3BA;
/// `JMP PRG011_A3BA`.
const HIT_EXIT_PATCH: [u8; 3] = [0x4C, TARGET_CHECK_CPU as u8, (TARGET_CHECK_CPU >> 8) as u8];

/// Let the warp-whistle gust end on a player standing at a screen edge.
pub(crate) fn fix_whistle_edge_loop(rom: &mut Rom) {
    rom.write_range(HIT_EXIT, &HIT_EXIT_PATCH);
}

#[cfg(test)]
mod asm_checks {
    use super::*;
    use crate::randomize::rom_data::asm;

    /// `JMP PRG011_A3D9`, the vanilla bytes at [`HIT_EXIT`].
    const HIT_EXIT_VANILLA: [u8; 3] = [0x4C, 0xD9, 0xA3];

    /// `PRG011_A3BA` in vanilla: `LDA <Map_WWOrHT_X ($88) / CMP
    /// Map_WW_TargetX,X ($A2F8) / BNE PRG011_A3D9`.
    const TARGET_CHECK: [u8; 7] = [0xA5, 0x88, 0xDD, 0xF8, 0xA2, 0xD0, 0x18];
    const TARGET_CHECK_FILE: usize = 0x163CA;

    /// The patched jump is a whole instruction over a whole instruction, and
    /// lands on the target check, which is itself well formed.
    #[test]
    fn hit_exit_jumps_to_the_target_check() {
        asm::check(&TARGET_CHECK)
            .origin(TARGET_CHECK_CPU)
            .fragment()
            .hook(&HIT_EXIT_VANILLA, 0, &HIT_EXIT_PATCH)
            .assert_ok();
    }

    /// Both sites still hold the bytes the patch assumes: the target check
    /// sits directly after the jump, and its miss branch goes where the jump
    /// went.
    #[test]
    fn vanilla_bytes_match() {
        let Ok(bytes) = std::fs::read("roms/Super Mario Bros. 3 (USA) (Rev 1).nes") else {
            return;
        };
        assert_eq!(bytes[HIT_EXIT..HIT_EXIT + 3], HIT_EXIT_VANILLA);
        assert_eq!(TARGET_CHECK_FILE, HIT_EXIT + 3);
        assert_eq!(bytes[TARGET_CHECK_FILE..TARGET_CHECK_FILE + 7], TARGET_CHECK);
        // BNE +$18 from the byte after it ($A3C1) lands on $A3D9.
        assert_eq!(0xA3C1 + TARGET_CHECK[6] as u16, 0xA3D9);
    }
}
