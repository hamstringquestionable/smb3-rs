//! Ends the Tanooki statue when a suit is collected — the vanilla "gray Hammer
//! Mario" softlock (themushroomkingdom.net bug #73).
//!
//! The statue is a countdown in `Player_Statue`, and the only code that runs it
//! down is `Player_TanookiStatue` (PRG008), which only the Tanooki suit's
//! movement routines call. So the statue must be cleared by whatever takes the
//! Tanooki suit away. The Fire Flower's pickup does (`ObjHit_FireFlower`), and
//! so does the Super Leaf's (`PRG001_AC52`), but the suit half of
//! `ObjHit_StarOrSuit` — Tanooki, Frog, Hammer, and the Shell Suit's grant —
//! does not. A statue that collects a Frog or Hammer Suit keeps the counter
//! forever: gray (`Level_SetPlayerPUpPal` picks the statue palette while it is
//! set) and unable to enter pipes (`Player_DoSpecialTiles` skips them), which
//! strands the player in 7-8's Big `?` room.
//!
//! Every suit path leaves through one `JMP PUp_GeneralCollect` at `$A837`. The
//! leaf's tail at `$AC52` is `LDA #$00 / STA Player_Statue / JMP
//! PUp_GeneralCollect`, so pointing that jump at it clears the statue and
//! otherwise finishes the pickup exactly as before: the queued suit is set
//! before the jump and nothing on the way touches it. Three bytes in place, no
//! free space.
//!
//! The one change outside the bug: a Tanooki statue that takes a second
//! Tanooki Suit now ends the statue at once, as the leaf and flower already do.

use crate::rom::Rom;

/// `PRG001_A837`: the `JMP PUp_GeneralCollect` every suit pickup ends on.
const SUIT_EXIT: usize = 0x02847;
/// `PRG001_AC52`, the Super Leaf's tail: clear the statue, then collect.
const LEAF_TAIL_CPU: u16 = 0xAC52;
/// `JMP PRG001_AC52`.
const SUIT_EXIT_PATCH: [u8; 3] = [0x4C, LEAF_TAIL_CPU as u8, (LEAF_TAIL_CPU >> 8) as u8];

/// Make collecting a suit end the Tanooki statue.
pub(crate) fn fix_statue_suit_softlock(rom: &mut Rom) {
    rom.write_range(SUIT_EXIT, &SUIT_EXIT_PATCH);
}

#[cfg(test)]
mod asm_checks {
    use super::*;
    use crate::randomize::rom_data::asm;

    /// `JMP PUp_GeneralCollect` (`$A8B0`), the vanilla bytes at [`SUIT_EXIT`].
    const SUIT_EXIT_VANILLA: [u8; 3] = [0x4C, 0xB0, 0xA8];

    /// `PRG001_AC52` in vanilla: `LDA #$00 / STA Player_Statue ($057A) / JMP
    /// PUp_GeneralCollect`.
    const LEAF_TAIL: [u8; 8] = [0xA9, 0x00, 0x8D, 0x7A, 0x05, 0x4C, 0xB0, 0xA8];
    const LEAF_TAIL_FILE: usize = 0x02C62;

    #[test]
    fn suit_exit_jumps_to_the_leaf_tail() {
        asm::check(&LEAF_TAIL)
            .origin(LEAF_TAIL_CPU)
            .hook(&SUIT_EXIT_VANILLA, 0, &SUIT_EXIT_PATCH)
            .assert_ok();
    }

    /// Both sites still hold the bytes the patch assumes, and the tail jumps
    /// on to the same place the suit exit did.
    #[test]
    fn vanilla_bytes_match() {
        let Ok(bytes) = std::fs::read("roms/Super Mario Bros. 3 (USA) (Rev 1).nes") else {
            return;
        };
        assert_eq!(bytes[SUIT_EXIT..SUIT_EXIT + 3], SUIT_EXIT_VANILLA);
        assert_eq!(bytes[LEAF_TAIL_FILE..LEAF_TAIL_FILE + 8], LEAF_TAIL);
        assert_eq!(LEAF_TAIL[5..], SUIT_EXIT_VANILLA);
    }
}
