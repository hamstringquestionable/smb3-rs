//! Flag-key encode/decode: the shareable base32 string that round-trips an
//! `Options` set (Crockford alphabet, versioned).
//!
//! # Format (v29)
//!
//! ```text
//! byte 0   version
//! byte 1   checksum over byte 0 and the payload as transmitted
//! byte 2+  payload — a bitfield, trailing zero bytes stripped
//! ```
//!
//! Three properties fall out of that shape, and each one is load-bearing:
//!
//! - **Bit collisions are unrepresentable.** The payload is a
//!   [`modular_bitfield`] struct, so bit positions are assigned by declaration
//!   order rather than written out by hand. Two options cannot land on the same
//!   bit, which is a class of bug this format used to catch one incident at a
//!   time.
//! - **Adding an option does not break existing keys.** The payload has spare
//!   capacity ([`FLAG_PAYLOAD_BYTES`]); a new option spends reserve bits, an
//!   older key decodes them as zero, and zero is "off" for every bool and the
//!   default for every enum here. So an addition needs **no version bump** —
//!   only *repurposing* an allocated bit does.
//! - **Mistyped keys are rejected instead of silently decoding to a different
//!   ruleset.** Before the checksum, ~90% of single-character typos produced a
//!   valid key for different settings with nothing on screen to say so.
//!
//! The version and checksum sit in a fixed two-byte envelope at the front on
//! purpose: both stay readable without knowing the payload layout, so a future
//! format can still be classified as "older"/"newer" rather than "garbage".

use super::*;
use modular_bitfield::prelude::*;

pub(super) const FLAG_KEY_VERSION: u8 = 29;

const FLAG_KEY_PREFIX: &str = "SMB3R-";

/// Salt mixed into the seed to derive the substream that resolves `Maybe`
/// flags. Keeping it on a separate stream means turning a flag to `Maybe`
/// never perturbs the main randomization RNG, so a seed with no `Maybe`
/// flags produces byte-identical output to before this feature existed.
pub(super) const MAYBE_SALT: u64 = 0x4D41_5942_455F_5631; // "MAYBE_V1"

/// Salt for the substream that rolls chest, Toad House, Hammer Bro and letter
/// items.
///
/// Those rolls used to draw from the main stream late in the run. They were
/// moved ahead of `overworld::pickup`, which reads the Hammer Bro reward table
/// out of the ROM to build the pool the builder reattaches — so the rewards
/// the builder distributes are now the randomized ones, decided once instead
/// of rolled, stamped and rolled again. A substream is what makes that move
/// cost nothing: the main stream never sees these draws, so the overworld is
/// byte-identical either way.
pub(super) const ITEM_SALT: u64 = 0x4954_454D_535F_5631; // "ITEMS_V1"

/// Bytes of payload the format can address, past the two-byte envelope.
///
/// 99 bits are spent today, leaving 141 in reserve — years of headroom at the
/// rate this project has actually added options (the layout was bumped six
/// times in the 38 days to 2026-08-06). It is deliberately generous rather than
/// "one more byte than we need": running out of reserve is the one thing that
/// forces a breaking version bump, and unused capacity is free. Trailing zero
/// bytes never leave the encoder, so raising this number does not lengthen a
/// single key.
///
/// Must match the `bytes` argument on `FlagBits` — the compiler enforces it,
/// since `from_bytes` takes the generated array type.
const FLAG_PAYLOAD_BYTES: usize = 30;

/// Version byte + checksum byte.
const ENVELOPE_BYTES: usize = 2;

/// Every pre-v29 key was exactly this many bytes: a version byte and 12 bytes
/// of hand-packed flags, with no checksum anywhere.
const LEGACY_KEY_BYTES: usize = 13;

/// Last format version that used the pre-v29 fixed-width layout. Nothing past
/// this will ever be added, which is what keeps [`legacy_version_of`] exact.
const LAST_LEGACY_VERSION: u8 = 28;

/// Crockford Base-32 alphabet (excludes I, L, O, U to avoid ambiguity).
pub(super) const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// Encode a byte slice into a Crockford Base-32 string.
/// Pads the final group with zero bits as needed.
pub(super) fn base32_encode(data: &[u8]) -> String {
    let bit_len = data.len() * 8;
    let out_len = bit_len.div_ceil(5);
    let mut result = String::with_capacity(out_len);
    let mut buf: u64 = 0;
    let mut bits: u32 = 0;
    for &byte in data {
        buf = (buf << 8) | byte as u64;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            result.push(CROCKFORD[((buf >> bits) & 0x1F) as usize] as char);
        }
    }
    if bits > 0 {
        result.push(CROCKFORD[((buf << (5 - bits)) & 0x1F) as usize] as char);
    }
    result
}

/// Decode a Crockford Base-32 string back into bytes.
/// Accepts mixed case; normalizes I→1, L→1, O→0 per Crockford spec.
///
/// Length is not fixed — a key carries only as many payload bytes as it needs
/// — but it is not free either: N bytes always encode to exactly `ceil(N*8/5)`
/// characters, and anything else is rejected. That catches a character appended
/// to or lost from the tail, which the checksum on its own can miss, since those
/// spare bits are padding that never reaches a byte.
pub(super) fn base32_decode(s: &str) -> Result<Vec<u8>, String> {
    let mut buf: u64 = 0;
    let mut bits: u32 = 0;
    let mut result = Vec::new();
    let mut chars = 0usize;
    for ch in s.chars() {
        chars += 1;
        let val = match ch.to_ascii_uppercase() {
            '0' | 'O' => 0,
            '1' | 'I' | 'L' => 1,
            '2' => 2,
            '3' => 3,
            '4' => 4,
            '5' => 5,
            '6' => 6,
            '7' => 7,
            '8' => 8,
            '9' => 9,
            'A' => 10,
            'B' => 11,
            'C' => 12,
            'D' => 13,
            'E' => 14,
            'F' => 15,
            'G' => 16,
            'H' => 17,
            'J' => 18,
            'K' => 19,
            'M' => 20,
            'N' => 21,
            'P' => 22,
            'Q' => 23,
            'R' => 24,
            'S' => 25,
            'T' => 26,
            'V' => 27,
            'W' => 28,
            'X' => 29,
            'Y' => 30,
            'Z' => 31,
            c => return Err(format!("Invalid character in flag key: '{c}'")),
        };
        buf = (buf << 5) | val as u64;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            result.push((buf >> bits) as u8);
        }
    }
    if chars != (result.len() * 8).div_ceil(5) {
        return Err(format!("Flag key is the wrong length ({chars} characters)"));
    }
    Ok(result)
}

/// CRC-8 (polynomial `0x07`, init 0) over the version byte and the payload as
/// transmitted.
///
/// **Position-weighted on purpose.** A plain sum — or worse, an XOR — is blind
/// to transposed bytes, so swapping two characters of a pasted key would sail
/// through. A CRC catches every single-byte error, every transposition, and
/// burst errors, for one byte of key.
///
/// This function is part of the wire format and must not change: a build reads
/// the envelope of a key from *any* version before it knows whether it can
/// decode the payload, which is what lets a mistyped key ("invalid") be told
/// apart from a key built by a different release ("older"/"newer").
pub(super) fn checksum(version: u8, payload: &[u8]) -> u8 {
    let mut crc: u8 = 0;
    for &byte in std::iter::once(&version).chain(payload) {
        crc ^= byte;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 { (crc << 1) ^ 0x07 } else { crc << 1 };
        }
    }
    crc
}

/// Trim surrounding whitespace and strip the "SMB3R-" prefix
/// case-insensitively if present. Compares as bytes so a non-ASCII key can't
/// panic on a char-boundary slice.
///
/// Shared by `from_flag_key` and `flag_key_version_of` so the two always see
/// the same string — otherwise a key one accepts and the other rejects would be
/// classified with the wrong reason.
fn strip_flag_key_prefix(key: &str) -> &str {
    let key = key.trim();
    let prefix_len = FLAG_KEY_PREFIX.len();
    if key.len() >= prefix_len
        && key.as_bytes()[..prefix_len].eq_ignore_ascii_case(FLAG_KEY_PREFIX.as_bytes())
    {
        &key[prefix_len..]
    } else {
        key
    }
}

/// Decode a prefix-stripped key into its raw bytes, rejecting anything that
/// fails the envelope check. On success `bytes[0]` is the version and
/// `bytes[ENVELOPE_BYTES..]` is the payload as transmitted.
fn decode_envelope(stripped: &str) -> Result<Vec<u8>, String> {
    let bytes = base32_decode(stripped)?;
    if bytes.len() < ENVELOPE_BYTES {
        return Err("Flag key is too short".to_string());
    }
    if bytes[1] != checksum(bytes[0], &bytes[ENVELOPE_BYTES..]) {
        return Err("Flag key failed its checksum — it looks mistyped or truncated".to_string());
    }
    Ok(bytes)
}

/// The flag-key format version this build reads.
pub fn current_flag_key_version() -> u8 {
    FLAG_KEY_VERSION
}

/// The format version a key claims, read without interpreting the rest of it.
///
/// Lets a caller tell "this key is from an older/newer build" apart from "this
/// isn't a flag key at all" — two failures that need different things from the
/// user.
///
/// The checksum is what makes that split honest: a key only gets as far as
/// reporting a version if its bytes are intact, so a typo is reported as a bad
/// key rather than sending the user hunting for a build that never existed.
pub fn flag_key_version_of(key: &str) -> Result<u8, String> {
    let stripped = strip_flag_key_prefix(key);
    match decode_envelope(stripped) {
        Ok(bytes) => Ok(bytes[0]),
        Err(e) => legacy_version_of(stripped).ok_or(e),
    }
}

/// Read the version off a pre-v29 key.
///
/// Those keys carry no checksum, so [`decode_envelope`] rejects every one of
/// them as damaged. Without this fallback, everyone still holding a v26 or v28
/// key — which is everyone, the day v29 ships — would be told their key is
/// mistyped and sent hunting for a typo that isn't there, instead of "this is
/// from an older version".
///
/// Exact rather than heuristic, and permanently bounded: the old layout was
/// always 13 bytes with the version in byte 0, and no version past 28 ever used
/// it. A v29+ key can also be 13 bytes, but its version byte is 29 or higher, so
/// the two can't be confused.
fn legacy_version_of(stripped: &str) -> Option<u8> {
    let bytes = base32_decode(stripped).ok()?;
    // `first()` rather than `bytes[0]`: an empty key decodes to no bytes, and
    // `then_some` would evaluate the index either way.
    let version = *bytes.first()?;
    let is_legacy = bytes.len() == LEGACY_KEY_BYTES && (1..=LAST_LEGACY_VERSION).contains(&version);
    is_legacy.then_some(version)
}

/// The message for a key whose format this build doesn't read.
fn unsupported_version(version: u8) -> String {
    format!("Unsupported flag key version {version} (expected {FLAG_KEY_VERSION})")
}

/// `Options` fields deliberately absent from the flag key, with the reason.
///
/// This is the *only* hand-maintained part of the mapping: everything else is
/// forced by the destructure in [`Options::to_flag_bits`], which names every
/// field and so fails to compile when `Options` grows one. Adding a name here
/// is a conscious decision, not an oversight.
pub(super) const NOT_ENCODED: &[&str] = &[
    "palettes",            // cosmetic; uses OS randomness, not seed-derived
    "palette_themed",      // cosmetic
    "player_color",        // cosmetic
    "remove_flashing",     // cosmetic/accessibility; static patch, no RNG
    "king_quotes",         // cosmetic flavor text; draws its RNG either way
    "fireball_hearts",     // cosmetic; static patch, no RNG
    "level_music",         // cosmetic; its own RNG substream
    "skip_rom_validation", // operational (CLI/WASM input handling), not randomization
    "generated_worlds",    // testrom's per-world switch; keys carry `generated_overworld`
];

/// The `Options` field names this build encodes into the flag key.
///
/// Derived — the serde field set minus [`NOT_ENCODED`] — so the web app's
/// `inFlagKey` markings can be checked against what Rust actually persists
/// instead of being documentation nobody verifies.
pub fn flag_key_fields() -> Vec<String> {
    let value = serde_json::to_value(Options::default()).expect("Options is always serializable");
    value
        .as_object()
        .expect("Options serializes to an object")
        .keys()
        .filter(|name| !NOT_ENCODED.contains(&name.as_str()))
        .cloned()
        .collect()
}

/// Wraps the generated bitfield so the whole macro expansion can be exempted
/// from `dead_code` in one place.
///
/// Reason: the macro emits a getter, a checked getter, a setter, a checked
/// setter and a builder method per field, in an `impl` block of its own. Decode
/// uses the checked getters and encode uses the builders; the rest are
/// unreachable by construction. The attribute has to sit on a module because it
/// doesn't survive onto the generated `impl` from the struct.
///
/// `unreachable_pub` is allowed for the same reason: the macro gives its
/// generated items `pub` visibility regardless of where the struct lives.
mod payload {
    #![allow(dead_code, unreachable_pub)]
    use super::*;

    /// The flag-key payload.
    ///
    /// **Declaration order is the wire format.** Fields are packed from bit 0
    /// of byte 0 upward in the order written here, so:
    ///
    /// - New options are **appended** immediately before the reserve. Never
    ///   reorder, never resize an existing field, never insert in the middle —
    ///   any of those silently repurposes bits that keys in circulation are
    ///   using, which is the one change that forces a version bump.
    /// - Removing an option leaves its bits behind as a named `_dead_*` hole
    ///   rather than closing the gap, for the same reason.
    #[bitfield(bytes = 30)]
    #[derive(Debug, Clone, Copy)]
    pub(super) struct FlagBits {
        // --- Bools (32) ---
        pub(super) powerups: bool,
        pub(super) world_order: bool,
        pub(super) big_q_blocks: bool,
        pub(super) chest_items: bool,
        pub(super) remove_whistles: bool,
        pub(super) shuffle_airships: bool,
        pub(super) shuffle_hammer_bros: bool,
        pub(super) shuffle_spade_games: bool,
        pub(super) shuffle_toad_houses: bool,
        pub(super) hands_levels: bool,
        pub(super) disable_autoscroll: bool,
        pub(super) include_beta_stages: bool,
        pub(super) swap_start_airship: bool,
        pub(super) limit_bro_movement: bool,
        pub(super) remove_n_cards: bool,
        pub(super) card_speed_clear: bool,
        pub(super) skip_wand_cutscene: bool,
        pub(super) adjust_boss_hitboxes: bool,
        pub(super) koopaling_hits: bool,
        pub(super) boomboom_hits: bool,
        pub(super) hammer_vulnerable_koopalings: bool,
        pub(super) random_koopalings: bool,
        pub(super) early_sun: bool,
        /// `DamageSystem::Japanese`. Damage was a bool before it was a
        /// three-way choice; the bit keeps its name and place so every key
        /// minted with it still decodes to Japanese. `one_hit_ko` below is
        /// the third value.
        pub(super) japanese_damage: bool,
        pub(super) infinite_mushroom_houses: bool,
        pub(super) fast_mushroom_house: bool,
        pub(super) faster_tail_speed: bool,
        pub(super) faster_frog: bool,
        pub(super) no_game_over_penalty: bool,
        pub(super) poison_mushrooms: bool,
        pub(super) modern_powerups: bool,
        pub(super) anchor_visuals: bool,

        // --- Player-hidden tri-state flags (2 bits each) ---
        // One field each now. The old layout split these into a value bit and a
        // "maybe" bit in a different byte, purely because no byte had two free
        // bits left.
        pub(super) hammer_breaks_locks: Tri,
        pub(super) hammer_breaks_bridges: Tri,
        pub(super) more_hammer_rocks: Tri,
        pub(super) eights_are_wild: Tri,
        pub(super) troll_pipes: Tri,
        pub(super) antechamber_shuffle: Tri,

        // --- Per-class enemy modes (2 bits each) ---
        pub(super) ground: EnemyMode,
        pub(super) shell: EnemyMode,
        pub(super) flying: EnemyMode,
        pub(super) piranhas: EnemyMode,
        pub(super) ghosts: EnemyMode,
        pub(super) thwomps: EnemyMode,
        pub(super) rotodiscs: EnemyMode,
        pub(super) cannons: EnemyMode,
        pub(super) water: EnemyMode,
        pub(super) bros: EnemyMode,
        pub(super) hb_encounters: EnemyMode,

        // --- Mode enums (2 bits each) ---
        /// Suit Blocks: 0 off, 1 on, 2 wild. Two bits because they were Random
        /// Fire Flower's Off/On/Wild, which Suit Blocks replaced, so a key
        /// minted with Random Fire Flower still asks for the matching mode
        /// (3 was never written and decodes as on).
        pub(super) suit_blocks: B2,
        pub(super) piranha_shuffle: PiranhaMode,

        // --- Wild-injection chaser set: one bit each, in WildChaser::ALL order ---
        pub(super) wild_sun: bool,
        pub(super) wild_lakitu: bool,
        pub(super) wild_bass: bool,

        // --- Numbers ---
        /// Index into [`STARTING_LIVES_VALUES`].
        pub(super) starting_lives: B2,
        /// 0–7, every pattern a real value.
        ///
        /// **0 used to be dead and decode to the default of 7.** It became the
        /// "start in Dark Land" count, which is the one kind of change the
        /// reserve-bit scheme does not cover for free — but it needs no version
        /// bump either, because no key in circulation carries it: the encoder
        /// clamped to 1–7 from the day the field existed. The only skew is a
        /// *newer* key read by an older build, which decodes 0 to 7 and plays
        /// seven worlds. An appended "start in Dark Land" bool would have had
        /// the identical failure there (an older build reads the bit as zero),
        /// so it would have bought nothing for an extra bit.
        pub(super) world_count: B3,
        /// Item IDs directly (0 = empty slot), including the `ITEM_RANDOM*`
        /// sentinels — 5 bits covers all of them, where the old layout needed a
        /// nibble plus a separate 2-bit mode.
        pub(super) starting_item_0: B5,
        pub(super) starting_item_1: B5,
        pub(super) starting_item_2: B5,

        // --- Appended after v29 shipped; older keys read these as zero/off ---
        pub(super) lakitu_stays_down: bool,
        /// Big [?] bonus-room shuffle. It shipped always-on for one beta cycle,
        /// so keys minted in that window carry a zero here and now decode to the
        /// vanilla rooms — deliberate, and the reason this is a plain appended
        /// bit rather than an inverted one.
        pub(super) shuffle_big_q_rooms: bool,
        /// Hazard-introduction limit. Zero is `Off`, so an older key decodes
        /// to the unrestricted picks it was minted with.
        pub(super) limit_hazards: HazardLimit,
        /// Friendlier Levels: hold the harshest levels out of the shuffle pool.
        pub(super) friendlier_levels: bool,
        /// Bro encounters run on a 10-second clock.
        pub(super) bro_battle_timer: bool,
        /// How many times one level may appear on the map. Zero is `Off`, so an
        /// older key decodes to the once-each deal it was minted with.
        pub(super) deja_vu: DejaVuMode,
        /// Deja Vu counts fortresses too. Written verbatim rather than zeroed
        /// when `deja_vu` is off, which is the opposite of what `maze_wands`
        /// does below — that field was normalized to keep an *existing* key
        /// string from moving, and this one is new and false by default, so it
        /// costs nothing either way. Verbatim wins on the tie: it keeps the
        /// bool exhaustiveness guard (`flag_key_encodes_every_bool_option`)
        /// honest, and it round-trips a pill the sender had lit. The writer,
        /// not the key, is what ignores it with the mode off.
        pub(super) deja_vu_forts: bool,
        /// World maze: the eight maps become one Metroidvania.
        pub(super) world_maze: bool,
        /// Wands the maze's castle demands, 0-7 — and **only written when
        /// `world_maze` is on**, so a key from a seed that never touches the
        /// mode is byte-for-byte what it was before this field existed. Zero is
        /// a real value with the maze on (a pure maze, no gate).
        /// How much the maze's map says about which fortress opens which lock.
        /// **Only written when `world_maze` is on**, like `maze_wands` above, so
        /// a key from a seed that never touches the mode is byte-for-byte what
        /// it was before this field existed.
        ///
        /// `Partial` (some) is the zero discriminant on purpose — see [`HintMode`]. A key
        /// minted before this option decodes to the hints it was minted with
        /// rather than to silence.
        pub(super) hints: HintMode,
        pub(super) maze_wands: B3,
        /// Item gates: a way forward shut until its key is found, which today
        /// means boats offshore behind the Anchor. One bit for the class, so the
        /// next gate kind costs none. Written
        /// verbatim rather than zeroed with the maze off, the way `deja_vu_forts`
        /// is — the field is new and false by default, so either choice leaves
        /// every key in circulation byte-for-byte what it was, and verbatim keeps
        /// the bool exhaustiveness guard honest. `randomize_inner` is what
        /// ignores it outside the mode.
        pub(super) item_gates: bool,
        /// Mariomon: no 1-Ups anywhere, and a Game Over ends the run. Appended
        /// and false by default, so every key in circulation is byte-for-byte
        /// what it was.
        pub(super) mariomon: bool,
        /// Water enemies stompable on dry land. Appended and false by default.
        pub(super) water_stomp: bool,
        /// Generated Overworld. Appended and false by default.
        pub(super) generated_overworld: bool,
        /// Uncapped maze pad jumps. Appended and false by default.
        pub(super) uncapped_pad_jumps: bool,
        /// Wandom: the maze rolls K and hides it behind the pyramid level.
        /// Appended and false by default. **Only written when `world_maze` is
        /// on**, like `maze_wands` beside it, whose value it replaces: a Wandom
        /// key writes `maze_wands` as 0 and this bit set, and decodes back to
        /// [`MAZE_WANDS_WANDOM`].
        pub(super) maze_wandom: bool,
        /// Hidden world numbers. Appended and false by default. Encoded as set,
        /// like `item_gates`; the maze is the only reader.
        pub(super) hidden_worlds: bool,
        /// Wandom's high end, **XOR its default 6**, so every Wandom key minted
        /// before the range existed (these bits zero) still decodes to 6. The
        /// low end rides in `maze_wands`, which a Wandom key leaves free, XOR 2
        /// for the same reason. Both zero unless Wandom is on.
        pub(super) maze_wandom_max: B3,
        /// `DamageSystem::OneHitKo`. Appended and false by default; encoded
        /// with `japanese_damage` clear, and wins if a hand-made key sets both.
        pub(super) one_hit_ko: bool,
        /// Random Power Up locations. Appended and false by default.
        pub(super) powerup_locations: bool,
        /// Boom-Boom Room. Appended and false by default.
        pub(super) boom_boom_room: bool,
        /// Faster arrow lifts, **inverted**: set means the lifts keep their
        /// vanilla speed. The speedup shipped always-on in 3.2.0, so every
        /// key in circulation (this bit zero) must decode to fast lifts.
        pub(super) slow_arrow_lifts: bool,
        /// Tricky Spots. Appended and false by default.
        pub(super) tricky_spots: bool,
        /// Special Suits, one bit per suit: bit 0 the Shell Suit, the other
        /// three held for the suits to come. Appended and zero by default.
        /// Written verbatim, like `item_gates`: the pipeline is what ignores it
        /// when neither Wild Suit Blocks nor Big ? Blocks is on.
        pub(super) special_suits: B4,
        /// Maze Lite. Appended and false by default, so every maze key minted
        /// before it existed still means Full. Written verbatim, like
        /// `item_gates`; the maze is the only reader.
        pub(super) maze_lite: bool,
        /// Power-up gates, the second item gate. Appended and false by
        /// default; encoded as set, like `item_gates`.
        pub(super) powerup_gates: bool,

        // --- Reserve ---
        // 111 bits. Adding an option is: declare it immediately above this
        // block, then take the same number of bits off the reserve. An older key
        // simply has those bits zero, which is "off" for a bool and the default
        // for every enum here, so it stays a correct key for the settings it
        // named — no version bump, and keys already in circulation keep working.
        //
        // Forgetting to shrink the reserve is a compile error, but a cryptic
        // one: the crate reports `OneMod8: TotalSizeIsMultipleOfEightBits is not
        // satisfied` against the struct. It means the widths no longer add up to
        // `bytes * 8`, nothing more.
        #[skip]
        __: B111,
    }
}

use payload::FlagBits;

/// Reduce a starting-item slot to a value the rest of the app knows: item IDs
/// `1..=13` and the four `ITEM_RANDOM*` sentinels, or 0 for an empty slot.
///
/// Applied on both sides. On encode it keeps a hand-written JSON or CLI input
/// inside the 5-bit field; on decode it drops the 18–31 patterns, which are
/// reachable from a corrupt or newer key but mean nothing to the inventory
/// writer.
///
/// The bound is the highest sentinel, so adding one means bumping it here too —
/// miss this and the new value is silently zeroed on *encode* as well as
/// decode, which looks like the option working in the UI and vanishing from the
/// key.
fn sanitize_item(raw: u8) -> u8 {
    if raw <= ITEM_RANDOM_NO_SUITS { raw } else { 0 }
}

impl Options {
    /// Pack options into the flag-key payload.
    #[rustfmt::skip]
    fn to_flag_bits(&self) -> FlagBits {
        // Destructured rather than field-accessed on purpose: adding a field to
        // `Options` is a compile error here until it is either encoded below or
        // bound as `field: _` and listed in `NOT_ENCODED`. That is what makes
        // "did we forget to encode this one?" a build failure instead of a test
        // that only ever covered the types someone remembered to list.
        let Options {
            powerups, world_order, big_q_blocks, chest_items, remove_whistles,
            shuffle_airships, shuffle_hammer_bros, shuffle_spade_games,
            shuffle_toad_houses, hands_levels, disable_autoscroll,
            include_beta_stages, swap_start_airship, limit_bro_movement,
            remove_n_cards, card_speed_clear, skip_wand_cutscene,
            adjust_boss_hitboxes, koopaling_hits, boomboom_hits,
            hammer_vulnerable_koopalings, random_koopalings, early_sun,
            damage, infinite_mushroom_houses, fast_mushroom_house,
            faster_tail_speed, faster_frog, lakitu_stays_down, no_game_over_penalty,
            shuffle_big_q_rooms,
            poison_mushrooms, modern_powerups, anchor_visuals,
            hammer_breaks_locks, hammer_breaks_bridges, more_hammer_rocks,
            eights_are_wild, troll_pipes, antechamber_shuffle,
            ground, shell, flying, piranhas, ghosts, thwomps, rotodiscs,
            cannons, water, bros, hb_encounters, limit_hazards, friendlier_levels,
            bro_battle_timer, deja_vu, deja_vu_forts,
            suit_blocks, piranha_shuffle, wild_injections,
            starting_lives, world_count, world_maze, maze_wands, maze_wands_min, maze_wands_max, hints, item_gates,
            mariomon, water_stomp, generated_overworld, uncapped_pad_jumps,
            hidden_worlds,
            maze_lite,
            powerup_locations,
            boom_boom_room,
            faster_arrow_lifts,
            tricky_spots,
            special_suits,
            powerup_gates,
            starting_items,
            // Not encoded — see NOT_ENCODED for the reason on each.
            palettes: _, palette_themed: _, player_color: _,
            remove_flashing: _, king_quotes: _, fireball_hearts: _, level_music: _,
            skip_rom_validation: _,
            generated_worlds: _,
        } = self;

        let wandom = *world_maze && *maze_wands == MAZE_WANDS_WANDOM;
        let item = |i: usize| starting_items.get(i).copied().unwrap_or(0);
        let has = |c: WildChaser| wild_injections.contains(&c);

        FlagBits::new()
            .with_powerups(*powerups)
            .with_world_order(*world_order)
            .with_big_q_blocks(*big_q_blocks)
            .with_chest_items(*chest_items)
            .with_remove_whistles(*remove_whistles)
            .with_shuffle_airships(*shuffle_airships)
            .with_shuffle_hammer_bros(*shuffle_hammer_bros)
            .with_shuffle_spade_games(*shuffle_spade_games)
            .with_shuffle_toad_houses(*shuffle_toad_houses)
            .with_hands_levels(*hands_levels)
            .with_disable_autoscroll(*disable_autoscroll)
            .with_include_beta_stages(*include_beta_stages)
            .with_swap_start_airship(*swap_start_airship)
            .with_limit_bro_movement(*limit_bro_movement)
            .with_remove_n_cards(*remove_n_cards)
            .with_card_speed_clear(*card_speed_clear)
            .with_skip_wand_cutscene(*skip_wand_cutscene)
            .with_adjust_boss_hitboxes(*adjust_boss_hitboxes)
            .with_koopaling_hits(*koopaling_hits)
            .with_boomboom_hits(*boomboom_hits)
            .with_hammer_vulnerable_koopalings(*hammer_vulnerable_koopalings)
            .with_random_koopalings(*random_koopalings)
            .with_early_sun(*early_sun)
            .with_japanese_damage(*damage == DamageSystem::Japanese)
            .with_one_hit_ko(*damage == DamageSystem::OneHitKo)
            .with_infinite_mushroom_houses(*infinite_mushroom_houses)
            .with_fast_mushroom_house(*fast_mushroom_house)
            .with_faster_tail_speed(*faster_tail_speed)
            .with_faster_frog(*faster_frog)
            .with_lakitu_stays_down(*lakitu_stays_down)
            .with_shuffle_big_q_rooms(*shuffle_big_q_rooms)
            .with_no_game_over_penalty(*no_game_over_penalty)
            .with_poison_mushrooms(*poison_mushrooms)
            .with_modern_powerups(*modern_powerups)
            .with_anchor_visuals(*anchor_visuals)
            .with_hammer_breaks_locks(*hammer_breaks_locks)
            .with_hammer_breaks_bridges(*hammer_breaks_bridges)
            .with_more_hammer_rocks(*more_hammer_rocks)
            .with_eights_are_wild(*eights_are_wild)
            .with_troll_pipes(*troll_pipes)
            .with_antechamber_shuffle(*antechamber_shuffle)
            .with_ground(*ground)
            .with_shell(*shell)
            .with_flying(*flying)
            .with_piranhas(*piranhas)
            .with_ghosts(*ghosts)
            .with_thwomps(*thwomps)
            .with_rotodiscs(*rotodiscs)
            .with_cannons(*cannons)
            .with_water(*water)
            .with_bros(*bros)
            .with_hb_encounters(*hb_encounters)
            .with_limit_hazards(*limit_hazards)
            .with_friendlier_levels(*friendlier_levels)
            .with_bro_battle_timer(*bro_battle_timer)
            .with_deja_vu(*deja_vu)
            .with_deja_vu_forts(*deja_vu_forts)
            .with_suit_blocks(suit_blocks.key_bits())
            .with_piranha_shuffle(*piranha_shuffle)
            .with_wild_sun(has(WildChaser::Sun))
            .with_wild_lakitu(has(WildChaser::Lakitu))
            .with_wild_bass(has(WildChaser::Bass))
            .with_starting_lives(lives_to_idx(*starting_lives))
            // Verbatim, including 0, and NOT normalized to 7 when the maze is
            // on. The maze does pin the spine to all eight worlds, but it pins
            // it in `randomize_inner` — the writer is what ignores this field,
            // the same split `deja_vu_forts` uses, and normalizing here would
            // move the key string of every maze key already minted with a
            // shorter spine.
            .with_world_count((*world_count).min(7))
            .with_world_maze(*world_maze)
            // Zero unless the maze is on. The field is meaningless with it
            // off, and encoding its default anyway would have moved the
            // default key string for every seed that never touches the mode —
            // which is a flag-key compatibility event bought for nothing.
            // Wandom rides on its own bit and writes the count as 0, so a key
            // that never picks it is byte-for-byte what it was before it existed.
            .with_maze_wands(if wandom {
                // The range's low end, XOR its default: see `maze_wandom_max`.
                (*maze_wands_min).min(7) ^ default_wandom_min()
            } else if *world_maze {
                (*maze_wands).min(7)
            } else {
                0
            })
            .with_maze_wandom_max(if wandom {
                (*maze_wands_max).min(7) ^ default_wandom_max()
            } else {
                0
            })
            .with_maze_wandom(wandom)
            .with_hidden_worlds(*hidden_worlds)
            .with_maze_lite(*maze_lite)
            .with_powerup_locations(*powerup_locations)
            .with_boom_boom_room(*boom_boom_room)
            .with_slow_arrow_lifts(!*faster_arrow_lifts)
            .with_tricky_spots(*tricky_spots)
            .with_special_suits(special_suits.key_bits())
            .with_powerup_gates(*powerup_gates)
            .with_hints(if *world_maze { *hints } else { HintMode::default() })
            .with_item_gates(*item_gates)
            .with_mariomon(*mariomon)
            .with_water_stomp(*water_stomp)
            .with_generated_overworld(*generated_overworld)
            .with_uncapped_pad_jumps(*uncapped_pad_jumps)
            .with_starting_item_0(sanitize_item(item(0)))
            .with_starting_item_1(sanitize_item(item(1)))
            .with_starting_item_2(sanitize_item(item(2)))
    }

    /// Unpack the flag-key payload back into options.
    ///
    /// Every enum is read through the crate's *checked* accessor. Three-variant
    /// enums in two bits leave a dead fourth pattern, and a key with reserve
    /// bits set by a newer build can land on it — a panicking accessor there
    /// would take the whole web app down, where falling back to the default is
    /// exactly the "an unknown value is off" rule the reserve already relies on.
    fn from_flag_bits(f: FlagBits) -> Options {
        let chasers: Vec<WildChaser> = [
            (WildChaser::Sun, f.wild_sun()),
            (WildChaser::Lakitu, f.wild_lakitu()),
            (WildChaser::Bass, f.wild_bass()),
        ]
        .into_iter()
        .filter(|&(_, set)| set)
        .map(|(c, _)| c)
        .collect();

        let items: Vec<u8> = [f.starting_item_0(), f.starting_item_1(), f.starting_item_2()]
            .into_iter()
            .map(sanitize_item)
            .filter(|&i| i != 0)
            .collect();

        Options {
            powerups: f.powerups(),
            world_order: f.world_order(),
            big_q_blocks: f.big_q_blocks(),
            chest_items: f.chest_items(),
            remove_whistles: f.remove_whistles(),
            shuffle_airships: f.shuffle_airships(),
            shuffle_hammer_bros: f.shuffle_hammer_bros(),
            shuffle_spade_games: f.shuffle_spade_games(),
            shuffle_toad_houses: f.shuffle_toad_houses(),
            hands_levels: f.hands_levels(),
            disable_autoscroll: f.disable_autoscroll(),
            include_beta_stages: f.include_beta_stages(),
            swap_start_airship: f.swap_start_airship(),
            bro_battle_timer: f.bro_battle_timer(),
            limit_bro_movement: f.limit_bro_movement(),
            remove_n_cards: f.remove_n_cards(),
            card_speed_clear: f.card_speed_clear(),
            skip_wand_cutscene: f.skip_wand_cutscene(),
            adjust_boss_hitboxes: f.adjust_boss_hitboxes(),
            koopaling_hits: f.koopaling_hits(),
            boomboom_hits: f.boomboom_hits(),
            hammer_vulnerable_koopalings: f.hammer_vulnerable_koopalings(),
            random_koopalings: f.random_koopalings(),
            early_sun: f.early_sun(),
            damage: if f.one_hit_ko() {
                DamageSystem::OneHitKo
            } else if f.japanese_damage() {
                DamageSystem::Japanese
            } else {
                DamageSystem::Standard
            },
            infinite_mushroom_houses: f.infinite_mushroom_houses(),
            fast_mushroom_house: f.fast_mushroom_house(),
            faster_tail_speed: f.faster_tail_speed(),
            faster_frog: f.faster_frog(),
            lakitu_stays_down: f.lakitu_stays_down(),
            shuffle_big_q_rooms: f.shuffle_big_q_rooms(),
            no_game_over_penalty: f.no_game_over_penalty(),
            mariomon: f.mariomon(),
            water_stomp: f.water_stomp(),
            generated_overworld: f.generated_overworld(),
            uncapped_pad_jumps: f.uncapped_pad_jumps(),
            poison_mushrooms: f.poison_mushrooms(),
            modern_powerups: f.modern_powerups(),
            anchor_visuals: f.anchor_visuals(),
            hammer_breaks_locks: f.hammer_breaks_locks_or_err().unwrap_or_default(),
            hammer_breaks_bridges: f.hammer_breaks_bridges_or_err().unwrap_or_default(),
            more_hammer_rocks: f.more_hammer_rocks_or_err().unwrap_or_default(),
            eights_are_wild: f.eights_are_wild_or_err().unwrap_or_default(),
            troll_pipes: f.troll_pipes_or_err().unwrap_or_default(),
            antechamber_shuffle: f.antechamber_shuffle_or_err().unwrap_or_default(),
            ground: f.ground_or_err().unwrap_or_default(),
            shell: f.shell_or_err().unwrap_or_default(),
            flying: f.flying_or_err().unwrap_or_default(),
            piranhas: f.piranhas_or_err().unwrap_or_default(),
            ghosts: f.ghosts_or_err().unwrap_or_default(),
            thwomps: f.thwomps_or_err().unwrap_or_default(),
            rotodiscs: f.rotodiscs_or_err().unwrap_or_default(),
            cannons: f.cannons_or_err().unwrap_or_default(),
            water: f.water_or_err().unwrap_or_default(),
            bros: f.bros_or_err().unwrap_or_default(),
            hb_encounters: f.hb_encounters_or_err().unwrap_or_default(),
            limit_hazards: f.limit_hazards_or_err().unwrap_or_default(),
            friendlier_levels: f.friendlier_levels(),
            deja_vu: f.deja_vu_or_err().unwrap_or_default(),
            deja_vu_forts: f.deja_vu_forts(),
            suit_blocks: SuitBlocks::from_key_bits(f.suit_blocks()),
            piranha_shuffle: f.piranha_shuffle_or_err().unwrap_or_default(),
            wild_injections: chasers,
            starting_lives: idx_to_lives(f.starting_lives()),
            world_maze: f.world_maze(),
            // 0 is a REAL value with the maze on — a pure maze, no gate on the
            // castle — so it is taken at face value there. With the maze off
            // the field was never encoded, so the default is the honest read.
            maze_wands: match (f.world_maze(), f.maze_wandom()) {
                (true, true) => MAZE_WANDS_WANDOM,
                (true, false) => f.maze_wands(),
                (false, _) => default_maze_wands(),
            },
            // Wandom's range, read back through the XOR its encoder applied —
            // so a key with these bits zero, every Wandom key minted before the
            // range existed included, reads as the default 2-6.
            maze_wands_min: if f.world_maze() && f.maze_wandom() {
                f.maze_wands() ^ default_wandom_min()
            } else {
                default_wandom_min()
            },
            maze_wands_max: if f.world_maze() && f.maze_wandom() {
                f.maze_wandom_max() ^ default_wandom_max()
            } else {
                default_wandom_max()
            },
            hints: if f.world_maze() {
                f.hints_or_err().unwrap_or_default()
            } else {
                HintMode::default()
            },
            item_gates: f.item_gates(),
            hidden_worlds: f.hidden_worlds(),
            maze_lite: f.maze_lite(),
            powerup_locations: f.powerup_locations(),
            boom_boom_room: f.boom_boom_room(),
            faster_arrow_lifts: !f.slow_arrow_lifts(),
            tricky_spots: f.tricky_spots(),
            special_suits: SpecialSuits::from_key_bits(f.special_suits()),
            powerup_gates: f.powerup_gates(),
            // Every pattern is a value now, 0 included — it is "start in Dark
            // Land", not "unset". A key minted before that meaning existed
            // cannot carry 0 (the encoder clamped to 1–7), so nothing older is
            // being reinterpreted; see the field's own comment.
            world_count: f.world_count(),
            starting_items: items,
            // Not encoded: fixed to the values a shared key should never
            // override. The web app skips these fields when applying a decoded
            // key, so a racer's cosmetic and ROM choices survive.
            palettes: true,
            palette_themed: false,
            player_color: None,
            remove_flashing: true,
            king_quotes: true,
            fireball_hearts: false,
            level_music: false,
            skip_rom_validation: false,
            generated_worlds: 0,
        }
    }

    /// Encode options into the raw key bytes: version, checksum, payload.
    pub(crate) fn to_flag_bytes(&self) -> Vec<u8> {
        let payload = self.to_flag_bits().into_bytes();
        // Trailing zero bytes carry nothing, so they are not transmitted. That
        // is what decouples the format's capacity from the key's length: the
        // reserve can be generous without anyone ever typing it.
        let used = payload.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
        let mut bytes = Vec::with_capacity(ENVELOPE_BYTES + used);
        bytes.push(FLAG_KEY_VERSION);
        bytes.push(checksum(FLAG_KEY_VERSION, &payload[..used]));
        bytes.extend_from_slice(&payload[..used]);
        bytes
    }

    /// Encode options into a compact Crockford Base-32 flag key (e.g. "SMB3R-1S0G...").
    pub fn to_flag_key(&self) -> String {
        let mut key = String::with_capacity(FLAG_KEY_PREFIX.len() + 24);
        key.push_str(FLAG_KEY_PREFIX);
        key.push_str(&base32_encode(&self.to_flag_bytes()));
        key
    }

    /// Decode a Crockford Base-32 flag key string into Options.
    pub fn from_flag_key(key: &str) -> Result<Options, String> {
        let stripped = strip_flag_key_prefix(key);
        let bytes = match decode_envelope(stripped) {
            Ok(bytes) => bytes,
            // A pre-v29 key fails the envelope check for want of a checksum, not
            // because it is damaged. Say which it is — the CLI shows this message
            // verbatim, and "mistyped" would be a lie.
            Err(checksum_err) => {
                return Err(legacy_version_of(stripped).map_or(checksum_err, unsupported_version));
            }
        };

        let version = bytes[0];
        if version != FLAG_KEY_VERSION {
            return Err(unsupported_version(version));
        }

        let body = &bytes[ENVELOPE_BYTES..];
        if body.len() > FLAG_PAYLOAD_BYTES {
            return Err(format!(
                "Flag key payload is too long ({} bytes, capacity {FLAG_PAYLOAD_BYTES})",
                body.len(),
            ));
        }
        // Zero-fill back to capacity: a key made before some later option
        // existed simply doesn't carry the bytes that option lives in.
        let mut payload = [0u8; FLAG_PAYLOAD_BYTES];
        payload[..body.len()].copy_from_slice(body);

        Ok(Options::from_flag_bits(FlagBits::from_bytes(payload)))
    }

    /// Returns true if any enemy class is enabled (not Off).
    pub fn any_enemies_active(&self) -> bool {
        self.ground != EnemyMode::Off
            || self.shell != EnemyMode::Off
            || self.flying != EnemyMode::Off
            || self.piranhas != EnemyMode::Off
            || self.ghosts != EnemyMode::Off
            || self.thwomps != EnemyMode::Off
            || self.rotodiscs != EnemyMode::Off
            || self.cannons != EnemyMode::Off
            || self.water != EnemyMode::Off
            || self.bros != EnemyMode::Off
            || self.hb_encounters != EnemyMode::Off
            || !self.wild_injections.is_empty()
    }
}
