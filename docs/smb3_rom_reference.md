# Super Mario Bros. 3 (USA Rev 1) ROM Hacking Reference

All offsets are for the iNES file (includes 16-byte header at 0x00000–0x0000F).
To convert CPU address to file offset: `file_offset = bank_start + (cpu_address - bank_base)`.

## ROM Layout

| Field | Value |
|---|---|
| File size | 393,232 bytes (0x5FFD0) |
| iNES header | 16 bytes: `4E 45 53 1A 10 10 40 00 ...` |
| PRG ROM | 16 pages x 16 KB = 256 KB (0x00010–0x4000F) |
| CHR ROM | 16 pages x 8 KB = 128 KB (0x40010–0x6000F) |
| Mapper | 4 (MMC3) |
| Mirroring | Horizontal |
| SRAM | Disabled |

## PRG Bank Layout (32 banks x 8 KB)

MMC3 maps two switchable 8 KB banks + two fixed banks:
- Banks 30–31 always at $8000–$9FFF and $E000–$FFFF

| Bank | File Offset | Contents |
|------|------------|----------|
| PRG000 | 0x00010–0x0200F | Object code bank 0 |
| PRG001 | 0x02010–0x0400F | Object IDs $00–$23 |
| PRG002 | 0x04010–0x0600F | Object IDs $24–$47 |
| PRG003 | 0x06010–0x0800F | Object IDs $48–$6B |
| PRG004 | 0x08010–0x0A00F | Object IDs $6C–$8F |
| PRG005 | 0x0A010–0x0C00F | Object IDs $90–$B3+ |
| PRG006 | 0x0C010–0x0E00F | All level object layouts |
| PRG007 | 0x0E010–0x1000F | Special objects, cannon fire, misc |
| PRG008 | 0x10010–0x1200F | Player code and animation |
| PRG009 | 0x12010–0x1400F | 2P Vs mode, auto-scroll |
| PRG010 | 0x14010–0x1600F | World map functionality (code) |
| PRG011 | 0x16010–0x1800F | World map data (objects, layouts) |
| PRG012 | 0x18010–0x1A00F | World map tileset (Tileset 0) |
| PRG013 | 0x1A010–0x1C00F | Underground tileset (Tileset 14) |
| PRG014 | 0x1C010–0x1E00F | Level tileset |
| PRG015 | 0x1E010–0x2000F | Plains tileset (Tileset 1) |
| PRG016 | 0x20010–0x2200F | Hilly tileset (Tileset 3) |
| PRG017 | 0x22010–0x2400F | Ice/Sky tileset (Tileset 4/12) |
| PRG018 | 0x24010–0x2600F | Pipe/Water tileset (Tileset 7) |
| PRG019 | 0x26010–0x2800F | Giant/Plant tileset (Tileset 5/11/13) |
| PRG020 | 0x28010–0x2A00F | Desert tileset (Tileset 2) |
| PRG021 | 0x2A010–0x2C00F | Dungeon tileset (Tileset 9) |
| PRG022 | 0x2C010–0x2E00F | Bonus tileset (Tileset 15/16/17) |
| PRG023 | 0x2E010–0x3000F | Ship tileset (Tileset 10) |
| PRG024 | 0x30010–0x3200F | Title screen, endings |
| PRG025 | 0x32010–0x3400F | Title screen (cont.), cinematics |
| PRG026 | 0x34010–0x3600F | Status bar, inventory |
| PRG027 | 0x36010–0x3800F | Shared gameplay routines |
| PRG028 | 0x38010–0x3A00F | Music engine (part 1) |
| PRG029 | 0x3A010–0x3C00F | Music engine (part 2) |
| PRG030 | 0x3C010–0x3E00F | Core game loop (always at $8000) |
| PRG031 | 0x3E010–0x4000F | Interrupt handlers (always at $E000) |

## CHR ROM (Graphics Tiles)

| Range | Size | Contents |
|-------|------|----------|
| 0x40010–0x6000F | 128 KB | All graphics tile data (sprites + backgrounds) |

### Fireball Sprites

Every fireball (Mario's, enemy fireballs, the Fire Chomp's tail) draws as the
8x16 pair `$65`/`$67` (tiles `$64`–`$67`, `$1640`). Those four tiles exist in two
sprite CHR pages, 1K pages `$04` (file 0x41250) and `$3C` (file 0x4F250), so a
redraw has to write both. The spin is not animation frames: it is the same two
tiles cycled through four attribute frames `01 01 C1 C1` (`SPR_PAL1`, then
`SPR_PAL1 | SPR_HFLIP | SPR_VFLIP`). Three tables, each the 4-byte pattern table
followed by the 4-byte attribute table:

| Table | Bank | File (attributes) | CPU |
|---|---|---|---|
| `FireChompTail_Attributes` | PRG003 | 0x07ADF | `$BACF` |
| `PlayerFireball_FlipBits` | PRG007 | 0x0E32B | `$A31B` |
| `Fireball_Attributes` (enemy fireballs) | PRG007 | 0x0FA04 | `$B9F4` |

MaCobra52's fireballs-to-hearts patch (`qol::apply_fireball_hearts`) redraws the
tiles and clears the flip bits on the last two frames, since a heart cannot be
flipped. The Dr. Mario reskins also redraw these tiles.

---

## Level Data

### Level Definitions by Tileset

Each range contains the level layout generators for that tileset/theme.

| File Offset | Size | Theme |
|------------|------|-------|
| 0x1A587–0x1C005 | ~6.6 KB | Underground |
| 0x1E512–0x20005 | ~6.7 KB | Plains |
| 0x20587–0x22005 | ~6.6 KB | Hilly |
| 0x227E0–0x24005 | ~6.2 KB | Ice / Sky |
| 0x24BA7–0x26005 | ~5.2 KB | Pipe / Water |
| 0x26A6F–0x28C05 | ~8.6 KB | Cloudy / Giant / Piranha Plant |
| 0x28F36–0x2A005 | ~4.3 KB | Desert |
| 0x2A7F7–0x2C005 | ~6.1 KB | Dungeon |
| 0x2EC07–0x30005 | ~5.1 KB | Ship |

### Level Header Format (9 bytes per level)

Bit meanings as `LevelLoad` (PRG030 `$97B7`) reads them; `rom_data::level_index::LevelHeader`
decodes the same fields.

| Byte | Bitmask | Contents |
|------|---------|----------|
| 0–1 | `aaaaaaaaaaaaaaaa` | `Level_AltLayout`: the layout a junction switches to |
| 2–3 | `aaaaaaaaaaaaaaaa` | `Level_AltObjects`: the object set a junction switches to |
| 4 | `aaa0bbbb` | a = Y-start properties (indexed table); b = last screen index (width = b + 1) |
| 5 | `abbccddd` | a = `Level_UnusedFlag` (set, never read); b = `Level_SelXStart`; c = object palette; d = BG palette |
| 6 | `abbcdddd` | a = `Level_PipeNotExit`; b = `Level_FreeVertScroll`; c = `Level_7Vertical`; d = `Level_AltTileset` |
| 7 | `aaabbbbb` | a = `Level_InitAction` (see `Level_InitAction_JumpTable`); b = `Level_BG_Page1_2` (BG CHR pages) |
| 8 | `aa00bbbb` | a = timer index into `GamePlay_TimeStart`; b = song index into `GamePlay_BGM` |

Byte 7's top bits were long documented here as a "friction factor"; the
engine reads them as the level's init action.

`GamePlay_BGM` is 11 bytes at PRG030 `$97AC` (file `0x3D7BC`, read by
`LDA $97AC,X` at file `0x3D8DD`): overworld, underground, underwater, fortress,
boss, airship, battle, toad house, athletic, throne room, sky. `LevelLoad`
queues the song through `Level_MusicQueue` (skipped while the P-switch or star
song plays, and always stored as the song to restore after them), and
`Level_MainLoop` starts it once the enter-level sound ends — not at all if it is
already playing, which is why music carries across a pipe between two areas
with the same index.

#### Finding Level Headers: Follow Pointers, Never Scan

A level's areas are reached only through pointers: the world pointer table
entry names the main area (layout, objects, tileset), and each header's bytes
0-3 plus byte 6's low nibble name the next area, which `Level_JctInit`
(PRG026) loads when Mario takes a pipe or door. Area N's objects therefore come
from area N-1's header. `rom_data::level_index::trace` walks exactly this.

**Scanning a level-data region from its start is not a way to find headers.**
Walking header → commands → `$FF` → header from each region start yields 729
"headers" in vanilla, 381 of them impossible (bank-end `$FF` filler, zeroed
blocks, and command bytes read as a header after the walk slips). The pointer
trace reaches 224 distinct areas from 322 entries.

Facts the trace pins (tests in `level_index/tests.rs`):

- **A command whose first byte is `$E0` or more is a junction, always 3 bytes.**
  `LevelLoad` (PRG030 `$98EE`) checks `AND #$E0 / CMP #$E0` before any tileset
  dispatch. Sizing it through the tileset's variable-size table instead (Ice/Sky
  lists dispatch 112 as 4-byte) swallows the `$FF` after `E7 xx 80`, running
  1-4, 6-2, 6-7, β7 and β8 into the next area. The shared
  `LevelDataRegion::command_size` had this bug until 2026-11-03: the powerups
  walk rerolled the song byte of 6-7's bonus room (`0x23CC8`) as a block.
- **Two chains end on dead alt pointers**, both naming tileset 0 (the map's):
  3-9's bonus room and 3HB18. The areas' exits never follow them.
- **3HB18 is a broken Hammer Bro entry: tileset 3 where its siblings have 1.**
  It shares their layout (`$B3E7`) and objects (`$C640`), but tileset 3 maps
  the Hilly bank, so `$B3E7` lands inside 7-3's last command. Loaded in Mesen
  (2026-11-03, `testrom --place 3HB18` against a `3HB17` control) it does not
  crash: the clock runs and Mario walks, but the arena is Hilly art with a
  wall-to-wall bush backdrop and one brick row instead of two. Its header
  also overlaps the W1 arena's: its song byte (`0x213FF`) is that arena's
  width, which is how random level music widened the W1 arena in 3.1.1
  (fixed in 3.1.2 by `level_index::shared_headers`). **The randomizer now
  corrects it**: `qol::fix_3hb18_tileset` writes tileset 1 into its pointer
  table entry (World 3 index 41) on every seed, before the catalog reads the
  tables, which makes it a copy of its siblings' arena. The vanilla ROM still
  has the quirk, and the `level_index` tests pin it there. Before that fix
  the randomizer excluded it with `HB_EXCLUDE_ENTRIES = [($C640, 3)]`, which
  left out the layout and so also dropped World 5's two hill arenas (`$ACB5`,
  5HB1-5HB9; `$B422`, 5HB10) from the Hammer Bro pool on every seed; it was
  removed with the fix.
- **8HB1-8HB17 are vanilla filler, not a hidden level.** All 17 are World 8
  pointer-table entries that sit on plain path tiles (`$44/$47/$48/$4A`).
  - Each pairs 7-7's layout (`$AAA8`) with its own object list at `$C03D`.
    The disassembly labels that list `W8HBO`, "World 8 Hammer Bro object
    mapping (sort of)".
  - The list holds a Buzzy Beetle, a Patooie, a green piranha, then twelve
    Paragoombas and a goal card at screens 3-6. The area is only 4 screens long,
    and in play the layout's wall hides most of them.
  - Vanilla W8 has no bro sprites, so nothing on the vanilla map enters these
    entries.
  - Played on 2026-11-11 (`testrom --place 8HB1 7-7`): it is 7-7's lobby with
    a few stray enemies, and nothing in it is worth reusing.
  - `HB_EXCLUDE_OBJ_PTRS` and the level-pool exclusion keep the randomizer away
    from it too.
- **Plains level data starts no later than `0x1E509`**, not at `0x1E512`:
  5-7's sub-area header is there. `LEVEL_DATA_REGIONS` and `rom_map.py` both
  use the later start, which is how `rom_map.py` missed that sub-area.
- **Toad Houses (tileset 7) reuse the objects pointer** as a house ID and
  treasure; `LevelLoad` swaps in the `TOADO` object set.
- **6A places object `$AB`**, which has no `OBJ_` constant in the disassembly;
  its init slot (PRG005) is `ObjInit_FireJetRight`, "doesn't really work".

#### The Level Clock

The header's "timer seed" is a 2-bit **index**, not a time. `LevelLoad` (PRG030
`$98B4`) folds bits 6-7 of byte 8 down to 0-3 and reads `GamePlay_TimeStart`
(PRG030 `$97A8`, file `0x3D7B8`, bytes `3, 4, 2, 0`), storing the result in
`Level_TimerMSD` — the *leading digit only*:

```asm
$98B4: B1 61       LDA [Level_LayPtr_AddrL],Y
$98B6: 29 C0       AND #%11000000
$98B8: 18 2A 2A 2A CLC; ROL A; ROL A; ROL A
$98BC: AA          TAX
$98BD: BD A8 97    LDA GamePlay_TimeStart,X
$98C0: 8D EE 05    STA Level_TimerMSD
$98C3: D0 03       BNE $98C8              ; non-zero -> done
$98C5: EE F3 05    INC Level_TimerEn      ; index 3 (value 0) disables the clock
```

So a header can ask for 300, 400, 200 or unlimited and nothing else. Any other
time has to be written into the digits directly.

| Address | Symbol | Notes |
|---|---|---|
| `$05EE` | `Level_TimerMSD` | Hundreds digit — the only one the header sets |
| `$05EF` | `Level_TimerMid` | Tens |
| `$05F0` | `Level_TimerLSD` | Units |
| `$05F1` | `Level_TimerTick` | Frame countdown, reloaded with `$28` |
| `$05F3` | `Level_TimerEn` | Any of bits 0-6 stops the countdown (the check is `AND #$7F`); bit 7 alone only freezes level animations |

**A clock unit is not a second — it is 41 frames, ≈ 0.68 s at 60.0988 Hz.**
`StatusBar_Fill_Time` (PRG026 `$AF9D`) does `DEC Level_TimerTick / BPL`,
reloading `$28` when it passes zero. So the clock runs about **47% fast**: a
300 level is ~3 minutes 25 seconds of real time, not five minutes.

**Most of that is deliberate.** `$28` is 40, and 40 frames is exactly 2/3 s at
60.0988 Hz — a round decimal, not a hardware-derived constant. The European
(PAL, 50.007 Hz) build stores the same `$28` (at `0x34FC8`; the routine shifts
3 bytes, the value does not), so it was not scaled to a refresh rate, and
41/50.007 = 0.82 s is no nearer a second than NTSC. A 1.5x clock is how the era
put a big round "300" on the status bar for a ~3-minute level. Only the *41st*
frame is accidental: `DEC`/`BPL` tests after decrementing, so the divider sits
one extra frame at `$FF` before reloading — 2.4% on top of the intended 50%.

Measured on FCEUX (vanilla PRG1, World 1-1, frame-counted between digit steps):

| Condition | frames/unit | min | max | s/unit |
|---|---|---|---|---|
| screen scrolling | **41.00** | 41 | 41 | **0.682** |
| standing still | 46.80 | 41 | 70 | 0.779 |

The rate is exact while the game is scrolling. It is *only* standing still that
stutters, and the reason is that the countdown is reached through a rendering
call the gameplay loop is allowed to skip (PRG030 `$8F5A`):

```asm
LDA Scroll_ToVRAMHi        ; scroll column pending
BNE skip
LDA Scroll_ToVRAMHA
BNE skip
LDA Level_SkipStatusBarUpd
BNE skip
LDA <Graphics_Queue        ; a video update is queued
BNE skip
...
LDA InvFlip_Counter        ; inventory flipping
BNE skip_updatevalues
JSR StatusBar_UpdateValues ; <- the only path to the clock
```

Timekeeping riding on a render call is the design flaw, but in practice the skip
is rare enough that 41 frames is the real rate. **Do not assume scrolling slows
it down — measurement says the opposite.**

**Making it real seconds is a two-byte change.** Both reload sites are `LDA #$28`
immediates — PRG026 `$AFB5` (file `0x34FC5`, operand `0x34FC6`) and PRG030
`$8506` (file `0x3C516`, operand `0x3C517`). Writing `$3B` (59) makes the
`DEC`/`BPL` span 60 frames. Measured with exactly that patch applied:

| Condition | frames/unit | min | max | s/unit |
|---|---|---|---|---|
| screen scrolling | **60.00** | 60 | 60 | **0.998** |
| standing still | 69.67 | 60 | 89 | 1.159 |

Accurate to 0.2% in motion. The idle stutter is the same proportional artefact
vanilla already has, not something the patch introduces. Because the header
times were chosen against a deliberately fast clock, every level becomes more
generous in real terms — a 300 level goes from ~3:25 to 5:00 — so it is a
change of intent, not a correctness fix. The randomizer applies it
unconditionally (`qol::level_clock`), on the grounds that a unit that equals a
second is a unit other features can state directly; `qol::bro_timer` is the
first to rely on it.

**Retiming the four header slots is three data bytes**, but only in multiples of
100: `GamePlay_TimeStart` entries go straight into the hundreds digit. Slot 3
(`00`) is the unlimited path and is used by 381 level headers, so only three
slots are real times; slot 1 (400) is used by 4 headers and is the cheap one to
repurpose. To reproduce vanilla's *real* durations on the fixed clock you would
need 137 / 205 / 273, which needs a tens digit — a parallel 4-byte table plus
~9 bytes folded into the existing `$98C0` hook, since `X` still holds the timer
index there.

**Lag stretches a unit, before and after the patch.** `Counter_1` ($15) is
incremented in the NMI handler (`prg031.asm`), so it counts real frames; the
divider is only touched from the main loop, which is paced by
`GraphicsBuf_Prep_And_WaitVSync`. A frame that overruns VBlank therefore costs
the clock a tick, and a unit becomes longer in wall-clock terms. Correcting
*that* is a different patch: drive the countdown from `Counter_1` deltas
(`LDA <Counter_1 / SBC last / STA last`) so skipped and lagged frames are
absorbed rather than lost. It needs ~25 bytes of free space and one spare RAM
byte — `Unused699` ($0699) is a candidate, written once in PRG030 and read
nowhere.

Only three places write the digits: the countdown itself, `DoTimeBonus`
(PRG000 `$C412`, the post-goal drain that converts leftover time to score), and
the blanket `Clear_RAM_thru_ZeroPage` with `LDY #$06` that wipes `$0000-$06FF`
on every path from a level back to the map. Nothing zeroes `Level_TimerMid` /
`Level_TimerLSD` at level *load* — they are simply already 0 because of that
clear. The same clear is why `Map_EnterViaID` (`$1E`, the map-object id the
player walked in through) cannot leak from one level into the next, even though
the ROM writes it in exactly one place (PRG011 `$B6D8`) and never clears it.

### Level Tile Generator Format

Levels use "tile generators" (variable/fixed-size construction routines), not raw tile grids.
World maps are stored as raw tile grids instead.

Each level's layout data consists of a **9-byte header** followed by **3-byte generator commands**
terminated by `0xFF`.

#### 3-Byte Generator Commands

Each command is `[byte0] [byte1] [byte2]` where:

```
byte0 (Temp_Var15):
  bits 7-5 = Generator group (0-7). Group 7 (0xE0) = level junction, not a tile generator.
  bit  4   = Address high flag (increments Map_Tile_AddrH, selects second half of screen memory)
  bits 3-0 = Row position (0-15) within the screen

byte1 (Temp_Var16):
  bits 7-4 = Screen number (0-15)
  bits 3-0 = Column position (0-15) within the screen

byte2 (LL_ShapeDef):
  If upper nibble = 0x0: Fixed-size generator path
  If upper nibble != 0:  Variable-size generator path
```

**Tile memory address calculation** (from `LoadLevel_Set_TileMemAddr` in PRG030):
- `TileAddr_Off = (byte0_lower4 << 4) | (byte1 & 0x0F)` — encodes row + column
- Screen base address: `Tile_Mem_Addr[(byte1 & 0xF0) >> 3]` (word-indexed table)
- If bit 4 of byte0 is set, `Map_Tile_AddrH` is incremented (second half of screen)
- Tile memory is column-major: next column = Y+1, next row = TileAddr_Off + 16
- Screen boundary: when `Y & 0x0F == 0`, add `$1B0` to Map_Tile_Addr

#### Fixed-Size Generators

Dispatch index = `((byte0 & 0xE0) >> 1) + byte2`

This gives a logical index into the tileset's `LeveLoad_FixedSizeGen_TSx` dispatch table
(which uses `DynJump` — internally does `ASL A` to convert to word offset).

**Tileset 1 (Plains) fixed-size dispatch table** (42 entries, indices 0-41):

| Index Range | Group | Handler | Description |
|-------------|-------|---------|-------------|
| 0-7 | 0 | Various | Bushes, clouds, doors, vines, etc. |
| 8-15 | 0 | $0000 (null) | Reserved/unused |
| 16-40 | 1 | `LoadLevel_PowerBlock` | Power blocks (see below) |
| 41 | 2 | `LoadLevel_EndGoal` | End-of-level goal |

**`LoadLevel_PowerBlock`** (PRG014): Takes the fixed-size index, subtracts 16, uses result
to index the `LL_PowerBlocks` table (24 entries) which maps to tile IDs:

| byte2 | Index-16 | Tile ID | Tile Name | Visual | Item |
|-------|----------|---------|-----------|--------|------|
| 0x00 | 0 | $60 | QBLOCKFLOWER | Q-block | Mushroom/Flower |
| 0x01 | 1 | $61 | QBLOCKLEAF | Q-block | Mushroom/Leaf |
| 0x02 | 2 | $62 | QBLOCKSTAR | Q-block | Star |
| 0x03 | 3 | $64 | QBLOCKCOINSTAR | Q-block | Coin/Star |
| 0x04 | 4 | $65 | QBLOCKCOIN2 | Q-block | Coin |
| 0x05 | 5 | $66 | MUNCHER | Muncher | — |
| 0x06 | 6 | $68 | BRICKFLOWER | Brick | Mushroom/Flower |
| 0x07 | 7 | $69 | BRICKLEAF | Brick | Mushroom/Leaf |
| 0x08 | 8 | $6A | BRICKSTAR | Brick | Star |
| 0x09 | 9 | $6C | BRICKCOINSTAR | Brick | Coin/Star |
| 0x0A | 10 | $6D | BRICK10COIN | Brick | 10-coin |
| 0x0B | 11 | $6E | BRICK1UP | Brick | 1-Up |
| 0x0C | 12 | $6F | BRICKVINE | Brick | Vine |
| 0x0D | 13 | $70 | BRICKPSWITCH | Brick | P-Switch |
| 0x0E | 14 | $44 | INVISCOIN | Invisible | Coin |
| 0x0F | 15 | $45 | INVIS1UP | Invisible | 1-Up |

ROM offset: `LL_PowerBlocks` table at **0x1CAD4** (24 bytes, PRG014).

**Important:** The `LL_PowerBlocks` table and `LoadLevel_PowerBlock` routine are **shared
across all tilesets** — group 1 fixed-size generators always dispatch to the same handler
regardless of tileset. This means byte2 values 0x00-0x0F have identical meaning in every level.

##### Group 2 Fixed-Size: Note and Wood Powerup Blocks

Group 2 fixed-size commands (`byte0 & 0xE0 == 0x40`) place specific tiles whose IDs
appear in `LL_PowerBlocks` at indices 16-23, so the runtime "hit a powerup tile" check
spawns an item just as it does for group 1. The same dispatch math applies
(`fixed_idx = ((byte0 & 0xE0) >> 1) + byte2`), so group-2 byte2 in 0x00-0x07 maps to
`fixed_idx` 32-39.

In tilesets where shapes 1-6 resolve to note/wood block tiles (most tilesets — see
`randomize_note_wood` per region in `rom_data.rs`), the layout is:

| byte2 | fixed_idx | Tile ID | Visual | Item |
|-------|-----------|---------|--------|------|
| 0x01 | 33 | $2F | Note block | Mushroom/Flower |
| 0x02 | 34 | $30 | Note block | Mushroom/Leaf |
| 0x03 | 35 | $31 | Note block | Star |
| 0x04 | 36 | $73 | Wood block (`?`) | Mushroom/Flower |
| 0x05 | 37 | $74 | Wood block (`?`) | Mushroom/Leaf |
| 0x06 | 38 | $75 | Wood block (`?`) | Star |

The canonical example is 1-3's "wood-block-with-leaf" at file offset **0x1EE95**
(`57 3C 05` → scr=3, col=12, row=7), which empirically produces the wood-textured
`?` block that drops a leaf. The randomizer's `powerups.rs` shuffles these within
`NOTE_SHAPES = {1, 2, 3}` and `WOOD_SHAPES = {4, 5, 6}`.

**Exceptions** (`randomize_note_wood: false` regions):
- **TS2 (Dungeon):** shapes 1-2 = `CCBridge`, shapes 3-7 = `TopDecoBlocks` decorations.

In that tileset the dispatch produces non-powerup tiles, so swapping byte2 would
corrupt level geometry.

**TS9 (Desert) was listed here until 2026-09-30, wrongly.** The note that its
shapes 1-5 were "palms / cacti" confused group 2 with group 0, where the desert
tree (shape 4) and cloud (shape `$0A`) live. `LeveLoad_FixedSizeGen_TS9`
(`prg020.asm`) sends indices 33-38 to `LoadLevel_PowerBlock` like every other
tileset, vanilla desert levels carry four such blocks (shapes 1, 2 and two 5s),
and on an emulator all six shapes draw as a note or wood block in the desert
bro arena, with wood shapes 4/5/6 giving a mushroom, a mushroom and a star to
small Mario when bumped. The stray desert tiles once blamed on this were the
level-region bank overrun (issue #34).

#### Variable-Size Generators

Dispatch index = `base_table[group] + (byte2 >> 4) - 1`

Where `base_table = {0, 15, 30, 45, 60, 75, 90, 105}` (15 slots per group).

The lower nibble of byte2 (`byte2 & 0x0F`) typically encodes width/size parameter.

**`LoadLevel_BlockRun`** (PRG014): Used for runs of identical block tiles.
Block type = `(byte2 - 0x10) >> 4` indexes into `LoadLevel_Blocks` table:

| Block Index | Dispatch Index | Tile Name | Description |
|-------------|---------------|-----------|-------------|
| 0 | 15 | BRICK | Plain brick |
| 1 | 16 | QBLOCKCOIN | Q-block with coin |
| 2 | 17 | BRICKCOIN | Brick with coin |
| 3 | 18 | WOODBLOCK | Wood block |
| 4 | 19 | GNOTE | Green note block |
| 5 | 20 | NOTE | Note block |
| 6 | 21 | WOODBLOCKBOUNCE | Bouncing wood block |
| 7 | 22 | COIN | Floating coin |
| 8 | 43 (special) | ICEBRICK | Ice brick |

Width = `byte2 & 0x0F`, tiles placed = width + 1 (loop uses BPL = inclusive).

ROM offset: `LoadLevel_Blocks` table at PRG014 (9 bytes, immediately before `LoadLevel_BlockRun`).

#### Variable-Length Commands (Extra Byte)

Most generator commands are 3 bytes, but some variable-size routines read a **4th byte**
from the layout data stream. If a parser assumes all commands are 3 bytes, every command
after the first extra-byte routine will be misaligned.

**Identifying 4-byte commands:**

The correct method is a **dispatch-based lookup** using tileset-specific extra-byte
dispatch lists. Each tileset has its own set of variable-size dispatches that consume
an extra byte.

**Tileset-specific extra-byte dispatches:**

| Tileset | Extra-Byte Dispatches | Source |
|---------|----------------------|--------|
| TS1 (Plains) | 11, 12, 35-42 | GroundRun, TopDecoBlocks |
| TS2 (Dungeon) | 13, 14, 35-42, 46, 47, 48, 57, 95, 96 | SolidBrick, BrightDiamondLong, TopDecoBlocks, Background, Lava, BrightDiamond, Group6 handlers |
| TS3 (Hilly) | 35-42, 60-71 | TopDecoBlocks, BGOrWater, DecoGround, DecoCeiling |
| TS4/12 (Ice/Sky) | 0, 35-42, 54, 60, 112 | LongWoodBlock, TopDecoBlocks, Muncher17, Group4 var, Group7 var |
| TS5/11/13 (Cloudy) | 13, 35-42, 45, 46, 48, 51 | DoubleCloud, TopDecoBlocks, CloudGoal, RoundCloudTop, CloudSpace, Lava |
| TS7 (Pipe/Water) | 35-42, 49, 57 | TopDecoBlocks, OrangeBlock, WaterFill |
| TS9 (Desert) | 10-13, 35-42 | DiagRect variants, TopDecoBlocks |
| TS10 (Ship) | 1, 2, 35-42, 48, 49, 51 | WoodBodyLong, TopDecoBlocks, MetalPlate, Crate, DoubleTipBodyWood |

**High-bit fallback rule (NOT universally reliable):**

Some external documentation suggests using `byte0 & 0x80` (high bit set = 4-byte command)
as a universal rule. This works for **TS3 and TS4/12** but produces incorrect alignment
for **TS1, TS2, and other tilesets**. The high-bit rule should only be used as a last
resort or for tilesets where the dispatch list is unknown. Always prefer dispatch-based
detection when the tileset is known.

**Tileset 1 (Plains) extra-byte examples:**

| Dispatch | Handler | Extra Byte Meaning |
|----------|---------|-------------------|
| 11, 12 | `LoadLevel_GroundRun` | Ground fill width |
| 35-42 | `LoadLevel_TopDecoBlocks` | Rectangle width |

**Other tilesets** have additional extra-byte routines (e.g., `LoadLevel_LavaRun`,
`LoadLevel_DecoGround`, `LoadLevel_DecoCeiling`). Each tileset's variable-size dispatch
table must be checked individually to identify which dispatches consume extra bytes.

The level simulator at `tools/level_sim.py` tracks extra-byte dispatches per tileset,
but it currently only implements TS1 dispatches (hardcoded).

#### 1-1 Level Data Reference

File offset: **0x1FB92** (CPU $BB82 in PRG015, bank mapped at $A000).
Header: 9 bytes at 0x1FB92. Generator data: 0x1FB9B–0x1FCA0 (86 commands + 0xFF terminator).

Bonus room: at **0x1FCA3** (CPU $BC93), entered via junction.

**Important:** Some generator routines consume a 4th byte from the data stream (see
"Variable-Length Commands" above). In TS1, `GroundRun` (dispatches 11-12) and
`TopDecoBlocks` (dispatches 35-42) read an extra byte. Parsing all commands as 3 bytes
will misalign every command after the first extra-byte routine, producing wrong results.
The level simulator at `tools/level_sim.py` handles this correctly.

#### A Level Tile's Solidity and Palette Both Come From Its ID

Neither is stored per metatile — the 1024-byte quadrant table in each metatile
bank holds CHR indices and nothing else. Both fall out of the tile ID:

**Palette = the top 2 bits.** `$00-$3F` → palette 0, `$40-$7F` → 1, `$80-$BF` →
2, `$C0-$FF` → 3. Plains is the clean demonstration: the white big blocks,
clouds and note blocks are all `$00-$3F` (palette 0, white), while the orange big
blocks, bricks and coins are all `$40-$7F` (palette 1, orange/gold). This is why
`TILEA_GNOTE` ($BC) is "the same note block, coloured wrong" — it is an
otherwise-identical tile parked in a different quadrant.

**Solid = `tile >= Tile_AttrTable[quadrant]`.** Each tileset supplies eight
threshold bytes — four for the downward/ground check, four for the upward/ceiling
check — sitting immediately after the quadrant table at bank + 0x400.
`Level_CheckGndLR_TileGTAttr` (PRG008) does the compare. Tileset 2's set is
`11 5A 9B E2 11 5A 9B E2`; tileset 1's is `25 50 A0 E2 2D 53 AD F0`. Spot-checks
against tileset 2: coin `$40` is quadrant 1 with root `$5A`, so not solid;
brick `$67` is, solid brick `$9C` is, bright diamond `$E4` is.

Two consequences worth remembering:

- **A "common" tile is not automatically solid in every tileset.** The threshold
  moves per tileset, so the same ID can be solid in one and background in
  another. Check the root before reusing a tile in a new tileset.
- **`Level_SlopeSetByQuad` is a red herring for this question.** It is rooted on
  the same thresholds and looks like a solidity table, but
  `Player_DetectSolids` only consults it when `Level_SlopeEn` is set *and* the
  tileset is 3 (Hills) or 14 (Underground). Reading it for any other tileset
  produces nonsense — it claims the fortress bright diamond is a 45° slope.

#### `LoadLevel_BlockRun` — byte2's High Nibble Picks the Block

Group 1, variable-size dispatches 15-22, shared across every tileset via
`LoadLevel_Blocks` (PRG014). The low nibble is run length minus one, so `$60` is
one note block and `$63` is a run of four. Retyping a placed block is a
one-nibble edit that changes no offsets:

| byte2 | Tile | Block |
|-------|------|-------|
| `$1X` | `$67` | Brick |
| `$2X` | `$63` | ? block with a coin |
| `$3X` | `$6B` | Brick with a coin |
| `$4X` | `$79` | Wood block |
| `$5X` | `$BC` | Green note block |
| `$6X` | `$2E` | Note block |
| `$7X` | `$72` | Bouncing wood block |
| `$8X` | `$40` | Coin |

`Level_ActionTiles` (PRG008) gives these their behaviour on a flat tile-ID
compare, so it is tileset-independent — but the hit-enable mask differs: note
blocks are `%0011` (top and bottom), bouncing wood blocks are `%1100` (sides
only), green note blocks `%1111`. A note block is the one to reach for when the
player must land on it. Coins are the only entry that consults collected-coin
memory (`LoadLevel_CheckBGHMem`), so retyping one away also drops that check.

**How vanilla draws a power-up inside a row of blocks** (found 2026-11 for
`items::powerup_locations`, checked by rendering every area): commands draw in
stream order and a later one overwrites, so there are three shapes.

- **Drawn over the run.** The run covers every cell and the power-up's fixed
  command comes after it (1-3, 4-6, 5-1, most Hammer Bro arenas). Moving the
  power-up is a new `b1`; the run's own block shows through where it was.
- **Drawn beside the run.** At the end of a row the run often stops one short
  and the power-up is the last block (2-5's `23 76 22` then `23 79 01`; 6F1,
  6-10, 7-8, 5F2, 1HB5). Lengthening the run by one (`b2 + 1`, and `b1 - 1` when
  it starts just after the power-up) turns this into the first shape.
- **Separate one-block commands.** Scattered blocks are each their own
  command: 1-2's plain note blocks are `LoadLevel_BlockRun` runs of one
  (`b2 = $60`). Swapping two commands' `b0` row and `b1` trades the blocks.

A few rows fit none of these without reordering the stream: 5-5's ? row and
3-5's first row (the power-up is drawn *before* the run that would cover it),
3-9's 18-brick row past its first 8-block run, and 8F1's 1-up brick row.

**Group 1 power blocks found in 1-1 (verified by simulator):**

| ROM Offset | Bytes | Tile | Screen | Row | Col |
|-----------|-------|------|--------|-----|-----|
| 0x1FBB4 | 33 0F 01 | QBLOCKLEAF ($61) | 0 | 3 | 15 |
| 0x1FBE2 | 38 29 01 | QBLOCKLEAF ($61) | 2 | 8 | 9 |
| 0x1FC25 | 28 5A 0B | BRICK1UP ($6E) | 5 | 8 | 10 |
| 0x1FC28 | 37 5C 01 | QBLOCKLEAF ($61) | 5 | 7 | 12 |
| 0x1FC6C | 37 7F 0D | BRICKPSWITCH ($70) | 7 | 7 | 15 |

This matches the MarioWiki count of 3 mushroom/leaf powerups (all QBLOCKLEAF).

**Tile visual verification:** The `Tile_Layout_TS1` table confirms that Q-block tiles
($60-$65) use CHR patterns $98/$99 (animated "?" appearance), while brick tiles
($67-$6F) all use patterns $B4/$B5 (standard brick appearance).

---

### Junctions and Sub-Areas

#### How Junctions Work

Group 7 commands (`byte0 & 0xE0 == 0xE0`) are **level junctions** — they do not
generate tiles. Junction byte2 encodes player spawn positions, NOT target addresses
(full decode in "Junction Spawn Positions" below).
The actual sub-area target is determined by the **header chain**: each 9-byte level
header contains pointers to the next sub-area's layout and enemy data.

#### Header Chain (How Sub-Areas Connect)

Each 9-byte layout header contains three fields that point to the next sub-area:

| Header Bytes | Field | Purpose |
|-------------|-------|---------|
| 0-1 | `alt_layout` | CPU address ($A000–$BFFF) of the sub-area's layout data |
| 2-3 | `alt_objects` | CPU address ($C000–$DFFF) of the sub-area's enemy data |
| 6, bits 0-3 | `alt_tileset` | Tileset for the sub-area |

When a junction is encountered during gameplay, the game loads the sub-area layout
from `alt_layout` (in the bank for `alt_tileset`) and enemies from `alt_objects`.
This means sub-areas can be in **different tilesets and different PRG banks** than
their entry point.

**Example: W2 Pyramid** — entry is tileset 9 (Desert) at `0x28F36`, with
`alt_layout=0xA577, alt_tileset=3, alt_objects=0xC5BC`. The interior sub-area
lives in tileset 3 (Hilly) at `0x20587` — a completely different PRG bank.

**Two-way loops**: Sub-area headers often point back to the entry level (the Pyramid
interior's `alt_layout` points back to the exterior). A visited set by `header_offset`
prevents infinite loops when tracing.

**Dead pointers**: Headers WITHOUT junctions (`junction_count == 0`) still contain
`alt_layout`/`alt_objects` values, but these are dead — they are never followed
during gameplay. Only follow the header chain when `junction_count > 0`.

#### Level Data Stream Structure

Each level data region contains a contiguous stream of level segments:

```
[9-byte header A][commands...][0xFF]
[9-byte header B][commands...][0xFF]   ← may or may not be a sub-area of A
[9-byte header C][commands...][0xFF]   ← another segment
...
```

**Important**: Contiguous position in the data stream does NOT imply a sub-area
relationship. Sub-areas are determined by the header chain (`alt_layout`/`alt_tileset`),
not by physical adjacency. A sub-area can be in an entirely different tileset region.

#### Entry Points vs Sub-Areas

- **Entry point**: A level segment whose layout CPU address is referenced by a world
  pointer table entry. When Mario steps on a map tile, the game looks up the
  `LevelLayouts` pointer to find the entry point.
- **Sub-area**: A level segment reached by following the header chain from an entry
  point. Sub-areas are identified by `alt_layout`/`alt_tileset` pointers, not by
  position in the data stream.

**Critical detail**: Multiple pointer table entries can point into the **same** data
segment at different byte offsets. For example, W1[11] (`lay=0xA95D`) and W3[34]
(`lay=0xAA79`) both point into the same 136-command Dungeon segment. They share the
same sub-areas (via header chain).

#### Chain Traversal: Junctions Hop Header-to-Header

**Each sub-area has its own 9-byte header.** When a junction fires from inside a
sub-area, the game uses **that sub-area's own** `alt_layout` / `alt_objects` /
`alt_tileset` — not the entry point's. This is how a player experiences "two pipes
in sequence":

1. Entry level header points at sub-area A.
2. Player triggers a junction inside sub-area A.
3. Game loads sub-area A's header and follows *its* `alt_layout` to reach sub-area B.

To redirect the player directly to sub-area B, rewrite the entry header's pointers
to sub-area B's values (skipping the visit to A entirely). To trace the full chain,
walk from the entry header through successive sub-area headers, using a visited-set
keyed on `header_offset` to stop on loops (see "Two-way loops" note above).

#### Redirecting a Junction Destination

To change where a header's junction leads, overwrite these 4 bytes plus one nibble:

| Target Bytes | Source Value |
|-------------|--------------|
| header + 0..=1 | new `alt_layout` (little-endian, `$A000–$BFFF`) |
| header + 2..=3 | new `alt_objects` (little-endian, `$C000–$DFFF`) |
| header + 6, bits 0-3 | new `alt_tileset` |

**Byte 6 caveat**: bits 4-7 carry unrelated state (scroll lock flag, etc.).
Read-modify-write: `byte6 = (byte6 & 0xF0) | new_tileset`.

**File offset of a header**: the entry-point header sits at the file offset of the
level's `lay_ptr`, i.e. `layout_file_offset(lay_ptr, tileset)` from
`tools/rom_map.py` (uses `PAGE_A000_BY_TILESET[tileset]`). For nested sub-areas,
resolve each `alt_layout` through its own `alt_tileset` before indexing.

**Working example** (W8 Hand → 3-7 coin heaven, from `hand_rooms.rs`):
- 8-Hnd1 main header at file `0x27D50`, vanilla bytes `17 BE CF D0 63 0B CB 0B 81`.
- Overwrite bytes 0..=3 with `4F AB 89 CE` (`alt_layout=$AB4F`, `alt_objects=$CE89`).
- Overwrite byte 6 low nibble: `0x0B` (preserves upper nibble = 0).
- Result: entering 8-Hnd1 and triggering its junction lands directly in the
  cloud-tileset coin-heaven room at `$AB4F` / `$CE89` / ts=11 in PRG019.

#### Junction Spawn Positions (Group 7 Command Decode)

Sources: southbird disasm `prg030.asm` (LevelLoad, layout parse loop),
`prg014.asm` (`LoadLevel_StoreJctStart`, CPU $DFD1), `prg026.asm`
(`Level_JctCtl_Do` $A9CD, `LevelJct_General` $AA87), `smb3.asm` RAM map.

**Where spawn data lives:** in the *source* area — the area the player is
leaving. A Group 7 command (`byte0 & 0xE0 == 0xE0`) is 3 bytes; whenever an
area's layout is parsed, each of its junction commands fills one slot of two
16-entry SRAM arrays:

```
idx = byte0 & 0x0F                 ; slot index
Level_JctYLHStart[idx] = byte1     ; $7F54-$7F63
Level_JctXLHStart[idx] = byte2     ; $7F64-$7F73
```

| Byte | Bits | Meaning |
|------|------|---------|
| byte1 | 0-3 | `Level_PipeExitDir` (exit animation; >= 3 also skips X centering) |
| byte1 | 4-6 | Y start index into `LevelJct_YLHStarts`/`LevelJct_VertStarts` (PRG026 $AA77/$AA7F) |
| byte1 | 7 | Destination is vertical mode |
| byte2 | 0-3 | Spawn X-Hi (destination screen number) |
| byte2 | 4-7 | Spawn X-Lo (tile column within screen; engine ORs `#$08` to center unless ExitDir >= 3) |

**Order of operations makes these *source* data:** on a pipe/door transition,
`HandleLevelJunction` (PRG026 $A930) calls `Level_JctCtl_Do` — which swaps the
layout pointers (`Level_JctInit`) *and immediately* computes the player's new
position from the slot arrays — and only afterwards jumps to display
preparation (PRG030 $897B), where the destination layout gets parsed. So the
slot values consumed by a transition are the ones filled when the **source**
area was parsed. Each area's junction commands define where the player appears
in the *destination* of transitions **out of** that area.

**Which slot is used:** `LevelJct_General` indexes the arrays with
`Player_XHi` — the screen the player occupies at the pipe/door (for a vertical
source area, a Y-progress value via `LevelJct_GetVScreenH` instead). Vanilla
contract: a pipe on screen N of area X requires X's own layout to contain a
junction command with `byte0 & 0x0F == N`, whose bytes 1-2 give the arrival
position in X's `alt_*` destination. (Verified across 5-3/6-6/7-5/7-7: each
main area's single junction command slot equals its exit pipe's screen.)
`LevelJct_GenericExit` (JctCtl=4) does NOT use the slot arrays at all: it
loads the world-keyed hardcoded destination (`LevelJctGE_*` tables) and sets
fixed spawn constants (`Player_X=$28`, `Player_Y=$80`, `Player_YHi=1`,
`PipeExitDir=1`, never vertical) — which is why an area can exit via a
`100xx` pipe without defining any junction commands (e.g. 4-3's interior,
which has zero junction commands and a null alt pointer).

**Consequence for redirects:** retargeting header X's `alt_*` pointers moves
the destination but the arrival position still comes from X's own junction
command. To land correctly in a new destination D, also overwrite bytes 1-2 of
X's junction command (at slot = X's pipe screen) with values valid for D —
e.g., the bytes of the command that vanilla-jumped into D. The slot nibble in
byte0 stays untouched (it matches X's pipe position). Because every transition
reads slots from the most recent parse (the source area's), redirected
pairings cannot interfere with each other's slots.

**`Level_JctCtl` values** (set by pipe/door code, dispatched via
`Level_JctCtl_Do` PRG026 $A9CD): 0 none, 1 init, 2 Big Question Block bonus
area (per-world hardcoded tables `LevelJctBQ_*`), 3 general (follows header
`alt_*` chain), 4 generic exit, 5 special Toad House (1-3 whistle). `$80` =
reuse current `Level_AltLayout`/`Level_AltObjects` values.

**Pipe encoding** (`Level_PipeMove`, bit7 clear = entering): bits 2-4 select
`001` exit level (world-map pipes), `010` Big Q Block area (JctCtl=2), `011`
general junction (JctCtl=3), `100` generic exit area (JctCtl=4), `101`
in-level transit (W7 pipe mazes; no junction — same area).

**Generic exit area (JctCtl=4):** hardcoded per-world tables at PRG026
`LevelJctGE_Layout`/`_Objects`/`_Tileset` ($AB17/$AB27/$AB37) — every world
uses the shared plains `W503_End` area except W4 (`GenericW4L`). Levels ending
in a `100xx` pipe bypass the header chain entirely on exit.

**Header load during a junction** (`LevelLoad` PRG030 $97B7): when
`Level_JctCtl != 0` the loader still reads the target header but **skips**
byte 4's vertical-start (bits 5-7) and byte 8's timer (bits 6-7) — the running
clock persists across junctions — while music (byte 8 bits 0-3), init action
(byte 7 bits 5-7), palettes, and size are re-read from the target header.

#### Big [?] Block Bonus Areas

Sources: southbird disasm `prg026.asm` (`LevelJct_BigQuestionBlock`),
`prg008.asm` (`Player_DoSpecialTiles`, `PipeEntryPrepare`), `prg005.asm`
(`ObjInit_BigQBlock`), `prg030.asm` (`LevelLoad`), `smb3.asm` tile constants.

Eight bonus *areas* — not eight rooms. Each is a multi-screen level that may
hold several one-screen rooms, and the screen you land on picks the room.

| Table | File offset | CPU (PRG026) | Size |
|---|---|---|---|
| `LevelJctBQ_Layout` | 0x3491B | $A90B | 8 words |
| `LevelJctBQ_Objects` | 0x3492B | $A91B | 8 words |
| `LevelJctBQ_Tileset` | 0x3493B | $A92B | 8 bytes (all 14 in vanilla) |

**Which area** — `LevelJct_BigQuestionBlock` indexes all three with `LDY
World_Num` (the randomizer replaces this with a level-identity lookup, see
`qol/big_q.rs`). The layout is read from whichever bank `PAGE_A000_ByTileset`
maps for the tileset byte, so an area's layout need not live in PRG013; the
object stream always comes from PRG006, which `LevelLoad` maps unconditionally
(`LDA #6 / STA PAGE_C000`) right before `JSR LevelLoad_CopyObjectList`.

**Which room inside it** — the arrival position comes from the *source* level's
own junction command (see "Junction Spawn Positions"): `Level_JctXLHStart[slot]`
= `(col << 4) | screen`. 5-2's slot-4 command at **0x1A807** is `E4 02 73`, and
BigQ5's 3-Up block sits at screen 3 column 7. An object entry's X-byte
(`(screen << 4) | col`) and the junction's byte2 are nibble-swaps of each other,
which makes "aim this pipe at that block" a one-byte edit.

**The return position is supplied by the bonus area, not the host.** On the way
out, `LevelJct_BigQuestionBlock` restores the layout pointers and then falls into
the same code the entry uses, reading `Level_JctXLHStart[Player_XHi]` — indexed
by the screen the player occupies *in the bonus room*. Every vanilla area
therefore carries one group-7 command per room screen, and the slots line up
exactly with where its blocks are:

| Area | Block screens | Junction slots |
|---|---|---|
| BigQ2 | 1 | 1, 4 |
| BigQ3 | 1, 4, 5 | 1, 4, 5 |
| BigQ4 | 2, 3 | 2, 3 |
| BigQ5 | 3, 7 | 3 (`61 65`), 7 (`42 E5`) |
| BigQ6 | 3, 5, 6 | 3, 5, 6 |
| BigQ7 | 4, 6 | 4, 6 |
| BigQ8 | 1, 4 | 4 |

A room whose screen has no such command returns the player to whatever stale
value that slot happens to hold — and if that value has byte1 bit 7 set, the
host area is re-entered in vertical mode, giving correct collision with the
wrong graphics.

**Getting back out needs no special tile.** `LevelJctBQ_Flag` is toggled on
entry and off on exit. While it is set, the vertical-pipe path ANDs the pipe
tile index with 1 (`PRG008_BCC4`, just before `PRG008_BCD6`) and the horizontal
path forces type 0 (just before `PRG008_BCA4`), which collapses all four
vertical pipe-1/pipe-2 end tiles onto the Big [?] junction type — so *any*
ordinary pipe in the room returns the player to the host level.

**Outside a bonus area the pipe type is the metatile.** The engine computes
`$B0 - tile` and uses the result >> 1 as the type:

| Tile | Name | Junction type |
|---|---|---|
| $AD / $AE | `TILE1_PIPETB1_L/R` | alt level (exit to map, or general junction) |
| $AF / $B0 | `TILE1_PIPETB2_L/R` | **Big [?] area** (JctCtl=2) |
| $B1 / $B2 | `TILE1_PIPETB3_L/R` | not enterable |
| $B3 / $B4 | `TILE1_PIPETB4_L/R` | within-level transit |
| $BD / $BE | `TILE3_PIPETB5_L/R` | exit to common end area (gated per tileset) |
| $B5 | `TILE1_PIPEH1_B` | horizontal, alt level |

`PipeTile_EnableByTileset` (PRG008, indexed by `Level_TilesetIdx`) gates only
the last two rows; $AD-$B4 are live in every tileset.

So converting an ordinary pipe into a Big [?] pipe is a layout edit ($AD/$AE →
$AF/$B0) **plus** a group-7 junction command at `slot == the pipe's screen` —
without one, the arrival reads a stale slot from a previous parse.

**One block per screen, once per world.** `BigQBlock_GotIt` (`$07E2`) is an
8-bit mask indexed by the block's `Objects_XHi` — its *screen*. Vanilla clears
it on world entry (`PRG030_84A0`), on returning to the map dead, and on game
over; `ObjInit_BigQBlock` spawns a block whose bit is set in its opened frame.
Two rooms on the same screen number share one bit. **The randomizer also clears
it on every level entry from the map** (`qol::big_q` Part A), so the bit lasts
one visit: piping out of the room and back in still finds the block opened,
but no other level's room can empty it.

**Vanilla reaches 11 of the 15 blocks.** Counting `OBJ_BIGQBLOCK_*` entries per
area: W1 0, W2 1, W3 3, W4 2, W5 2, W6 3, W7 2, W8 2. Eleven levels have a Big
[?] pipe (3-5, 3-9, 4-F2, 5-2, 5-5, 6-3, 6-9, 6-10, 7-F1, 7-8, 8-1), so W1's
empty area, W2's whole area (no W1/W2 level has such a pipe) and one spare room
each in W3/W4/W8 are never opened.

**The pipe is not always in the area the level's map tile enters.** Ten of the
eleven hosts carry their Big [?] pipe in their entry area, so `Level_ObjPtrOrig`
at the pipe equals the pointer-table `obj_ptr`. **7-F1 does not:** its map entry
is layout $B28E / objects $D4E4, and the junction command `E6 02 16` (0x2B47E,
CPU $B46E) lies in the *alternate* area $B3CB, whose objects are the shared
`Empty_ObjLayout` ($C006). Anything that identifies the host from
`Level_ObjPtrOrig` alone therefore fails for 7-F1 and must fall back to the
map-entry pointer saved at level init. (6-9's pipe is likewise outside its entry
area, in the donated interior $C60E — but that pointer is distinct, so it still
identifies the level.)

**"Unused Level 5" (TCRF)** is a ninth, fully unreferenced set: eight Big [?]
rooms, one per screen 0-7, every block a Tanooki Suit ($98).

| Part | File offset | CPU | Bank | Bytes |
|---|---|---|---|---|
| Layout | 0x2B764 | $B754 | PRG021 (fortress tileset 2) | 294 |
| Objects | 0x0D411 | $D401 | PRG006 | 26 |

**Screen 2 is shipped modified.** Its two `Coin` commands at 0x2B7C0 and
0x2B7C3 are retyped to note blocks (`LoadLevel_BlockRun`, byte2 `$80` → `$60`)
and moved to rows 20/15 whenever a Big [?] host draws an Unused Level 5 room —
see `SCREEN2_NOTES` in `big_q_rooms.rs`. Vanilla screen 2 arrives down a shaft
(columns 1-4) that runs unbroken to the floor while its block sits at row 10,
column 10, so a player who does not drift right through the rows 8-10 gap during
the fall lands with nothing to climb and leaves the room unspendable. The note
blocks are the climb. `$2E` is solid here because solidity is
`tile >= Tile_AttrTable[quadrant]` and tileset 2's quadrant-0 root is `$11`;
`Level_ActionTiles` handles the bounce and is tileset-independent. No vanilla
fortress-tileset level places one, so this is the first.

Neither address appears in the world pointer tables (0x19438–0x19C00) or as a
header alt pointer. Loaded normally its pipes exit to the world map, which is
what TCRF describes; reached through a Big [?] junction the flag rule above
turns them into return pipes. `testrom --bigq-unused5 <screen>` points all
eight table entries at it and aims 5-2's pipe at one room.

Unlike the per-world areas it carries **no group-7 commands at all**, so it
supplies no return position — see `UNUSED5_ARRIVALS` and
`UNUSED5_SPARE_COMMANDS` in `testrom.rs` for the arrival aims and for how a
return junction is written into it. Its layout stream is byte-tight (terminator
at 0x2B889, World 8's fortress layout at 0x2B88A), so a junction command has to
replace an existing command. Per-room command budgets, from parsing the stream
with the fortress tileset's sizes:

| Screen | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---|---|---|---|---|---|---|---|
| Commands | 10 | 5 | 10 | 4 | 21 | 22 | 4 | 8 |
| Bytes | 35 | 18 | 36 | 14 | 66 | 69 | 15 | 31 |

Wiring all eight rooms costs 24 bytes, so deleting any one of screens 0, 2, 4, 5
or 7 pays for the other seven with room to spare.

**Its palette index is the placeholder.** Header byte 5 bits 0-2 select the BG
palette within the tileset, and the loader re-reads palettes from the target
header on a junction — so one byte recolours the whole area. Unused Level 5
carries index 6, which in the fortress tileset is shared with exactly one other
level, `Empty`; that is why it renders in black and white. Indices real
fortress-tileset levels use:

| Index | Used by |
|---|---|
| 0 | most mini-fortresses — 3-F1, 4-F1, 8-F, the W5 towers, several alt areas |
| 1 | Koopaling throne rooms (1-K … 7-K), paired with object palette 10 |
| 3 | World 3's fortresses (3-F2, 3-F1A, 3-F2A) |
| 4 | 1-F, 4-F2, 5-F1/F2, 6-F1, 7-F1/F2, 8-FA, Bowser's castle |
| 6 | `Empty` and this level only — the placeholder |

**Variable-command sizes are per tileset.** `game.xml` in the southbird disasm
carries them: a `<generator>` whose `<param>` is commented `<!-- 1 -->` reads a
fourth byte. Fortress (tileset 2) four-byte generators are 13, 14, 35-42, 46-48,
57; Plains is 11, 12, 35-42. Parsing a layout with the wrong set desyncs
silently and the stream still appears to terminate.

#### OBJ_TREASURESET (0xD6) — Treasure Box Items

A `0xD6` entry in an enemy data stream sets the contents of the next
`OBJ_TREASUREBOX` (`0x52`) that spawns. The 3-byte layout is the same as any enemy
entry, but the Y-byte encodes the **item ID**, not a row position:

| Byte | Meaning |
|------|---------|
| 0 | `0xD6` (object ID) |
| 1 | `(screen << 4) \| col` (position X-byte) |
| 2 | Item ID (vanilla uses mushroom=0x01, flower=0x02, leaf=0x03, etc.) |

A complete treasure room is a 3-entry enemy stream:
```
D6 <xy> <item>   ; item setter
52 <xy> <xy>     ; OBJ_TREASUREBOX sprite
BA <xy> <xy>     ; OBJ_TREASUREBOXAPPEAR event
FF               ; terminator
```

**All 5 `OBJ_TREASURESET` chests in the vanilla ROM** (item byte offsets,
randomized by `items::randomize` via a hardcoded `TREASURE_CHEST_OFFSETS` list in
`src/randomize/items/mod.rs` — no auto-discovery):

| Y-byte offset | Sub-area enemy_ptr | Vanilla item | Where |
|--------------|-------------------|--------------|-------|
| `0x0C427` | `$C414` | MusicBox (0x0D) | Princess cutscene chest |
| `0x0CE9F` | `$CE89` | Cloud (0x07) | 3-7 coin-heaven sub-area |
| `0x0D0E2` | `$D0CF` | Leaf (0x03) | Shared 8-Hnd1/2/3 treasure room |
| `0x0D36A` | `$D351` | Whistle (0x0C) | 1-F's sub-area — the warp-whistle chest |
| `0x0DA3F` | `$DA29` | Star (0x09) | Star chest |

`0x0D36A` is the one worth naming: that chest sits in 1-F's sub-area, in the
room the level's *secret exit* reaches, so it can be taken without fighting
Boom-Boom — which is why whether the detour pays depends entirely on what
randomization put in it. `items::ONE_F_CHEST_ITEM` names the offset for readers
(the oracle king reads it back), and `overworld_writer`'s `one_f_world` reports
which world the deal put that fortress in.

Any new chest (e.g. via cloning an enemy stream or redirecting a junction) must
have its new Y-byte offset appended to `TREASURE_CHEST_OFFSETS` or it will stay
stuck on its vanilla value across every seed.

#### Reusable Sub-Area Destinations

Known sub-areas that work cleanly as redirect targets (verified playable):

| Destination | Target | Notes |
|-------------|--------|-------|
| 3-7 Coin Heaven | `alt_layout=$AB4F`, `alt_objects=$CE89`, `ts=11` | Vanilla D3 autoscroll at file `0x0CE9A` — NOP to disable (done by `autoscroll::disable_autoscroll`). Contains the Cloud chest at `0x0CE9F`. |

#### Enemy Data Pointers: Entry vs Sub-Area

Each level has TWO sources of enemy data:

1. **Pointer table `obj_ptr`** (ObjSets word): The enemy data used when entering the
   level from the world map. This is what the game loads first.
2. **Previous header's `alt_objects`** (bytes 2-3): When transitioning to a sub-area,
   the game loads enemies from the parent header's `alt_objects` pointer.

These are usually **different pointers**. A fortress entry might have `obj_ptr=0xD32B`
(containing Boom-Boom) while its layout header has `alt_objects=0xD351` (pointing to
the sub-area's enemies). The Boom-Boom enemy is often in a sub-area reached via
header chain, not in the entry point's `obj_ptr`.

#### Fortress Detection via Sub-Area Tracing

To identify all fortress/boss levels, you must check for Boom-Boom enemies
(IDs 0x4A, 0x4B, 0x4C) in BOTH:

1. The pointer table entry's `obj_ptr` enemy data
2. All sub-area headers' `enemy_ptr` enemy data reachable from the entry point

The `tools/rom_map.py` `build_level_groups()` function implements this by:
- Building a `(tileset, layout_cpu)` index across all parsed level regions
- For each pointer table entry, finding its entry-point level via the index
- Following the header chain (`alt_layout`/`alt_tileset`) to trace all sub-areas
- Scanning all enemy pointers (both obj_ptr and sub-area enemy_ptrs) for boss IDs

#### Boom-Boom Groups (13 total in unmodified ROM)

These are all pointer table entries whose level group contains a Boom-Boom enemy,
identified by `level_groups` in `tools/rom_map.json`:

| World Refs | Region | Detection Method |
|-----------|--------|-----------------|
| W1[11], W3[34] | Dungeon (TS2) | W1[11] obj_ptr has Boom-Boom; W3[34] shares segment |
| W2[13] | Desert (TS9) | obj_ptr has Boom-Boom |
| W3[13], W5[12] | Dungeon (TS2) | W3[13] obj_ptr has Boom-Boom; W5[12] shares segment |
| W4[9] | Dungeon (TS2) | obj_ptr has Boom-Boom |
| W4[16], W8[26], W8[40] | Dungeon (TS2) | W4[16], W8[26] obj_ptrs; W8[40] is Bowser |
| W5[31] | Dungeon (TS2) | obj_ptr has Boom-Boom |
| W6[9], W6[48], W7[40] | Dungeon (TS2) | W6[9], W6[48] obj_ptrs; W7[40] shares segment |
| W6[27] | Ice/Sky (TS4/12) | Sub-area enemy_ptr 0xCACE has Boom-Boom |
| W7[5] | Dungeon (TS2) | obj_ptr has Boom-Boom |
| W8[8,17,18,28,35] | Underground (TS14) | Sub-area enemy_ptr 0xD528 has Boom-Boom (tanks) |
| W8[7] | Ship (TS10) | Layout header enemy_ptr 0xDA1F has Boom-Boom |
| W8[10] | Ship (TS10) | Layout header enemy_ptr 0xDA24 has Boom-Boom |
| W8[36] | Ship (TS10) | Layout header enemy_ptr 0xDA1A has Boom-Boom |

**Entries that leak if only checking entry-point obj_ptr:**
W3[34] (ts=2), W5[12] (ts=2), W6[27] (ts=12), W7[40] (ts=2), W8[7] (ts=10),
W8[10] (ts=10), W8[36] (ts=10) — these 7 entries have no boss in their obj_ptr
enemy data and would incorrectly appear in `collect_shuffleable()` as regular levels,
causing tileset leakage when shuffled.

#### Boom-Boom Boss Rooms: Floating Platforms (researched 2026-11-17)

Every fortress boss room has the same shell. It is one screen wide, the
screen Boom-Boom is placed on. Column 15 is a wall (generator `$E8`), the
ceiling is row 15 and the floor is row 25, except in 3F2 and 8F1, where it
is row 26 (Boom-Boom stands one row lower there too). Mario
comes in from the left. A jumping Boom-Boom stands on the floor at column 12
or 13. The floating platforms are ordinary layout commands
`[row, screen<<4|col, $E0, width-1]`, a run of fortress blocks (TS2), at rows
19-22. Moving one means rewriting `b0`'s low 5 bits and `b1`, in place, with
no change to the stream's length. Found with `rominfo --level` plus the
`terrain_render` instrument:

| Fort | Boss area/screen | Platforms (row, col, width) |
|------|------------------|-----------------------------|
| 1F | 0 / 9 | none |
| 2F | 0 / 10 | none (desert, TS9) |
| 3F1 | 0 / 10 | none |
| 3F2 | 1 / 5 | (20,4,1) (21,11,1) |
| 4F1 | 0 / 8 | (21,6,3) |
| 4F2 | 0 / 8 | (21,2,2) (21,11,2) (22,7,1) |
| 5F1 | 1 / 3 | none |
| 5F2 | 0 / 4 | none |
| 6F1 | 0 / 7 | (22,4,1) (22,10,1) |
| 6F2 | 1 / 1 | (21,4) (19,8) (22,11), TS12 group-3 shapes `$10`/`$13`, 3-byte |
| 6F3 | 0 / 10 | (19,5,1) (19,10,1) (22,3,1) (22,8,1) (22,12,1) |
| 7F1 | 0 / 6 | none |
| 7F2 | 1 / 3 | (22,3,1) (22,7,1) (22,11,1) |
| 8F1 | 0 / 14 | none |
| 8-Navy, 8-Air, 8-STnk | 1 / 0 | none (TS10, one-screen sub-area, 13 three-byte commands) |

The three World 8 rooms are byte-identical boxes. A fourth copy, 8-Tank's room
(boss: Boomerang Bro), is laid out at the same place. The four streams sit back
to back at 0x2FD1D..0x2FDE0, 49 bytes each. Every one of the 13 commands draws
structure: the background fill, the ceiling, two walls, the seven 2-wide floor
pieces (`[$19, col, $61]`) and two ceiling-hole edges. None can be removed.

When Boom-Boom dies it turns into the `?` ball (`BoomBoom_Death`, PRG003
`$AE95`) where it stands. The ball then falls under `Object_Move`, so it can
land on a platform.

`2F`'s room is the same shape (the render shows it open at rows 16-25), built
with desert generators.

**Commands that can be stolen for a platform.** A command must sit in the same
area as the room, because its position is relative to that area's stream. The
search: take each command out in turn, reload the area with the terrain
loader, and compare the tile grid.

- *Fully overdrawn* (no tile changes when removed), 4 bytes, in a
  boss area: 1F `0x2A99E`, 5F2 `0x2A870`, 8F1 `0x2BA21` and `0x2BA85`.
  5F2's is not usable as it stands: it comes before the command that fills the
  room's background, so a platform written there is painted over. Swapping it
  with a later command of the same size would fix that. Also,
  outside an empty room: 4F2 `0x2B65B`, and 6F2 `0x22C4D`, `0x22C6E`, `0x22CD2`.
- *Three-byte solid shapes in TS2*: group-0 fixed shape `$02` is the
  Rotodisc pivot block. It draws one solid tile `$9E`, and every one sits
  under a Rotodisc object, so the ones in place cannot be taken. Group-1
  `$1n` is a run of `n+1` bricks (breakable). Group-1 `$8n` is a run of
  coins (tile `$40`, not solid). Rewriting `b2` turns a coin run into a brick
  run in place, at the same length. The group-1 shape list is the
  `LoadLevel_Generator_TS2` jump table in `prg021.asm` (index 15 = bricks,
  16 = `?` with coin, 22 = coins).
- 5F1's boss area holds seven coin-run commands in its first screen, plus three
  hidden 1-up blocks. 3F1 and 7F1 have only window decorations (fixed shape
  `$00`, tile `$43`, not solid). 2F (TS9) was not decoded.

Identifying the 17 fortress/boss entries was harder than expected. This section
documents the approaches tried, why they failed, and what was ultimately chosen.
This is essential context if revisiting dynamic detection or implementing sub-area
shuffling in the future.

**Approach 1: obj_ptr range heuristic (`obj >= 0xD000`)**

The initial approach assumed fortress entries always have `obj_ptr >= 0xD000`. This
is wrong — many regular action levels also have enemy data in the $D000+ range
(e.g., World 2 desert levels, World 4 giant levels, World 8 tanks/ships). This
produced both false positives (regular levels flagged as fortresses) and false
negatives (fortresses with $C000-range obj_ptrs missed). The root cause of the
"fortress tileset leaking" bug: 7 entries with Boom-Boom only in sub-area enemy
data were not detected as fortresses and ended up in the regular level shuffle pool.

**Approach 2: Dynamic enemy scanning of entry-point obj_ptr only**

Scanning each entry's `obj_ptr` enemy data for Boom-Boom IDs (0x4A, 0x4B, 0x4C)
correctly identifies 10 of the 17 fortress entries but misses the 7 listed above
where Boom-Boom lives in a sub-area reached via junction. This approach is necessary
but not sufficient.

**Approach 3: Forward scanning past 0xFF terminators (sub-area tracing in Rust)**

After scanning the entry-point's enemy data, continue scanning forward past 0xFF
terminators to find sub-area headers and check their `enemy_ptr` fields for
Boom-Boom. This was implemented in `levels.rs` as a `has_boomboom_in_sub_areas`
helper (long since deleted — the approach failed, see below).

**Why it failed:** There is no reliable way to know where one level's sub-areas end
and another level's data begins. Level data regions pack multiple levels contiguously,
and sub-areas can cross tilesets (e.g., W2 Pyramid exterior is tileset 9 but interior
is tileset 3). Forward scanning within a single region inevitably crosses into other
levels' data, producing massive false positives. In testing, this identified **58
entries** as fortresses instead of the correct 17.

**Approach 3b: Sub-area boundary detection heuristics**

Attempted to detect sub-area boundaries using:
- Q-Ball (0x4A) as an end marker: **Zero** Q-Ball objects exist in ROM enemy data.
  Q-Ball is spawned by code when Boom-Boom is defeated, never placed as an enemy.
- Command count limits (break at >700 commands): Helps filter garbage data past
  real level regions but doesn't solve the inter-level boundary problem.
- Empty segment detection (0-command levels with invalid enemy_ptr): Filters some
  garbage but insufficient for general boundary detection.

None of these heuristics reliably distinguish "sub-area of current level" from
"start of next level."

**Approach 4: Header-chain tracing in rom_map.py (chosen for tooling)**

The `build_level_groups()` function in `tools/rom_map.py` follows the header chain:
each 9-byte header has `alt_layout` (bytes 0-1), `alt_objects` (bytes 2-3), and
`alt_tileset` (byte 6, bits 0-3) pointing to the next sub-area. The function:

1. Builds a `(tileset, layout_cpu)` → level_dict index across all parsed regions
2. For each pointer table entry, looks up its entry-point level in the index
3. Follows the header chain (`alt_layout`/`alt_tileset`) until a dead end or loop
4. Only follows when `junction_count > 0` (dead alt_layout pointers otherwise)
5. Uses a visited set by `header_offset` to prevent infinite loops

This correctly handles cross-tileset sub-areas (e.g., W2 Pyramid: tileset 9 →
tileset 3) that the old contiguous-segment heuristic missed entirely.

**Known false positive**: The W8 layout at `lay=0xB0F7` groups 5 entries
(W8[8,17,18,28,35]) whose sub-area chain eventually reaches an enemy segment
containing Boom-Boom. However, none of these map tiles actually lead to a
Boom-Boom fight in gameplay. This layout's sub-area data overlaps with other
levels' sub-areas in the data stream — the grouping algorithm cannot distinguish
"reachable via junction" from "happens to follow in the byte stream." This group
is excluded from FORTRESS_ENTRIES.

**Approach 5: Hardcoded constant (chosen for Rust implementation)**

Given that the ROM is fixed (USA Rev 1) and the fortress set never changes, all
17 entries are hardcoded as `FORTRESS_ENTRIES` in
`src/randomize/rom_data/tables.rs`. This is consistent with the existing
`AIRSHIP_ENTRIES` and `BOWSER_ENTRY` patterns.
The values were derived from `rom_map.py`'s `build_level_groups()` analysis and
manually verified against known gameplay.

**Bowser's castle exclusion:** W8[40] (`BOWSER_ENTRY` constant, `(7, 40)`) is
excluded from shuffling. The game ending
sequence is hardcoded to trigger from this specific level — shuffling it to another
map slot would make the game unwinnable. This exclusion is separate from the
`FORTRESS_ENTRIES` filter (which also excludes W8[40] as a Boom-Boom group member).

If dynamic detection is ever needed (e.g., for ROM hacks with modified fortress
placement), Approach 4 is the correct foundation — but it requires the full
level-group analysis that `rom_map.py` provides, not the simplified forward
scanning attempted in Approach 3.

#### Sub-Area Structure: Notes for Future Shuffling

If sub-area shuffling is implemented in the future, the following structural
details are important.

**Sub-area composition of fortresses:**

Fortresses typically contain 2-4 areas connected by pipe/door junctions:
- Area 0: Entry room (referenced by pointer table, has its own enemy data via obj_ptr)
- Area 1-N: Sub-rooms reached via junction commands in the layout data
- Final area: Boss room containing Boom-Boom (enemy data via that area's header enemy_ptr)

Example: World 3's second fortress (W3[34]) has 4 areas — Mario starts in area 0,
travels through 2 intermediate rooms via pipe transitions, and reaches the Boom-Boom
boss in area 3.

**What makes a sub-area shuffleable:**

Not all sub-areas are interchangeable. Constraints include:
1. **Tileset compatibility**: Sub-areas specify their own tileset via `alt_tileset`,
   but the graphics (CHR banks) must be loaded for that tileset. Cross-tileset
   sub-areas work because the game reloads the CHR bank during transition.
2. **Enemy data coupling**: Each sub-area gets its enemies from the parent header's
   `alt_objects`. The enemies must make sense for the tileset and room geometry.
3. **Header chain consistency**: Sub-areas are linked by `alt_layout`/`alt_tileset`
   in each header. Reordering sub-areas requires updating these pointers in the
   parent headers. The parent's junction count must match the number of transitions.
4. **Boss room preservation**: The final sub-area (boss room) must always contain
   a Boom-Boom enemy for the fortress to be completable.
5. **Shared segments**: Multiple pointer table entries can share the same entry-point
   header (e.g., W1[11] and W3[34]). Modifying shared data affects all entries
   that reference it.

**Data available for sub-area analysis:**

`tools/rom_map.json` `level_groups` contains per-group:
- `sub_areas`: list of all areas in the group, each with `header_offset`,
  `layout_cpu`, `enemy_ptr`, `screens`, `command_count`, `junction_count`,
  and boss flags (`has_boomboom`, `has_koopaling`, `has_bowser`)
- `world_refs`: which pointer table entries share this level group
- `entry_obj_ptrs`: enemy data pointers for the entry points

**Simplest sub-area shuffle approach:**

Rather than shuffling individual sub-areas (which requires solving all the
constraints above), shuffle entire "fortress interiors" as atomic units. This
is what `randomize_fortresses()` already does — it swaps the complete
(obj_ptr, lay_ptr, tileset) tuple between fortress map slots. The entire level
including all its sub-areas moves as one piece. This is safe because:
- The layout data stream is read-only (not modified, just re-pointed)
- The pointer table entry carries the tileset with it
- All sub-areas follow the entry point in the data stream and move with it

For more granular sub-area shuffling (e.g., mixing rooms between fortresses),
the junction target problem must be solved — likely by rewriting layout data
to reorder sub-area headers in the stream, which requires careful management
of the limited space in each tileset's data region.

---

## Enemy / Object Data

| File Offset | Size | Description |
|------------|------|-------------|
| 0x0BFD8–0x0E00D | ~8.2 KB | Enemy/object data for all levels (PRG006) |

### Data Format

The enemy/object data is a sequence of **segments** separated by `0xFF` terminators.
Each segment represents one level's (or sub-area's) object set:

```
[0xFF]                          ; Terminator / separator
[page_flag]                     ; 1 byte: page/screen flag (usually 0x00 or 0x01)
[obj_id] [x_pos] [y_pos]       ; 3 bytes per object entry
[obj_id] [x_pos] [y_pos]       ; ...repeated for each object
...
[0xFF]                          ; Terminator
```

Each entry is exactly **3 bytes**: object ID, X position, Y position.
The leading `0xFF` bytes at the start of the block are empty/unused segments.
Per-level object files in the disassembly (e.g. `PRG/objects/1-1.asm`) confirm this format.

### Position Byte Resolution

The X and Y bytes are **tile-resolution** (1 unit = 16 pixels = 1 tile column/row).
There is no sub-tile granularity in the data byte itself. To shift a sprite by
less than one tile, the spawn code in PRG must be patched to bias the in-RAM
pixel position after the data is read.

### Per-ID Sprite Anchoring Quirks

Some object sprites render with a hardcoded pixel offset from their data-byte
anchor — meaning the sprite does not appear centered on the (X, Y) tile in the
data. When randomization swaps an enemy whose anchor convention differs from
the slot's original tenant, the replacement looks visually offset.

Known cases:

- **`OBJ_BIGREDPIRANHA` (0x7F)** — sprite renders approximately **8 pixels
  (½ tile) right** of its data X. When BRP is randomized into a slot that
  previously held a different piranha (e.g. `OBJ_VENUSFIRETRAP` 0xA6 in 1-1),
  the BRP head visibly leans right of the pipe. Decrementing the data X by 1
  overshoots in the opposite direction by the same ~½ tile (verified by
  comparing X+0, X−1, X−2, X−3 test ROMs). A correct fix would require a
  6502 patch in PRG004 (where IDs 0x6C–0x8F live) to add +8 to the sprite's
  pixel X at spawn — not implemented; the cosmetic offset is left as-is.

- **`OBJ_BOSSATTACK` (0x75)** — these are the **Bowser-statue fireballs**
  in 8-Bowser, NOT a generic boss attack despite the name. Per the
  southbird disasm at `PRG/prg004.asm:455`:
  > "NOTE: This initialization state is used ONLY for the in-level Bowser
  > Fireballs (that you see just prior to Bowser himself), even though
  > this object is actually intended for use by Bowser or the Koopalings
  > as a respective attack."
  >
  At spawn, `ObjInit_BossAttack` (prg004.asm:453) sets XVel toward player
  (±0x10), Var5 = Var4 = 2, and queues the flame sound. They arc toward
  the player. There is no separate "statue" object — the statue head is
  drawn by background art at the spawn position.

### Enemy Data Segment Layout (8-Bowser, 5-F2)

These two segments have known "shooter/projectile" layouts where the
projectile origins line up with visible-art statue or podoboo positions.
Documented here because randomization must respect the position pool,
not just the obj_id, to keep the visuals coherent.

#### 8-Bowser Sub-Area 1 (file offset `0xD61B`, 14 entries)

The pre-Bowser corridor. Vanilla:

| # | Offset | ID | X | Y | Role |
|---|--------|----|----|----|------|
| 0 | 0xD61C | 0x3F | 0x04 | 0x18 | DryBones |
| 1 | 0xD61F | 0x3F | 0x0A | 0x18 | DryBones |
| 2 | 0xD622 | 0x8C | 0x16 | 0x10 | ThwompRightSlide |
| 3 | 0xD625 | 0xD0 | 0x40 | 0x15 | CFIRE_LASER (statue 1) |
| 4–7 | … | 0x75 | 0x62–0x7E | 0x15–0x17 | Fireballs |
| 8 | 0xD634 | 0xD0 | 0xA3 | 0x16 | CFIRE_LASER (statue 2) |
| 9–13 | … | 0x75 | 0xD1–0xE5 | 0x14–0x17 | Fireballs |

**9 known laser-capable statue positions** (empirically derived by
diffing 21 fred-randomizer outputs — fred ships a curated table; we
lifted these from observed laser placements):

```
(0x40, 0x15)   (0x45, 0x16)   (0x4C, 0x14)   (0x52, 0x15)
(0x7C, 0x11)   (0xA3, 0x16)   (0xA9, 0x13)   (0xB0, 0x13)   (0xBC, 0x13)
```

Vanilla uses `(0x40, 0x15)` and `(0xA3, 0x16)`. The other 7 are
"shootable but vanilla-decorative" — the level art has a statue head
there but no `CFIRE_LASER` entry points at it. SMB3-RS's `bowser_castle`
composer picks any 2 of the 9 and writes them at the two laser entry
slots, coordinating fireball placement so the segment stays X-sorted.
It reads the room after the enemy pass and keeps every other entry as
that pass left it, so the two Dry Bones randomize (before 2026-11 a
hard-coded table put them back).

Fireball X spread in fred's data spans the whole segment
(`0x18..0xEF`). Y values cluster in `0x11..0x17` (7-row band).

**Where the doors drop the player.** The main area's four junction
commands give the arrival X in this sub-area (byte 2: screen = low
nibble, column = high nibble):

| Junction (file) | Bytes | Arrival X |
|---|---|---|
| 0x2BCB3 | `E3 48 21` | `$12` |
| 0x2BDED | `E9 68 32` | `$23` |
| 0x2BDBD | `E8 68 63` | `$36` |
| 0x2BE16 | `EB 68 69` | `$96` |

`$96` lands mid-gauntlet; the others are left of every fireball the
composer places. A statue fireball spawns aimed at the player, so one
within a screen of `$96` hits a player who has just come through the
door. The composer keeps `$8E..$9E` clear. (The 2.2.2 fix kept `$80..$86`
clear instead, around this sub-area's own slot-8 junction — the way back
up, not the way in.)

#### 5-F2 Sub-Area 1 (file offset `0xD2C9`, 26 entries)

Podoboo gauntlet — 16 Podoboo (0x9E) + 6 Ceiling Podoboo (0x53) + 2
DryBones (0x3F) + 2 Boos (0x2F). The randomizer's composer
(`podoboo_gauntlet.rs`) runs after the enemy pass and moves only the
podoboos; the Boos and Dry Bones keep what that pass rolled. (Before
2026-11 it rebuilt the room from a hard-coded table, which undid those
rolls and put upward water jets, 0x65, on the Boo spots.) Vanilla lists
the Dry Bones at 0x28 after the podoboos at 0x2C/0x2E and the Boo at
0x6F before the podoboo at 0x6A, so the stream is not X-sorted as
shipped. Y high nibble = vertical page (page
0 for ceiling podoboos, page 1 for regular). The composer preserves
the high nibble so a ceiling podoboo can't fall to a regular page or
vice versa.

Tight vanilla X gaps where naive ±2 jitter could break sort order:
`0x0B↔0x0D` (gap 2), `0x2C↔0x2E` (gap 2), `0x78↔0x79` (gap 1).

### Segment Writer Architecture

Enemy data segments are the level loader's input — entries within a
segment must stay in ascending X order or activation timing breaks.
SMB3-RS routes all segment edits through `src/randomize/levels/segment_writer.rs`
which sorts by X, validates count and X-collision invariants, and
writes back. Per-level "composer" modules (`bowser_castle.rs`,
`podoboo_gauntlet.rs`, etc.) build a full proposed entry list and pass
it through the writer rather than editing bytes directly. This avoids
the class of bug where two independent randomizers touching the same
segment produce sort-order violations or collisions.

### Complete Object ID List

Source: `smb3.asm` from the [Southbird disassembly](https://github.com/captainsouthbird/smb3).

**Special objects (must NEVER be randomized):**

| ID | Name | Description |
|----|------|-------------|
| 0x06 | OBJ_BOUNCEDOWNUP | Down/up block bounce effect |
| 0x07 | OBJ_WARPHIDE | Hidden warp whistle trigger (1-3) |
| 0x08 | OBJ_PSWITCHDOOR | P-Switch door |
| 0x09 | OBJ_AIRSHIPANCHOR | Airship anchor |
| 0x0B | OBJ_POWERUP_1UP | 1-Up Mushroom |
| 0x0C | OBJ_POWERUP_STARMAN | Starman / super suits |
| 0x0D | OBJ_POWERUP_MUSHROOM | Super Mushroom |
| 0x0E | OBJ_BOSS_KOOPALING | Koopaling boss |
| 0x18 | OBJ_BOSS_BOWSER | King Bowser |
| 0x19 | OBJ_POWERUP_FIREFLOWER | Fire Flower |
| 0x1B | OBJ_BOUNCELEFTRIGHT | Left/right block bounce effect |
| 0x1E | OBJ_POWERUP_SUPERLEAF | Super Leaf |
| 0x1F | OBJ_GROWINGVINE | Growing vine |
| 0x21 | OBJ_POWERUP_MUSHCARD | Free mushroom card |
| 0x22 | OBJ_POWERUP_FIRECARD | Free flower card |
| 0x23 | OBJ_POWERUP_STARCARD | Free star card |
| 0x25 | OBJ_PIPEWAYCONTROLLER | Pipe-to-pipe location setter |
| 0x34 | OBJ_TOAD | Toad and house message |
| 0x35 | OBJ_TOADHOUSEITEM | Toad House treasure box item |
| 0x41 | OBJ_ENDLEVELCARD | End-of-level card |
| 0x47 | OBJ_GIANTBLOCKCTL | Giant World block enabler |
| 0x4A | OBJ_BOOMBOOMQBALL | Boom Boom end-level ball |
| 0x4B | OBJ_BOOMBOOMJUMP | Jumping Boom-Boom (boss) |
| 0x4C | OBJ_BOOMBOOMFLY | Flying Boom-Boom (boss) |
| 0x50 | OBJ_BOBOMBEXPLODE | Ready-to-explode Bob-Omb |
| 0x52 | OBJ_TREASUREBOX | Treasure box |
| 0x5C | OBJ_ICEBLOCK | Ice block (held item) |
| 0x75 | OBJ_BOSSATTACK | Bowser-statue fireball (in-level use only) — see Per-ID Sprite Anchoring Quirks |
| 0x84 | OBJ_SPINYEGG | Spiny egg (from Lakitu) |
| 0x85 | OBJ_SPINYEGGDUD | Dud spiny egg |
| 0x94 | OBJ_BIGQBLOCK_3UP | Big ? block (3 1-ups) |
| 0x95 | OBJ_BIGQBLOCK_MUSHROOM | Big ? block (mushroom) |
| 0x96 | OBJ_BIGQBLOCK_FIREFLOWER | Big ? block (fire flower) |
| 0x97 | OBJ_BIGQBLOCK_SUPERLEAF | Big ? block (leaf) |
| 0x98 | OBJ_BIGQBLOCK_TANOOKI | Big ? block (tanooki) |
| 0x99 | OBJ_BIGQBLOCK_FROG | Big ? block (frog suit) |
| 0x9A | OBJ_BIGQBLOCK_HAMMER | Big ? block (hammer suit) |
| 0xB4 | OBJ_CHEEPCHEEPBEGIN | Event: cheep cheep swarm |
| 0xB5 | OBJ_GREENCHEEPBEGIN | Event: spike cheeps |
| 0xB6 | OBJ_LAKITUFLEE | Event: Lakitu flee |
| 0xB7 | OBJ_PARABEETLESBEGIN | Event: parabeetles flyby |
| 0xB8 | OBJ_CLOUDSINBGBEGIN | Event: floating clouds |
| 0xB9 | OBJ_WOODPLATFORMBEGIN | Event: random wood platforms |
| 0xBA | OBJ_TREASUREBOXAPPEAR | Event: treasure box appear |
| 0xBB | OBJ_CANCELEVENT | Event: cancel level event |
| 0xBC–0xD0 | OBJ_CFIRE_* | Cannons, pipes, launchers (21 types) |
| 0xD1 | OBJ_SPAWN3GREENTROOPAS | Spawner: 3 green paratroopas |
| 0xD2 | OBJ_SPAWN3ORANGECHEEPS | Spawner: 3 orange cheep cheeps |
| 0xD3 | OBJ_AUTOSCROLL | Autoscroll controller |
| 0xD4 | OBJ_BONUSCONTROLLER | White Toad House / Coin Ship judge |
| 0xD5 | OBJ_TOADANDKING | Toad and king (end of world) |
| 0xD6 | OBJ_TREASURESET | Treasure box item setter |

**Platforms & environmental objects (must NEVER be randomized):**

| ID | Name | Description |
|----|------|-------------|
| 0x24 | OBJ_CLOUDPLATFORM_FAST | Fast cloud platform |
| 0x26 | OBJ_WOODENPLAT_RIDER | Riding log |
| 0x27 | OBJ_OSCILLATING_H | Horizontal oscillating platform |
| 0x28 | OBJ_OSCILLATING_V | Vertical oscillating platform |
| 0x2C | OBJ_CLOUDPLATFORM | Cloud platform |
| 0x2E | OBJ_INVISIBLELIFT | Invisible lift |
| 0x36 | OBJ_WOODENPLATFORM | Floating wooden platform |
| 0x37 | OBJ_OSCILLATING_HS | Short horizontal oscillation |
| 0x38 | OBJ_OSCILLATING_VS | Short vertical oscillation |
| 0x3A | OBJ_FALLINGPLATFORM | Donut lift platform |
| 0x3C | OBJ_WOODENPLATFORMFALL | Falling wooden platform |
| 0x3E | OBJ_WOODENPLATFORMFLOAT | Floating log (on water) |
| 0x44 | OBJ_WOODENPLATUNSTABLE | Fall-after-touch log |
| 0x49 | OBJ_FLOATINGBGCLOUD | Background cloud |
| 0x54 | OBJ_DONUTLIFTSHAKEFALL | Donut lift shake/fall |
| 0x65 | OBJ_WATERCURRENTUPWARD | Upward water current |
| 0x66 | OBJ_WATERCURRENTDOWNARD | Downward water current |
| 0x90 | OBJ_TILTINGPLATFORM | Tilting platform |
| 0x91 | OBJ_TWIRLINGPLATCWNS | Twirling platform (CW non-stop) |
| 0x92 | OBJ_TWIRLINGPLATCW | Twirling platform (CW) |
| 0x93 | OBJ_TWIRLINGPERIODIC | Twirling platform (periodic) |
| 0x9D | OBJ_FIREJET_UPWARD | Upward fire jet |
| 0xA8 | OBJ_ARROWONE | One-direction arrow platform |
| 0xA9 | OBJ_ARROWANY | Changeable arrow platform |
| 0xAA | OBJ_AIRSHIPPROP | Airship propeller |
| 0xAC | OBJ_FIREJET_LEFT | Left fire jet |
| 0xAE | OBJ_BOLTLIFT | Bolt lift |
| 0xB0 | OBJ_BIGCANNONBALL | Big cannonball |
| 0xB1 | OBJ_FIREJET_RIGHT | Right fire jet |
| 0xB2 | OBJ_FIREJET_UPSIDEDOWN | Upside-down fire jet |

#### Water currents at pipes (`$65` / `$66`)

**Where to put one.** Vanilla's currents at pipe mouths (3-1, 3-5, 7-2) all
use the same spot: **x = the pipe's left column** (a pipe is two tiles wide),
**y = the row of the pipe's opening**. `levels::frog_gate` follows it for
3-9's exit pipe, whose opening is at columns 140-141, row 19: the current is
`$66` at x `$8C`, y `$13`.

**What it does** (`ObjNorm_WaterCurrent`, PRG003). Each frame, a player
horizontally within about 32 px of the object (`x diff + 8 < $20`) and on the
current's side of it (below for `$66`, above for `$65`) has Player_YVel nudged
by distance, in 32 px bands:

| Distance | Downward (`CurrentDownward_YAccel`) | Upward (`CurrentUpward_YAccel`) |
|---|---|---|
| 0-31 px | +3 | -3 |
| 32-63 px | +2 | -3 |
| 64-95 px | +1 | -2 |
| 96-127 px | 0 | -1 |

The downward push stops adding once YVel reaches `$3B`; the upward one stops
at `-$3C` or when the player just hit a ceiling. Both set `Player_InAir`, and
the object blows a bubble every 16 frames. A normal swim stroke only
subtracts `PLAYER_SWIM_YVEL` (`$20`) from YVel per A press, so the current
wins, while the Frog's swim writes YVel outright each frame and ignores it —
which is what makes 3-9 a Frog gate under Power-up Gates.

**Enemies (safe to randomize within class):**

| ID | Name | Class |
|----|------|-------|
| 0x29 | OBJ_SPIKE | Ground |
| 0x2A | OBJ_PATOOIE | Ground |
| 0x2B | OBJ_GOOMBAINSHOE | Ground (Kuribo's Shoe) |
| 0x33 | OBJ_NIPPER | Ground |
| 0x39 | OBJ_NIPPERHOPPING | Ground |
| 0x3F | OBJ_DRYBONES | Ground |
| 0x40 | OBJ_BUSTERBEATLE | Ground |
| 0x55 | OBJ_BOBOMB | Ground |
| 0x6B | OBJ_PILEDRIVER | Ground |
| 0x70 | OBJ_BUZZYBEATLE | Ground |
| 0x71 | OBJ_SPINY | Ground |
| 0x72 | OBJ_GOOMBA | Ground |
| 0x6C | OBJ_GREENTROOPA | Koopa (shell-bearing) |
| 0x6D | OBJ_REDTROOPA | Koopa (shell-bearing) |
| 0x7A | OBJ_BIGGREENTROOPA | Big enemy |
| 0x7B | OBJ_BIGREDTROOPA | Big enemy |
| 0x7C | OBJ_BIGGOOMBA | Big enemy |
| 0x7E | OBJ_BIGGREENHOPPER | Big enemy |
| 0x6E | OBJ_PARATROOPAGREENHOP | Flying |
| 0x6F | OBJ_FLYINGREDPARATROOPA | Flying |
| 0x73 | OBJ_PARAGOOMBA | Flying |
| 0x74 | OBJ_PARAGOOMBAWITHMICROS | Flying |
| 0x80 | OBJ_FLYINGGREENPARATROOPA | Flying |
| 0x61 | OBJ_BLOOPERWITHKIDS | Water |
| 0x62 | OBJ_BLOOPER | Water |
| 0x63 | OBJ_BIGBERTHABIRTHER | Water |
| 0x64 | OBJ_CHEEPCHEEPHOPPER | Water |
| 0x6A | OBJ_BLOOPERCHILDSHOOT | Water |
| 0x81 | OBJ_HAMMERBRO | Bro |
| 0x82 | OBJ_BOOMERANGBRO | Bro |
| 0x86 | OBJ_HEAVYBRO | Bro |
| 0x87 | OBJ_FIREBRO | Bro |
| 0xA0 | OBJ_GREENPIRANHA | Piranha |
| 0xA1 | OBJ_GREENPIRANHA_FLIPPED | Piranha |
| 0xA2 | OBJ_REDPIRANHA | Piranha |
| 0xA3 | OBJ_REDPIRANHA_FLIPPED | Piranha |
| 0xA4 | OBJ_GREENPIRANHA_FIRE | Piranha |
| 0xA5 | OBJ_GREENPIRANHA_FIREC | Piranha |
| 0xA6 | OBJ_VENUSFIRETRAP | Piranha |
| 0xA7 | OBJ_VENUSFIRETRAP_CEIL | Piranha |
| 0x77 | OBJ_GREENCHEEP | Cheep |
| 0x88 | OBJ_ORANGECHEEP | Cheep |

**Other enemies (not randomized — unique behavior):**

| ID | Name | Description |
|----|------|-------------|
| 0x17 | OBJ_SPINYCHEEP | Spiny cheep (unique water enemy) |
| 0x2D | OBJ_BIGBERTHA | Big Bertha (eats player) |
| 0x2F | OBJ_BOO | Boo Diddly |
| 0x30 | OBJ_HOTFOOT_SHY | Hot Foot (shy variant) |
| 0x31 | OBJ_BOOSTRETCH | Stretch Boo (upright) |
| 0x32 | OBJ_BOOSTRETCH_FLIP | Stretch Boo (flipped) |
| 0x3B | OBJ_CHARGINGCHEEPCHEEP | Charging cheep cheep |
| 0x3D | OBJ_NIPPERFIREBREATHER | Fire-breathing nipper |
| 0x42 | OBJ_CHEEPCHEEPPOOL2POOL | Pool-hopping cheep (3 pool) |
| 0x43 | OBJ_CHEEPCHEEPPOOL2POOL2 | Pool-hopping cheep (2 pool) |
| 0x45 | OBJ_HOTFOOT | Hot Foot (random walk) |
| 0x46 | OBJ_PIRANHASPIKEBALL | Tall plant with spike ball |
| 0x48 | OBJ_TINYCHEEPCHEEP | Tiny cheep cheep |
| 0x4F | OBJ_CHAINCHOMPFREE | Chain chomp (freed) |
| 0x51 | OBJ_ROTODISCDUAL | Dual rotodisc (CW sync) |
| 0x53 | OBJ_PODOBOOCEILING | Podoboo from ceiling |
| 0x56 | OBJ_PIRANHASIDEWAYSLEFT | Sideways piranha (left) |
| 0x57 | OBJ_PIRANHASIDEWAYSRIGHT | Sideways piranha (right) |
| 0x58 | OBJ_FIRECHOMP | Fire Chomp |
| 0x59 | OBJ_FIRESNAKE | Fire Snake |
| 0x5A | OBJ_ROTODISCCLOCKWISE | Rotodisc (CW) |
| 0x5B | OBJ_ROTODISCCCLOCKWISE | Rotodisc (CCW) |
| 0x5D | OBJ_TORNADO | Tornado |
| 0x5E | OBJ_ROTODISCDUALOPPOSE | Dual rotodisc (opposed H) |
| 0x5F | OBJ_ROTODISCDUALOPPOSE2 | Dual rotodisc (opposed V) |
| 0x60 | OBJ_ROTODISCDUALCCLOCK | Dual rotodisc (CCW sync) |
| 0x67 | OBJ_LAVALOTUS | Lava lotus |
| 0x68 | OBJ_TWIRLINGBUZZY | Twirling buzzy beetle |
| 0x69 | OBJ_TWIRLINGSPINY | Twirling spiny |
| 0x76 | OBJ_JUMPINGCHEEPCHEEP | Jumping cheep cheep |
| 0x78 | OBJ_BULLETBILL | Bullet Bill |
| 0x79 | OBJ_BULLETBILLHOMING | Homing Bullet Bill |
| 0x7D | OBJ_BIGGREENPIRANHA | Big green piranha |
| 0x7F | OBJ_BIGREDPIRANHA | Big red piranha |
| 0x83 | OBJ_LAKITU | Lakitu |
| 0x89 | OBJ_CHAINCHOMP | Chain Chomp |
| 0x8A | OBJ_THWOMP | Thwomp (standard) |
| 0x8B | OBJ_THWOMPLEFTSLIDE | Thwomp (left slide) |
| 0x8C | OBJ_THWOMPRIGHTSLIDE | Thwomp (right slide) |
| 0x8D | OBJ_THWOMPUPDOWN | Thwomp (up/down) |
| 0x8E | OBJ_THWOMPDIAGONALUL | Thwomp (diagonal UL) |
| 0x8F | OBJ_THWOMPDIAGONALDL | Thwomp (diagonal DL) |
| 0x9E | OBJ_PODOBOO | Podoboo |
| 0x9F | OBJ_PARABEETLE | Parabeetle |
| 0xAD | OBJ_ROCKYWRENCH | Rocky Wrench |
| 0xAF | OBJ_ENEMYSUN | Angry Sun |

### Unused Group-0 Objects — Repurposable ID Slots (PRG001)

Object group 0 (IDs $00–$23, dispatched from PRG001, CPU $A000–$BFFF, file offset = CPU − $A000 + 0x2010) contains seven leftover objects with live handlers but no name in the Southbird disassembly: **$01, $02, $04, $05, $0A, $1A, $1C**. All seven are fully repurposable (verified 2026-08-02).

> **$0A is now taken**: `src/randomize/items/poison_mushroom.rs` (the
> `--poison-mushrooms` flag) installs the Poison Mushroom trap object there
> (upside-down 1-Up sprite, hurts on touch). It **reuses the 1-Up's Norm
> handler** (`ObjNorm_PUp1UpMush` at $A77E) and adds only a 17-byte Init+Hit
> stub pair at $A703, so it inherits the rise-out-of-block animation and
> powerup-style hit-testing.
>
> **The block-spawn hook** (`src/randomize/items/block_spawn.rs`, shared by
> Poison Mushroom and Suit Blocks) takes the rest of that island, $A714–$A77D.
> Both block-spawn sites that run `STA Level_ObjectID,Y` (`99 71 06` at file
> `0x02597` / `0x02AED`, CPU $A587 / $AADD, where `LDA Bouncer_PUp,Y` has just
> resolved the block's object) are patched to `JSR` it. On entry `X` is the
> bouncing block (its position is the block's) and `Y` = 5. The routine
> replays the store, then for a watched ID hashes
> `(Map_Entered_X + Map_Entered_Y + block X + block Y) >> 4 + XHi + YHi + salt`.
> `Map_Entered_Y/XHi/X` are `$7976/$7978/$797A`, per player, indexed by
> `Player_Current` ($0726); the map entry makes Deja Vu copies differ. Then:
> - a 1-Up ($0B) becomes poison ($0A) on bit 0;
> - a suit-block marker ($03, see "From a hit tile to a spawned object") becomes
>   the Starman ($0C) or one of three suit objects on the hash's low two bits
>   (Suit Blocks On), or one of five mystery objects on its low three bits
>   (Wild: Fire, Fire, Leaf, Leaf, Tanooki, Frog, Hammer, and a per-seed suit).
>   In Wild, small Mario (`Player_Suit` = 0, zero page `$ED`) gets a plain
>   mushroom ($0D) instead, before the hash — see "Suit Blocks Wild" below.
>
> It covers brick-1up **and** invis-1up (both resolve to `Bouncer_PUp[7]=$0B`).
> 100 of 106 bytes are used at Wild + poison (89 with Modern Power-ups, which
> skips the small check); On + poison is 79, suits only 58, poison only 43.
>
> **$01, $02 and $1A are now taken** by Suit Blocks: Tanooki, Frog and Hammer.
> **$0F and $10 are taken in Wild** (Fire Flower, Super Leaf), and **$11 by
> the Shell Suit** (Special Suits, Wild only; same install, attribute `$00`). They are
> `ObjInit_DoNothing` slots like the three below, with PRG000 attribute `$00`,
> so Wild also copies the Starman's `$C1` into `Object_AttrFlags` (file
> `0x00304` + ID). Checked 2026-11-22: no loaded level object stream places any
> group-0 ID but $07, $08, $09, $0E and $18 (`rominfo --level`, every name),
> and the only raw-immediate `STA Level_ObjectID` stores are $00 and $04.
> All three already had the Starman's PRG000 `Object_AttrFlags` (`BOUNDBOX01 |
> FIREIMMUNITY | HITNOTKILL`), so only PRG001's tables change:
> - **Norm:** `$A7D6`, the star's own, colour cycle included (the suit handler
>   sets `PUp_StarManFlash = $80`).
> - **Init:** `ObjInit_StarOrSuit`, the star's own.
> - **PatStart:** the mushroom's (`$0D`), so they draw as a mushroom. Its
>   tiles are in the same always-loaded page as the star's. Every other
>   attribute byte is the star's.
> - **Hit:** an entry that loads the `Player_Suit` value (Tanooki 5, Frog 4,
>   Hammer 6; Wild's Fire 2, Leaf 3) and jumps to `$A81C`, four bytes into
>   `PRG001_A818`, past its table lookup.
> - **PatTableSel** (`$A144`, file `0x2154`; missing from the list below): this
>   must be copied from the star (`OPTS_NOCHANGE`), because $01/$02 vanilla ask
>   for pages $48/$4C.
>
> $04, $05 and $1C remain open.

- **No level data uses them** — zero hits across all 2077 enemy entries in `rom_map.json`.
- **No code spawns them** — every `STA Level_ObjectID` site in the disassembly was audited; all use named `OBJ_` constants or table-driven spawn lists containing only named IDs. (Two raw-immediate near-misses are benign: PRG000 $D07E stores a *frame* of 3; PRG005 wooden-platform spawner stores $00 as a placeholder before setting the real ID.)
- **Handlers are referenced only from the three per-ID jump tables** — no cross-calls from other code.

Vanilla behavior of each (from handler code, so a repurposer knows what dies):

| ID | Behavior |
|----|----------|
| $01 | Springboard, contact phase: snaps to player X, marks player mid-air, arms var1=$B0 launch |
| $02 | Springboard, launch phase: compress animation via table at $A361, feeds `Bouncer_PUpVel` into player Y velocity; holding A upgrades launch to $88 |
| $04 | "Mimic" enemy: 16x32 sprite, copies the player's X/Y velocity onto itself on contact |
| $05 | Hopping chaser: idles, 1-in-64 random activation for $90 ticks, lunges (YVel −$20) facing player; stomping bounces player −$40 in facing direction |
| $0A | Rideable platform-creature: player lands on its back (player Y = object Y − 25), left/right input steers it |
| $1A | "Stop" pickup: on contact deletes itself and zeroes player X/Y velocity |
| $1C | Flee-and-drop: init launches it away from player (XVel ±$40, YVel −$80) and spawns a Super Mushroom in slot 5 at its own position |

**Per-ID dispatch/attribute tables** (all in PRG001 at fixed `.org` addresses; one entry per ID $00–$23; repurposing an ID means updating its slot in each):

| Table | CPU | File offset | Entry size |
|-------|-----|-------------|-----------|
| ObjectGroup00_InitJumpTable | $A000 | 0x2010 | word |
| ObjectGroup00_NormalJumpTable | $A048 | 0x2058 | word |
| ObjectGroup00_CollideJumpTable (hit) | $A090 | 0x20A0 | word |
| ObjectGroup00_Attributes | $A0D8 | 0x20E8 | byte |
| ObjectGroup00_Attributes2 | $A0FC | 0x210C | byte |
| ObjectGroup00_Attributes3 | $A120 | 0x2130 | byte |
| ObjectGroup00_KillAction | $A168 | 0x2178 | byte |
| ObjectGroup00_PatternStarts | $A18C | 0x219C | byte |
| ObjectGroup00_PatternSets | $A1B0 | 0x21C0 | table |

Handler entry points as read from the Rev 1 ROM jump tables (`DoNothing` = $D3A0 in the fixed bank):

| ID | Init | Norm | Hit |
|----|------|------|-----|
| $01 | $A27B | $A284 | $A2BC |
| $02 | $A321 | $A36C | DoNothing |
| $04 | $A3A6 | $A3B9 | $A3CB |
| $05 | $A3DE | $A3F1 | $A464 |
| $0A | $A703 | $A709 | $A724 |
| $1A | DoNothing | $AA21 | $AA33 |
| $1C | $AB3D | $AB7B | DoNothing |

**Reclaimable code regions** (dead once the table entries are repointed; boundaries verified against neighboring labels):

| CPU range | File offset | Bytes | Contents |
|-----------|-------------|-------|----------|
| $A27B–$A4AD | 0x228B–0x24BD | 563 | Obj01/02/04/05 handlers + unreferenced 13-byte blob at $A4A1 (next: ObjInit_BounceDU $A4AE) |
| $A703–$A77D | 0x2713–0x278D | 123 | Obj0A init/norm/hit + stray RTS (next: ObjNorm_PUp1UpMush $A77E) |
| $AA21–$AA48 | 0x2A31–0x2A58 | 40 | Obj1A norm/hit + unreferenced 8-byte blob at $AA41 (next: ObjInit_BounceLR $AA49) |
| $AB3D–$AB8E | 0x2B4D–0x2B9E | 82 | Obj1C init/norm (next: Leaf_YVels $AB8F) |

Total ≈ 808 bytes of reclaimable PRG001 space. New handler code must live in bank 1 (or trampoline to the fixed bank), since that's the bank paged in when a group-0 object runs.

**Caveats:**
- The `DoNothing` slots ($0F–$16, $1D, $20) look free too, but each needs the same spawn-site audit before use — $00 in particular is used as a placeholder ID by the wooden-platform spawner, leave it alone.
- The randomizer's CHR model (`sprite_bank()`, CHR pinning) ignores IDs below $24; anything that makes the builder or injection emit one of these IDs must teach that model about it first.

---

### Object Slot Table — 8 Slots, Three Tiers (RAM $0661)

`Objects_State` ($0661) has 8 entries, but they are **not interchangeable**.
`Level_PrepareNewObject` (PRG000 $D499) clears three different sets of variables
depending on the index, which is what defines the tiers (verified 2026-08-18):

| Slots | Role | Who spawns there |
|-------|------|------------------|
| **0–4** | "general" objects, full variable set | Every enemy from the level's own stream (`prg005.asm` $B911: `LDX #$04 … DEX/BPL`), pick-up-able ice blocks, Lakitu's Spiny Eggs, Buster Beetle's thrown blocks |
| **5** | power-ups only | Three sites, all **unconditional** — see below |
| **6–7** | block bouncers | `OBJ_ENDLEVELCARD` also force-steals slot 6 (forced just above `PRG005_B911`) |

**Five general slots is the real budget for a level.** When they are full, the
enemy stream stops spawning and `Level_IceBlock_GrabNew` refuses silently.

**Slot 5 is written without a free check** — an ice block or anything else
parked there is simply overwritten by the next power-up:

| Site | Context |
|------|---------|
| `prg001.asm:1128` | block-bump power-up |
| `prg001.asm:2267` | block-bump power-up (loads `Objects_State,Y` and then **never tests it** — Southbird: *"? Maybe they were going to check first?"*) |
| `prg002.asm:714` | Giant World brick power-up |

#### Arrays narrower than 8 — what index 5 aliases

Any object placed in slot 5 or above that touches one of these reads or writes
the **next** variable in RAM. Index 5 specifically:

| Array | Base | Width | Index 5 lands on | Live? |
|-------|------|-------|------------------|-------|
| `Objects_KillTally` | $05F5 | 5 | `PlayerProj_YHi[0]` $05FA | **yes** |
| `Objects_Timer3` | $06A6 | 5 | `Objects_Timer4[0]` $06AB | **yes** |
| `Objects_Timer4` | $06AB | 5 | $06B0 | no (unused) |
| `Objects_InWater` | $06B7 | 5 | $06BC | no (unused) |
| `Objects_Var6` | $0770 | 5 | `Objects_TargetingXVal[0]` $0775 | **yes** |
| `Objects_TargetingXVal` | $0775 | 5 | `Objects_TargetingYVal[0]` $077A | **yes** |
| `Objects_Slope` | $07B5 | 5 | $07BA | no (unused) |
| `Objects_Var10`–`Var14` | $7CC8–$7CE0 | 5 each | the next `Var` array | **yes** |
| `Objects_HitCount` | $7CF6 | 5 | `RotatingColor_Cnt` $7CFB | **yes** (rainbow BG palettes) |
| `Objects_Var3` | $7FD0 | 5 | $7FD5 | — |
| `Objects_Var4` | $7F (ZP) | 5 | $84 = `Pipe_PlayerX` / `Level_GndLUT_Addr` | **yes** |

Eight-wide despite sitting in the "slot 0–4 only" clear block, so safe at any
index: `Objects_Var5`, `Objects_Var7`, `Objects_PlayerHitStat`,
`Objects_UseShortHTest`, `Objects_IsGiant`.

Vanilla itself has a benign off-by-one here: `Level_PrepareNewObject` clears
`Objects_InWater,X` inside its `CPX #$06` (slots 0–5) block even though the
array is 5 wide, so every power-up spawn writes 0 to the unused $06BC.

### `ObjectGroup_KillAction` — "Killed" Means Different Things Per Object

`Objects_State == 6` (`OBJSTATE_KILLED`) is **not** a reliable "this object is
dying" signal. `ObjState_Killed` (PRG000) dispatches on the object's
`ObjectGroup_KillAction` nibble, and the outcomes differ:

| Action | Name | Terminal? |
|--------|------|-----------|
| 0–4, 6 | draw variants → `Object_DoKilledAction` (sets VFLIP, applies movement, tumbles until `Object_FallAndDelete` removes it) | yes |
| 5 | `KILLACT_NORMALANDKILLED` — runs full normal AI **and** the killed action | yes (still falls) |
| 7 | `KILLACT_POOFDEATH` → converts to state 8 | yes |
| 8 | `KILLACT_DRAWMOVENOHALT` | yes, via fall |
| **9** | **`KILLACT_NORMALSTATE` — `JMP Object_DoNormal` and nothing else** | **no** |

Action 9 objects are flagged killed and then run their normal routine
indefinitely: no flip, no fall, no deletion path. Users:

```
$18 BOSS_BOWSER   $2D BIGBERTHA        $3B CHARGINGCHEEPCHEEP
$46 PIRANHASPIKEBALL   $58 FIRECHOMP   $59 FIRESNAKE
$5C ICEBLOCK      $61 BLOOPERWITHKIDS  $6A BLOOPERCHILDSHOOT
$6B PILEDRIVER    $83 LAKITU
```

Four of the five objects `Object_Delete` special-cases for `Buffer_Occupied`
release (Fire Chomp, Fire Snake, both Bloopers) are in that list, and the fifth
(Chain Chomp) is action 5 — so anything that culls objects by state must not
treat state 6 as free-to-delete.

**State 8 (`OBJSTATE_POOFDEATH`) is the one unambiguously terminal state.**
`ObjState_PoofDying` (PRG000 $CAA6) is entirely object-independent: it counts
`Objects_Timer` down from $1F, draws four frames from `PoofDeath_Pats`, then
jumps to `Object_SetDeadEmpty`. Only two sites ever write it — `Object_PoofDie`
(kill action 7: Piranhas, Boos, Hot Feet) and `ObjNorm_PiranhaSpikeBall` — and
none of them is a boss or a buffer-holding object.

### Off-Screen Deletion Is Deliberately Throttled

`Object_DeleteOffScreen` (PRG000 $D3E0) runs its geometry test only on
alternate frames:

```asm
	TXA
	ADD <Counter_1
	LSR A
	BCS PRG000_D463   ; "Keeps down on CPU cycles spent wondering about the object"
```

It is also invoked **per object routine, not globally** — an object whose AI
never calls it is never scroll-deleted — and the window is a screen or more
past the edge ($20/$D0 lo, widened to $40/$B0 for the `_N4` variant). So a slot
stays occupied for a while after its object leaves view. NOP-ing the `BCS`
(2 bytes) roughly doubles how fast slots free up, at a CPU cost.

### Permanent Slot Holders: Lakitu and the Angry Sun

**Lakitu ($83) never dies in vanilla, and has no respawn timer.**
`ObjNorm_Lakitu` (PRG004) catches a defeated Lakitu once `Objects_YHi >= 2`
(fallen clear of the level) and re-seeds it in place at CPU $AD2F: X =
`Horz_Scroll_Hi − 2` screens, state back to `NORMAL`, Y restored from
`Objects_TargetingYVal`/`TargetingXVal` (stashed by `ObjInit_Lakitu`). The delay
is purely fall time plus the walk back, so `SBC #$02` is the only "how long"
knob and it is distance, not time.

`Lakitu_Active` ($7CF0) is a **global** flag, set by `ObjInit_Lakitu`, cleared
only by `LevelEvent_LakituFlee` (level event 3). While it is set:

```asm
	LDA Lakitu_Active
	BNE PRG004_AD65            ; active -> skip the despawn entirely
	JSR Object_DeleteOffScreen ; Lakitu is leaving...
```

…so Lakitu is **exempt from off-screen deletion for its whole life**, holding
one general slot for the entire level. Clearing the flag makes it flee the
player *and* become despawnable, and also stops the egg tosses, which are gated
on the same flag. `Lakitu_TossEnemy` (loop at `PRG004_AE2C`) spawns each Spiny Egg with
the identical `LDY #$04 … DEY/BPL` search, so a Lakitu plus two live eggs is
three of the five general slots.

> `qol/lakitu.rs` (`--lakitu-stays-down`) replaces the respawn block's first
> three bytes with `JMP Object_SetDeadEmpty` ($D45E). `Object_SetDeadEmpty`
> rather than `Object_SetDeadAndNotSpawned` — the latter clears the object's
> `Level_ObjectsSpawned` bit so it returns on scroll-back, the former leaves it
> set and the Lakitu is finished.

**The Angry Sun ($AF) is pinned too, by a different mechanism.** `ObjNorm_Sun`
(PRG005) *does* call `Object_DeleteOffScreen`, but it also adds
`Level_ScrollDiffH` to its own X every frame — it rides the camera and so never
leaves the delete window. And once killed (action 5) it only sets frame 1 and
returns, with no transition and no delete. An injected Sun is a permanent slot
as well.

### Pick-Up-Able Ice Blocks (`TILEA_ICEBRICK` $32)

Not ice-world-specific: $32 is a **shared tile index across every tileset**.
Blocks are emitted by `LoadLevel_IceBricks` (`prg014.asm`), which is just
`LDX #$08` falling into `LoadLevel_BlockRun`, wired as **object dispatch 43** in
every tileset's jump table. `tools/level_sim.py` skipped dispatch 43 until
2026-08-18, which made every pick-up-able block in the game invisible to it.

The grab lives in `Level_DoCommonSpecialTiles` (PRG008 $B5D1) and refuses when:

- the player is in Kuribo's Shoe
- the tile-detect index is 3 (**the head tile** — you must be *beside* a block, never under it)
- `Level_ChgTileEvent` ($0564) is non-zero (one-deep global tile-change queue)
- `Level_IceBlock_GrabNew` ($B655) finds no free slot in **0–4** — returns X=$FF, and the caller then skips the tile deletion entirely, so the failure is **completely silent**: no sound, no shake, no animation

`Objects_Timer3` is the melt timer: $80 at grab, decremented at ¼ rate while
held (~8.5 s), and `Object_ShellDoWakeUp` ($D0E1) poofs the block at zero.

Levels containing them, by dispatch-43 command count (main areas only, measured
2026-08-18) — the top two are far ahead of everything else, and both are built
around throwing blocks, so a starved slot table can stall progress there:

| World / entry | Level | Tileset | disp-43 commands |
|---------------|-------|---------|------------------|
| W7 e38 | **7-9** | 9 (desert) | **45** |
| W3 e38 | **3-9** | 1 (plains) | **23** |
| W5 e1 | — | 14 (underground) | 9 |
| W6 e2 | 6-2 | 12 (ice) | 3 |
| W1 e18 | — | 14 | 2 |
| W3 e9 | — | 14 | 2 |
| W3 e31 | — | 14 | 2 |
| W6 e29 | — | 14 | 2 |
| W7 e19 | — | 9 | 2 |
| W3 e3 | — | 1 | 1 |
| W3 e20 | — | 6 (water) | 1 |
| W3 e27 | — | 4 (high-up) | 1 |
| W4 e20 | 4-2 | 11 (giant) | 1 |
| W6 e17, W6 e23, W8 e0, W8 e8 | pipe entries | 14 | 1 each |

Counts are a **lower bound**: the scan covers each entry's main area only, not
sub-areas. 4-2's single command is the easiest one to reach in the whole game —
three blocks resting on solid ground at screen 2, cols 1–3 — which makes it the
level of choice for testing grab behaviour. 7-9's are mostly 3-tall columns
floating in mid-air, reachable only from an adjacent platform or in flight.

### Score Values Are Clamped Before Use

Worth knowing before treating a corrupted score index as dangerous:
`Score_PopUp` ($C467) only *stores* into `Scores_Value`, and the consumer in
PRG007 ($AA8F) caps it:

```asm
	CMP #$0D
	BLT PRG007_AAA8   ; in range
	LDA Scores_Value,X
	AND #$80
	ORA #$0d	; Cap at 1-up ($0D) regardless of value
```

Nothing indexes a table with the raw value, so an out-of-range tally cannot
overrun anything — the worst outcome is an undeserved 1-up.

### The Coin Counter Breaks Above 127 (PRG026)

`Inventory_Coins` is **one binary byte** at `$7DA2` (`$7DC5` for Luigi) — not
BCD, not a digit pair — and `StatusBar_Fill_Coins` at CPU **$B073**
(file **0x35083**) is its only reader in the ROM. It converts to the two status-bar
tiles `StatusBar_CoinH`/`CoinL` (`$7F46`/`$7F47`).

The 100-coin 1-up lives at one site, CPU $B08A (file **0x3509A**, verified bytes
`C9 64 90 11 38 E9 64 9D`): `CMP #100 / BCC / SEC / SBC #100 / STA` then
`INC Player_Lives,X`. Nineteen bytes from $B08C to $B09E, reclaimable in place if
the rollover is ever repurposed.

**The trap:** the tens loop at CPU $B09F (file **0x350AF**, verified bytes
`C9 0A 30 07 38 E9 0A C8`) branches with **`BMI`, not `BCC`**. At `A >= 128` the
comparison goes negative and the loop exits immediately, writing tile `$F0 + A` —
garbage glyphs. So **any patch that lets the coin count exceed 127 corrupts the
display before it ever needs a third digit.**

Two more facts for anyone widening it:

- **Room for a third digit exists, to the right.** `StatusBar_UpdTemplate` at CPU
  **$B428** (file **0x35438**, 34 bytes) puts the coin digits at row 25 cols
  18-19, and the cards start at col 22 (`CardVStartU`), so cols 20-21 are free.
- **`MapBonusChk_CoinShip` compares the status-bar *tiles*,** not the counter
  (`prg011.asm:2308-2316`, against `StatusBar_CoinH`/`CoinL` and
  `StatusBar_Score+5`). Changing the digits or the blanking rule silently changes
  when the Coin Ship appears.

The counter lives in the cart's WRAM, so it survives levels, world changes and
deaths — but the game-over **Continue** path clears it. `PRG030_92FE`
(file **0x3D30E**, verified bytes `A9 06 85 00 A9 00 99 9C 7D 88 C6 00 10 F8`)
walks `Y` down from 6 storing zero into `Inventory_Cards,Y`, so it wipes
`$7D9C..$7DA2` — three card slots, three score bytes, and the coin byte. The
length is written in the disassembly as
`LDA #(Inventory_Coins - Inventory_Cards)`, i.e. "up to and including coins" by
construction. **`Inventory_Items` ($7D80..$7D9B) is below the start of that loop
and is never touched**, which is what lets a permanent-item inventory survive a
Continue with no new code.

### Every 1-Up in the Game: the Seven `INC Player_Lives,X` Sites

`Player_Lives` is `$0736` (Mario) / `$0737` (Luigi), and with one exception
every award in the ROM is the same three bytes, `FE 36 07` —
`INC Player_Lives,X` with `X = Player_Current`. Suppressing extra lives is
therefore an offset list, not a code change. Verified against USA Rev1:

| File | Bank / CPU | Southbird label | Reachable in 1P |
|---|---|---|---|
| **0x05D99** | PRG002 | `EndLevelCard_Give1UpsAndCycle` | yes — end-of-level card award, one INC per life |
| **0x0EB0F** | PRG007 | score-popup path, `CPY #$0D` | yes — the green mushroom, stomp chains, every in-level 1-Up |
| **0x2D2BE** | PRG022 $D2AE | before `Roulette_DrawXUpReward` | yes — Spade-panel roulette X-Up |
| **0x2DD50** | PRG022 $DD40 | `CMP #CARD_1UP` match | yes — N-Spade card game |
| **0x350A7** | PRG026 $B097 | coin rollover (see above) | yes — 100 coins |
| 0x2CD75 | PRG022 $CD65 | `Bonus_GetDiePrize` | **no** — 2P dice bonus game only |
| — | PRG009 $A011 | `Vs_CardAwardLives` | **no** — 2P Vs. battle only |

The last one is also the one exception to the idiom: it `ADD`s from
`Vs_LivesReward` (PRG009 **$A000**, file **0x12010**, eight bytes indexed by an
OR of `Vs_CardWeight` values), so it can hand out 2, 3 or 5 at once. Zeroing
that table is the way to neuter it; `qol::card_speed_clear` already zeroes
index 7.

`qol::apply_mariomon` NOPs the five 1P-reachable sites and leaves the two
2P-only ones as upstream does.

### The Game Over Menu Reads Its Cursor Twice, in Two Banks

`Map_GameOver_CursorY` (**$7DCB**) is both the popup cursor's Y position *and*
the selection: `$60` on the top entry (CONTINUE), `$68` on the bottom one
(END), so **bit 3 is the answer** and the engine tests it with `AND #$08`
rather than comparing. `GameOver_DoMenu` toggles it with `EOR #$08`.

The decision is then spread across two banks, which is the part worth knowing
before patching either half:

1. **PRG010 $C738 (`GameOver_DoMenu`, file 0x14748)** turns the cursor into
   `GameOver_State`: `LDX #$09` (END), `AND #$08`, `BNE` past `LDX #$02`
   (CONTINUE). State 2 erases the box and twirls the player back onto the map.
   State 9 falls out of `GameOver_Loop` entirely — "handled specially outside
   of this routine".
2. **PRG030 $92B6 (file 0x3D2C6)** is where state 9 lands, and it re-reads
   `$7DCB` and branches on bit 3 a *second* time. Set → `$932A`, the
   out-of-lives hand-off (reset, or pass the turn to the other player in 2P).
   Clear → restore lives to 4 and the saved map position, then clear cards,
   coins and map completions — the Game Over penalty
   `qol::apply_no_game_over_penalty` defuses.

So "continue" is reachable through two independent doors, and closing only the
PRG010 one leaves the PRG030 restore path live. `qol::apply_mariomon` shuts
both: it retunes the `LDX #$02` operand to `#$09` and NOPs the `AND #$08` at
PRG030 $92C1 (file 0x3D2D1), after which `A` is `$60` or `$68`, both non-zero,
so the hand-off is taken whichever entry was picked.

**The popup text is written twice, too.** The map is horizontally mirrored, so
`Video_DoGameOver00` (PRG010, file ~0x14110) emits each string into both
nametables, and the second copy is split around the seam: CONTINUE is one run
at VRAM `$29AF` and, separately, `"C"` at `$29BF` plus `"ONTINUE"` at `$29A0`.
Any retitling has to hit both, at file **0x1412C** and **0x141AC**.

### Reclaimable Dead *Code* in PRG000 — Invisible to `--free-space`

`smb3-rs --free-space` counts `$FF` filler runs, so it reports PRG000 as having
**zero** free bytes. PRG000 nonetheless contains dead *code*, which matters
because it is the bank mapped at **$C000–$DFFF for the whole of
`Player_DoGameplay` and the object update loop** (PRG030 sets `PAGE_C000 = 0`
immediately before calling both). It is therefore the only sizeable dead space
reachable by a plain `JSR` from in-level code in an always-live window — the
always-mapped banks are effectively full (PRG030's largest gap is 42 bytes,
PRG031's is 30).

All three verified unreferenced 2026-08-18:

| CPU range | File offset | Bytes | Contents |
|-----------|-------------|-------|----------|
| $C3E7–$C406 | 0x003F7 | **32** | Unlabelled leftover "float around" debug routine (reads `Pad_Holding`, writes `Player_XVel`/`YVel` directly) plus the 3-byte velocity table only it reads. Nothing falls into it — the byte before is the end of `PowerUp_Ability` — and no `JSR`/`JMP $C3EA` exists anywhere in the ROM (the `PRG010_C3EA` hits are a different bank). |
| $D9EC–$DA14 | 0x019FC | **41** | SMB3-J-only suit-loss code, skipped by the vanilla `JMP $DA15` at $D9E9. Its two inbound labels (`PRG000_D9F7`, and `SMB3J_SuitLossFrame`) are referenced *only from inside the block itself*. |
| $D9CC–$D9D2 | 0x019DC | 7 | `SMB3J_SuitLossFrame` table, read only by the block above. Separated from it by live code. |

Also in PRG000, already partly claimed: **$C918–$C926** (15 bytes, file 0x00928)
— bytes skipped by the vanilla `JMP $C927` at $C915; 7 are used by
`FS_HOLD_LEFT_HELPER`, leaving 8.

**Caveat:** these are unclaimed but *unregistered*. Taking any of them means
adding a `FREE_SPACE_ALLOCATIONS` row in `rom_data/free_space.rs`, which is what
makes the write-log audit and the overlap tests cover it.

---

## Power-Up / Item Data

### Global Item ID Table

| ID | Item |
|----|------|
| 0x00 | Nothing / Mushroom (context-dependent) |
| 0x01 | Mushroom |
| 0x02 | Fire Flower |
| 0x03 | Super Leaf (Raccoon) |
| 0x04 | Frog Suit |
| 0x05 | Tanooki Suit |
| 0x06 | Hammer Suit |
| 0x07 | Jugem's Cloud |
| 0x08 | P-Wing |
| 0x09 | Starman |
| 0x0A | Anchor |
| 0x0B | Hammer |
| 0x0C | Warp Whistle |
| 0x0D | Music Box |

### Inventory Item-Use Dispatch (PRG026)

When the player uses an inventory item on the map, `Inv_UseItem` at CPU $A53A (file 0x3454A)
loads the item ID from `$7D80,Y` and dispatches via a `DynJump` table at CPU $A540 (file 0x34550).

**DynJump table (14 word entries, little-endian).** Dumped from the ROM
2026-09-12 — the 28 bytes at 0x34550 are
`a6a4 b6a5×8 71a6 82a6 bba6 60a7 a1a6`. **Four of the handler addresses below
were wrong before that dump** (Starman, Hammer, Whistle and Music Box were each
listed one byte high or, for the last two, at unrelated addresses); they are
corrected here.

| Index | Item | Handler | CPU Addr | File Offset |
|-------|------|---------|----------|-------------|
| 0 | *(empty slot)* | — | $A4A6 | 0x344B6 |
| 1 | Mushroom | Inv_UseItem_Powerup | $A5B6 | 0x345C6 |
| 2 | Fire Flower | Inv_UseItem_Powerup | $A5B6 | 0x345C6 |
| 3 | Super Leaf | Inv_UseItem_Powerup | $A5B6 | 0x345C6 |
| 4 | Frog Suit | Inv_UseItem_Powerup | $A5B6 | 0x345C6 |
| 5 | Tanooki Suit | Inv_UseItem_Powerup | $A5B6 | 0x345C6 |
| 6 | Hammer Suit | Inv_UseItem_Powerup | $A5B6 | 0x345C6 |
| 7 | Cloud | Inv_UseItem_Powerup | $A5B6 | 0x345C6 |
| 8 | P-Wing | Inv_UseItem_Powerup | $A5B6 | 0x345C6 |
| 9 | Starman | Inv_UseItem_Starman | $A671 | 0x34681 |
| 10 | Anchor | Inv_UseItem_Anchor | $A682 | 0x34692 |
| 11 | Hammer | Inv_UseItem_Hammer | $A6BB | 0x346CB |
| 12 | Whistle | Inv_UseItem_Whistle | $A760 | 0x34770 |
| 13 | Music Box | Inv_UseItem_MusicBox | $A6A1 | 0x346B1 |

Items 1–8 all route to the shared `Inv_UseItem_Powerup` handler. Items 9+ have dedicated
handlers with incompatible animation/state machine layouts.

**The shared tail, and what consumes an item.** Every handler that succeeds ends
`JSR Inv_UseItem_ShiftOver` ($A61B) then `JMP Inventory_ForceFlip` ($A426).
`ShiftOver` is the half that *deletes* the item — it copies each later slot back
over the used one and zeroes the last. So **a handler that omits it leaves the
item in the inventory**, which is the whole mechanism behind a permanent,
re-usable item; there is no flag for it anywhere. `Inventory_ForceFlip` closes
the panel and returns to the map.

`Inv_UseItem_Denial` ($A687) is the failure tail: queue `SND_MAPDENY` ($80) into
`Sound_QMap` ($04F6) and `RTS`, leaving the item alone. It is shared — the
Hammer jumps to it when no rock is adjacent — so it is live code sitting inside
the vanilla Anchor handler's byte range and must not be reclaimed along with it.
`Sound_QLevel1` ($04F2) with `SND_LEVELPOOF` ($80) is the matching success cue.

**PRG010 is still mapped at $C000 while the inventory panel is open.**
`Inv_UseItem_Hammer` calls `MapTile_Get_By_Offset` there, so an item handler in
PRG026 can `JSR` into map-side code at $C000-$DFFF directly. The $8000 window is
PRG030 as always, so map tables like `Tile_Mem_Addr` are reachable too.

**Anchor specifics.** `Inv_UseItem_Anchor` tests and sets `Map_Anchored`
($7970), a per-map flag `Map_Init` clears (`prg030.asm:548`). With the wand
cutscene skipped the airship never leaves its castle tile, so the vanilla effect
is dead — which is what makes item $0A the free slot that both
`items::write_mystery_anchor` and `canoe_gate` repurpose.

Inside `Inv_UseItem_Powerup`, the instruction `LDX $7D80,Y` at CPU $A5C8 (file 0x345D8)
re-reads the item ID into X. **`X` is the whole interface** — the handler acts on it
directly, so a patch that substitutes an item need only leave a different value in `X`.

> **Correction (2026-09-12).** This paragraph used to say the value "drives the
> powerup animation state machine in PRG031 via `$07F5`", and that the handler
> stores the item to `$07F5`. **Both halves are wrong.** `$07F5` is
> `Music2_Hold` (`smb3.asm:2185`) — the sound engine's slot for a Set 2 song to
> restart after a Set 1 song finishes (`prg031.asm:405/530/554`). Counting the
> RAM map from the `$07E3-$07EF unused` padding gives `DMC_Queue` $07F0,
> `DMC_Current` $07F1, `Sound_Sq1_CurFL` $07F2, `Music_NseStart` $07F3, one pad
> byte $07F4, then `Music2_Hold` $07F5.
>
> **What the handler actually does** is `STA World_Map_Power,X` at CPU **$A608**
> (file **0x34618**, verified bytes `9D 46 07`) — it writes the map-side suit
> reserve. That is the entire effect of "using" a power-up item; everything else
> in the handler is palette, sound and the poof animation.
>
> This error had a cost: `items.rs`'s mystery-anchor trampoline carried a
> `STX $07F5` on the strength of it, writing an item ID into the sound engine
> for no reason. Removed in 2.0.1.

`Inv_UseItem_Anchor` ($A682) sets `Map_Anchored`, plays the anchor sound, removes the
item from inventory, and returns — it never enters the powerup animation path.

### The Suit Reserve: How a Map Item Becomes a Level Power-Up (PRG008 / PRG030)

Three sites, all verified 2026-09-12, and together they are the whole of it —
**the inventory panel is already an "equip" screen**, and nothing more elaborate
exists behind it:

| What | CPU | File | Bytes | Meaning |
|---|---|---|---|---|
| Equip | $A608 | 0x34618 | `9D 46 07` | `STA World_Map_Power,X` — `Inv_UseItem_Powerup`'s only lasting effect |
| Level entry | $A24D | 0x1025D | `BD 46 07 85 ED` | `LDA World_Map_Power,X / STA Player_Suit` in `Level_Initialize` |
| Level exit | $8F38 | 0x3CF48 | `A5 ED 9D 46 07` | `LDA Player_Suit / STA World_Map_Power,X`, only when `Level_ExitToMap` |

`World_Map_Power` is `$0746`/`$0747` (per player) — the **map-side reserve**.
`Player_Suit` is `$00ED` — the **in-level current suit**. `Map_Power_Disp`
(`$03F3`) is display only, re-seeded from the reserve on map load.

Two consequences worth knowing before patching anything here:

- **Death costs the suit through the exit copy, not through a death routine.**
  `Player_Die` sets `Player_QueueSuit = 1`, which zeroes `Player_Suit`, and the
  zero is then written back to the reserve by the site above. NOPing the three
  bytes of the `STA` at 0x3CF48 makes the map suit sticky across a death.
- **Cloud (7) and P-Wing (8) are special-cased inside the handler.** Cloud skips
  the `STA World_Map_Power,X` entirely; P-Wing writes 3 (Leaf). Any scheme that
  treats "the equipped item" as a plain item ID has to account for both.

### The Inventory Is a Compacted List (PRG026)

`Inventory_Items` (`$7D80`, 28 slots, four rows of seven) is not an addressed
array — it is a **packed list with no holes**, and the engine's routines both
assume and maintain that:

- **Use** — `Inv_UseItem_ShiftOver` memmoves the whole tail down over the used
  slot (`LDA Inventory_Items+1,Y / STA Inventory_Items,Y`, loop at
  `PRG026_A638`, file **0x34648**, running to index 27) and zeroes the last one.
  It shifts the tail wholesale, so it does **not** close a pre-existing hole —
  a gap just moves down with everything else.
- **Panel input** — `PRG026_A4A1` (file **0x344B1**) reads slot 0 first and
  `RTS`es when it is zero. Left/right *and* the A-press "use" path both sit
  behind that check, so **an empty slot 0 makes the whole panel inert**: no
  cursor, no item use, even when later slots hold items.
- **Holes above slot 0 are survivable.** Moving the highlight onto an empty slot
  re-enters the move in the same direction (`PRG026_A4EB`, file **0x344FB**), so
  the cursor skips gaps. Only slot 0 is fatal.

**Consequence for any patch that seeds the inventory**: write from slot 0 upward
and leave no gap. Parking an item in a high slot at new-game time — a guaranteed
whistle, say — makes it permanently unreachable unless something else fills
every slot beneath it. The world maze hit exactly this: its whistle sat in slot
3 above the (by default empty) starting-item slots 0-2 and could never be used.

### Inventory Item Draw (PRG026)

`Inventory_DrawItemsOrCards` at CPU **$A366** (file **0x34376**) draws every non-empty
reserve slot. Per slot it does:

```
LDY $0D                ; slot index 0-27
LDA $7D80,Y            ; item ID (file 0x34378 = B9 80 7D)
BEQ +0x1E              ; empty? skip past draw
ASL A / ASL A / TAY    ; Y = item * 4 (file 0x3437D = 0A 0A A8)
LDA $03E5 / AND #$07 / CMP #$04 / BEQ +4 / TYA / ORA #$02 / TAY  ; bottom-row select
LDX $0C
LDA ($0E),Y            ; fetch from InvItem_Tile_Layout
STA $0301,X            ; -> sprite RAM
...
```

`InvItem_Tile_Layout` is 14 rows × 4 bytes (one row per Global Item ID 0x00-0x0D); each
row is a 2×2 grid of 8×8 CHR pattern IDs. The Anchor row (item 0x0A) is at table
offset **0x28** and contains `02 03 12 13`.

Palette is hardcoded `#$03` (no per-item attribute table; the routine STAs `#$03` to the
two attribute slots of each sprite pair).

**Patch site to force every drawn slot to a single item's tiles:** replace `0A 0A A8` at
file `0x3437D` with `LDY #<offset>; NOP`. The `LDA $7D80,Y / BEQ` prologue is preserved
so empty slots still skip; non-empty slots fetch from the chosen row.

**Hilite (cursor-selected slot)** uses a separate routine `Inv_Display_Hilite` at CPU
**$A868** (file **0x34878**, verified bytes `A0 C8 A5 DA F0 08` = `LDY #$C8 /
LDA Map_UseItem / BEQ`; the previously documented $A86B was three bytes into it)
with its own table `InvItem_Hilite_Layout` at CPU **$A84C**
(file **0x3485C**) — 14 rows × 2 bytes (left/right CHR pattern). The routine loads the
hovered slot's item ID via `LDX $7D80,Y` at CPU $A88E (file 0x3489E) then computes the
2-byte-stride index with `TXA; ASL A; TAX` at CPU $A899 (file **0x348A9** = `8A 0A AA`).
**Patch:** `0x348A9` `8A 0A AA` → `A2 <id*2> EA` (`LDX #<idx>; NOP`). For the Anchor
(`InvItem_Hilite_Layout` row offset `0x14` = `95 97`) the patch is `A2 14 EA`.

**Hilite palette** is uploaded separately by `InvItem_SetColor` (called from
`Inventory_DoHilites`). The vanilla per-item palette table `InvItem_Pal` at CPU **$A514**
(file **0x34524**, 14 bytes) is read via `LDA InvItem_Pal,X` at CPU $A52A
(file **0x3453A** = `BD 14 A5`); the value is then written to `Palette_Buffer+$1E`
($07DF), which colors the highlighted slot's tiles. The routine early-exits when
`Level_Tileset == 7` (Toad House interior) so it has no effect there.
**Patch site to lock the hilite color to a single palette entry:** `0x3453A` `BD 14 A5` →
`A9 <pal> EA`. For the Anchor (`InvItem_Pal[0x0A] = $07`) the patch is `A9 07 EA`.

### Toad House Item Reveal (PRG002)

Toad House chests are object **OBJ $35 / `OBJ_TOADHOUSEITEM`**, distinct from in-level
treasure boxes (OBJ $52). The handler `ObjNorm_ToadHouseItem` lives in PRG002
(southbird `PRG/prg002.asm` lines 4082-4240). It reads `Objects_Frame,X` (the actual
item ID, RAM `$0669`) three times:

| CPU | File | Role | Safe to redirect for visual-only? |
|-----|------|------|-----------------------------------|
| $B4F7 | 0x05507 | `LDY Objects_Frame,X` then `LDA ToadItem_PalPerItem,Y` — sets BG palette | yes |
| $B55A | 0x0556A | `LDA Objects_Frame,X` then `STA Inventory_Items,Y` — gives item to player | **no** — patching changes the reward |
| $B57A | 0x0558A | `LDA Objects_Frame,X` then `TAX; LDA ToadItem_PatternLeft-1,X; ...` — selects floating-item sprite tiles + attr | yes |

**Patches to force the visual reveal to a fixed item without changing the reward:**
- `0x05507` `BC 69 06` → `A0 <id> EA` (`LDY #<id>; NOP`) — for Anchor: `A0 0A EA`.
- `0x0558A` `BD 69 06` → `A9 <id> EA` (`LDA #<id>; NOP`) — for Anchor: `A9 0A EA`.
- Leave `0x0556A` alone so the player still receives the real item.

#### Which item a house gives: `THouse_Treasure` and two adjacent tables (PRG029)

A Toad House's reward is selected by **its own object-pointer high byte**, not by
its tileset or position: `PRG030_893F` intercepts tileset 7 and reinterprets the
entry's object pointer, low byte → `THouse_ID`, **high byte → `THouse_Treasure`**
(`$03EB`). So a house's "level pointer" *is* its reward selector.

`ToadHouse_ChestPressB` (PRG029, CPU **$D16B**) resolves it. The bytes at file
**0x3B1AB** onward, read from the ROM 2026-09-12 (PRG029 maps file = CPU +
`0x2A010`):

```
AE EB 03   LDX THouse_Treasure
CA         DEX                    ; X = THouse_Treasure - 1
E0 05      CPX #$05
30 0E      BMI +14                ; X < 5 -> straight to the Item2Inventory load
; --- X >= 5 only: a random draw within a 3-wide window ---
AD 82 07   LDA RandomN
29 0F      AND #$0F
A8         TAY
B9 54 D1   LDA ToadHouse_RandomItem,Y   ; 0, 1 or 2
18 7D 4A D1  CLC / ADC ToadHouse_ItemOff,X   ; + the window base
AA         TAX
BD 3B D1   LDA ToadHouse_Item2Inventory,X
AA E8      TAX / INX              ; 0 means "no box opened"
60         RTS
```

**The three tables are contiguous, and their exact lengths matter:**

| Table | CPU | File | Length | Vanilla |
|---|---|---|---|---|
| `ToadHouse_Item2Inventory` | $D13B | 0x3B14B | **15** | `0C 08 04 05 06 04 05 06 01 02 03 04 02 03 05` |
| `ToadHouse_ItemOff` | $D14A | 0x3B15A | 10 | `02 03 0A 0A 0A 05 08 0B 0E 11` |
| `ToadHouse_RandomItem` | $D154 | 0x3B164 | 16 | `00 01 02` ×5 + `00` |

`$D14A − $D13B = 15` is the boundary check — a writer that treats
`Item2Inventory` as longer than 15 bytes lands in `ItemOff`. **That is a real bug
this project shipped**: `items.rs` wrote 21 bytes here until 2.0.1, on a "7
houses × 3 items" misreading of the first table.

`ItemOff[0..4]` are dead in vanilla — the `BMI` at 0x3B1B1 takes a direct index
for `X < 5`, so the first byte ever read is **`ItemOff[5]`** (`$05`, the "random
super suit" window: indices 5-7 = Frog / Tanooki / Hammer). `ItemOff[6]` (`$08`)
is the basic-item window (indices 8-10 = Mushroom / Flower / Leaf) and is the one
most houses use. Index arithmetic stays inside the 15-entry table as long as the
item pool caps at `0x0C`: the draw adds 0-2, so `0x0C + 2 = 14`.

**There are 22 Toad Houses, not 7**, and they are identified in the world
pointer tables by `lay = $AD60` with `obj_lo = $00`. Census by treasure type
(from the pointer tables, 2026-09-12):

| Type | X | Reads | Count | Worlds |
|---|---|---|---|---|
| 3 | 2 | direct — Frog | 2 | W2, W3 |
| 4 | 3 | direct — Tanooki | 2 | W4, W5 |
| 5 | 4 | direct — Hammer | 1 | W6 |
| 6 | 5 | `ItemOff[5]` — random suit | 2 | W7 ×2 |
| 7 | 6 | `ItemOff[6]` — random basic | 10 | W1-W7 |
| 8 | 7 | `ItemOff[7]` | 3 | W3 ×3 |
| 9 | 8 | `ItemOff[8]` | 2 | W4, W5 |

Types 1 (whistle) and 2 (P-Wing) exist in `Item2Inventory` but no house carries
them in its pointer — they are set at runtime (`prg001.asm:2791` forces
`THouse_Treasure = 1` for the 1-3 whistle house).

**One item per visit.** Three chest tiles are drawn (`ToadHouse_Box_X`) but all
three share the single `THouse_Treasure`, and opening any of them sets
`Map_ReturnStatus = 0` and `INC Level_ExitToMap`.

### Princess Letter Cutscene Item (PRG027)

The between-worlds Princess letter cutscene flashes the awarded item's sprite next to
the letter text. The reward path and the visual path are separated:

- **Give-item path** — `Letter_GiveIncludedItem` at CPU **$A1D9** reads from
  `LetterItem_ByWorld` at file **0x360DE** (7 bytes, one per W1-W7, vanilla
  `08 07 0D 08 07 08 00`), caches the picked ID into `CineKing_Var` at RAM `$9A`,
  and stores it into `Inventory_Items`. **Must remain vanilla.**
- **Per-frame visual path** — `TAndK_WaitForA` re-reads `$9A` each frame via
  `LDY $9A` at CPU **$A18D** (file **0x3619D** = `A4 9A`) and uses Y to index four
  tile/attr tables at $A0D4, $A0E1, $A0EE, … to render the floating item sprite.

**Patch site to force the cutscene visual to a fixed item without changing the
reward:** replace `A4 9A` at file `0x3619D` with `A0 <id>` (`LDY #<id>`). For the
Anchor: `A0 0A`. The item stored into the player's inventory is unaffected.

### Treasure Box (In-Level Chest) Draw

The Toad-House / fortress chest object is handled in PRG003:
- `ObjInit_TreasureBox` at CPU **$A297** (file **0x62A7**)
- `ObjNorm_TreasureBox` at CPU **$A2C6** (file **0x62D6**) with a per-item branch at
  CPU **$A33A** (file **0x634A**)

Both handlers read the chest's payload from **`Level_TreasureItem`** at RAM **`$7963`**
via `LDA $7963` (3 bytes `AD 63 79`). Three reads total in PRG003:

| CPU | File | Role | Safe to redirect for visual-only? |
|-----|------|------|-----------------------------------|
| $A297 | 0x62A7 | Init: seeds palette via `ToadItem_PalPerItem,Y` + stores `Objects_Var5,X` | yes |
| $A321 | 0x6331 | Calls `Player_GetItem` — actually awards the item to the player | **no** — patching changes the reward |
| $A33A | 0x634A | Sets `Objects_Frame,X` (sprite frame) + indexes `TBoxItem_MirrorFlags,Y` | yes |

`TBoxItem_MirrorFlags` (PRG003, just before `ObjNorm_IceBlock`) is 14 bytes:
`00 81 82 03 80 81 82 03 00 81 02 03 00 01` — item 0x0A (Anchor) = `02`.

`ToadItem_PalPerItem` lives in PRG000 (CPU base $C000) around CPU $C400; full 14-byte
table: `30 16 2A 2A 2A 17 27 36 27 30 07 36 27 27` (item 0x0A = `$07`).

**Patch sites to force the visual reveal to a specific item without changing the
reward:** replace `AD 63 79` at `0x62A7` and `0x634A` with `LDA #<id>; NOP`
(`A9 <id> EA`). Leave `0x6331` alone so `Player_GetItem` still receives the real item.

### LATP_QBlocks — ? Block Item Table

File offset: **0x1168D** (17 bytes, in PRG008)

This table maps ? block tile types to the item they produce. Tile IDs start at
`TILEA_QBLOCKFLOWER` ($60), so tile $60 = index 0, tile $61 = index 1, etc.

| Index | Tile | Name | Default | Item |
|-------|------|------|---------|------|
| 0 | $60 | QBLOCKFLOWER | $01 | Mushroom / Fire Flower |
| 1 | $61 | QBLOCKLEAF | $02 | Super Leaf |
| 2 | $62 | QBLOCKSTAR | $03 | Starman |
| 3 | $63 | QBLOCKCOIN | $04 | Coin |
| 4 | $64 | QBLOCKCOINSTAR | $05 | Coin or Star |
| 5 | $65 | QBLOCKCOIN2 | $04 | Coin |
| 6 | $66 | MUNCHER | $00 | Mushroom (context) |
| 7+ | $67+ | BRICK etc. | varies | Bricks, special blocks |

LATP item IDs (different from Global Item IDs and Player_Suit values):
- $00 = Mushroom (context-dependent)
- $01 = Mushroom / Fire Flower
- $02 = Super Leaf
- $03 = Starman
- $04 = Coin
- $05 = Coin or Star

**Important:** Index 1 (leaf) must not be randomized — World 6-5 requires a
leaf ? block to beat the level (flying needed).

#### From a hit tile to a spawned object (verified 2026-11-19)

1. **Tile → item code.** `LATP_PowerUps` (`prg008.asm:4830`; the ? range is
   `LATP_QBlocks` above) gives every action tile an item code `0`–`B`.
2. **Item code → handler.** `LATP_HandleSpecialBounceTiles` jumps through
   `LATP_JumpTable` (file `0x117E1`, one word per code). Each handler sets
   `PUp_StarManFlash` ($0586: `$00` flower/leaf, `$80` star and coin-or-star)
   and returns `Y` = an index into PRG001's `Bouncer_PUp`. `Y` = 0 means no
   bounce; `$80` means a brick broke.
3. **Index → object.** `Player_Bounce` = restore-tile nibble | `Y` becomes the
   bouncing block's `Objects_Var1`. At bump position 10, PRG001 (`$A56F` /
   `$AAC5`) does `Var1 AND #$0F` → `LDA Bouncer_PUp,Y` (file `0x024FC`:
   `00 00 19 1E 0C 0D 1F 0B` = none, none, flower, leaf, star, mushroom, vine,
   1-Up). That object is stored into slot 5 at `$A587` / `$AADD`.

The low nibble is never range-checked. **Index 8 reads `$03`**, the first byte
of `Bounce_TileReplacements` (`CHNGTILE_TOGNOTEBLOCK`), which no vanilla block
produces. That makes it a clean marker. Nothing else reads `Player_Bounce`
except as zero/non-zero, and its high nibble (the restore tile) is untouched.

**Spare pieces:**
- **Tile `$65`** (`TILEA_QBLOCKCOIN2`, "? block with coin (again)") duplicates
  `$63`. Three vanilla blocks use it, all via power-block shape 4: 2-1
  (`0x294EC`), 7-1 (`0x24CEA`) and Unused5 (`0x2B85A`). Shape 3 (coin-or-star)
  gives the same coin unless Mario is invincible. Its `LATP_QBlocks` byte is
  at file `0x11692`.
- **Every block family's star is item code 3** (`LATP_Star`): ? `$62` (file
  `0x1168F`), brick `$6A` (`0x11697`), note `$31` (`0x11688`) and wood `$75`
  (`0x1168C`). The coin-or-star blocks are code 5 (`LATP_CoinStar`), a
  separate handler, so the star chains never pass through code 3.
- **Code `B`** (`LATP_BrickAltClear`, `$B90D`, file `0x1191D`, 10 bytes) is
  reached only by `TILE9_PIPEWORKS_JCT`, the unused desert pipeworks tile.
- There are no spare brick, note or wood tiles. Brick coin-or-star (`$6C`) and
  ? coin-or-star (`$64`) drive star chains in 3-2, 5-1, 5-7, 6-1, 7-3 and 8F1.
- Undefined `TILEA_` numbers are not free. Tile numbers outside the shared
  block ranges are per-tileset: `$76`–`$78` are Plains' Bullet Bill cannon,
  for example.

**Suit Blocks** (`items::block_spawn`) uses all of this. `$65` and the brick,
note and wood stars → code `B`; the ? star `$62` keeps code 3, so 7-7's fixed
stars stay stars. The handler at `$B90D` is rewritten to `LDA #$80 / STA
PUp_StarManFlash / LDY #8 / RTS` — `LATP_Star` with the marker index, so a
suit block that comes out a star cycles like one. The spawn hook sees `$03`
and swaps in the Starman or a suit object; see "Unused Group-0 Objects".

**The power-up gate** (`maze::powerup_gate`, 2026-11-21; the Power-up Gates
option since 2026-12, rebased onto Wild and the Shell Suit) takes the 36 bytes
of `LATP_Flower`, `LATP_Leaf` and `LATP_Star` (`$B7EC–$B80F`, file
`0x117FC`). Each is reached only from its own `LATP_JumpTable` word, and the
run ends exactly at `LATP_Coin` (`$B810`). Codes 1-3 are repointed at `$B7EE`;
code `B` (suit blocks) is not touched here. The routine picks the vanilla
product (a small player still gets the mushroom from a flower or leaf block,
and the star ignores size), then shifts `maze_state::POWERUPS_FOUND` (`$7ADF`)
right by the `Bouncer_PUp` index. Carry then holds bit `index - 1`, so the
bits are flower `$02`, leaf `$04`, star `$08` and mushroom `$10`. With carry
clear the `BCC` lands on `LATP_Coin`. Things verified while writing it: the
only caller (`prg008.asm:4985`) reads only `Y` on return, so `Temp_Var1` is
free inside a handler, and `LATP_CoinCommon` overwrites both `Y` and
`Temp_Var1`, so the coin path is indifferent to what it is entered with.
Modern Power-ups' two operand writes (`0x11802`, `0x11810`) fall inside this
run; the gate's Modern arm replaces `LDY Player_Suit` with `LDY #$01` instead.

**Suits have a bit each**: Tanooki `$20`, Frog `$40`, Hammer `$80`. They gate
three things:

- **Big ? suit boxes** (`FS_BIGQ_GATE`, PRG005 file `0x0BFD6`, `$BFC6`): a
  `JSR` over `BigQBlock_Open`'s `LDY #5 / JSR BigQBlock_EmergePowerup`
  (`$B6E5`). A box `$98`-`$9A` shifts `$7ADF` right by its ID less `$92`; with
  the bit clear it becomes the 3-Up box `$94` before its prize emerges, and
  vanilla's own 3-Up test pays three 1-ups. Boxes below `$98` (the 3-Up and the
  unused `$95`-`$97`) are not gated.
- **Suit blocks** (`items::block_spawn`): the spawn routine `JSR`s a 38-byte
  pick (`FS_SUIT_PICK`, PRG001 `0x0386A`, `$B85A`) in place of its `AND #3` /
  `AND #7` table read. A bits table after the pool keys each slot by what it
  holds (Fire and Leaf by their own bits, the star by `$08`); the pick counts
  `hash & 15` down over the unlocked slots, so duplicates keep their weight and
  all-unlocked is exactly the ungated pick, and gives the 1-up past the pool
  when none is unlocked.
- **Wild's small Mario** (`FS_SMALL_PICK`, PRG001 `0x03FE6`, `$BFD6`, 16
  bytes): the mushroom only with bit `$10`, a 1-up before.

Both PRG001 runs are the Shell Suit's (`FS_SHELL_GRANT`, `FS_SHELL_FLIP`). The
pipeline turns Special Suits off under the gates, so each run has one owner
per seed.

**The unlock icon** (file `0x3581D`, CPU `$B80D`, PRG026) is what the on-clear
dispatcher calls instead of `StatusBar_Fill_World` when its table holds a
power-up row. It rescans the table for that cell, and on a match queues two
8-tile rows at `$2B36`/`$2B56` (`CardVStartU`/`L`'s first card): blank box,
`$AA`, the item's `InvItem_Tile_Layout` tiles, `$AA`, blank box. Then it falls
on to `StatusBar_Fill_World`. Nothing remembers the icon: on the map the card
boxes are drawn only at map entry (before op 8) and when the item box closes,
and both read the real `Inventory_Cards`, so the icon lasts until one of those
or the next level. In 2P the turn hand-over redraws the bar for the other
player. The map's own BG and sprite CHR (`$14`-`$17`, `$20`-`$23`) have no
power-up art. The bar's pages `$5C`-`$5F` do, which is why it goes there.

**The Starman is the suit object.** A Big ? box's suit is a Starman whose
`Objects_Frame` is 1/2/3. The frame picks the picture (suit art lives only in
page `$4C`, which only the Big ? box objects request), the palette at Init
(`Star_Palettes`, `$A7xx`), and, at touch, the suit through
`PUp_StarOrSuitFrames` (`00 05 04 06`). The suit half of
`ObjHit_StarOrSuit` starts at `PRG001_A818` (`TAY` / `LDA
PUp_StarOrSuitFrames,Y` / …), entered with `A` = 1/2/3. `ObjNorm_StarOrSuit`
(`$A7D6`) colour-cycles while `PUp_StarManFlash` is negative; the suit
objects enter it there, so they cycle too. (Until 2026-11 they entered at
`$A7E0`, past the cycle, and drew an upside-down star in the suit's Big ?
palette.)

**Any suit, from `$A81C`.** `PRG001_A818` is `TAY` / `LDA
PUp_StarOrSuitFrames,Y` / `CMP <Player_Suit` / `BEQ` (already wearing it:
just the power-up sound) / `TAY` / `INY` / `STY Player_QueueSuit` / poof /
collect. Entered at `$A81C` (`C5 ED`, the `CMP`) with a `Player_Suit` value
already in `A`, it queues *any* power-up, not just the table's three: Fire
(2) and Leaf (3) work, with the suit poof instead of the flower's flicker.

#### Suit Blocks Wild (2026-11-22)

Wild (`SuitBlocks::Wild`) takes the star out of the suit block. Its pool is
Fire $0F ×2, Leaf $10 ×2, Tanooki, Frog, Hammer, and one of the three again,
picked per seed (`AND #7` needs eight slots for five outcomes). The suit tiles
are `$65` and the brick, note and wood **flowers** (`LATP_QBlocks` file
`0x11695`, `LATP_Notes` `0x11686`, `LATP_Woodblocks` `0x1168A`, all vanilla
code 1); the brick, note and wood stars keep code 3 and stay real stars. The
reroll (`items::powerups`) rolls suit block 5 to 1 over the star tile in every
family, and never the star where a block must make small Mario big or (with
Hammer Vulnerable Koopalings) on an airship.

**The mushroom reads `PUp_StarManFlash`.** `ObjInit_PUpMush` and
the mushroom's draw path treat a non-zero flash as "came out of a Big ? box":
it gets a sideways X velocity, pops up at `-$38` and skips the rise mask, so it
appears over the block instead of rising out of it. The flower's Init and
Norm read it the same way. The suit handler sets the flash to `$80` for the
colour cycle, so Wild's small-Mario path clears it before spawning the
mushroom — `ASL PUp_StarManFlash` turns `$80` into `$00` in three bytes.

#### The Shell Suit: a new suit as suit 6 plus a marker (2026-11-24)

`SpecialSuits::Shell` (`items::shell_suit`) puts a Shell Suit in Wild's
eighth slot, on object `$11`, and in the Big ? Mushroom box (`$95`, never
placed in vanilla; only the Big ? Blocks shuffle deals it). That box's
`BigQBlock_Item` / `BigQBlock_StarManFlash` entries (PRG005 file `0x0B6E3` /
`0x0B6EA`) become the Starman and `$07`: frame 3 (`PUp_StarManFlash AND #3`,
the Hammer picture) plus bit 2, which no reader of `PUp_StarManFlash` looks at
(the star/suit path uses `AND #3` and the sign; mushroom, flower and leaf only
test non-zero). `ObjInit_StarOrSuit`'s last store (`$A7D2`) jumps to a stub
that sets `Objects_FlipBits` (`$0679`) bit 7 when bit 2 is set, and the grant
reads that bit: upside-down means Shell. A Shell **is** `Player_Suit` 6, so every per-suit
table, the duck pose and the Hammer Suit's fireball block (`prg007.asm` ~5220,
which fakes `Player_StarInv` around `SObj_PlayerCollide` while ducking) carry
over. What tells it apart is a per-player byte at **`$7BD0`/`$7BD1`** (indexed
by `Player_Current`), in the unused SRAM run `$7BD0-$7C1F`: the suit last
granted, bit 7 set for a Shell. It only counts while `Player_Suit` is 6, so a
Shell hurt down to Big leaves it stale and harmless.

**Every way to suit 6 rewrites it.** In a level that is the star's suit grant
(`PRG001_A818`), reached by Big `?` boxes (frame index through
`PUp_StarOrSuitFrames` at `$A7FA`) and every mystery object (straight to
`$A81C` with the suit in `A`). The hook takes `$A818`'s `TAY / LDA
frames,Y` and the mystery entries' target, stores the marker, and when bit 7
changes jumps to `$A820` (`TAY / INY / STY Player_QueueSuit`) instead of the
"already wearing it?" compare — otherwise Hammer → Shell, suit 6 to suit 6,
would only play a sound. A queued suit always re-runs
`Level_SetPlayerPUpPal` (`Player_Update`, PRG008 `$A3F2`), even the same one.
On the map the only way is an inventory suit (`PRG026_A608`, `STA
World_Map_Power,X`), which now stores the new power-up into the marker too.

**The sites**, all whole-instruction swaps for a `JSR`:

| Site | Vanilla | Becomes |
|---|---|---|
| PRG000 `$D267` | `LDA Player_Kuribo / ORA Player_Statue / BNE D272` | shoe, statue or Shell: stomp the unstompable |
| PRG000 `$D27C` | `LDA Player_Statue / ORA Player_Kuribo / BEQ D29B` | the shoe's kill-on-stomp — for a Shell only when `ObjectGroup_Attributes3,Y` (`$A120`, `Y` = group index) has `OA3_NOTSTOMPABLE` |
| PRG008 `$BDA4` | `LDA Player_Kuribo / BEQ BDAE` (muncher) | shoe or Shell |
| PRG007 `$A247` | `LDA <Player_Suit / CMP #6` (throw gate) | a Shell reads as Big |
| PRG008 `$A550` | `LDA <Player_Suit / TAY` (`Level_SetPlayerPUpPal`) | `Y` = 3 for a Shell |
| PRG010 `$CE57` | `LDA Map_PostJC_PUpPP2,Y` (accent after a map move) | green for a Shell |
| PRG027 `$B8DD` | `LDA InitPals_Per_MapPUp+3,Y` (accent on map load) | green for a Shell |

The shared test lives in PRG030 (`FS_SHELL_TEST`, `$934C`) because PRG000 and
PRG008 have no free bytes; it answers in carry and keeps `X` and `Y`, which the
stomp code (object, group index) and the muncher loop both hold live.

**`PowerUp_Palettes` row 3 is free.** The Leaf row (file `0x10545`) is
`00 00 00 00` and never read: `Level_SetPlayerPUpPal` gives suit 3 Mario's or
Luigi's own row. The Shell's palette goes there — the Hammer row after the
palette randomizer, accent (`$0F`, the black) made `$1A`.

Left alone on purpose: the spike check (`PRG008_BD89`, same shape as the
muncher's; munchers only, by the user's call), the shell-kick site
(`PRG000_D343` — a Shell still kicks shells), and the Bob-omb sites in PRG003
(the shoe kills a Bob-omb on touch because it can't hold one; a Shell can).
The kill site is gated on `OA3_NOTSTOMPABLE` because the shoe's path kills
everything it lands on: the first playtest's Koopas and Buzzy Beetles died
instead of shelling. Under water (`$D267` is reached from the "in water" test
too) a Shell can stomp: the unstompable die the shoe's way, the rest take the
ordinary stomp.

**"Stomps like a Kuribo's Shoe" is the limit as well as the promise.** The
stomp lives in `Player_HitEnemy`, so an enemy whose touch never calls it hurts
the shoe and the Shell alike. Thirteen PRG002 enemies touch with a bare
`.word Player_GetHurt` in `ObjectGroup01_CollideJumpTable` — Ptooie and its
spike ball, Boo and both Boo Stretches, both Hot Foots, the three Nippers, the
charging Cheep Cheep and both pool-to-pool Cheep Cheeps — and Thwomps,
Rotodiscs, Podoboos and the bosses run collision of their own. A playtest
found Boo and Hot Foot; the user chose to leave all of them as they are.
Reaching the thirteen would be an 11-byte "Shell? `Player_HitEnemy` :
`Player_GetHurt`" stub, plus `OA3_NOTSTOMPABLE` on the nine that lack it
(only the stomp code reads that bit).

#### Kuribo's Shoe anywhere: tried and parked (2026-11-23)

A sixth Wild outcome, Kuribo's Shoe, with Select to kick it off, was built and
dropped because of its graphics (below). The code is on the local branch
`feature/kuribo-shoe` (commit `91bfb3b`, never pushed): `items::shoe_drop`,
its tests and `asm::check`, and the six-outcome pool in `block_spawn`. What
it established:

**Granting it is free.** `Player_QueueSuit` (`$0578`) = `$80` puts Mario in the
shoe in any level (`Player_Update`, PRG008: `INC Player_Kuribo`, `$0577`). The
star's suit grant at `$A81C` queues `A + 1` unless `A` equals `Player_Suit`, so
`LDA #$7F` / `JMP $A81C` gives the shoe, with the suit poof and sound. It is
the same 3-byte hit entry as Wild's other suits; object `$11` (an
`ObjInit_DoNothing` slot) was the one it used; the Shell Suit has it now.

**The shoe's graphics are the level's, not Mario's — this is what killed it.**
The shoe frames (`PF18` big, `PF43` small, `prg029.asm`) draw Mario's top from
his own page (`PatTable_BankSel+2`) but the shoe from tiles `$A9`/`$AB`, which
sit in sprite bank 5 (`PatTable_BankSel+4`, `$071D`), the enemy page. Vanilla
has the right page there only because the Goomba in a shoe requests it
(`OPTS_SETPT5 | $0B`), so outside 5-3 the shoe draws as garbage. The flying
shoe (`LostShoe_Pattern`, PRG007) uses the same tiles. This is probably why
vanilla poofs the shoe away at the goal (`prg029.asm:1103`).

- **How bank 5 is decided.** Every live object whose `ObjectGroup_PatTableSel`
  entry is non-zero writes its page **every frame it runs**
  (`Object_DoStateAction`, PRG000 `$CA7A`); only state 8 (poof dying) and
  `Objects_DisPatChng` (set by an exploding Bob-omb) skip it. The page persists
  until someone writes another. Objects run after the player each frame
  (`Player_DoGameplay`, then `Objects_HandleScrollAndUpdate`, PRG030), and the
  NMI uploads what was written last.
- **So a one-time load at pickup does not stick:** with a page-requesting enemy
  active it is overwritten in the same frame, before it is ever shown.
- **A per-frame write from `Player_Draw` lets enemies win:** it is
  overwritten whenever an enemy needs the bank, and shows the shoe otherwise.
  Tried (5 bytes: `LDY #$0B` / `STY $071D`), unplaytested. The shoe is still
  garbled whenever such an enemy is on screen. The open risk is an object that
  draws from bank 5 *without* requesting it, which would get the shoe page.
- **The only real fix is Mario's own pages:** two free 8x16 tile pairs at the
  same index in every page the shoe frames use (frame page offset 0 of each
  power-up root in `Player_PUpRootPage`, `$50 $54 $00 $40 $44`, plus `$53` for
  small), with `PF18`/`PF43` repointed. Not checked; the flying shoe would
  still need bank 5.

**PRG029 is mapped for every draw of Mario.** `Player_Draw29`
(`prg008.asm:422`) swaps PRG029 into `$C000`, calls `Player_Draw` (PRG029
`$CE9F`, file `0x3AEAF`) and swaps PRG000 back. Every state that shows Mario
(normal, vine, pipe, the grow/shrink transitions) goes through `Player_Draw`,
so a hook there runs once a frame in a level, from a bank with kilobytes free.
It is the natural home for any per-frame *player* feature: RAM, PRG008 (still
at `$A000`) and PRG030/031 are reachable; PRG000's `$C000` code is **not** (it
is switched out for the call), so anything from PRG000 has to be copied.
PRG027 also calls `Player_Draw`, from a cutscene.

**The hook site is shared.** `Player_Draw`+2, `LDA Player_FramePageOff,X`
(`BD 37 CE`, file `0x3AEB1`), is already Faster Frog's hook (`JSR $C5F0`,
applied in the MaCobra stage). A second feature hooking there should read the
site first and end with a `JMP` to whatever `JSR` it finds (or the displaced
load + `RTS` on a vanilla site), so both run. `X` (the frame) must survive;
`Y` is free (the next instruction reloads it).

**Dropping the shoe from PRG029** is a copy of vanilla's hit path:
`Player_LoseKuribo` (PRG000 `$DAB5`, file `0x1AC5`) claims a special-object
slot (`SpecialObj_ID` `$7FC6`, 6 slots, searched from 5 down) as
`SOBJ_KURIBOSHOE` (`$09`) at Mario's position (`SpecialObj_YLo` `$05BF`, `YHi`
`$7FD5`, `XLo` `$05C9`), `YVel` (`$05D3`) `-$30`, `XVel` (`$05DD`) `±16` away
from his facing (`Player_FlipBits` `$EF`), `Data` (`$06C7`) 0; `$DA32` queues
`SND_LEVELSHOE` (`$A0`) in `Sound_QLevel1` (`$04F2`). A hit also sets
`Player_FlashInv` (`$0552`) = `$71`. Select is bit `$20` of `Pad_Input` (`$18`,
new presses). The whole drop was 81 bytes plus a 3-4 byte tail.

**P-Wing, for reference.** Vanilla's P-Wing is just `Player_Power` = `$7F` and
`Player_FlyTime` = `$FF` at level init (`prg008.asm:502-512`); `$FF` is never
counted down, so a P-Wing mystery outcome would need those two writes at grant
time (about 5 bytes beside the hit entry in PRG001). Not built.

**PRG029's big run is unreferenced.** `prg029.asm` brackets `$C5EA..$CBFF`
with "BEGIN/END HUGE UNUSED SPACE". `FS_FASTER_FROG` (`$C5F0`, 24 bytes) sits
at its start; everything after it is free.

**PRG008 slack (not claimed).** `prg008.asm` marks `$A6AD..$A6BA` "Anybody
want to claim this?": three stray bytes and an unreachable `ORA` / `JSR` /
`JSR` / `JMP Player_Draw29`, about 14 bytes — PRG008's only known free run.

**The 2P Vs Challenge's sprite pages are not Vs-only.** It loads `$04`-`$07`
into the four sprite banks (`Do_2PVsChallenge`, PRG030), and each is also used
in normal play: `$04` by the title screen, `$05` by Toad, the Toad House item
and the treasure box (`OPTS_SETPT5 | $05`) and the letter scene, `$06` by the
end card's twinkle and `$07` by its spin-away (PRG002). Tiles on them that only
the Vs game draws could take new art, but only where those pages are loaded.
Which tiles are Vs-only has not been checked.

### Other Block / Power-Up Offsets

| File Offset | Size | Description |
|------------|------|-------------|
| 0x02611–0x02618 | 8 bytes | Bumped block attribute data (unknown secondary table) |
| 0x0261B–0x0262A | 16 bytes | Bumped block tile mappings |
| 0x003F0–0x003F6 | 7 bytes | Power-up properties (bit format: xxxxxx SF, S=no slide, F=flight) |
| 0x024EE–0x024F4 | 7 bytes | ? Block sprite output table |
| 0x01A3E | 1 byte | Post-hit transformation (what form after taking damage) |

### Player Power-Up States (RAM)

| Value | Form |
|-------|------|
| 0x00 | Small Mario |
| 0x01 | Super Mario |
| 0x02 | Fire Mario |
| 0x03 | Raccoon Mario |
| 0x04 | Frog Mario |
| 0x05 | Tanooki Mario |
| 0x06 | Hammer Mario |

The suit byte is `Player_Suit` (`$00ED`); the map-side reserve it is loaded from
on level entry is `World_Map_Power` (`$0746`/`$0747`) — see **The Suit Reserve**
above.

#### `PowerUp_Ability` — the engine's own per-suit capability table

`PowerUp_Ability` at CPU **$C3E0** (file **0x003F0**, PRG000), 7 bytes indexed by
`Player_Suit`, verified 2026-09-12:

```
suit:  0     1     2     3     4     5     6
      $00   $00   $00   $01   $02   $01   $02
      small super fire  racc  frog  tanu  hammer
```

Bit 0 is **can fly**; bit 1 is the Frog/Hammer no-slide behaviour. So a reusable
"can this player fly" test is 7 bytes and needs no new state:

```
LDY Player_Suit      ; A4 ED
LDA PowerUp_Ability,Y ; B9 E0 C3
AND #$01             ; 29 01
```

Two things this makes explicit: the **Hammer suit cannot fly** (`$02`, bit 0
clear), and only Raccoon and Tanooki can. PRG000 must be mapped at `$C000`, so
this is usable in-level but not from map-side code.

Flight itself gates on *both* the suit and a full P-meter: `Player_Power`
(`$03DD`) at `$7F` with `Player_FlyTime` (`$056E`) zero starts flight, and on the
ground the ability bit above is re-tested and clears `FlyTime` if unset. A P-Wing
sets `Player_FlyTime = $FF` (unlimited).

---

## Palette Data

### NES Palette Notes

Valid NES colors: 0x00–0x3F (64 colors). Avoid 0x0D (causes issues on some hardware).
Each palette entry is typically 3 color bytes + 1 shared background color.

### Character Palettes

| File Offset | Size | Description |
|------------|------|-------------|
| 0x10539–0x1053C | 4 bytes | Small/Big/Raccoon Mario |
| 0x1053D–0x10540 | 4 bytes | Small/Big/Raccoon Luigi |
| 0x10541–0x10544 | 4 bytes | Fire Mario/Luigi |
| 0x10549–0x1054C | 4 bytes | Frog Mario/Luigi |
| 0x1054D–0x10550 | 4 bytes | Tanooki Mario/Luigi |
| 0x10551–0x10554 | 4 bytes | Hammer Mario/Luigi |

### Other Palettes

| File Offset | Size | Description |
|------------|------|-------------|
| 0x36DAA–0x36DAD | 4 bytes | Lava / Rotodisc palette: `PalSet_Fort` BG Pal 4, sub-palette 2 |
| 0x36DFE–0x36E01 | 4 bytes | Bowser / Donut Lift palette: `PalSet_Fort` SPR Pal 1 (row 9), sub-palette 3 |

### Palette Sets — `PalSet_*` (PRG027, verified 2026-10-09)

Every level, map, Toad House, bonus game and 2P Vs screen gets its 32 colors from
one routine, `Setup_PalData` (PRG027 `$B83F`, file 0x3784F). It copies them into
`Pal_Data` (`$7DDE`, 32 bytes), the master copy that the fades and the PPU upload
work from. This subsection was checked against the Rev 1 ROM bytes, not just the
disassembly's comments: the table contents, the pointer table, the loader's
opcodes, and every store to the variables involved.

**How a palette is chosen.**

1. `Level_Tileset` (`$070A`) × 2 indexes `Palette_By_Tileset` (`$B7D2`, file
   0x377E2–0x37807, 19 words) to pick a set.
2. `PalSel_Tile_Colors` (`$073A`) × 16 picks one BG row of that set, which is
   copied into `Pal_Data+0..15`.
3. `PalSel_Obj_Colors` (`$073B`) × 16 picks one sprite row, copied into
   `Pal_Data+16..31`.
4. `Pal_Data+0` is then copied over `+16/+20/+24/+28`. That makes every
   sprite sub-palette's first byte (`$FF` in the table) the shared background
   color.

For a level, the two selectors come from header byte 5 (PRG030 at file 0x3D829):
`PalSel_Tile_Colors = b5 & 7` (the `d` field, rows 0–7) and
`PalSel_Obj_Colors = c | 8` (the `c` field, rows 8–11). The spade game sets
1/9 and the N-spade game sets 2/10. On the map, PRG012's `Map_Tile_ColorSets` /
`Map_Object_ColorSets` (file 0x1842D, indexed by `World_Num`) set them.

The override `Pal_Force_Set12` (zero page `$1A`) would make the routine load
another set by index instead of by tileset. Vanilla never sets it: the only
store to `$1A` in the ROM is the routine's own `LDA #0 / STA $1A`.

**Layout.** Every set is 12 rows × 16 bytes = 192 bytes (`$C0`): 8 BG rows
(`BG Pal 0–7`), then 4 sprite rows (`SPR Pal 0–3`, selected as 8–11). Each row
is four 4-byte sub-palettes, so **sub-palettes start at 0x36BE2 + 4n**. The
earlier probe-based model used a grid starting at 0x36BE4, which is 2 bytes off
this one, and grouped bytes into ~56-byte "bands". Neither matches the ROM.
Its "band" labels (W6 map, plains HUD, shared slots) came from paints that
crossed set boundaries, and are retired.

| `Level_Tileset` | Set | CPU | File range |
|---|---|---|---|
| 0 | `PalSet_Maps` | `$ABD2` | 0x36BE2–0x36CA1 |
| 1 | `PalSet_Plains` | `$AC92` | 0x36CA2–0x36D61 |
| 2 | `PalSet_Fort` | `$AD52` | 0x36D62–0x36E21 |
| 3, 14 | `PalSet_HillsUnder` (hills, underground) | `$AE12` | 0x36E22–0x36EE1 |
| 4 | `PalSet_HighUp` | `$AED2` | 0x36EE2–0x36FA1 |
| 5 | `PalSet_Plant` | `$AF92` | 0x36FA2–0x37061 |
| 6 | `PalSet_Water` | `$B052` | 0x37062–0x37121 |
| 7 | `PalSet_Toad` | `$B112` | 0x37122–0x371E1 |
| 8 | `PalSet_PipeMaze` | `$B1D2` | 0x371E2–0x372A1 |
| 9 | `PalSet_Desert` | `$B292` | 0x372A2–0x37361 |
| 10 | `PalSet_Airship` | `$B352` | 0x37362–0x37421 |
| 11 | `PalSet_Giant` | `$B412` | 0x37422–0x374E1 |
| 12 | `PalSet_Ice` | `$B4D2` | 0x374E2–0x375A1 |
| 13 | `PalSet_Sky` | `$B592` | 0x375A2–0x37661 |
| 18 | `PalSet_2PVs` | `$B652` | 0x37662–0x37721 |
| 15, 16, 17 | `PalSet_Bonus` (bonus intro, spade, N-spade) | `$B712` | 0x37722–0x377E1 |

**`PalSet_Maps` is used only on the world map.** Only three code paths store 0
to `Level_Tileset`, all in PRG030: map init, map entry, and the return to the
map after a game over. No world pointer table entry uses tileset 0. All 8 calls
to `Setup_PalData` are in PRG030. A pipe or door junction copies the header's
alternate tileset into `Level_Tileset`, and 131 headers carry 0 there. The only
ones on real map levels are two W6 ice levels (map row 6, columns 12 and 36),
and both have alternate layout and object pointers of `$0000`, so they have no
sub-area to enter. That last point is read from the headers, not
emulator-tested.

Map rows: BG row = `Map_Tile_ColorSets[World_Num]` =
`00 01 00 03 04 05 06 07 02`. So W1 and W3 share row 0, W9 (the warp zone)
uses row 2, and each other world uses its own row. Sprite row = 9 in W8 and 8
everywhere else. Rows 10–11 are unused copies.

**Do not paint `Palette_By_Tileset`.** Overwriting it sends the loader to a
garbage address, which is the crash the earlier probes hit and recorded as a
"level layout pointer table at 0x377E0".

**What follows the pointer table is not set data either:**

| File range | CPU | Label | Contents |
|---|---|---|---|
| 0x37808–0x3781F | `$B7F8` | `BonusGame_PlayerPal` | Mario/Luigi palettes for the bonus game (24 B) |
| 0x37820–0x37821 | `$B810` | `Map_PlayerPalFix` | Map base color: `$16` Mario, `$1A` Luigi |
| 0x37822–0x3782A | `$B812` | `InitPal_Per_MapPowerup` | Suit → palette index (9 B) |
| 0x3782B–0x3784E | `$B81B` | `InitPals_Per_MapPUp` | Map player palette per suit, 9 × 4 B |
| 0x3784F– | `$B83F` | `Setup_PalData` | Code (the `$AD` at 0x3784F is `LDA $070A`) |

#### The Player's Colors Outside Levels (verified 2026-10-09)

The in-level suit palettes (see *Character Palettes*) are not the only copy.
The map and the bonus games draw the Player from five more tables, and a
player-color change has to reach all of them or the map shows different
colors from the level:

| Table | File | Layout | Loaded when |
|---|---|---|---|
| `InitPals_Per_MapPUp` (PRG027) | 0x3782B | 9 × `[FF, body, face, accent]`, by map power-up, shared by Mario and Luigi | the map is drawn (`Setup_PalData` tail) |
| `Map_PlayerPalFix` (PRG027) | 0x37820 | `[Mario, Luigi]` body | same |
| `InvItem_PerPowerUp_Palette` / `…2` (PRG026) | 0x3457F / 0x345A3 | Mario's then Luigi's 9 × `[body, face, accent, FF]`; Luigi's P-Wing entry has no `FF` | an item is used on the map |
| `Map_PostJC_PUpPP1` / `PUpPML` / `PUpPP2` (PRG010) | 0x14DCA / 0x14DD1 / 0x14DD3 | 7 bodies, `[Mario, Luigi]` bodies, 7 accents | Judgem's Cloud wears off |
| `BonusGame_PlayerPal` (PRG027) | 0x37808 | Mario then Luigi, each `[0F, body, 30, face]` + `[0F, body, 30, accent]`; a third pair follows | the bonus games |

The shared map table only holds Mario's red. Two places swap Luigi's green
in: `CMP #$16 / BNE` at **0x378FF** (map load) and **0x14E5D** (after
Judgem's Cloud). If a suit's body byte is `$16`, they load `Map_PlayerPalFix`
/ `PUpPML` indexed by `Player_Current` instead. So the `CMP` operand must
equal whatever Mario's body byte is; when the table changes and the operand
doesn't, Luigi wears Mario's colors on the map. `palettes.rs`'s
`apply_map_wardrobe` rewrites both operands with the tables for that reason.

> **Note**: opening the inventory triggers a palette re-upload that reverts
> level-screen palettes to vanilla mid-frame, then restores them on close
> (observed in probe runs).

### PRG025 Palette Upload Streams (unverified)

These are PPU-upload "scripts": sequences of `00 3F xx LL <LL bytes>` blocks
that the PPU upload routine streams to `$2007`. `00 3F xx` is the destination
VRAM address (palette RAM starts at `$3F00`), `LL` is the byte count, and the
body is raw NES color bytes. They were found by reverse-engineering the
"Super Mario Bros. 3 Recolored v1.0" IPS, which rewrites all of them.

> **Unverified semantics.** These rows were identified by structural patterns
> and the Recolored diff, not read out of the disassembly, and level palettes do
> **not** come from here (see `PalSet_*` above). Confirm against `prg025.asm`
> before basing a write on any row.

| File Offset | Size | Pattern | Likely Purpose (inferred) |
|-------------|------|---------|----------------|
| 0x33046–0x331A2 | 349 B | 8 × `00 3F 00 20 0F 0F …32 colors…` (32-byte full BG+sprite palette set) | Full-palette upload streams (fades/transitions?) |
| 0x331BB–0x331DE | 35 B  | dense ≤0x3F bytes | Adjunct palette set (FG vs BG?) |
| 0x331EE–0x331F8 | 11 B  | dense ≤0x3F bytes | Small palette block (3 entries × ≈4 B) |
| 0x33201–0x3320B | 11 B  | dense ≤0x3F bytes | Small palette block |
| 0x33214–0x33277 | 100 B | mixed (palette bytes + 6502 code patterns `bd 03 ff`/`2a`) | Palette upload **routine** (FG draw helper) |
| 0x332A5–0x3338E | 234 B | 8 × `00 3F 1x` mini-uploads + interspersed code | Sprite-palette dispatch routine |
| 0x333A7–0x333B1 | 11 B  | dense ≤0x3F bytes | Small palette block |
| 0x333CA–0x333D4 | 11 B  | dense ≤0x3F bytes | Small palette block |
| 0x333ED–0x333F7 | 11 B  | dense ≤0x3F bytes | Small palette block |
| 0x33410–0x33496 | 135 B | 4 × `00 3F 00 20 0F 0F …16 bytes…` | BG palette upload set, 4 entries |
| 0x3349D–0x334AB | 15 B  | dense ≤0x3F bytes | Small palette block |
| 0x334C4–0x33530 | 109 B | 5 × `00 3F 10 10 0F 0F …16 bytes…` (sprite palettes only) | Sprite palette upload set, 5 entries; loads only `$3F10–$3F1F` |

> **Probe technique.** The earlier empirical work painted each table to NES `0x24`
> (hot magenta) and watched which graphics turned pink, with
> `patches/smb3practice_SE.ips` applied for warp whistles, level select and open
> movement. The probe generator (`gen_palette_probes.py`) is deleted; recover it
> from git history if needed. For the `PalSet_*` region the table above
> supersedes those probe results.

### Recolored diff sweep findings (2026-07-08)

A full sweep of Recolored's changes across the palette data (for themed-palette
coverage expansion) established:

- **0x33046–0x335xx (PRG025 upload streams + map attribute data):
  Recolored RESTRUCTURED this region**: it inserted bytes, shifting the
  remainder of the stream, and repointed referencing code elsewhere. Vanilla
  data appears at Recolored offsets ±8. In-place quartet swaps against this
  region would corrupt the stream structure; supporting it would require
  porting Recolored's code repoints too. **Skipped by the themed randomizer.**
- **0x36BE2–0x377E1 (`PalSet_*`)**: Recolored recolors these in place. The
  sweep walked them on the old 0x36BE4 grid, so the "slot table tail
  (0x36DA8)", "pool (0x36E20)" and "slice" regions it names are slices of the
  sets listed above, 2 bytes off the real sub-palette boundaries.
- **0x37844–0x37850 (past the old "slice 4")**: these are the last entries of
  `InitPals_Per_MapPUp` (map suit palettes, ending 0x3784E). The byte at
  0x3784F is `$AD`, the first opcode of `Setup_PalData`, so it must stay
  identical.
- Scattered single-byte `99→92` diffs across PRG026–PRG027 are the `JSR $FE99 →
  JSR $FE92` jump-engine relocation: code, never palette-swappable.

Themed-palette randomizer coverage after this sweep: all Recolored-changed
quartets in the `PalSet_*` region (`palette_variants.rs` variant swap; its
`SLOT*`/`SLICE*`/`POOL` group names follow the retired band model), plus
hue-rotation-only coverage of kept-vanilla chromatic quartets
(`ROTATE_ONLY_QUARTETS`).

> The cluster-by-cluster reverse engineering behind this section was done with
> `tools/palette_inspect.py` (dumped every Recolored cluster, classified it, and
> showed vanilla vs. recolored hex side-by-side). That tool has been deleted now
> that its output is captured here and in `palette_variants.rs`; recover it from
> git history if the Recolored IPS needs re-analysing.

### Jump Engine — `$FE99` (Fixed Bank, NOT Palette-Specific)

`$FE99` (file 0x3FEA9) is the SMB3 **inline-table jump engine** (often labeled
`Jump_Engine` / `JE` in disassemblies):

```
$FE99: 0A          ASL A          ; index *= 2
       A8          TAY
       68 85 00    PLA; STA $00   ; pull return-addr lo
       68 85 01    PLA; STA $01   ; pull return-addr hi → $0000/$0001 = base of inline table
       C8 B1 00    INY; LDA ($00),Y
       85 02       STA $02
       C8 B1 00    INY; LDA ($00),Y
       85 03       STA $03
       6C 02 00    JMP ($0002)    ; indirect-jump to selected handler
```

Calling convention: `JSR $FE99 / .DW handler0, handler1, …` with the index in `A`.
Used by ~105 callsites across all 16 PRG banks for general state-machine dispatch
(not exclusively palette code). Anything that wants to wholesale replace SMB3
behavior often hooks here — the Recolored IPS, for example, relocates this routine
to `$FE92` and rewrites every `JSR $FE99` to `JSR $FE92` so it can wedge custom
logic into the engine without rebuilding callers.

### Title Screen

| File Offset | Description |
|------------|-------------|
| 0x30ABA–0x30AC1 | Title screen "3" flashing color sequence |
| 0x32AC2+ | Title screen background fade sequences |
| 0x32AFE | Title screen background final color |
| 0x317B1 | Sprite loop hook: vanilla `JSR $B7D6`, patched to `JMP $E914` for seed hash sprites |
| 0x31976 | Sprite palette data (4 palettes × 4 bytes); palette 3 is modifiable here |
| 0x326AD | `Title_Load_Palette` (PRG025): 32-byte upload to $3F00 — 16 background colors, then the 16 sprite colors (4 per palette) the title screen actually runs with. Sprite palette 0 = `0F 16 36 0F` (red), 2 = `0F 27 30 0F` (orange). This is the table to read for title sprite colors; 0x31976 does not reach them. |
| 0x3E924 | Free space in PRG031 (CPU $E914): seed hash sprite copy routine (25 bytes) |
| 0x3E93D | Free space in PRG031 (CPU $E92D): seed hash sprite data table (40 bytes) |

**Why the hash's colour is fixed:** sprite palettes 0 and 1 are Mario's and
Luigi's, and any player re-skin rewrites them — the same seed then renders red on
vanilla, green under a Luigi skin and cyan under a Toad skin. The hash used to
encode a digit in the choice of palette 0 vs 2, which made that digit
unverifiable: a player comparing title screens can't tell a recoloured palette
from a different seed, and unlike a re-skinned *shape* (which reads as "that's a
skin") a colour carries no signal to discount. The icons now always draw in
palette 2, which no re-skin touches, and the lost entropy is more than recovered
by a wider icon set — 20^5 = 3,200,000 against the old 15^5 × 2 = 1,518,750.

**Title screen seed hash sprites:** 5 icons displayed vertically in the top-left corner.
Each icon is 16×16 (two 8×16 sprites side by side). Uses 8x16 sprite mode — odd tile IDs
select PT1 ($1000–$1FFF). Tiles can be drawn from any CHR slot (R2–R5) since the slot is
determined by tile ID, not a global setting. The ASM routine copies sprite data to OAM with
stride (every 8th sprite slot) to avoid the 8-sprites-per-scanline hardware limit.

**Title screen sprite CHR banks:** the reset path in PRG030 (`PRG030_845A`, the "Load title
screen graphics" block) sets MMC3 R2–R5 to pages `$20 / $21 / $04 / $7F` before handing off to
the title handler. So a sprite tile ID of $00–$3F reads from page $20, $40–$7F from $21,
$80–$BF from $04, and $C0–$FF from $7F — i.e. CHR file offset
`0x40010 + page * 0x400 + (tile & 0x3F) * 16`. Note that `Title_DrawMarioLuigi` (PRG024)
overwrites R2/R3 with the bros' own VROM pages (`$50` + sprite page for a small bro) whenever it
runs, so those two slots are the ones to re-check if title sprites ever come out wrong. Decoding
the seed-hash icon table under the reset banks reproduces the art `ICON_TILES` names (icon 7,
tile $13 in R2, is the mushroom house), which is what the web app relies on to draw the icons
from the player's own ROM (`title_screen.rs::seed_hash_preview`).

---

## Metatile Banking System

11 metatile banks (0x0C–0x17, 0x1A), each containing 256 slots at CPU $A000 with 1024-byte maps.

| Bank | Tileset Style | BG Bank 0 CHR Page | BG Bank 2 CHR Page |
|------|--------------|-------------------|-------------------|
| 0x0C | World Map | 0x14 (Ani: 70, 72, 74) | 0x16 |
| 0x0D | Underground | 0x1C | 0x60 |
| 0x0E | Battle | 0x58 | 0x60 |
| 0x0F | Plains | 0x08 | 0x60 |
| 0x10 | Hills | 0x1C | 0x60 |
| 0x11 | Mountains/Ice | 0x0C | 0x60 |
| 0x12 | Water/Toad/Pipes | 0x58/0x5C/0x58 | 0x60/0x5E/0x60 |
| 0x13 | Pipe/Giant/Clouds | 0x58/0x6E/0x38 | 0x3E/0x60/0x60 |
| 0x14 | Desert | 0x30 | 0x60 |
| 0x15 | Fortress | 0x10 | 0x60 |
| 0x16 | Bonus/Slots/Cards | 0x24/0x2C/0x5C | 0x5E/0x2E/0x5E |
| 0x17 | Airship | 0x34 | 0x6A |
| 0x1A | HUD | 0x5C | 0x5E |

### Bank Layout Pitfall: Level Data vs. Metatile Tables

Each $A000 level-data bank is 8KB (file offset = 0x10 + bank × 0x2000) and the
level-data walk must never cross a bank boundary. Concretely: the
Cloudy/Giant/Plant (TS5/11/13) bank (PRG 19, file 0x26010–0x28010) ends with an
empty stub level at 0x28000–0x28009, so its level data ends at **0x2800A**. The
next bank (PRG 20, the Desert/TS9 bank) opens with the **desert metatile
quadrant table at 0x28010–0x28410** (UL/LL/UR/LR × 256, same layout as the
world-map table at 0x18010), followed by further tileset tables/code until the
first desert level header at 0x28F36. A region scan that overruns 0x28010
misparses these tables as level headers/commands and "finds" phantom powerup
blocks inside metatile definitions — writing to them corrupts desert metatile
quadrants (e.g. metatile 0x8F LL → stray palm-leaf-tip CHR tile 0x0B next to
every battle-scene palm crown, and junk tiles near 2-1's pipes). This was the
root cause of issue #34.

### Tileset-to-PRG Page Mapping

Maps 19 tilesets (0–18) to their ROM page banks:

```
PAGE_C000_ByTileset: 10, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 22, 22, 22, 14
PAGE_A000_ByTileset: 11, 15, 21, 16, 17, 19, 18, 18, 18, 20, 23, 19, 17, 19, 13, 26, 26, 26,  9
```

Tileset index → PRG bank at $A000 (level data) and $C000 (tileset code).

---

## World Map Data

### Overworld Map Tiles

**Tile grid pointer table:** 9 × 2-byte little-endian CPU pointers at file offset **0x185A8** (CPU $A598, PRG012). Each points to a world's tile grid data. Entry 9 is the Warp Zone.

**Storage format:** Row-major per screen (confirmed from `Map_Reload_with_Completions` in prg012.asm). Each screen is a 144-byte block of 9 rows × 16 columns, stored row-major (16 consecutive bytes per row). Multi-screen worlds have consecutive 144-byte blocks. A `0xFF` terminator byte follows each world's grid data. Total tile data spans **0x185BA–0x19102** (~2.9 KB).

The loading code copies each 144-byte screen block with a sequential `LDA [src],Y / STA [dst],Y` loop (Y = 0..143), then advances the destination pointer by $1B0 for the next screen (the gap accommodates unused vertical space in tile memory).

World maps are stored as raw tile grids (unlike levels which use generators).

**Per-world tile grid details:**

| World | CPU Addr | File Offset | Columns | Screens | Data Bytes | End Offset |
|-------|----------|-------------|---------|---------|------------|------------|
| W1 | $A5AA | 0x185BA | 16 | 1 | 144 + 1 | 0x1864A |
| W2 | $A63B | 0x1864B | 32 | 2 | 288 + 1 | 0x1876B |
| W3 | $A75C | 0x1876C | 48 | 3 | 432 + 1 | 0x1891C |
| W4 | $A90D | 0x1891D | 32 | 2 | 288 + 1 | 0x18A3D |
| W5 | $AA2E | 0x18A3E | 32 | 2 | 288 + 1 | 0x18B5E |
| W6 | $AB4F | 0x18B5F | 48 | 3 | 432 + 1 | 0x18D0F |
| W7 | $AD00 | 0x18D10 | 32 | 2 | 288 + 1 | 0x18E30 |
| W8 | $AE21 | 0x18E31 | 64 | 4 | 576 + 1 | 0x19071 |
| Warp | $B062 | 0x19072 | — | — | — | — |

**Row-major per-screen addressing:** Tile at grid (row R, column C) is at file offset:
```
world_start + (C // 16) * 144 + R * 16 + (C % 16)
```

**36 unique tile IDs** appear under pointer table entries (confirmed via 100% hit rate mapping across all 340 entries in 8 worlds). Key categories:

| Tile ID(s) | Category | Notes |
|------------|----------|-------|
| 0x03–0x0C | Level panel tiles | Border-range tiles reused as level entry dots |
| 0x44 | Path tile | Horizontal path segment |
| 0x47, 0x48, 0x4A, 0x4B | Path tiles | Various directional path segments (most common under entries) |
| 0x50 | Toad house / special | Toad houses and special map nodes |
| 0x5F | Path tile | Rare path variant |
| 0x67 | Fortress tile | Mini-fortress entrance |
| 0x68, 0x69 | Pipe tiles | Map pipe connectors |
| 0xAE, 0xAF | Fortress parts | Alternate fortress tiles |
| 0xB4 | Background (void) | Empty space / water fill (no entries land here) |
| 0xB5, 0xBB, 0xBC | Path/level tiles | Various level-associated tiles |
| 0xC9 | Airship dock | Airship landing tile |
| 0xCC | Bowser's castle | Final castle tile |
| 0xD9, 0xDC–0xDE | Dark Land tiles | W8-specific level tiles |
| 0xE0 | Special node | Alternate toad house / special |
| 0xE5, 0xE6 | Level tiles | Various level entries |
| 0xE8 | Bonus game tile | Spade panel / N-Spade |
| 0xEB | Fortress tile | Alternate fortress |
| 0xFF | Border / unused | Map edge |

> **Stale rows above (noted 2026-10-11, not yet corrected):** `$B4` is the
> dancing bush, not void; `$68`/`$69` draw as a pyramid; `$5F` is the W5 Spiral
> Castle (`TILE_SPIRAL`); `$AE`/`$AF` and `$D9`/`$DC`–`$DE` are island and sky
> blank nodes. Southbird's `TILE_*` constants (`smb3.asm` ~line 3545) are the
> better source for a single byte.

#### Scenery and decoration tiles

Names from Southbird's `TILE_*` constants where it has one; the rest from the
project owner (2026-10-11). Gathered for generated-map decorations
(`docs/procedural_maps_design.md`).

| Tile | Southbird | Looks like | Notes |
|------|-----------|-----------|-------|
| `$42` | — | plain ground | all four quadrants blank (`FE`) |
| `$53` | `TILE_ROCK` | rock | permanent; pixel-identical to breakable `$52` |
| `$55` | — | star | |
| `$57`–`$5E` | — | miniature ground | W5's view down from the sky; `$57`–`$5D` appear only in W5, `$5E` nowhere |
| `$82`–`$A9` | `$82` `TILE_WATER_INVT`, `$9D` `TILE_RIVERVERT` | water and shores | `$9D` is "vertical river segment (gets bridged)": vanilla rivers run north–south under a horizontal bridge `$B3`, the only bridge with a water-gap form |
| `$B4` | `TILE_DANCINGBUSH` | bush ("cactus") | animated; vanilla's filler in W1's empty space |
| `$BB` | `TILE_DANCINGPALM` | palm tree | animated; World 2 |
| `$BD` | `TILE_DANCINGFLOWER` | fire flower | animated; also in `Map_EnterSpecialTiles` (DANCINGFLOWER) |
| `$BE` | — | plant | |
| `$BF` | `TILE_POOL` | pool / oasis | W2; completable on page 2 (see the rows 7/8 completion-bit note) |
| `$E1` | — | mushroom | |
| `$E9` | `TILE_WORLD5STAR` | star | W5 sky |
| `$EA` | — | rock | W6 uses it 67 times |

#### Water tiles: one water/land picture each

*(Measured 2026-10-11, and used to draw generated lakes.)* Read through their
CHR, the 40 tiles `$82`–`$A9` are a complete shoreline kit. In the map's
background CHR, **colour 1 is water and colour 3 is land** (0 and 2 draw the
shore outline). Sampled at nine points per tile (the corners, the edge
middles and the centre, each the majority of a 3×3 pixel block), every one of
the 40 is water in the centre and a **different** picture around it: `$8D` is
open water, `$99` the top-left corner of a lake, `$9D` a one-tile vertical
channel (Southbird's `TILE_RIVERVERT`), `$A2` a horizontal one.

So water is drawn like paths: mark which cells are water, give each cell's
edge middle water when that neighbour is water and each corner water when
both edges and the diagonal are, and look the picture up. The table and the
test that re-derives it from the CHR are `WATER_TILES` and
`water_pictures_match_the_graphics` in `overworld/map_source/generated.rs`.

In vanilla the kit is used consistently between water tiles: on the edges
they share, 5555 sample points agree and 307 disagree, and the disagreements
are almost all open water butting straight onto a node, pipe, bush or plain
ground (vanilla sometimes skips the shore there).

**Reading the tile byte alone does not work.** Treating `$82`–`$A9` as "water"
and recording each cell's 8 water/land neighbours (off-map counted as water)
gives 75 of 132 patterns
with more than one tile; a cell with water all round is drawn as 11 different
tiles. The picture lives in the quadrants, not in the neighbourhood.

### World Map Functionality (PRG010: 0x14010–0x1600F)

Key tables in PRG010 (indexed by World_Num 0–7):

| Label | File Offset | Description |
|-------|-------------|-------------|
| `World_BGM_Arrival` | — | 9-byte table: music track per world (8 worlds + warp zone) |
| `FortressFXBase_ByWorld` | 0x148A8 | 8-byte table: fortress effect indices per world |
| `World_Map_Max_PanR` | 0x14F44 | 8-byte table: max rightward scroll per world (see below) |
| `Map_EnterSpecialTiles` | — | Tile types that trigger level entry (see bug note below) |

**`World_Map_Max_PanR` values** (8 bytes at 0x14F44):

```
W1=0x10, W2=0x20, W3=0x30, W4=0x30, W5=0x00, W6=0x30, W7=0x20, W8=0x00
```

Units: 0x10 = 1 screen of rightward scroll. Screens visible = (value >> 4) + 1.

**Max_PanR vs tile grid size discrepancies:** W4 has Max_PanR=0x30 (4 screens) but only 32 columns (2 screens) of tile data. W5 has Max_PanR=0x00 (1 screen) but 32 columns (2 screens) — the ground/sky halves are stored as 16 columns each. W8 has Max_PanR=0x00 (1 screen) but 64 columns (4 screens) — the linear stage sequence uses different screen segments, not scrolling.

**`Map_EnterSpecialTiles` list:** TOADHOUSE, SPADEBONUS, PIPE, ALTTOADHOUSE, CASTLEBOTTOM,
SPIRAL, ALTSPIRAL, PATHANDNUB, DANCINGFLOWER, HANDTRAP, BOWSERCASTLELL

**Known bug:** The tile entry check loop iterates up to index $1A instead of $0A,
causing subsequent palette data bytes to be incorrectly treated as enterable tile types.

### World-Map Tile Behavior

The behavior of any world-map tile byte (0x00–0xFF) is determined by which of these
small registries it appears in. Each registry adds one behavior; the tile's full
identity is the union of its registry memberships, plus its CHR pattern + palette page.

| Registry | File offset | Size | Effect |
|---|---|---|---|
| Map_EnterSpecialTiles | `0x14DBF` | 11 bytes | Pressing A on tile triggers the uniform "enter level" path (see below) |
| Parallel byte block (unused for dispatch) | `0x14DCA` | 11 bytes | Looks like an op-code table but is **not consumed** by special-entry dispatch — see "Special-entry dispatch is uniform" below |
| Walk LEFT  | `0x15258` | 9 bytes | Tile is walkable leftward |
| Walk RIGHT | `0x15261` | 9 bytes | Walkable rightward |
| Walk DOWN  | `0x1526A` | 9 bytes | Walkable downward |
| Walk UP    | `0x15273` | 9 bytes | Walkable upward |
| Removable obstacles | `0x18447` | 8 bytes | Cleared after fortress beat (locks/rocks/water) |
| Special-completion | `0x18457` | 5 bytes | One-shot tracked in Map_Completions |
| Page thresholds | `0x18410` | 8 bytes | Universal level-gate thresholds per palette page (`03 67 BF E9` duplicated). All worlds use the same values via tileset `0x0E`. See "World-Map Level Gating" below. |
| Background (hardcoded) | — | — | `0x02 0xB4 0xFF` non-walkable |

**Map_EnterSpecialTiles entries** (tile byte → name; the third column is the byte at the
parallel offset `0x14DCA`, kept here for reference but not used for dispatch):

| idx | tile | name | parallel byte |
|---|---|---|---|
| 0 | `0x50` | TOADHOUSE      | `0x16` |
| 1 | `0xE8` | SPADEBONUS     | `0x16` |
| 2 | `0xBC` | PIPE           | `0x27` |
| 3 | `0xE0` | ALTTOADHOUSE   | `0x16` |
| 4 | `0xC9` | CASTLEBOTTOM   | `0x2A` |
| 5 | `0x5F` | SPIRAL         | `0x17` |
| 6 | `0xDF` | ALTSPIRAL      | `0x30` |
| 7 | `0x66` | PATHANDNUB     | `0x16` |
| 8 | `0xBD` | DANCINGFLOWER  | `0x1A` |
| 9 | `0xE6` | HANDTRAP       | `0x0F` |
| 10 | `0xCC` | BOWSERCASTLELL | `0x0F` |

Per-tile visual differences come from the metatile pattern bank (PRG012 bank 0x0C) and
the palette page encoded in the high 2 bits of the tile byte — not from any per-tile
handler dispatch.

#### Special-entry dispatch is uniform

A common misreading of the table at `0x14DCA` is that it acts as a parallel jump-target
table — that pressing A on `0xBC` (PIPE) dispatches to handler `0x27`, on `0xE6`
(HANDTRAP) to handler `0x0F`, etc. This is **wrong**. Tracing the PRG010 search loop:

```
$CEC9: CMP $CDAF,Y              ; search Map_EnterSpecialTiles (Y from $1A down)
       BEQ $CEA7                ; on match — Y is the matched index
       ...
$CEA7: LDA #$10                 ; ALL matches set the same Map_Operation
       STA $0729                ; → "begin enter level" effect
       ...
       JMP $CF29                ; continue into pre-level-load setup
```

Y (the matched index) is **never used** to look up the parallel byte. Every special-entry
match — TOADHOUSE, PIPE, HANDTRAP, BOWSERCASTLELL, etc. — runs the same handler at
`$CEA7` and enters the slot's pointer-table-entry as a regular level. This is the same
path taken when Mario presses A on a level number tile (which falls into `$CEA7` via the
gate-threshold check at `$CDF8` rather than via the special-entry search).

What about HANDTRAP's grab and PIPE's transit-pipe behavior?

- **HANDTRAP** is a **separate** post-walk-arrival check at `$CF15` (`CMP #$E6 / BNE skip
  / ... / INC $0729` to bump `Map_Operation` from `$10` to `$11` = grab). It fires while
  Mario is walking onto the tile, not on A-press, and is keyed on the tile byte directly.
- **PIPE transit** is not driven by op `0x27` either. The "where does this pipe go"
  lookup is a property of the slot's pointer-table-entry (a PipeTransit-type entry that
  loads a transit level whose `OBJ_PIPEWAYCONTROLLER` reads the pipe-destination tables
  in PRG002). On a regular-level slot, stamping `0xBC` produces a pipe-look tile that
  enters the underlying regular level on A — no transit, no destination lookup. This is
  exactly what `troll_pipes` exploits (`src/randomize/overworld/troll_pipes.rs`).

The 11 parallel bytes at `0x14DCA` may be vestigial dev-time data, may be consumed by
some other code path entirely, or may have been a planned-but-cut dispatch mechanism.
Whatever they are, the special-entry path doesn't read them.

### World-Map Metatile Pattern Bank (PRG012 bank 0x0C)

Each tile byte is rendered as 4 CHR pattern indices forming a 2×2 metatile (16×16 px).
The bank is **shared across all 8 worlds** — re-skinning a tile changes its appearance in
every world.

**The order is UL / LL / UR / LR — column-major, not row-major.** This table
said NW/NE/SW/SE until 2026-09-05, which transposes the off-diagonal; the same
file already had it right at the desert-metatile note above ("UL/LL/UR/LR × 256,
same layout as the world-map table at 0x18010"). `prg012.asm:14-18` says so, and
the ROM settles it: `TILE_HORZPATH $45` is `FE E1 FE E1`, which under UL/LL/UR/LR
is a blank top row over a path bottom row — a horizontal path. Under
NW/NE/SW/SE it would be a vertical stripe down the right-hand edge.

| Quadrant | File offset | Size |
|---|---|---|
| upper-left | `0x18010 + tile` | 256 bytes |
| **lower-left** | `0x18110 + tile` | 256 bytes |
| **upper-right** | `0x18210 + tile` | 256 bytes |
| lower-right | `0x18310 + tile` | 256 bytes |

Total: 4 × 256 = 1024 bytes (matches the doc's "1024-byte maps" per metatile bank).

### World-Map Palette Rule

**Palette is encoded in the upper 2 bits of the tile byte itself** — there is no per-tile
palette lookup table (per southbird disasm comment in PRG013: *"Remember that palette is
determined by the upper 2 bits of a TILE (not the PATTERN)"*).

| Range | High 2 bits | Palette code |
|---|---|---|
| `0x00–0x3F` | `00` | 0 |
| `0x40–0x7F` | `01` | 1 |
| `0x80–0xBF` | `10` | 2 |
| `0xC0–0xFF` | `11` | 3 |

Each world picks one of 9 ColorSets via `Map_Tile_ColorSets`
(`.byte $00, $01, $00, $03, $04, $05, $06, $07, $02` — W1 and W3 share ColorSet 0).
The 4 palettes within a ColorSet define what the 4 pages look like in that world.

This is also why `Tile_Attributes_TS0` / THRESHOLDS at `0x18410` is 4 bytes (`03 67 BF E9`)
— one per palette page.

**Practical consequence**: two tile bytes with the same CHR pattern but different palette
pages render as visually-different tiles (e.g. `0x44` and `0xD9` share CHR `FE FE FE CD`
but `0x44` uses palette 1 and `0xD9` uses palette 3). To clone a tile's full visual,
choose the destination byte in the same palette page as the source.

### Tile-Byte Lookup Tool

Use `tools/rom_map.py --tile <byte>` (or the `/tile` slash command) to inspect any tile
byte: CHR pattern, palette page, behavior registry membership, vanilla usage, and visually
identical siblings (same CHR; differs only by palette).

### World-Map Level Gating

The "you can only back out of a level slot" rule that lets the player walk freely along
paths but blocks them from crossing through level/fortress slots is implemented purely as
a **per-palette-page byte-value threshold**, not a per-tile flag table. This is the
level-gate mechanism.

**Routine** — `MO_NormalMoveEnter` at PRG010 `$CDDC`. When Mario stands on a tile with a
pointer-table entry and presses a direction:

```
LDA <World_Map_Tile          ; A = current tile byte ($E5)
AND #$C0 / ROL ROL ROL / TAY ; Y = palette page of current tile (0..3)
LDA <World_Map_Tile
CMP $7E98,Y                  ; threshold for that palette page
BCS $CEA7                    ; gate fires → reverse-direction-only handler
                             ; (else fall through to normal move)
```

The gate applies to the **current** tile (the one Mario is standing on). When it fires,
operation `0x10` is dispatched, which restricts Mario to backing out the way he came.

**Rule:** a tile byte is gated if `byte >= threshold[byte's palette page]`. Bytes
**below** the threshold pass freely; bytes **at or above** trigger the reverse-only gate.

**Thresholds are universal across all 8 worlds.** A common misreading is to expect a
per-world threshold table, but the load chain is:

1. World init runs `LDY $0727 / LDA $A92B,Y / STA $070A` (at file `0x349FF`). The table
   at `$A92B` (file `0x3493B`) maps `World_Num → tileset` and contains
   `0E 0E 0E 0E 0E 0E 0E 0E` — i.e. **all 8 worlds resolve to tileset `0x0E` (14)** for
   the world-map renderer.
2. The `$F52E` STA loop reads `$070A`, doubles it as Y, fetches a 16-bit pointer from
   `$94F1,Y / $94F2,Y` (a 16-entry tileset → data-pointer table at file `0x3D501`), then
   copies 8 bytes from that pointer into `$7E94..$7E9B`.
3. The pointer table has tilesets 0–14 all pointing to `$A400` (with PRG006 mapped at
   `$A000–$BFFF`, that's file `0x18410`). Tileset 15 points elsewhere and is unused for
   world maps.
4. The 8 bytes at file `0x18410` are `03 67 BF E9 03 67 BF E9` — duplicated (only the
   second half at `$7E98–$7E9B` is used by the level-gate `CMP $7E98,Y`; what `$7E94–
   $7E97` is consumed by, if anything, isn't documented here).

So **all worlds use the same thresholds**:

| Page | Range       | Threshold | Gated bytes (≥ threshold)       |
|------|-------------|-----------|---------------------------------|
| 0    | `0x00–0x3F` | `0x03`    | `0x03–0x3F` (level numbers)     |
| 1    | `0x40–0x7F` | `0x67`    | `0x67–0x7F`                     |
| 2    | `0x80–0xBF` | `0xBF`    | only `0xBF`                     |
| 3    | `0xC0–0xFF` | `0xE9`    | `0xE9–0xFF`                     |

To change thresholds for a world, two routes:

- **Edit the shared table at `0x18410`** — affects every world identically.
- **Hijack `$070A`** — write a non-`0x0E` value before world load and add a new entry to
  the pointer table at `$94F1` pointing to a custom 8-byte block. The single unused entry
  is tileset 15 (currently `$9517`).

**Design rationale.** Vanilla didn't need a separate "is level slot" flag table because
the tileset's byte-to-visual mapping was chosen so that level tiles land in the high
range of each palette page and walkable nodes (paths, HB, toad-houses, pipes, spades,
hand-traps, dancing flowers) land in the low range. The 4-byte threshold draws the
dividing line per page. Examples:

| Tile  | Page | Byte | vs threshold       | Gated? |
|-------|------|------|--------------------|--------|
| `0x03` (level "1")     | 0 | `0x03` | `>= 0x03`            | ✓ (gates in every world) |
| `0x44` (grass path)    | 1 | `0x44` | `< 0x67`             | — |
| `0x50` (toad house)    | 1 | `0x50` | `< 0x67`             | — |
| `0x66` (path-and-nub)  | 1 | `0x66` | `< 0x67`             | — |
| `0x6D` (high page-1)   | 1 | `0x6D` | `>= 0x67`            | ✓ |
| `0xBC` (pipe)          | 2 | `0xBC` | `< 0xBF`             | — |
| `0xE6` (HANDTRAP)      | 3 | `0xE6` | `< 0xE9`             | — |
| `0xE8` (spade)         | 3 | `0xE8` | `< 0xE9`             | — |

`0xE6` and `0xE8` are **deliberately** placed just below the threshold so they walk
freely. There is **no per-tile CMP or exemption hook** — exemption is purely a function
of the byte being below the line.

**Relationship to walk tables.** The level gate decides "can Mario *leave* this tile?"
(checked when standing-and-pressing-direction). Walk tables (`0x15258 / 0x15261 / 0x1526A
/ 0x15273`, one per direction) decide "can Mario *step onto* the destination tile?"
(checked during pre-move validation). Both must pass for movement to proceed. They are
independent — a tile can be in walk tables but still gated (e.g., level tiles), or
below-threshold but not in walk tables (rare; usually background).

**Hooking the gate.** The actual `CMP $7E98,Y / BCS gate` instruction sequence sits at
file offset `0x14E08–0x14E0C` (CPU `$CDF8`, 5 bytes). Replace with `JMP custom + 2 NOP`
to install a tile-aware bypass for selected new tile bytes (used by the hidden-hand POC
`/tmp/poc_hidden_hand_1_1.py`).

**Connection to row 8 completion bits.** The same threshold table also acts as a
completion-unsafe heuristic in `Map_Reload_with_Completions` (see "MAP_COMPLETE_BITS
coverage" below). A row-7 byte that is at-or-above its page threshold counts as
completion-unsafe and blocks the row-8 fallthrough. This is the same data doing double
duty — original purpose is movement gating; the completion path reuses it as a "this
position is a level/special tile, don't touch" filter.

### Pipe Destination Tables (PRG002: 0x046AA–0x0470D)

Four 24-byte tables control where Mario appears on the overworld map after exiting a pipe transit level. Each table is indexed by the **dest byte** from the `OBJ_PIPEWAYCONTROLLER` (object 0x25) in the pipe transit level's enemy data. Each byte packs **two nibble values**: upper nibble = "left" pipe endpoint, lower nibble = "right" pipe endpoint. The game selects which nibble based on Mario's position within the pipe transit level (left/upper vs right/lower half).

| Table | File Offset | Description |
|-------|-------------|-------------|
| `PipewayCtlr_MapXHi` | 0x046AA | Screen number for each endpoint (packed nibbles) |
| `PipewayCtlr_MapX` | 0x046C2 | Column position for each endpoint (packed nibbles) |
| `PipewayCtlr_MapY` | 0x046DA | Row nibble for each endpoint (packed nibbles) |
| `PipewayCtlr_MapScrlXHi` | 0x046F2 | Scroll screen; bit 3 = center flag (adds 128px camera offset). Vanilla: A=0, B=1 always. Pipe shuffle sets equal to MapXHi (no center) to avoid camera misalignment at screen boundaries |

**Dest byte assignments** (from pipe transit level enemy data `01 25 02 XX FF`):

| Dest | World | Pair |
|------|-------|------|
| 0x00 | W5 | Spiral Tower pair |
| 0x01 | W2 | Single pipe pair |
| 0x02–0x03 | W6 | Two pipe pairs |
| 0x04–0x0B | W7 | Eight pipe pairs |
| 0x0C–0x11 | W8 | Six pipe pairs |
| 0x12–0x14 | W3 | Three pipe pairs |
| 0x15–0x16 | W4 | Two pipe pairs |
| 0x17 | W5 | Single pipe pair |

**Dest 0x00 is not unused.** It is World 5's Spiral Tower, which is
functionally an ordinary pipe pair wearing the `$5F` castle tile — see
`DEST_TO_WORLD` (`rom_data/tables.rs:551`) and `W5_SPIRAL_ENTRIES`
(`node_catalog/classify.rs:19`). That gives W5 two pairs, which is what
`VANILLA_PIPE_PAIRS` records.

**All 24 indices are allocated, and the tables cannot grow in place.**
The per-world pairs sum to exactly 24 — `[0, 1, 3, 2, 2, 2, 8, 6]` for
W1–W8 — so there is no spare dest byte. The four tables are contiguous
at stride 24, and in `prg002.asm` the last of them
(`PipewayCtlr_MapScrlXHi`, line 1378) is followed immediately by
`ObjNorm_PipewayCtlr` code at line 1404. A 25th entry therefore means
relocating **all four** tables into free space, and a new pair also
needs a transit level minted (two `PIPEWAYCONTROLLER` pointer-table
entries).

The practical consequence, since it prices several ideas at once:
*moving* a pipe pair between worlds is free — reassign an existing dest
index — while *adding* one is a ROM-space project.

**Example** — W2 pipe pair (dest 0x01):
- `MapY[1] = 0x86` → upper=8 (row_nibble 8, entry 19), lower=6 (row_nibble 6, entry 16)
- `MapX[1] = 0x8E` → upper=8 (col 8, entry 19), lower=E (col 14, entry 16)
- `MapXHi[1] = 0x00` → both endpoints on screen 0

**Pipe transit level structure:**
- Each pipe pair shares a single `obj_ptr` (enemy data) containing `01 25 02 XX FF`
- Both endpoints have tileset 14, 1-screen layout, and are classified as `too_short` in level shuffle
- The two endpoints have different `lay_ptr` values but their layout data is chained: entry A's area 2 = entry B's area 1 (via junction at 0xFF terminator)
- Layout header byte 5 differs: `0x04` vs `0x44` (bit 6 controls pipe direction / vertical scroll mode)
- **A-side entry** has byte5 bit 6 = 0 (`0x04`): player enters from the left, exits right. The game reads the **lower nibble** (B position) as the exit destination.
- **B-side entry** has byte5 bit 6 = 1 (`0x44`): player enters from the right, exits left. The game reads the **upper nibble** (A position) as the exit destination.

**Critical**: When assigning pipe pool entries to positions, the A-side entry (byte5 bit 6 = 0) **must** be placed at `pos_a` (upper nibble) and the B-side entry (byte5 bit 6 = 1) at `pos_b` (lower nibble). If swapped, the exit nibble points back to the entry position, creating a self-referencing pipe.

**When moving a pipe endpoint**, update the corresponding nibble (upper or lower) in all four tables to match the new map position. The nibble assignment (upper vs lower) corresponds to which side of the pipe transit level that endpoint enters from.

### World Map Object Data (PRG011: 0x16010–0x1800F)

Pointer tables indexed by World_Num (8 entries each):

| Label | Description |
|-------|-------------|
| `Map_List_Object_Ys` | Pointers to per-world Y coordinate tables |
| `Map_List_Object_XHis` | Pointers to per-world X high-byte tables |
| `Map_List_Object_XLos` | Pointers to per-world X low-byte tables |
| `Map_List_Object_IDs` | Pointers to per-world object type tables |
| `Map_List_Object_Items` | Pointers to per-world item reward tables |

9 objects max per world (Hammer Bros, bonus objects, HELP bubble, Airship, etc.)

Master pointer table file offsets: `Map_List_Object_Ys` 0x16020, `_XHis` 0x16030,
`_XLos` 0x16040, `_IDs` 0x16050 (8 LE CPU words each; entries point into PRG011,
CPU $A000–$BFFF → file `0x16010 + (cpu - 0xA000)`). A slot's grid position encodes
as `Y = (row+2)*16`, `XHi = col/16`, `XLo = (col%16)*16`.

**Canoe object (ID 0x10) is not W3-specific.** Writing a canoe into an otherwise
empty map-object slot makes it function in any world — the engine processes all
populated slots, not just W3's. The randomizer uses this to add a W8 canoe at
slot 6 (vanilla W8 uses slots 0–5: `01 00 0E 0D 0F 0E …`), floating beside a
dock tile (`0x4B`) so the player can board it. See the randomizer's
`write_map_sprite` and W8 `CANOE_EDGES` (mainland `(5,6)` → islands
`(3,8)/(5,10)/(5,12)`).

**How the canoe moves** (`Map_CheckDoMove`, `prg010.asm` ~line 3378; read
2026-10-13 for generated W3). One function handles walking and sailing:

1. **Boarding.** On a dock (`TILE_DOCK` `$4B`), a direction press looks for a
   canoe exactly one tile that way (`Map_CanoeCheck*Off`): a cardinal
   neighbour of the dock. The search covers map-object slots 7 down to 1,
   never slot 0, and stops at the first canoe, so **one canoe per map**.
2. **In the canoe**, the target tile is tested in order:
   - in the direction's walkable list (`Map_Object_Valid_Left/Right/Down/Up`:
     path, bridge and over-water path tiles only, by axis; no node tiles):
     a normal 2-tile walk, *with `Map_InCanoe_Flag` still set*. A lattice map
     never offers this, since both ends of every path cell are nodes (except
     the bridge hop below);
   - `$4B` dock: the flag clears and the player steps off. **The only exit.**
   - `$82`–`$A9` (`TILE_WATER_INVT` up to, not including,
     `TILE_VERTPATHWLU`): the canoe moves one tile (16 units). **Any water
     tile**, including the water gap `$9D`;
   - below `$82`: bump. `$AA` and up: nothing.
3. So **paths and bridges over water cut the canoe's water** (all are
   `$AA`+). A gap `$9D` is sailable while shut and blocks once its fortress
   bridges it, so canoe reachability must never depend on a gap cell.

**The canoe under a bridge (Generated Overworld only, 2026-10-23).**
`Map_Object_Valid_Down` (file `0x1526A`, CPU `$D25A`) and `Map_Object_Valid_Up`
(`0x15273`, `$D263`) are `46 46 46 B1 AA AB B0 DB BA`: three `TILE_VERTPATH`
pad them to the left/right lists' nine. `qol::canoe_under_bridges` turns the
first of each into `TILE_BRIDGE` `$B3`, so a canoe pressing up or down into a
bridge takes the walk branch above: a 32-unit move, which in the canoe runs at
one unit and one pixel a frame (`PRG010_CEE4`: `-2`, then `+1` back, with the
`MapMove_Delta*C` steps), so it hops two tiles, over the bridge onto the far
side, and never rests on it. Hammer Bro marching (`prg011.asm` ~3365) reads
the same lists. It is safe only where no bridge sits on the top or bottom row
(the hop leaves the map: vanilla W3 has one at `(0,17)`, reachable once the
canoe can hop `(2,17)`), none has a path or node above or below, and every
bridge has the canoe's water on both sides or neither. Generated maps
guarantee all three; vanilla W3 does not, so the patch goes in only when all
eight maps were generated.

The always-on canoe summon (`qol/canoe_summon.rs`, A on a dock calls the boat
to the adjacent water; replaced by `maze::canoe_gate` when item gates are on)
means a parked canoe never strands anyone. The death-respawn fix
(`qol/canoe.rs`) is position-independent.

**Paths over water.** Water on both sides of the path; the variant says which
ends meet land:

| | Water both ends | Land top / left | Land bottom / right | Land both ends |
|---|---|---|---|---|
| Vertical | `$B0` `TILE_VERTPATHW` | `$AA` `…WLU` | `$AB` `…WLL` | `$BA` `…WLB` |
| Horizontal | `$AC` `TILE_HORZPATHW` | `$B7` `…WLL` | `$B8` `…WLR` | `$B9` `…WLB` |

### Which map-object slots the engine treats specially (2026-11-08)

Verified against the disassembly for the sprite-slot ledger
(`overworld::sprite_slots`, `docs/sprite_slots_design.md`). Every loop over
the nine slots covers all of them — drawing, marching, entering, completion
(`prg011:1974`, `DEY/BPL`), `Map_Init` — except these:

| Slot | Special case | Where | Consequence |
|---|---|---|---|
| 0 | skipped by the died-on-an-object check | `prg011:1161`, `DEY/BNE`, "Ignores the HELP bubble" | only acts on the airship (scurry away) and a coin ship (reverts to a Hammer Bro), so a coin ship in slot 0 would not revert |
| 0 | skipped by the canoe search | `prg010:3490`, `DEX/BNE` | a canoe in slot 0 is never found |
| 0 | never hidden while a beaten object poofs | `MapObject_DrawSleepEnter`, `CPX #$00` (0 is `Map_HideObj`'s "none") | a beaten object there stays drawn until the poof empties the slot; **playtested 2026-11-08 with a World 8 tank: cosmetic only** — no re-entry, normal death, stays cleared |
| 1 | the airship's: `Map_Object_Airship` (op 4 travel), the "on top of the airship" scurry, `Map_Anchored` | `prg011:1191`, `2890-3260` | all dispatched by object **id**, so dead with autoscroll removal, which retires the only writer of the airship id (`TAndK_WaitPlayerButtonA`, `prg024:306`) |
| 1 | the death-skid wait ORs slot 1's march counter | `prg011:1409` | harmless for any object: march counters are zero at that point |

**World 8's slot 0** holds HELP (`$01`) parked off the map (y=`$10`, screen 5
of a 4-screen map), on generated maps too. Nothing reads it — no king, no wand,
and the maze's slot-0 clear is keyed on `WANDS_TABLE[7]`, never set — so the
randomizer moves World 8's level tank there.

### World-Map Object March Validation (PRG011)

How wandering map objects (Hammer Bros, N-Spade, white toad house, coin ship)
decide where they may move after each level completion. All addresses verified
against the southbird disassembly (prg011.asm) and ROM bytes. PRG011 file =
CPU − $A000 + 0x16010.

**Routines** (marchers use `Map_Object_March`; the W7 plant and W8 artillery
use `Map_Object_Stationary` and never move):

| Routine | CPU | File | Role |
|---------|-----|------|------|
| `Map_MarchValidateTravel` | `$B39D` (entry) | `0x173AD` | Validates a candidate travel direction; called with A = random 0–3 |
| — retry-pick loop | `$B3A3` | `0x173B3` | Re-pick target: rejects `JMP` here (does NOT reset the give-up counter) |
| — landing-zone PickTravel `JSR $B43B` | `$B3FD` | `0x1740D` | Second PickTravel call (2-tiles-ahead landing zone) — randomizer hook site |
| — blacklist scan | `$B406` | `0x17416` | `CMP Map_Object_Forbid_LandingTiles-1,Y` loop |
| — threshold check | `$B425` | `0x17435` | `CMP $7E98,Y` (Tile_AttrTable+4, shared level-gate thresholds) |
| `Map_Object_March_PickTravel` | `$B43B` | `0x1744B` | Computes the target tile's SRAM address + row/col nibbles |

**Movement model:** each march hop is **2 tiles**. The pass-through tile
(1 ahead) must be in `Map_Object_Valid_Left/Right/Down/Up` (PRG010, the same
9-byte path-tile registries at file 0x15258/0x15261/0x1526A/0x15273 the player
walk uses) — so marchers only travel along the path network and can never
cross water; they CAN cross screens (the travel offset tables carry X-Hi
deltas). The landing tile (2 ahead) is then checked against:

1. `Map_Object_Forbid_LandingTiles` — 17-byte blacklist at `$B388` / file
   `0x17398`: completed-level checkmark panels (`TILE_MARIOCOMP_*` /
   `LUIGICOMP_*`), pipe, spade, spirals, fort rubble, Start, dancing
   palm/bush. Match → `JMP $B3A3` (reject, re-pick). This is why bros never
   park on beaten *regular* levels. The opt-in `limit_bro_movement` patch
   (macobra.rs) rewrites this table into a 12-entry whitelist of node tiles
   and inverts the scan branch at `$B409` / file `0x17419`.
2. `Map_MarchXtraForbidTiles` — 4 bytes right after: toad houses,
   castle-bottom, path-and-nub. Match → extend march (`Map_March_Count` $20
   → $40) so the object keeps moving.
3. `Tile_AttrTable+4,Y` (`$7E98`, per-palette-page level-gate thresholds, the
   same RAM the player gate uses) — an "enterable" landing (tile ≥ its page
   threshold) also extends the march instead of resting.

**A marcher stops dead on the Player.** `Map_Object_March_NonNormal`
(`PRG011_AEDF`) runs every frame of the march and clears `Map_March_Count`
the moment the object's `ActY`/`ActXH`/`ActX` equal either Player's map
position, mid-march or not. Once `Map_Operation` returns to `$0D`, the
object-entry check (`PRG011_B6A1`: exact position match) pulls the Player
into the level on that node. So a bro that merely *passes over* the Player
catches them. That matters on a beaten plant/army node, where the Player
stands right when bros march.

**The `$40` hop is never re-validated.** When the +2 landing is enterable
(or a `Map_MarchXtraForbidTiles` tile), `PRG011_B42A` doubles the counter
and the object travels to +4 with no check on that tile: not the
blacklist, not the whitelist, not the march veto. That gap is still open.

**Give-up path:** after 4 failed direction attempts (`Temp_Var2`), the routine
does `PLA/PLA/RTS` — returning to its caller's *caller*, so the object stays
put for this turn. Any injected reject must preserve this stack contract.

**PickTravel state** (decoded from ROM bytes; zero-page temp numbering per
southbird): after `Map_Object_March_PickTravel` returns,
`Map_Tile_Addr` (`$63/$64`) = `Tile_Mem_Addr[screen] + $F0` and `Temp_Var3`
(`$02`) = Y-coordinate byte OR'd with the column-within-screen, so
**`($63) + $02` is the landing tile's absolute SRAM address** — unique per
(screen, row, col) in the loaded world (`World_Num` `$0727` disambiguates).
`Tile_Mem_Addr` is a word table in PRG030 (fixed bank) at CPU `$8000` / file
`0x3C010`, base `$6000`, stride `$1B0` per screen. Grid coords encode as
`addr = $6000 + (col/16)*$1B0 + $F0 + (row+2)*16 + col%16` (hi byte always
≥ `$61`). `Temp_Var15/16` (`$0E/$0F`) plus A/X/Y/flags are dead scratch at
the hook site. Relevant object RAM: `Map_Object_ActY` `$0500`, `ActX` `$050F`,
`ActXH` `$051E`, `Map_Object_Data` (march direction) `$052D`,
`Map_March_Count` `$053C`.

**Randomizer hook (march veto,** `overworld/writer/march_veto.rs`**):** the
`JSR $B43B` at `$B3FD` is replaced with a JSR to a trampoline in PRG011 free
space (`FS_MARCH_VETO`, file `0x17D70` / CPU `$BD60`; 59-byte routine +
8-byte per-world offset table + 40-byte address list). It computes the
landing SRAM address as above and rejects the hop (`PLA/PLA` +
`JMP $B3A3`) when the address matches the current world's registry — the
plant/army auto-enter nodes, which the engine never converts to checkmark
tiles (winning only poofs the sprite), plus any landing on the hand-trap
tile `$E6` (subsuming MaCobra's former `bros_no_hands` `$B425` hook; `$E6`
stays in the pass-through registries so bros still walk *through* hands).
Composes with `limit_bro_movement` in either order — disjoint byte ranges,
and the veto fires before either table-scan regime.

### Map_Unused7EEA — Dead Code LUT (PRG011: 0x16018)

An 8-byte LUT at PRG011 CPU `$A008` (file `0x16018`), labeled `Map_Unused7EEA_Vals` in
southbird, indexed by `World_Num` (0–7). Loaded into `Map_Unused7EEA` at RAM `$7EEA`
during `Map_Init` (PRG011 CPU `$A1E1`, file `0x161F1`) and **never read anywhere else in
vanilla**. Southbird comment: *"Unused; Value retrieved from LUT at initialization of
world, but never used otherwise."*

Vanilla values: `02 04 03 FF 03 04 03 05`.

**Hijack potential:** Safe to repurpose as a per-world indirected byte under full
randomizer control — the vanilla engine writes it automatically at the right moment with
zero side effects. Used by `qol::random_koopalings` (source: fcoughlin/Fred) as a
"Koopaling identity remap": the LUT is overwritten with a fresh permutation of
Koopaling original world indices (`0..=6`, W8 kept at `0x05` for Bowser), and 11 sites
in PRG001's Koopaling handler are rewritten from `LDA $0727` → `LDA $7EEA`.

Vanilla CMP constants at those sites match Koopaling original world indices
(Wendy=W3=2, Roy=W5=4, Lemmy=W6=5, Ludwig=W7=6), so existing branches fire for the
correct Koopaling identity without further rewrites.

#### PRG001 Patch Sites (11 total)

Each site is a 3-byte instruction; only the 2-byte operand is rewritten.

| File Offset | CPU Addr | Opcode   | Vanilla Op | Enclosing Routine          | Controls |
|-------------|----------|----------|------------|----------------------------|----------|
| `0x02E30`   | `$AE20`  | `LDA`    | `$0727`    | `ObjInit_Koopaling`        | Palette base index (`* 4 → Koopaling_Palettes`) |
| `0x02ED4`   | `$AEC4`  | `LDY`    | `$0727`    | `ObjNorm_Koopaling`        | CHR bank selection (`KoopalingPatSet4/5` → `PatTable_BankSel+4/5`) |
| `0x02F3B`   | `$AF2B`  | `LDA`    | `$0727`    | `Koopaling_Normal`         | `CMP #$05` Lemmy AI replacement (→ `PRG001_B671` ball routine) |
| `0x02FAE`   | `$AF9E`  | `LDA`    | `$0727`    | wand-fire branch           | `CMP #$02` Wendy ring projectile (vs vanilla wand blast) |
| `0x02FE5`   | `$AFD5`  | `ADC`    | `$0727`    | jump-selection branch      | Jump table index (`hit_count*7 + world` into `Koopaling_JumpChanceMask` / `Koopaling_JumpYVels`) |
| `0x02FF6`   | `$AFE6`  | `LDA`    | `$0727`    | idle/ready branch          | `CMP #$02` Wendy firing cadence (hit-count gate vs bitmask) |
| `0x03020`   | `$B010`  | `LDY`    | `$0727`    | pre-fire setup             | `CPY #$02` Wendy straight aim (skip `Object_CalcHomingVels`) |
| `0x03181`   | `$B171`  | `LDA`    | `$0727`    | stomp-response (`B15D`)    | `CMP #$05` Lemmy ball respawn on stomp |
| `0x03372`   | `$B362`  | `LDY`    | `$0727`    | `Koopaling_DrawAndAnimate` | Sprite tile layout (`Koopaling_PatLookup`) |
| `0x033E8`   | `$B3D8`  | `LDY`    | `$0727`    | `Draw_KoopalingWand`       | Wand sprite offset relative to hand |
| `0x03612`   | `$B602`  | `LDA`    | `$0727`    | `Koopaling_DetectWorld`    | `CMP #$04`/`CMP #$06` Roy+Ludwig heavy physics (enhanced gravity, floor-shake, player paralysis) |

Per-Koopaling uniqueness:
- **Larry, Morton, Iggy** — fully generic (only differ via visual/jump tables)
- **Wendy** — unique ring projectile + firing cadence + straight aim (3 sites)
- **Roy, Ludwig** — share heavy-gravity branch (1 site)
- **Lemmy** — most unique, entire AI replaced + ball respawn on stomp (2 sites)

Not controlled by `$0727` (and therefore not remapped): hit count to defeat (hardcoded
`#$0A` in `ObjInit_Koopaling`, then `#$03` in `PRG001_B185`), timer constants, and
wand-state dispatch (`Level_GetWandState`).

#### Sprite CHR Bank Tables (`ObjNorm_Koopaling`, `$AEC4`)

`ObjNorm_Koopaling` loads two sprite CHR pages per Koopaling into `PatTable_BankSel`
slots +4 / +5, indexed by `$0727` (remapped to `$7EEA`, i.e. by identity):

```
$AEC4: AC EA 7E   LDY $7EEA          ; identity 0-6 (post-remap; vanilla LDY $0727)
$AEC7: B9 72 AE   LDA KoopalingPatSet4,Y   ; -> $071D (BankSel+4)
$AECD: B9 79 AE   LDA KoopalingPatSet5,Y   ; -> $071E (BankSel+5)
```

| Table | CPU | File | Values (identity 0-6: Larry Morton Wendy Iggy Roy Lemmy Ludwig) |
|-------|-----|------|-----------------------------------------------------------------|
| `KoopalingPatSet4` (slot +4, **body**)       | `$AE72` | `0x02E82` | `48 49 4a 48 49 48 4a` |
| `KoopalingPatSet5` (slot +5, **projectile**) | `$AE79` | `0x02E89` | `37 37 4a 37 37 48 37` |

Slot +4 is the boss body; slot +5 is the projectile graphic. Slot +5 keys to attack
type: **`0x4A` = ring** (Wendy only), **`0x48` = ball** (Lemmy), **`0x37` = plain wand
blast** (everyone else). Moving the ring *behavior* to another identity (the three ring
CMP sites) requires also moving the ring page: `qol::random_koopalings` rewrites
`KoopalingPatSet5` so `0x4A` follows the ring identity, `0x48` stays on Lemmy, and all
others get `0x37`. Without it the new ring boss loads `0x37` and the ring renders garbled.

### The Airship Room Chain (W1-W7)

Each `AIRSHIP_ENTRIES` row (the dock tile) enters four rooms. Each room's level
header begins with the next room's layout and enemy pointers (bytes 0-1, 2-3), so
the chain is data, not code. Layout / enemy-stream CPU pointers, vanilla:

| World | King's room | Anchor intro (3 scr) | Airship | Koopaling arena |
|-------|-------------|----------------------|---------|-----------------|
| W1 | `$A837/$D2AF` | `$AC29/$D69C` | `$ADB7/$D6EA` | `$BA02/$D9E6` |
| W2 | `$A7E7/$D2AF` | `$ABF7/$D69C` | `$AEAB/$D71C` | `$BA4B/$D9EB` |
| W3 | `$A7F7/$D2AF` | `$AC10/$D69C` | `$B009/$D757` | `$BAA0/$D9F0` |
| W4 | `$A807/$D2AF` | `$B425/$D69C` | `$B13A/$D798` | `$AC42/$D6A1` |
| W5 | `$A817/$D2AF` | `$B43E/$D69C` | `$AC97/$D6A6` | `$BAF5/$D9F5` |
| W6 | `$A827/$D2AF` | `$B457/$D69C` | `$B2B3/$D7E5` | `$BB4A/$D9FA` |
| W7 | `$A847/$D2AF` | `$B470/$D69C` | `$B489/$D814` | `$BBBA/$D9FF` |

Verified against the W1 headers: king's room `29 AC 9C D6`, anchor intro
`B7 AD EA D6`, airship `02 BA E6 D9`.

- **The king's room only chains onward while the HELP bubble stands** (see
  `docs/world_maze_design.md` → "The king rescue"). `$D2AF` is one
  `OBJ_TOADANDKING`, shared by all seven.
- **Autoscroll removal (the default) skips the first two rooms.** It repoints each
  dock row straight at that world's airship (`levels/autoscroll.rs`). The airship
  shuffle runs after it and permutes those repointed rows, so the airship and its
  arena move together.
- **The Koopaling does not move with the arena.** The arena stream holds one
  generic Koopaling object, whose identity is read at run time from `World_Num`
  (`$0727`), or from `$7EEA` when `random_koopalings` is on (see "Map_Unused7EEA"
  above). `World_Num` is the internal world, not the displayed one, so World
  Order shuffles the order you meet the Koopalings in but keeps each one on its
  map. The Koopaling stomp-count table is also indexed by `$0727`, so the count
  belongs to the world.

### Airship Travel Data

| Label | Description |
|-------|-------------|
| `Map_Airship_Travel_BaseIdx` | Per-world base index (W1=0, W2=3, W3=6, ...) |
| `MAT_Y_W[1-8][A-C]` | Y destinations: 3 sets x 6 values per world |
| `MAT_X_W[1-8][A-C]` | X destinations: packed (lo=screen, hi=X pos) |

### Free Space (PRG012)

**0x19103–0x193D9**: Region between overworld tile grid data and the InitIndex master pointer table (starts at 0x193DA). **WARNING:** 0x19103–0x1910F contains a tile lookup table, and 0x19110+ contains active map screen code (level-entry logic: `ROL $07`, `LDA $073C,X`, etc.). This is NOT free space — writing here corrupts the map screen and crashes on level entry.

**0x19DD0–0x19FFF** (560 bytes): Free space after overworld tile/code region. The randomizer stamps an identification block at **0x19DF0**:

| Offset | Size | Content |
|--------|------|---------|
| +0 | 3 | `S3R` magic bytes |
| +3 | 1 | Length of the flag key bytes that follow (`N`) |
| +4 | N | Flag key bytes (encoded Options; byte 0 is the flag-key format version, byte 1 its checksum) |
| +4+N | 8 | Seed (little-endian u64) |

`N` varies: since flag-key format v29 the encoder drops trailing zero bytes, so
a set of options that doesn't reach the tail of the payload produces a shorter
key. Typical block size is 22–26 bytes; the format's ceiling is 3 + 1 + 32 + 8 =
44.

**Note:** The Big ? Block trampoline and flag stamp both live in this region.

**0x35530–0x35592** (99 bytes): Used by Big ? Block lookup routine (PRG026).

### Level Pointer Tables (PRG012: 0x18010–0x1A00F)

`Map_PrepareLevel` uses the player's world map position to look up level data via
per-world tables. Five master pointer tables (9 words each, one per world + warp zone)
index into per-world sub-tables:

| Master Table | File Offset | Description |
|-------------|-------------|-------------|
| `Map_ByXHi_InitIndex` | 0x193DA | Per-screen search start indices |
| `Map_ByRowType` | 0x193EC | Row/type + tileset (lower nibble = tileset ID) |
| `Map_ByScrCol` | 0x193FE | Screen/column positions for matching |
| `Map_ObjSets` | 0x19410 | Enemy/object data CPU address pointers |
| `Map_LevelLayouts` | 0x19422 | Level layout data CPU address pointers |

Each master table entry is a 16-bit CPU address pointing to the per-world sub-table
in PRG012. Per-world sub-tables are contiguous: ByRowType (N bytes), ByScrCol (N bytes),
ObjSets (N words), LevelLayouts (N words).

**InitIndex sub-table structure:** Each world's `Map_ByXHi_InitIndex` sub-table is **always 4 bytes** (the gap between InitIndex and ByRowType CPU pointers is always 4), located immediately before the `ByRowType` sub-table. Each byte is the entry index to start searching from for that screen (optimization so the game doesn't scan the entire table). Screens beyond the world's actual screen count use the entry count N as a sentinel (= "no entries"). Must be recomputed if entries are reordered within a world.

Example — W1 InitIndex (1 screen, 4 bytes): `00 15 15 15` (screen 0 at entry 0, screens 1-3 sentinel=21).
Example — W3 InitIndex (3 screens, 4 bytes): `00 1B 2F 34` (screens 0–2 at entries 0, 27, 47; screen 3 sentinel=52).

**Per-world sub-table locations:**

| World | RowType Offset | Entries | Description |
|-------|---------------|---------|-------------|
| 1 | 0x19438 | 21 | Grass Land |
| 2 | 0x194BA | 47 | Desert Land |
| 3 | 0x195D8 | 52 | Water Land |
| 4 | 0x19714 | 34 | Giant Land |
| 5 | 0x197E4 | 42 | Sky Land |
| 6 | 0x198E4 | 57 | Ice Land |
| 7 | 0x19A3E | 46 | Pipe Land |
| 8 | 0x19B56 | 41 | Dark Land |

**ByRowType byte encoding:** upper nibble = row position ("row_nibble"), lower nibble = tileset ID.

**Coordinate mapping (confirmed from disassembly — 100% hit rate across all 340 entries):**

Row mapping (derived from `Map_GetTile` in prg012.asm):
```
grid_row = row_nibble - 2
```
Map tiles are loaded at `Tile_Mem_Addr + $110`, but `Map_GetTile` uses base `Tile_Mem_Addr + $100`. The tile offset is `((World_Map_Y - 16) & 0xF0) | column`. With `World_Map_Y = row_nibble * 16`, this yields `grid_row = row_nibble - 2`.

| row_nibble | World_Map_Y | grid_row |
|-----------|-------------|----------|
| 0x2 | 0x20 | 0 |
| 0x3 | 0x30 | 1 |
| 0x4 | 0x40 | 2 |
| 0x5 | 0x50 | 3 |
| 0x6 | 0x60 | 4 |
| 0x7 | 0x70 | 5 |
| 0x8 | 0x80 | 6 |
| 0x9 | 0x90 | 7 |
| 0xA | 0xA0 | 8 |

Vanilla game only uses even row_nibbles (2,4,6,8,A) → even grid rows (0,2,4,6,8). Odd grid rows contain path/decoration but no enterable nodes.

Column mapping (from `Map_PrepareLevel`):
```
screen = ByScrCol >> 4
column = ByScrCol & 0x0F
grid_col = screen * 16 + column
```
The game computes ByScrCol as `(World_Map_XHi << 4) | (World_Map_X >> 4)`.

**Entry type identification by ObjSets pointer value:**
- `obj >= 0xC000 && lay != 0x0000`: action level (regular or fortress)
- `obj == 0x0700`: Toad House
- `obj == 0x0001` with `lay == 0x0000`: bonus game / N-Spade
- `obj < 0x1000` (other small values): hand traps, pipe junctions, special

**Note on obj_ptr ranges:** The `obj >= 0xD000` range does NOT reliably indicate
fortresses. Many regular action levels have enemy data in $D000+ (World 2 desert,
World 4 giant, World 8 tanks/ships). Fortress identification requires checking for
Boom-Boom enemies — see "Boom-Boom Detection" section above.

**Level loading flow:** Player map position → match against ByRowType + ByScrCol →
extract tileset from lower nibble → load ObjSets pointer into `Level_ObjPtr_AddrL/H` →
load LevelLayouts pointer into `Level_LayPtr_AddrL/H` → bank-switch via
`PAGE_A000_ByTileset[Level_Tileset]` → execute level generators.

### World Map Starting Positions

| Label | File Offset | Description |
|-------|-------------|-------------|
| `Map_Y_Starts` | `0x3C39A` (PRG030), 8 bytes | Per-world initial Y coordinate. Lives in PRG030's world-enter routine — **not** PRG010, where the map's other tables are. `MAP_Y_STARTS_OFF` in `rom_data/free_space.rs` is the constant; `world_travel.rs` reads it through `prg030_file_to_cpu`. |
| Fixed X = 0x20 | — | Same X start for all worlds |

### Fortress Lock & Bridge FX (PRG010: 0x147CD–0x148B7)

> **VANILLA ONLY — the randomizer no longer uses any of this (2026-09-06).**
> The whole 17-slot subsystem is retired: one word of the map-operation jump
> table (`MAP_OP8_VECTOR`, file `0x144D2`) now points operation 8 at a
> from-scratch, position-keyed routine that occupies this very address range as
> `FS_FORTRESS_FX` (537 bytes at `0x147CD`). There are no FX slots to index, no
> `FortressFX_W1–W8`, and no `FortressFXBase_ByWorld` in an output ROM.
> **What the randomizer does today: `src/randomize/overworld/lock_keys.rs` and
> `docs/fx_table_redesign.md`.** The screen-check patch this section describes
> at file `0x15554` is likewise gone — that run now holds `FS_LOCK_ENTRIES`, the
> new position-keyed lock table, and the check is inline in a routine we own.
>
> This section stays because it is still an accurate account of the *vanilla*
> mechanism, which `overworld_pickup::open_fx_gaps` reads before placement and
> which the replacement was designed against.

When a fortress is cleared (Boom-Boom defeated, magic ball collected), the game triggers
a map effect that busts a lock or builds a bridge, opening progression on the overworld.
The entire system lives in PRG010 and uses **17 FX slots** (0x00–0x10), one per
fortress/ship in the game.

**Op 8 runs after every return to the map alive, not only fortress clears**
(traced 2026-11-07). Back on the map, `PRG030_90C4` sets `Y = 6` if
`Map_ReturnStatus` says the player lived (Toad Houses and bonus games included)
and `Y = 2` if they died, and `PRG030_9128` stores it in `Map_Operation`. Op 6
(`MO_Wait14Ticks`) waits and increments to 7; op 7 (`MO_DoLevelClear`,
`prg011.asm:1660`) completes whatever tile the player stands on, and every one
of its branches (panel flip, poof, map object, pipe) ends at `PRG011_ABBE`,
which stores 8 — the airship-object branch reaches 8 by `INC`. So a chest
ending, a secret exit or a level placed twice all pass op 8 with the player
on the cell they just cleared. The randomizer's rewritten effect
(`lock_keys::FORTRESS_FX`) leaves at once when no orb armed it, and with an
on-clear trigger (`lock_keys::install_on_clear`, first used by Wandom) it hands
that player cell to `maze::on_clear`'s table instead.

**Map-side code can borrow PRG026, and that is how the table fits.** The map
loop itself swaps `$A000` between page 11 and page 26 every frame
(`prg030.asm`, `PRG030_86F9` / `PRG030_8715`: 26 for the inventory and
`StatusBar_UpdateValues`, 11 for `Map_DoMap`), so the map running with PRG026
mapped — NMI included — is vanilla's normal state. A routine reached from map
code may therefore `LDA #26 / STA PAGE_A000 / JSR PRGROM_Change_A000` and call
into PRG026's ~2 KB tail. It must put page 11 back before returning into
anything in PRG011; code in `$A000` can do that itself by tail-calling
`PRGROM_Change_A000` (`$FFC2`, clobbers `A` only), whose `RTS` then returns to
its caller's caller.

**Mechanism (`MO_DoFortressFX` at Map_Operation 8):**

1. Clearing a fortress sets `Map_DoFortressFX` to a 1-based index (which fortress
   *within this world* was just cleared: 1st, 2nd, 3rd, or 4th).
2. `MO_DoFortressFX` decrements to 0-based, then computes:
   `absolute_index = FortressFXBase_ByWorld[World_Num] + Map_DoFortressFX`
3. Reads the FX slot value from `FortressFX_W1[absolute_index]` (0x00–0x10).
4. Uses the FX slot to index into all visual/map replacement tables below.

**Routine layout and entry points (CPU addresses, PRG010 = file − 0x8010):**

| Address | What it does |
|---------|--------------|
| `$C8E6` | `LDA #$01 / STA $20` — sets `Map_ClearLevelFXCnt`. Randomizer hook site. |
| `$C8EA`–`$C94F` | Queues the replacement tile into `Graphics_Buffer` (the VRAM write) |
| `$C952` | `Map_Completions` block: loads `FortressFX_MapCompIdx` into `$0A`/`$0B` |
| `$C964`–`$C969` | `LDA $7D00,Y / AND $0B / BNE $C9C9` — **already-busted check** |
| `$C96B`–`$C9A2` | Sets the bits (both players), then writes the tile into map RAM |
| `$C9A4` | Poof-sprite animation loop, driven by `$20` counting up to 7 |
| `$C9C9` | Clears `Map_DoFortressFX` / `$20` and ends the effect |

Note the ordering: **the VRAM write is queued before the busted check.** Vanilla
re-runs the effect for an already-broken lock, repainting a tile that already
shows the replacement — invisible normally, but a disclosure on a dark page.
Entering at `$C952` therefore skips only the VRAM write; `$20` chosen at entry
selects whether the poof plays (`$20=1`) or the effect ends at once (`$20=6`).
`$C952` is self-contained — it reloads the slot from `$0745` and needs no
register setup. See `fortress_fx.rs` (issue #131).

**Data tables (all 17 entries, indexed by FX slot 0x00–0x10):**

| File Offset | Size | Label | Description |
|------------|------|-------|-------------|
| 0x147CD | 17 | `FortressFX_VAddrH` | VRAM high byte for lock/bridge tile position |
| 0x147DE | 17 | `FortressFX_VAddrL` | VRAM low byte for lock/bridge tile position |
| 0x147EF | 34 | `FortressFX_MapCompIdx` | `Map_Completions` column + bit per FX slot (17×2 bytes) |
| 0x14811 | 68 | `FortressFX_Patterns` | Replacement 8×8 patterns per FX slot (17×4 bytes) |
| 0x14855 | 17 | `FortressFX_MapLocationRow` | Map row (Y position) for tile replacement |
| 0x14866 | 17 | `FortressFX_MapLocation` | Map screen (lo nibble) + column (hi nibble) |
| 0x14877 | 17 | `FortressFX_MapTileReplace` | Replacement map tile ID |
| 0x14888 | 32 | `FortressFX_W1–W8` | Per-world FX slot assignments (4 slots per world, 0-padded) |
| 0x148A8 | 8+8 | `FortressFXBase_ByWorld` | Per-world base index into `FortressFX_Wx` (8 used + 8 extra) |

**Per-world FX slot assignments (`FortressFX_W1–W8` at 0x14888):**

```
W1: 00 00 00 00   →  slot 0x00 (1 fortress, 3 unused)
W2: 01 00 00 00   →  slot 0x01 (1 fortress, 3 unused)
W3: 02 03 00 00   →  slots 0x02, 0x03 (2 fortresses)
W4: 04 05 00 00   →  slots 0x04, 0x05 (2 fortresses)
W5: 06 07 00 00   →  slots 0x06, 0x07 (2 fortresses)
W6: 08 09 0A 00   →  slots 0x08, 0x09, 0x0A (3 fortresses)
W7: 0B 0C 00 00   →  slots 0x0B, 0x0C (2 fortresses)
W8: 0D 0E 0F 10   →  slots 0x0D, 0x0E, 0x0F, 0x10 (4 fortresses/ships)
```

**`FortressFXBase_ByWorld` (0x148A8):** `00 04 08 0C 10 14 18 1C` — each world's
entries are 4 bytes apart (matching the 4-slot-per-world layout above).

**FX slot details (17 slots, 0x00–0x10):**

| Slot | World | VRAM Addr | Scr | Col | Row | Tile | Type |
|------|-------|-----------|-----|-----|-----|------|------|
| 0x00 | W1 | $2948 | 0 | 4 | $50 | $46 | Lock |
| 0x01 | W2 | $2A50 | 0 | 8 | $90 | $46 | Lock |
| 0x02 | W3 | $2A12 | 0 | 9 | $80 | $45 | Bridge |
| 0x03 | W3 | $294C | 1 | 6 | $50 | $46 | Lock |
| 0x04 | W4 | $2906 | 1 | 3 | $40 | $45 | Bridge |
| 0x05 | W4 | $2996 | 0 | 11 | $60 | $B3 | Bridge (water) |
| 0x06 | W5 | $2986 | 0 | 3 | $60 | $B3 | Bridge (water) |
| 0x07 | W5 | $298E | 1 | 7 | $60 | $DA | Bridge (sky) |
| 0x08 | W6 | $299A | 0 | 13 | $60 | $DA | Bridge (sky) |
| 0x09 | W6 | $2892 | 1 | 9 | $20 | $B3 | Bridge (water) |
| 0x0A | W6 | $298A | 2 | 5 | $60 | $45 | Bridge |
| 0x0B | W7 | $291A | 0 | 13 | $40 | $46 | Lock |
| 0x0C | W7 | $29CE | 1 | 7 | $70 | $45 | Bridge |
| 0x0D | W8 | $2910 | 0 | 8 | $40 | $46 | Lock |
| 0x0E | W8 | $2952 | 1 | 9 | $50 | $45 | Bridge |
| 0x0F | W8 | $2998 | 2 | 12 | $60 | $46 | Lock |
| 0x10 | W8 | $29CA | 3 | 5 | $70 | $45 | Bridge |

**Lock/bridge tile IDs (before → after clearing):**

| Type | Original Tile | Replacement Tile | Patterns |
|------|--------------|-----------------|----------|
| Lock | $54 | $46 (open path) | FE C0 FE C0 |
| Bridge | $56 | $45 (bridge) | FE FE E1 E1 |
| Water bridge | $9D | $B3 (water bridge) | D4 D6 D5 D7 |
| Sky bridge | $E4 | $DA (sky bridge) | FE FE E1 E1 |
| Lock (W8-3) | $54 | $46 (open path) | FF FF FF FF |

The "replacement tile" (`FortressFX_MapTileReplace`) is whatever path tile was at the
lock/bridge position before the lock was placed. When placing a lock at a new position,
read the current tile first and store it as the replacement.

**CRITICAL — Pattern bytes must match the replacement tile, not the gap type:**

The 4-byte `FortressFX_Patterns` entry for each slot determines the VRAM CHR tiles
written when the lock/gap opens. These must match the visual appearance of the
replacement tile. Using the wrong patterns causes the tile to render incorrectly
(e.g., a horizontal path looking like a vertical path) even if the collision map tile
(`FortressFX_MapTileReplace`) is correct.

| Replace Tile | Patterns | Visual |
|-------------|----------|--------|
| $46 (vertical path) | FE C0 FE C0 | Vertical path segment |
| $45 (horizontal path) | FE FE E1 E1 | Horizontal path/bridge |
| $DA (sky bridge path) | FE FE E1 E1 | Horizontal path/bridge |
| $B3 (water bridge path) | D4 D6 D5 D7 | Water bridge tiles |
| $B7 (horizontal path) | FE FE E1 E1 | Horizontal path/bridge |
| (W8 slot 0x0F only) | FF FF FF FF | Special W8 tiles |

When placing a lock on an arbitrary path tile, derive the patterns from the original
tile at that position — NOT from whether the gap tile is a lock ($54) or bridge ($56).

**VRAM address formula (verified against all 17 slots):**

```
VRAM = 0x2880 + grid_row * 64 + col_in_screen * 2
```

Where `grid_row = (FortressFX_MapLocationRow >> 4) - 2` and `col_in_screen = col % 16`.
The screen number does not factor into the VRAM address because the game only renders
one screen at a time — the FX triggers on whichever screen is currently displayed.

**Cross-screen FX animation bug (patched by randomizer):**

In vanilla, each fortress and its lock/bridge are always on the same screen. When the
player beats a fortress and returns to the map, the camera shows the fortress screen,
which is also the lock screen, so the VRAM pattern write and poof sprites land on the
correct tiles.

When fortress/lock positions are shuffled, the lock can end up on a different screen.
The `MO_DoFortressFX` routine (CPU $C8A9 in PRG010) does NOT scroll to the lock's
screen before animating — it writes VRAM patterns and places sprites relative to the
currently displayed screen. This causes two visual artifacts:

1. VRAM patterns written to nametable tiles that belong to the fortress's screen, not
   the lock's screen (wrong tile modified on screen).
2. Poof sprites placed at the lock's `col_in_screen` position on the wrong screen.

The map DATA update (replacement tile via screen pointer table + `Map_Completions`)
is NOT screen-relative and always works correctly. So the correct tile IS placed at
the lock position; the visual animation is what goes wrong.

**Fix (retired — see the table below; neither this 39 nor the 46 stated there is
live, and file 0x15554 now holds `FS_LOCK_ENTRIES`):** Hook 3 bytes at file
0x148F6 (CPU $C8E6) to `JMP $D544` (PRG010 free
space at file 0x15554, 39 bytes). Custom code checks whether the lock is on a
visible screen by comparing `FortressFX_MapLocation[slot] & 0x0F` (lock screen)
against the current viewport state. The map scrolls in 128-pixel half-screen
steps: `$12` (Map_Scroll_XHi) is the scroll page and `$FD` (Map_Scroll_X) is
either 0 or 128. When `$FD=128`, the viewport straddles two grid screens. The
lock is considered visible if `lock_screen == $12`, OR if `lock_screen == $12+1`
AND `$FD >= $80`. If visible, the full animation plays normally. If not visible,
`$20` is set to 6 (last animation frame) and execution jumps to $C952
(Map_Completions update), skipping the VRAM write and abbreviating the poof to
a single frame.

**`MO_DoFortressFX` flow (CPU $C8A9, PRG010 bank at $C000):**

1. If `$20` ≠ 0: jump to animation loop at $C9A4 (continue existing animation).
2. If `$0745` (`Map_DoFortressFX`) = 0: nothing to do, exit.
3. Init fortress crumble timer `$0711` = $20 (32 frames). Each frame calls $C9D6
   which toggles CHR bank ($16 between $18/$19) and decrements $0711. No scrolling.
4. When `$0711` reaches 0: decrement `$0745`, look up FX slot via
   `FortressFXBase_ByWorld[World_Num] + $0745` → `FortressFX_W1[$slot]`.
5. Set `$20` = 1 (animation start), then:
   - $C8EA–$C94F: Write VRAM patterns to PPU buffer ($0300+) at FX_VAddr address.
   - $C952–$C9A2: Update `Map_Completions`, write replacement tile to map data via
     screen pointer table at $8000.
   - $C9A4–$C9C6: Animation frame loop — every 4 game frames, INC `$20`. When
     `$20` = 7, animation done. Poof sprites via `DoFortressFXPoof` ($ABCF).

**Scroll state variables during map screen:**

| Address | Name | Description |
|---------|------|-------------|
| $FD | Map_Scroll_X | PPU horizontal scroll (0–255), written to $2005 |
| $12 | Map_Scroll_XHi | Scroll screen / page number (0–3), updated with $FD |
| $FC | Map_Scroll_Y | PPU vertical scroll, written to $2005 (second write) |

**PRG030 free space usage (file 0x3DF20+ / CPU $9F10+):**

PRG030 is the fixed bank, always mapped at $8000–$9FFF. Free space starts at 0x3DF20.

| Offset | Size | CPU | Purpose |
|--------|------|-----|---------|
| 0x3DF20 | 28 | $9F10 | World order: lookup routine (12) + next-world table (8) + display table (8) |
| 0x3DF3C | 20 | $9F2C | Big ? Block: save obj_ptr trampoline (level init hook) |

**PRG010 free space usage (file 0x15554 / CPU $D544):**

| Offset | Size | Purpose |
|--------|------|---------|
| 0x15554 | ~~46~~ | ~~FX screen-check patch (JMP target from $C8E6)~~ — **retired 2026-09-06.** This run now holds `FS_LOCK_ENTRIES` (112 bytes); the screen check is inline in the routine that replaced `MO_DoFortressFX`. The old figure was also stated as 39 bytes elsewhere in this section; neither number is live |
| 0x15DF0 | 35 | Canoe softlock fix: save death respawn position (JSR target from $C6EA) |

**PRG011 free space usage (file 0x17D00 / CPU $BCF0):**

| Offset | Size | Purpose |
|--------|------|---------|
| 0x17D00 | 66 | Canoe softlock fix: backup/restore map tile data (JSR targets from $A22F and $C6EA) |

**`FortressFX_MapLocationRow` encoding:** `(grid_row + 2) << 4`

**CRITICAL — low nibble must remain 0.** The engine's map-data tile write at
`$C99B` (file `0x149AB`) is `ORA $C845,X`: it ORs the whole row byte into the
in-screen column index when computing the destination offset for the
replacement tile. Any bit set in `FortressFX_MapLocationRow & 0x0F` corrupts
the column — for even `col_in_screen` values with bit 0 set, the tile lands one
column right of the lock, leaving the original lock tile in place. The
animation plays, `Map_Completions` is updated correctly (separate table), so
the symptom is "lock breaks visually but stays solid until the world is
exited and re-entered." Do not stash side-channel flags in this byte.

**`FortressFX_MapLocation` encoding:** `(col_in_screen << 4) | screen`

**`FortressFX_MapCompIdx` (0x147EF):** Each FX slot has a 2-byte entry: the first byte is
the column index into `Map_Completions` RAM ($7E40+), the second byte is the bit mask to
OR into that column. Both Mario's and Luigi's `Map_Completions` arrays are updated
(offset $00 and $40 respectively). This prevents the lock/bridge from reverting.

**CRITICAL — `Map_Completions` encoding (verified via PRG012 disassembly):**

The `Map_Completions` array is shared between level completion tracking and fortress FX
persistence. `Map_Reload_with_Completions` (PRG012) iterates every column and bit,
checking for completions and applying tile replacements.

- **Column** = the map grid column: `screen * 16 + col_in_screen`
- **Bit** = row position via `Map_Complete_Bits` LUT (PRG012):
  `$80, $40, $20, $10, $08, $04, $02, $01` → rows 0, 1, 2, 3, 4, 5, 6, 7

So for a lock at grid position (row, col) on screen S:
```
comp_col = S * 16 + col_in_screen
comp_bit = Map_Complete_Bits[row] = $80 >> row
```

Example: lock at grid (1, 8) on screen 0 → col=0x08, bit=0x40.
Example: lock at grid (3, 4) on screen 0 → col=0x04, bit=0x10 (vanilla W1 lock).

**Map_Removable_Tiles (PRG012):** The game also has a separate `Map_Removable_Tiles`
table that lists tile IDs eligible for removal during map completion processing:
`TILE_ROCKBREAKH, TILE_ROCKBREAKV, TILE_LOCKVERT ($54), TILE_FORT ($67),
TILE_ALTFORT, TILE_ALTLOCK, TILE_LOCKHORZ ($56), TILE_RIVERVERT`. These tiles are checked
during `Map_Reload_with_Completions` and replaced with their `Map_RemoveTo_Tiles`
counterparts when the corresponding completion bit is set.

### World transitions and per-world map state

*(Researched 2026-09-03 for the world-maze experiment. Every address below was
verified against the ROM, not read off the disassembly's labels.)*

**A world map is never saved — it is recomputed.** Three things combine:

| Piece | Where | Mutable? |
|---|---|---|
| The layout | ROM, PRG012 grid data | no |
| The working copy | `Tile_Mem` `$6000-$794F` | rebuilt on every map load |
| The delta | `Map_Completions` `$7D00-$7D7F` | the only persistent record |

`Map_Reload_with_Completions` (PRG012) decompresses the world's grid from ROM
into `Tile_Mem`, then replays the bitfield over the top: for each set bit it
swaps the tile at that cell via `Map_Removable_Tiles` → `Map_RemoveTo_Tiles`.
Since the lock and fortress tiles are in that table, **setting a completion bit
is sufficient to make a lock open or a fortress crumble** — no tile write
needed. That is how vanilla persists both across an ordinary map reload.

Consequence for any "return to a world" feature: retaining a world's map state
is exactly retaining its 128 bytes of `Map_Completions`. Nothing else about the
map is state.

**The bitfield walks BOTH halves.** The loop runs to `CMP #$80` — all 128 bytes,
Mario's and Luigi's — and folds the column index with `AND #$30`, which aliases
Luigi's `$40-$7F` bytes onto the same four screens as Mario's. The disassembly
says so at the fold:

```asm
	; Note: Loop goes through both Players sets of completion bits, but
	; this AND will basically cause 2 passes across the map...
	AND #$30
```

So Luigi's half is **not** private storage even in a one-player game: whatever is
in it is drawn onto the map.

**Who writes which half.** Per-run progress goes to the current player only;
*permanent map alterations* are mirrored to both, so they survive a game over:

| Writer | Halves | Disassembly comment |
|---|---|---|
| Level clear, `PRG011_BA67` | current player | — |
| Fortress clear, `PRG011_BA7C` | **both** | "Fortress only... mark complete on both Players (so it remains after Game Over)" |
| Lock bust / bridge build, `MO_DoFortressFX` | **both** | "Mark lock busted / bridge built (Luigi)" |
| Rock break, `Map_SetCompletion_By_Poof` (PRG026) | **both** | "Rock removal sets completion bit for BOTH Players!" |

`PRG030_9314` then ANDs the two halves on game over, which is precisely what
keeps forts and locks broken while wiping plain level clears.

**There is exactly one world-init entry, and it wipes the bitfield.**
`PRG030_84A0` (file `0x3C4B0`), reached only from the airship-cleared path
(`INC World_Num`) and the warp zone (`World_Num = Map_Warp_PrevWorld`). It never
returns — it falls through into `WorldMap_Loop`. Its first act maps PRG010 into
`$C000` and PRG011 into `$A000`; then, at CPU `$84CD` (file `0x3C4DD`), ten
bytes and three whole instructions:

```asm
	LDY #$7F
	LDA #$00
	STA Map_Completions,Y
	DEY
	BPL -6
```

Nothing branches into the middle of it, and PRG010 is already mapped when it
runs, so it is a clean hook site for anything that wants to bank the state
instead of destroying it. `Map_Reload_with_Completions` is called much later in
the same routine, so a restore placed here is picked up with no redraw work.

**Fortress FX addressing** (PRG010, all confirmed):

| Address | Meaning |
|---|---|
| `$C878` | `FortressFX_W1` — packed per-world rows of FX slot numbers |
| `$C898` | `FortressFXBase_ByWorld` — byte offset of each world's row |
| `$C7DF` | `FortressFX_MapCompIdx` — `(column, row bit)` per slot |
| `$C8E3` | resolved slot stored into `Map_DoFortressFX` (`$0745`) |
| `$C8E6` | 4 bytes, `LDA #$01 / STA Map_ClearLevelFXCnt` — the standard hook site |
| `$C8EA` | resume point: full animation |
| `$C952` | data-only path (map data + `Map_Completions`, no VRAM) |
| `$C9C9` | **already-busted exit** — zeroes `$0745` and `$20`, `INC Map_Operation`, `JMP $CF29`. The clean "nothing to do" bail-out. |

Lookup is `FortressFX_W1[FortressFXBase_ByWorld[world] + ordinal - 1]`, where the
ordinal is the high nibble of the fortress's Boom-Boom Y byte. Rows are packed,
not strided — vanilla's bases happen to be `world * 4`, which is a coincidence
of vanilla's four-per-world allocation, not a rule.

**Other map RAM confirmed this session:** `Pad_Holding` = `$17`, `Pad_Input` =
`$18` (zero page), `World_Num` = `$0727`, `Map_NoLoseTurn` = `$796E`,
`Map_WasInPipeway` = `$7973`, `MO_NormalMoveEnter` (map operation `$D`, the
normal standing-on-the-map state) at CPU `$CDCA` = file `0x14DDA`.

### World-entry and warp-whistle animation timing (PRG010 / PRG011)

*(Researched 2026-09-11. Frame counts derived from the per-frame deltas in the
disassembly and confirmed against the ROM bytes.)*

**Entering a world is three phases, and only two of them move.** `Map_Operation`
`$00` = `MO_WorldXIntro` (PRG010, CPU `$C4FA`) dispatches on `World_EnterState`:

| `World_EnterState` | Routine | Frames | What |
|---|---|---|---|
| 0 | `WorldIntro_BoxTimer` | **128** | the "WORLD n" card, motionless |
| 1 | `WorldIntro_EraseAndStars` | ~24 | erase the card a strip a frame, stars open out |
| 2 | `WorldIntro_CompleteStars` | ~24 | stars close onto the player |

State 0 is a pure dwell: `Map_Intro_Tick` (`$0711`) is seeded `$80` and
decremented once a frame. The operand lives at CPU `$C50F` = file `0x1451F`, and
that single byte is the whole dial.

**`Map_Intro_Tick` is a shared scratch counter, so patch the card's own
self-init and not the variable's writers.** At least five map routines seed it
with different values for unrelated purposes (`GameOver_Complete` `$10`,
`GameOver_Timeout` `$10`, others 8 / 14 / `$20`). Two further sites seed it `$80`
— `WWFX_WarpLanding`'s island init (PRG011) and a level-return path around
PRG010 `$CD53`. The card's own seed is guarded by `LDA Map_Intro_Tick / BNE`,
so a caller that pre-seeds keeps its value:

```
$C509: AD 11 07    LDA Map_Intro_Tick
$C50C: D0 05       BNE $C513          ; already running -> skip the re-seed
$C50E: A9 80       LDA #$80           ; <- the dial, operand at $C50F
$C511: 8D 11 07    STA Map_Intro_Tick
$C514: CE 11 07    DEC Map_Intro_Tick
```

**Every normal world entry re-seeds it here**, because `$84A0`'s init block
(PRG030, just before `PRG030_857E`) zeroes both `Map_Intro_Tick` and
`World_EnterState`. Airship progression, telepad arrival and whistle travel all
route through `$84A0`, so all three get the card's own value.

The star sweep is `Map_StarsOutRad` stepping `+4` per frame until `>= $5F`, then
`-4` per frame to zero (`MapStarsIntro_Do`, PRG011). Both the step and
the `SUB #$04 / BNE` termination assume that stride — it is not a free dial.

**The warp whistle's own sequence**, for comparison:

| State (`Map_WarpWind_FX` `$8B`) | Routine | Frames |
|---|---|---|
| 1 | `WWFX_WarpWhistleFlash` | 32 (`Map_WWOrHT_Cnt` `$89` = `$20`) |
| 2 | `WWFX_WarpDoWind` | **120** — the gust crossing the screen |

| Table | CPU | File | Vanilla |
|---|---|---|---|
| `Map_WW_StartX` | `$A2F4` | `0x16304` | `00 F0` |
| `Map_WW_DeltaX` | `$A2F6` | `0x16306` | `02 FE` |
| `Map_WW_TargetX` | `$A2F8` | `0x16308` | `F0 00` |

`Map_WW_DeltaX` is the speed dial, and it is read only by `WWFX_WarpDoWind` and
`WWFX_WarpLanding` — both whistle states. **A replacement delta must divide
16**: `WWFX_WarpDoWind` erases the player's map sprite on an exact
`CMP` of the wind's X against `World_Map_X - Horz_Scroll`, and map positions are
always multiples of 16, so a delta of 6 would step straight past the player and
leave them drawn while the gust blew through. It should divide 240 too, or the
target-edge compare that ends the state never fires.

**Vanilla bug: the gust never ends on a screen-edge player.** On the hit frame
`WWFX_WarpDoWind` does `JMP PRG011_A3D9` (CPU `$A3B7`, file `0x163C7`) straight
to the draw, skipping the target-edge compare at `PRG011_A3BA`. The map scrolls
by whole screens, so a standing player's screen X is column × 16: in column 15
(X 240, gust from the left) or column 0 (X 0, gust from the right) the player
*is* the target, the compare is skipped on exactly the frame it would pass,
and the gust wraps through 255 and repeats forever. Vanilla W7 has nodes in
both columns; the W7 lagoon canoe reaches the map's right edge.
`qol::fix_whistle_edge_loop` retargets that `JMP` to `$A3BA` (always on).

The 32-frame flash is **not** whistle-private: `WarpWhistle_Flash` (PRG011
`$A32B`; its `LDA #$20` sits at `$A32F`, operand at `$A330` = file `0x16340`) is
also the hand trap's `HT_Flash`. The wind sprite alternates frames on `Map_WWOrHT_Cnt AND
#$10`, i.e. every 16 ticks, and that draw site is shared with the hand trap too.

### Free SRAM

`$6000-$7FFF` is MMC3 work RAM. Beyond the named variables, the disassembly
declares **384 bytes** as bare anonymous `.ds` runs. Largest first:

| Range | Bytes |
|---|---|
| `$7A73-$7ADF` | 109 |
| `$7997-$79FF` | 105 |
| `$7BD0-$7C1F` | 80 (the Shell Suit's marker takes `$7BD0-$7BD1`) |
| `$7E9E-$7EB5` | 24 |
| *(15 smaller runs)* | 66 |

The top two are each referenced **nowhere** in the disassembly but their own
declaration, and unlike the context-reused zero-page blocks — which the
disassembly marks with explicit `.org`s — this is plain untouched SRAM. Both are
in use by `world_persist` on `experiment/world-maze` and behave as free.

Named-but-unused entries are additional candidates, notably `THouse_OpenByID`
(`$7F2E-$7F3D`, 16 bytes, "UNUSED would keep track of chests opened for a given
Toad House ID") and `Map_Unused7EEA`.


**CRITICAL — Gap tile selection must match path orientation:**
The `Map_RemoveTo_Tiles` replacements are hardcoded: `$54` → `$46` (vertical path),
`$56` → `$45` (horizontal path). When placing an obstacle on the map, the gap tile
must match the underlying path direction: use `$54` (lock) on vertical paths and
`$56` (bridge gap) on horizontal paths. Using the wrong gap tile causes the path
to change orientation on map reload (e.g., horizontal path turns vertical).

**Complete procedure for repointing a lock to a new position:**

1. Read the current tile at the new position (this becomes `FortressFX_MapTileReplace`)
2. Write the appropriate gap tile at the new position: $54 for vertical paths, $56 for horizontal paths
3. Restore the old lock position to its original path tile (e.g., $46)
4. Update FX slot tables:
   - `FortressFX_VAddrH/L` = `0x2880 + grid_row * 64 + col_in_screen * 2`
   - `FortressFX_MapLocationRow` = `(grid_row + 2) << 4`
   - `FortressFX_MapLocation` = `(col_in_screen << 4) | screen`
   - `FortressFX_MapTileReplace` = saved original tile
   - `FortressFX_MapCompIdx` = `(screen * 16 + col_in_screen, 0x80 >> grid_row)` — **encodes the LOCK/OBSTACLE position, not the fortress position** (verified across all 17 vanilla slots)
   - `FortressFX_Patterns` = 4 bytes per type (see table above)
5. If the fortress moved to a different world, update:
   - `FortressFX_W1–W8` slot assignments for source and destination worlds
   - Boom-Boom Y-byte upper nibble to the new ordinal within the destination world
   - Pre-open the old lock/bridge position if no fortress remains to clear it

**Boom-Boom Y-byte and Map_DoFortressFX:**

The fortress ordinal (which fortress within the world was cleared) originates from the
Boom-Boom enemy's Y-byte in the level's enemy data. The upper nibble encodes the 1-based
ordinal; the lower nibble is Boom-Boom's spawn Y position on screen.

- Boom-Boom init at `$A9EA` (PRG003): copies Y-byte from `$88,X` to `$7F,X`, then
  overwrites `$88,X` with 1 (resetting the Y-page for gameplay).
- Crystal ball handler at `$A8F6` (PRG003): reads `$7F,X` and stores it to
  `Map_DoFortressFX` (`$0745`).
- `MO_DoFortressFX` at `$C8A9` (PRG010): decrements `$0745`, adds
  `FortressFXBase_ByWorld[World_Num]`, and indexes into `FortressFX_W1–W8` to get
  the FX slot.

All 17 Boom-Boom Y-byte ROM offsets are in PRG006 enemy data (`$C000` bank, file
base `0x0C010`). See `BOOMBOOM_Y_OFFSETS` in `src/randomize/rom_data/tables.rs`
for the complete list — **test-only since the fortress-FX rework**, because
production writes no enemy data for this at all.

**Interaction with fortress shuffling — retired (2026-09-06):**

This used to matter. When fortress level data moved between map slots, the
Boom-Boom enemy data travelled with it, including the Y-byte whose upper nibble
picked the FX slot, so the shuffler had to rewrite that nibble to the new
position's ordinal. None of that survives: `lock_keys::apply` **masks the spawn
Y-nibble of all 17 unconditionally**, and which lock a fortress opens is read
from the position-keyed table rather than derived from the nibble. There is no
`randomize_fortresses` function any more — placement is `node_catalog` →
`overworld_build` → `overworld_writer`.

### Lock Shuffle Design Constraints

> **HISTORICAL — the FX-slot ordinal model below is not how locks work now.**
> These constraints came out of the abandoned `lock-shuffle-wip` branch, which
> reasoned in FX slots ("beating fort with ordinal N opens FX slot N−1"). The
> shipped design has no FX-slot ordinal at all: `lock_keys.rs` pairs a fortress
> and a lock **directly by map position** (`key_pos` / `target_pos`). Kept for
> the engine constraints it records, which remain true of vanilla.

Key constraints discovered while implementing lock shuffle (see `lock-shuffle-wip` branch
for the failed attempt):

**Execution order:** Lock shuffle MUST run after pipe shuffle, because pipe shuffle calls
`resort_pointer_table()` which reorders pointer table entries. Use `grid_pos` (map
coordinates) instead of `entry_idx` (pointer table index) to identify fortress positions,
since grid positions are stable across resort.

**Ordinal semantics:** Beating fort with ordinal N opens FX slot N-1. The pair
(fort, lock) at ordinal N means: beating that fort opens that lock. The lock should
unblock the NEXT fort in the progression — not the fort it's paired with. Getting this
backwards creates deadlocks where a fort can't be reached because its own lock blocks it.

**Combined blocking:** N locks picked individually for their blocking quality may
collectively block ALL forts. Each lock scored in isolation may block one fort, but
2+ locks together may create an impassable barrier. Must validate that the full set of
chosen locks still allows at least one fort to be reached, and that a valid beat→open
progression exists.

**MAP_COMPLETE_BITS coverage:** The LUT has 8 entries mapping rows 0–7 to bits 7–0.
The `Map_Reload_with_Completions` loop (`$A508–$A512`) searches indices 7 down to 1
via `DEX / BNE`; index 0 (`$80` = row 0) is handled by fallthrough when no match is
found.  Bit 0 (`$01`, index 7) maps to row offset `$80` = **row 7**.

**Row 8 fallthrough** (`$A55C–$A56D`): When the current bit is `$01` and the tile at
row 7 was NOT caught by any completion/replacement check, the code adds `$10` to the
tile offset (moving to row 8, offset `$90`) and re-checks.  This means row 8
completion works **only if the row 7 tile in the same column is "safe"** — i.e. not
matched by the special-tiles table (`$A447`), the page thresholds (`$A400`), or
`Map_Removable_Tiles`.  If the row 7 tile IS caught, it gets replaced and the row 8
tile is never reached.

**The write side shares the bit for the same reason.** `Map_MarkLevelComplete`
(PRG011 `$BA20`) resolves the player's row by scanning `Map_CompleteY` — `.byte
$20, $30, $40, $50, $60, $70, $80`, **seven entries, rows 0-6 only** — and on no
match falls through to `LDY #$07`. `World_Map_Y` for row 7 is `$90` and for row 8
`$A0`, so *both* land on index 7 and `Map_CompleteBit[7]` = `$01`. Rows 0-6 each
own a distinct bit (`$80 $40 $20 $10 $08 $04 $02`); `$01` is the only shared one
on the whole map. That is what bounds the blast radius of any stray completion:
a bit claimed at rows 0-6 can only ever affect the cell that claimed it.

**What can claim a bit at all.** `Map_MarkLevelComplete` has exactly one caller,
the level-clear FX in PRG011, and that block is gated at `PRG011_A9FE` on **the
tile the player is standing on**: it must be in `Map_ForcePoofTiles` (toad house,
spade, hand trap, dancing flower, alt toad house) or pass `CMP Tile_AttrTable+4,Y
/ BGE` for its quadrant. A Hammer Bro rides a plain path tile (`$44/$47/$48/$4A`,
quadrant 1, threshold `$67`), which fails that test — so **beating a Hammer Bro
never marks a tile complete, claims no bit, and stamps no M/L**, wherever the bro
was placed or marched to. Vanilla relies on this: W2 pointer entry 24 is a Hammer
Bro at `(8, 6)`, directly under the oasis that owns column 6's `$01` bit.

(The march does *try* to keep bros off enterable tiles — `PRG011_B415` sets
`Map_March_Count` to `$40` for a 4-tile hop when the 2-tile landing is
enterable-class — but it is best-effort: the +4 landing is never re-validated and
an already-`$40` counter lands regardless. It is not a guarantee, and nothing
here needs it to be.)

Tiles that block the row 8 fallthrough (completion-unsafe at row 7):
- Special: `$50, $E8, $E6, $BD, $E0`
- Fortress: `$67, $EB` (→ `Map_Removable_Tiles` path)
- Page thresholds: page0 ≥ `$03`, page1 ≥ `$67`, page2 ≥ `$BF`, page3 ≥ `$E9`
- Removable: `$51, $52, $54, $67, $EB, $E4, $56, $9D`

**Randomizer constraints:** one source of truth, `WorldState::row78_barred`
(`overworld/build/state.rs`), read by `legal_blanks`, `lock_candidates` and the
hammer-bro fill. It bars the partner cell of all **three** things that claim
the shared bit:

- placed content — a Level / Fortress / BonusGame / ToadHouse slot;
- a lock, which is a `Map_Removable_Tiles` entry and so is redrawn from the bit
  on every map reload;
- **map terrain the engine reads as completable** — scenery, not a pointer
  entry, which is how it went missed. W2's oasis (`TILE_POOL`, `$BF`) at
  `(7, 6)` is the live case: it survives pickup and lands exactly on the page-2
  `Tile_Attributes_TS0` threshold, so before 2026-09-01 seeds put a level or a
  fortress at `(8, 6)` that could never show beaten, and a lock there would
  have grown back on reload.

`row78_completion_bit_is_never_double_claimed` (`overworld/writer/tests.rs`)
asserts it on the *written* ROM, where terrain, content and locks are finally
the same kind of thing — the view the engine has. The check needs both rows
completion-unsafe: a Hammer Bro rides a plain path tile the pass never touches,
and W6's `$EA` scenery band occupies both rows with no entry on either.

**Vanilla FX positions:** Bridges ($56), water gaps ($9D), and sky gaps ($E4) should only
appear at the 13 vanilla FX positions. Locks ($54) can be placed on any path tile.

**W1 fortress secret exit:** The W1 fortress can be completed via a secret exit that does
NOT trigger the Boom-Boom FX (no crystal ball). Its lock must not block progression —
the airship should be reachable even if the W1 fortress lock stays closed.

### W3 Drawbridges

World 3 has 4 drawbridge tiles on its overworld map that toggle between passable and
blocked every time the player completes a regular level. Two are horizontal (`$B2`) and
two are vertical (`$B1`). The toggle means only one set is passable at a time, which
creates unpredictable routing for randomizer play.

**Toggle mechanism (PRG010):**

After completing a level, the post-level handler checks:
```
IF Map_NoLoseTurn == 0 AND World_Num == 2 THEN
    World3_Bridge = World3_Bridge XOR 0x01
```

| File Offset | Bytes | Instruction | Description |
|------------|-------|-------------|-------------|
| 0x14A5E | AD 6E 79 | LDA Map_NoLoseTurn | Check if turn consumed |
| 0x14A61 | D0 26 | BNE skip | Skip if no-lose turn (Toad House, pipe) |
| 0x14A64 | AD 27 07 | LDA World_Num | Check world |
| 0x14A67 | C9 02 | CMP #$02 | World 3? |
| 0x14A69 | D0 08 | BNE skip | Skip if not W3 |
| 0x14A6B | AD BB 07 | LDA World3_Bridge | Load bridge state |
| 0x14A6E | 49 01 | EOR #$01 | Flip bit 0 |
| 0x14A70 | 8D BB 07 | STA World3_Bridge | Store back |

RAM `$07BB` (`World3_Bridge`): 0 = horizontal bridges passable, 1 = vertical bridges passable.

**Drawbridge map tile positions:**

| ROM Offset | Tile | Type | Screen | Row | Col |
|-----------|------|------|--------|-----|-----|
| 0x18777 | $B2 | Horizontal | 0 | 0 | 11 |
| 0x18779 | $B2 | Horizontal | 0 | 0 | 13 |
| 0x1880C | $B1 | Vertical | 0 | 1 | 16 |
| 0x188F3 | $B1 | Vertical | 1 | 6 | 39 |

**Passability check (PRG010, 0x15346):** Uses two lookup tables per direction:
- `Map_DrawBridgeCheck` = [B2, B2, B1, B1] (tile to check, per direction R/L/D/U)
- `Map_DrawBridgeCheckV` = [00, 00, 01, 01] (required World3_Bridge value)

**QoL fix:** Replace all 4 drawbridge tiles with regular bridge tile $B3 (always passable,
has bridge graphic) and NOP the toggle code at 0x14A6B (8 bytes → EA×8). Using $B3 instead
of plain path tiles ($45/$46) preserves the visual bridge appearance on the map.

### Breakable Rocks (Hammer Item)

Breakable rocks ($51 horizontal, $52 vertical) can be destroyed by the Hammer inventory
item. This uses a separate system from the FX locks — handled by `Inv_UseItem_Hammer`
in PRG026 (0x34010 bank).

**Mechanism:**
1. Hammer use checks 4 adjacent tiles for $51 or $52
2. Replaces rock with path tile ($51→$45, $52→$46) via `RockBreak_Replace` table
3. Sets `Map_Completions` bit via `Map_SetCompletion_By_Poof` for persistence
4. On map reload, `Map_Removable_Tiles[0..1]` handles rock→path restoration

**Key data tables:**

| Data | ROM Offset | Contents |
|------|-----------|----------|
| Map_Removable_Tiles | 0x18447 | 51 52 54 67 EB E4 56 9D (8 entries) |
| Map_RemoveTo_Tiles | 0x1844F | 45 46 46 60 E3 DA 45 B3 (8 entries) |
| RockBreak_Replace | 0x346C1 | 45 46 (replacement path tiles) |
| RockBreak_TileFix | 0x346C3 | FE FE E1 FE FE C0 E1 C0 (VRAM CHR patterns) |

**All breakable rocks in the ROM (9 total):**

| World | ROM Offset | Tile | Screen | Row | Col | Grid Col |
|-------|-----------|------|--------|-----|-----|----------|
| W2 | 0x186B8 | $51 | 0 | 6 | 13 | 13 |
| W2 | 0x186E0 | $51 | 1 | 0 | 5 | 21 |
| W3 | 0x187DB | $51 | 0 | 6 | 15 | 15 |
| W3 | 0x187F1 | $51 | 0 | 8 | 5 | 5 |
| W3 | 0x187F3 | $51 | 0 | 8 | 7 | 7 |
| W4 | 0x189E3 | $52 | 1 | 3 | 6 | 22 |
| W4 | 0x18A16 | $51 | 1 | 6 | 9 | 25 |
| W6 | 0x18B8C | $51 | 0 | 2 | 13 | 13 |
| W6 | 0x18C58 | $51 | 1 | 6 | 9 | 25 |

Unbreakable rocks ($53) are decorative barriers — the hammer cannot break them.

**QoL fix (W2 secret rock only):** Replace the rock at 0x186E0 ($51→$45) to open the
secret path on W2 screen 1 without requiring a hammer item.

### World Progression

World advancement is sequential via `INC World_Num` at file offset **0x3D0A1** (PRG030, CPU $9091).

Original bytes: `EE 27 07 4C A0 84` (INC $0727; JMP $84A0)

The code runs after the king's room cinematic (wand return) when a world boss is defeated. There is no "next world" lookup table in the original ROM — progression is always +1.

**Free space for patches:** PRG030 has unused space at **0x3DF20–0x3DF4F** (CPU $9F10–$9F3F), 48 bytes of $FF. The Big ? Block obj_ptr save trampoline uses 0x3DF20–0x3DF33 (20 bytes).

**Free space (PRG031):** **0x3FFF0–0x40009** (CPU $FFE0–$FFF9), 26 bytes. Originally 3 unused `$FF` bytes + "SUPER MARIO 3" ASCII string + dead padding before the interrupt vectors at $FFFA. Not referenced by any code. The card speed clear trampoline uses all 26 bytes (0x3FFF0–0x40009).

World BGM table (PRG030): file offset **0x3C424**, 9 bytes (worlds 1-8 + warp whistle): `01 02 03 04 05 06 07 08 0B`

#### Autoscroll / Pointer Table Resort Ordering

The autoscroll patch writes airship pointer table redirects (ByRowType, ObjSets,
LevelLayouts) to **hardcoded vanilla offsets** for each world's airship entry. The
overworld builder's `resort_pointer_table()` rearranges pointer table entries by sort
key `(screen, row_nib, col)`, which can displace airship entries from their vanilla
indices.

**Critical ordering requirement:** The autoscroll patch must run **before** the
overworld builder. If it runs after, the resort may have moved airship entries to
different indices, and the autoscroll patch overwrites the wrong entries — corrupting
non-airship levels and leaving actual airship entries unpatched. This causes crashes
(reset to title screen) after beating airships.

Running autoscroll first writes to the correct vanilla offsets, then the resort
correctly re-sorts everything (including the patched airship entries) into sort order.

#### World Order Debug Flag Fix

The world-init routine at ROM **0x30CC0** (PRG024) initializes both `World_Num` ($0727)
and `Debug_Flag` ($0160) from the same `LDA #$00` operand at **0x30CC3**:

```
0x30CC0:  A9 00        LDA #$00
0x30CC2:  --           (operand byte at 0x30CC3)
0x30CC4:  8D 27 07     STA $0727    ; World_Num
0x30CC7:  8D 60 01     STA $0160    ; Debug_Flag
```

When world order randomization patches the `LDA #$00` operand to the starting world
number (e.g., `LDA #$05`), the same value leaks into `Debug_Flag`. A non-zero debug
flag enables debug mode, which breaks normal gameplay.

**Fix:** NOP out the `STA $0160` instruction (3 bytes at **0x30CC7** replaced with
`EA EA EA`). The reset handler already clears $0160 to zero on power-on, so skipping
this redundant write is safe.

**Note:** An earlier approach used a JMP-to-free-space trampoline to split the two
STA instructions with separate LDA operands. This caused a 2-player switching bug
and was abandoned in favor of the simpler NOP approach.

## The Princess's Speech (PRG024)

`EndText` (CPU `$BAC9`, file 0x31AD9) is the princess's "...Just kidding!"
speech: 90 bytes in the king's-letter font (`encode_char` in
`king_quotes.rs`), then a `$00` at 0x31B33. `EndText_DoPrincessText` draws one
byte per tick from VRAM `$2969` and wraps after screen column 23, so the box
is **6 rows of exactly 15 characters**; it stops after the sixth row, not at
the `$00`. Short lines are padded with `$FE`. The randomizer replaces it on
every seed (`write_princess_thanks`).

## Ending Credits Montage (PRG024/PRG025)

After Bowser, `Ending_Credits` (PRG024, CPU $BB8B) raises a curtain and plays a
montage that shows one hand-drawn scene per world. `Ending2_DoEndPic` loops the
counter `Ending2_CurWorld` from 0 to 7; for each world it fades a picture in,
holds, fades out, then advances. The pictures are **fixed vignettes** drawn in a
dedicated ending tileset (grassland / desert / water / pipe / ice / cloud /
giant / dark-castle) — they are *not* renderings of the overworld map grid.

Every per-world asset is a parallel 8-entry table indexed by `Ending2_CurWorld`,
so showing the worlds in a different order is a pure permutation of these tables
(`new[position] = old[world_shown_there]`). No code changes are required.

| Table | File offset | Stride | Label |
|-------|-------------|--------|-------|
| Series-queue start cmd | 0x31E39 | 1 B | `PRG024_BE29` (start of the $2A–$4C graphics-load command range) |
| Series-queue end cmd   | 0x31E41 | 1 B | `PRG024_BE31` (end of that range) |
| CHR pattern bank 2     | 0x31F6E | 1 B | `Ending2_EndPicPatTable2` |
| CHR pattern bank 3     | 0x31F76 | 1 B | `Ending2_EndPicPatTable3` |
| CHR pattern bank 4     | 0x31F7E | 1 B | `Ending2_EndPicPatTable4` |
| CHR pattern bank 5     | 0x31F86 | 1 B | `Ending2_EndPicPatTable5` |
| Sprite list ptr hi     | 0x31F8E | 1 B | `Ending2_EndPicSpriteListH` |
| Sprite list ptr lo     | 0x31F96 | 1 B | `Ending2_EndPicSpriteListL` |
| Sprite list length     | 0x31F9E | 1 B | `Ending2_EndPicSpriteListLen` |
| Picture buffer ptr hi  | 0x32126 | 1 B | `EndPicByWorld_H` → `EndPic_World1..8` |
| Picture buffer ptr lo  | 0x3212E | 1 B | `EndPicByWorld_L` |
| Picture VRAM start hi   | 0x325DA | 1 B | `EndPic_VRAMStart_H` |
| Picture VRAM start lo   | 0x325E2 | 1 B | `EndPic_VRAMStart_L` |
| Palette pointer table   | 0x32684 | 2 B | `Video_Upd_Table2` cmds $4D–$54 (`EndSeq_World1Pal..World8Pal`) |

- **Picture buffers** (`EndPic_World1..8`, from 0x32136): each decompresses to
  0xC1 bytes into `Ending_CmdBuffer`. Compression: a byte with bit 7 set emits
  `(byte & 0x7F)` **twice**; otherwise it emits once. The scene is a bordered
  frame — top row `70 71…72`, interior rows delimited by `73 73`, bottom row
  `74 71…75`.
- **Palette** is fired as `Graphics_Queue = Ending2_CurWorld + $4D`, so command
  `$4D + position` indexes entry `position` of the palette pointer table above.
- **"WORLD n" caption:** the number/name label ("WORLD 1 / GRASS LAND", etc.) is
  **not** a permuted pointer — it's a background tile stream inside each scene's
  `$2A..$4C` graphics-load command data, drawn *outside* the mini-map frame. The
  digit is a single glyph, `tile = $76 + n` (`$77` = "1" … `$7E` = "8"), found
  right after the `"WORLD "` prefix (`DE F4 EF F1 E3 5C`). Because it's baked
  into the (permuted-by-index but not rewritten) command data, reordering the
  montage alone leaves each scene showing its *original* number; the digit must
  be rewritten to the montage position separately. Per-world caption digit file
  offsets: W1 `0x32D9B`, W2 `0x32E00`, W3 `0x32E5E`, W4 `0x32EAC`,
  W5 `0x32EDE` **and** `0x32F18` (its scene streams the caption twice),
  W6 `0x32F39`, W7 `0x32FE1`, W8 `0x3305F`.
- **Finale:** world 7 (Dark Land) is always shown last; the "THE END" sprite
  card and P-Wing-for-everybody reset follow.

`src/randomize/cosmetic/credits.rs` reorders this montage to follow the World Order
progression (permuting the tables above), redraws each mini-map from the
randomized overworld grid, **and** rewrites each scene's "WORLD n" caption digit
to its montage position (so the first-shown world reads "WORLD 1"). It only
rewrites data, never code.

### Mini-map picture format & rendering

Each `EndPic_WorldN` buffer (from 0x32136, packed back-to-back) decompresses to
0xC1 bytes = a 16×12 tile frame (14×10 interior). Compression: a byte with bit 7
set emits `(byte & 0x7F)` **twice**, else once — so every tile ID is < 0x80.
Frame borders: `70 71…72` (top), `73 73` row edges, `74 71…75` (bottom).

Rendering a mini-map (see `tools/credits_render.py`) requires four inputs:
- **BG CHR:** tiles $00-$3F ← CHR page $7c, $40-$7F ← $7d, $80-$BF ← $76,
  $C0-$FF ← $77 (`Ending_Credits` sets `PatTable_BankSel`/`+1` = $7c/$76). CHR
  file base 0x40010 + page*0x400.
- **Nametable:** the buffer is written 16 wide at `EndPic_VRAMStart` (+0x20 per
  row, 12 rows) into NT2 ($2800); the per-world series graphics commands
  (`Video_Upd_Table2` $2A..$4C, ranges in `PRG024_BE29/BE31`) add nametable +
  **attribute** ($2BC0) data. Command format: `[addr_hi addr_lo][cmd][data…]`,
  `cmd` bit7 = vertical (+32) stride, bit6 = RLE (one repeated byte), bits0-5 =
  count; a `$00` byte terminates.
- **Attributes:** $2BC0 region, 1 byte per 4×4-tile block (2 bits per 16×16 quad).
- **Palette:** `EndSeq_WorldNPal` (32 bytes → $3F00), pointer table at 0x32684.

**The mini-map is a ~1:1 grid of one map screen.** Like the vanilla vignettes
(which each show a single 16-column screen of their world), `render_world_maps`
picks one screen at random per world and draws it 1:1: the playable overworld is
14 columns wide (columns 0 and `cols-1` are the `$02` border) and the mini-map
interior is also 14 wide, and vertical-path columns line up exactly. Each
overworld metatile maps to one mini-tile via a lookup (`credits::MINI_TILE_LUT`,
tallied from the vanilla maps at their 1:1-aligned cells); the chosen screen's
inner 14 columns fill the interior, the 9 map rows fill the 10 interior rows
(bottom repeated), and the shared frame border is kept. The eight regenerated
pictures are then **repacked** contiguously into their shared buffer region
(0x32136 .. 0x325DA, 1188 B; ~1150 B used) and `EndPicByWorld_H/L` repointed —
so buffers can grow/shrink as long as the total fits. Attributes, palette,
sprites, and CHR banks are untouched. `render_world_maps` runs **before** the
credits reorder (which permutes those same pointers).

### Per-World Specific Offsets

| File Offset | Size | Description |
|------------|------|-------------|
| 0x16190 | 72 bytes (9×8) | Map-object reward item table (Global Item IDs) |
| 0x1625B | varies | Map horizontal spawn positions |

**Map-object reward table (`0x16190`)** is a flat block laid out **parallel to the
map-object slot tables**: 9 bytes per world, indexed by the same slot index as
`Map_List_Object_IDs`. `reward[world*9 + slot]` is the Global Item ID awarded for
clearing the encounter at that slot. Non-encounter slots (Mario marker slot 0,
canoe, W8 army) hold `0x00`. Every Hammer-Bro slot (obj id `0x03–0x06`) and both
W7 piranha slots (obj id `0x07`) carry a nonzero reward. **The reward is keyed to
`(world, slot)`, not to the level/`obj_ptr` under the sprite** — so relocating a
map-object sprite to a different `(world, slot)` requires copying its reward byte
to the destination slot, or the moved encounter takes the destination slot's
vanilla reward. Vanilla HB rewards: W1 Leaf; W2 Star/Tanooki/Hammer; W3
Tanooki/Leaf; W4 Mushroom/Leaf/FireFlower; W5 FireFlower/Star/Leaf; W6
Tanooki/Mushroom/Leaf.

---

## Rewards & Mini-Games

| File Offset | Size | Description |
|------------|------|-------------|
| 0x360DE | 7 bytes | Princess reward items (one per world, uses Global Item IDs) |
| 0x2D721–0x2D732 | 18 bytes | N-Spade card deck layout |
| 0x3B14B | ~48 bytes | Mushroom house chest contents (3-byte groups) |
| 0x2D1AD–0x2D1B0 | 4 bytes | Roulette 1-up match counts |

### N-Spade Card Values

| Value | Card |
|-------|------|
| 0x00 | Mushroom |
| 0x01 | Flower |
| 0x02 | Star |
| 0x03 | 1-Up |
| 0x04 | 10 Coins |
| 0x05 | 20 Coins |

### The 2-Player Vs Challenge — 339 bytes RECLAIMED in PRG030

**Retired 2026-09-27 by `randomize/qol/two_player_vs.rs`, unconditionally on every
seed.** Both runs below are free. The Shell Suit's `FS_SHELL_TEST` took the
first 72 bytes of the 301 (2026-11-24); the rest, from `$9394`, and the 38 are
**unclaimed** — the next feature that needs them adds its own `FS_*` row, exactly the way `FS_FORTRESS_FX` works,
because neither run is `$FF` and `--free-space` cannot see either of them. Check
`FREE_SPACE_ALLOCATIONS` alongside the scan, never instead of it.

| run | file | bytes | unreferenced because |
|---|---|---|---|
| `$88F4..$8919` | 0x3C904 | 38 | `LDA Map_Enter2PFlag` at `$88F0` became `LDA #$00`, so the `BEQ` past it is always taken |
| `$934C..$9478` | 0x3D35C | **301** | `JMP Do_2PVsChallenge` at `$8AE4` became three `NOP`s, removing the block's only reference |

29 further bytes are dead in PRG010 (`$CE8A..$CEA6` — the compares and the
flag store the new jump skips). The Shell Suit's map-move accent
(`FS_SHELL_MAP_MOVE`) takes the first 16; it sits right beside the site it
serves at `$CE57`.

**Why it was retired rather than fixed.** Its trigger compares three coordinate
bytes and nothing else, which is unsound once the two players can be in
different worlds (see `player_worlds`), and the collision path reaches `$CEA7`
— "begin enter level" — **without running the tile-enterability test at all**,
because the thing it is about to enter is the Vs battlefield rather than the
tile's level. That made standing on your partner turn an otherwise-dead tile
enterable. The removal sends the A-press to `PRG010_CEBF` instead, which is the
path that already ran whenever the players were not stacked, so a beaten tile
now correctly does nothing.

The survey that established all of this follows, and remains the record of what
was checked.

The Vs Challenge is the minigame two players get when one presses A while
standing on the other's map tile. It is spread over four banks, but only the
PRG030 part is worth anything:

| Bank | What | Value |
|---|---|---|
| **PRG030** | `$88F4..$8919` (38 bytes, the setup between the flag test and `PRG030_891A`) and `Do_2PVsChallenge` at **`$934C..$9478`, file 0x3D35C..0x3D489 (301 bytes)** | **high** — the scarcest bank |
| PRG009 | `Vs_2PVsPauseHandler`, `Vs_2PVsInit`, `Vs_2PVsRun` — the minigame itself | low (167 free already) |
| PRG014 | `Vs_Battlefields` table + `PRG/levels/2PVs.asm` battlefield data | low |
| PRG027 | `PalSet_2PVs` (palette set 18) | low (657 free already) |

**It was cleanly detachable**, which is what made the removal safe:

- `Do_2PVsChallenge` has **exactly one reference in the ROM** — `JMP
  Do_2PVsChallenge` at `$8AE4` (file 0x3CAF4, bytes `4C 4C 93`), reached only
  when `Level_Tileset == 18`.
- Every internal label of the 301-byte block (`PRG030_939A`, `_93B1`, `_93E7`,
  `_93F1`, `_93F4`, `_946C`) is referenced **only from inside it** — checked
  across the whole disassembly. Its one outward branch is the closing
  `JMP PRG030_8FB2`.
- `Map_Enter2PFlag` (**zero page `$1D`**) is the trigger and has **exactly two
  references ROM-wide**: set to `#$12` at the collision test in PRG010
  (`prg010.asm` ~2748), read at `$88F0` (file 0x3C900, `A5 1D / F0 26`).

**How it was disabled.** Three splices, eight bytes: `LDA Player_Lives,Y` at
`$CE87` became `JMP PRG010_CEBF`; `LDA Map_Enter2PFlag` at `$88F0` became
`LDA #$00`; `JMP Do_2PVsChallenge` at `$8AE4` became three `NOP`s. Only the
first is needed to change behaviour — the other two are what make the freed runs
unreferenced by construction rather than by argument.

**One trap worth keeping.** Neutralising only the flag read would not have
worked: the collision site sets the flag and then falls through to
`Map_Operation = $10`, so the game would have begun a level entry with no level
behind it. The disable has to be upstream, at the collision test.

---

## Sprite Data

| File Offset | Size | Description |
|------------|------|-------------|
| 0x1E010–0x1E3FF | ~1 KB | Background level sprites |
| 0x3AC10–0x3AC60 | ~80 bytes | Mario/Luigi sprite pointer table |
| 0x3AC61–0x3AE46 | ~485 bytes | Mario/Luigi sprite raw data |
| 0x3AE47–0x3AE97 | ~80 bytes | Mario/Luigi sprite tile set |

### Player Sprite Composition (PRG029, `Player_Draw`)

The player is drawn as **six 8×16 sprites** in a 3-column × 2-row block: three
"upper half" sprites at the player's Y, three "lower half" sprites 16 px below,
columns 8 px apart. Everything needed to reproduce a frame outside the emulator
lives in three PRG029 tables (PRG029 = file `0x3A010–0x3C00F`, mapped at `$C000`,
so file offset = `0x3A010 + (addr - 0xC000)`):

| Table | Address | File | Size | Contents |
|-------|---------|------|------|----------|
| `SPPF_Offsets` | `$CC00` | 0x3AC00 | 81 B | One byte per `Player_Frame` ($00–$50); `byte * 2` indexes from `SPPF_Table - 4` |
| `SPPF_Table` | `$CC51` | 0x3AC51 | 81 × 6 B | Six sprite patterns per frame: upper row (left, middle, right) then lower row |
| `Player_FramePageOff` | `$CE37` | 0x3AE37 | 81 B | CHR page offset (0–3) added to the power-up root page for that frame |
| `Player_PUpRootPage` | `$CE98` | 0x3AE98 | 7 B | Root 1KB CHR page per suit: Small `$50`, Big `$54`, Fire `$54`, Raccoon `$00`, Frog `$50`, Tanooki `$40`, Hammer `$44` |

`Player_Draw` loads `Player_PUpRootPage[Player_Suit] + Player_FramePageOff[Player_Frame]`
into `PatTable_BankSel+2`, so a frame's tiles all come from **one 1KB CHR page**
(64 tiles) mapped at `$1000`. Sprites are 8×16, so a pattern byte's bit 0 selects
the pattern table and the actual tile pair is `(pattern & $FE, +1)` within that
page. Pattern **`$F1` is the magic "don't display this sprite" flag**.

Mirroring: if the two lower-row patterns are equal, the frame is a symmetric
pose — the left column draws unflipped and the middle column draws horizontally
flipped (rather than the right column being used). Frame constants are in the
Southbird disassembly (`PF_*`); `PF_WALKBIG_BASE` = `$0C` is both the first walk
frame and the standing pose for big/fire/hammer.

`tools/gen_visual_previews.py` implements exactly this to render the standing
player out of a (possibly re-skinned) ROM.

### Enemy Sprite CHR Bank Switching (PatTable_BankSel)

SMB3 uses a 6-byte RAM array at **$0719–$071E** (`PatTable_BankSel`) to control
which 1KB CHR ROM pages are mapped into the NES PPU's pattern tables via MMC3:

| Index | PPU Address | Size | MMC3 Reg | Purpose |
|-------|------------|------|----------|---------|
| +0 | $0000–$07FF | 2KB | R0 | BG tiles first half |
| +1 | $0800–$0FFF | 2KB | R1 | BG tiles second half |
| +2 | $1000–$13FF | 1KB | R2 | Player sprites (base) |
| +3 | $1400–$17FF | 1KB | R3 | Player sprites (anim) |
| +4 | $1800–$1BFF | 1KB | R4 | Enemy sprite bank A |
| +5 | $1C00–$1FFF | 1KB | R5 | Enemy sprite bank B |

Each enemy has a `PatTableSel` entry in its object group's dispatch table
(PRG000–PRG005). The encoding:
- `$00` (OPTS_NOCHANGE): no bank switch, uses whatever is loaded
- `$01–$7F` (bit 7 clear): load value into `PatTable_BankSel+4` (slot +4)
- `$80–$FF` (bit 7 set): load `value & $7F` into `PatTable_BankSel+5` (slot +5)

**Conflict rule:** Only one CHR page can be active per slot at a time. If two
on-screen enemies both write to the same slot with different pages, the last
one rendered wins and the other draws garbled sprites.

**Reading sprite CHR by eye:** sprites are drawn in 8x16 mode, so the art is
stored as (even tile = top half, odd tile = bottom half). Dumped as a flat
16-wide tile grid — what a naive CHR viewer shows — every sprite's two halves
sit *side by side* and nothing is recognizable; it looks like the page holds
noise. Lay the page out as 8x16 pairs instead and it reads normally. The pair
count per row is a free parameter: a 16x16 enemy needs two adjacent pairs in one
row, but taller art only lines up at the stride its own frames were stored at,
so that stride has to be nudged per page. `web/chr-picker.html` does both.

Large bosses (Bowser, the Koopalings) are *not* rectangles in CHR at any
stride — their metasprites are assembled tile-by-tile by their draw routines,
so reproducing one outside the game means reading that routine's sprite list.

#### CHR Pages for Randomizable Enemies

| Enemy ID | Name | CHR Page | Slot |
|----------|------|----------|------|
| 0x2B | Goomba in Shoe (Kuribo) | $0B | +4 |
| 0x29 | Spike | $0A | +4 |
| 0x2A | Patooie | $0A | +4 |
| 0x2F | Boo (Boo Diddly) | $12 | +4 |
| 0x30 | Hot Foot (shy) | $12 | +4 |
| 0x33 | Nipper | $0A | +4 |
| 0x39 | NipperHopping | $0A | +4 |
| 0x3F | Dry Bones | $13 | +5 |
| 0x40 | Buster Beetle | $0A | +4 |
| 0x45 | Hot Foot | $12 | +4 |
| 0x55 | Bob-omb | $0B | +4 |
| 0x61 | Blooper w/ Kids | $1A | +4 |
| 0x62 | Blooper | $1A | +4 |
| 0x63 | Big Bertha | $1A | +4 |
| 0x64 | CheepCheep Hopper | $4F | +5 |
| 0x6A | Blooper Child Shoot | $1A | +4 |
| 0x6B | Piledriver | $4F | +5 |
| 0x6C | Green Troopa | $4F | +5 |
| 0x6D | Red Troopa | $4F | +5 |
| 0x6E | Paratroopa Green Hop | $4F | +5 |
| 0x6F | Flying Red Paratroopa | $4F | +5 |
| 0x70 | Buzzy Beetle | $0B | +4 |
| 0x71 | Spiny | $0B | +4 |
| 0x72 | Goomba | $4F | +5 |
| 0x73 | Para-Goomba | $4F | +5 |
| 0x74 | Para-Goomba w/ Micros | $4F | +5 |
| 0x77 | Green Cheep | — | NOCHANGE |
| 0x7A | Big Green Troopa | $3D | +4 |
| 0x7B | Big Red Troopa | $3D | +4 |
| 0x7C | Big Goomba | $3D | +4 |
| 0x7D | Big Green Piranha | $3D | +4 |
| 0x7E | Big Green Hopper | $3D | +4 |
| 0x7F | Big Red Piranha | $3D | +4 |
| 0x80 | Flying Green Paratroopa | $4F | +5 |
| 0x81 | Hammer Bro | $4E | +4 |
| 0x82 | Boomerang Bro | $4E | +4 |
| 0x83 | Lakitu | $0B | +4 |
| 0x86 | Heavy Bro | $4E | +4 |
| 0x87 | Fire Bro | $4E | +4 |
| 0x88 | Orange Cheep | $4F | +5 |
| 0x8A | Thwomp | $12 | +4 |
| 0x8B | Thwomp Left Slide | $12 | +4 |
| 0x8C | Thwomp Right Slide | $12 | +4 |
| 0x8D | Thwomp Up/Down | $12 | +4 |
| 0x8E | Thwomp Diagonal UL | $12 | +4 |
| 0x8F | Thwomp Diagonal DL | $12 | +4 |
| 0xA0–0xA7 | Piranha variants | $4F | +5 |

#### CHR Pages for Non-Swappable Objects (used by two-pass pre-scan)

| Object ID | Name | CHR Page | Slot |
|-----------|------|----------|------|
| 0x18 | Bowser | $3A | +4 |
| 0x24 | Platform Drop | $0E | +4 |
| 0x26–0x28 | Tilt/Seesaw/Circle Platform | $0E | +4 |
| 0x2C | Cloud Platform | $0E | +4 |
| 0x31–0x32 | Stretch Boo variants | $12 | +4 |
| 0x36–0x38 | Scale/Waterfall Platforms | $0E | +4 |
| 0x3C | Circle Platform | $0E | +4 |
| 0x44 | Platform URLL | $0E | +4 |
| 0x4A | Boom-Boom | $13 | +4 |
| 0x4B–0x4C | Boom-Boom Fly/Split | $33 | +5 |
| 0x51 | Rotodisc CW | $12 | +4 |
| 0x53 | Podoboo | $12 | +4 |
| 0x54 | Missile Bill | $0E | +4 |
| 0x58 | Fire Chomp | $0E | +4 |
| 0x5A–0x5B | Rotodisc CCW/CW2 | $12 | +4 |
| 0x5E–0x60 | Rotodisc Fast/1.5 | $12 | +4 |
| 0x90–0x93 | Moving Platforms | $4F | +5 |
| 0x94–0x9A | Big ? Blocks | $4C | +4 |
| 0x9D | Fire Jet Upward | $37 | +5 |
| 0x9E | Podoboo Fire Jet 2 | $12 | +4 |
| 0xA8 | Muncher | $5A | +4 |
| 0xAC | Fire Jet Left | $37 | +5 |
| 0xB1 | Fire Jet Right | $37 | +5 |
| 0xB2 | Fire Jet Upside-down (Down) | $37 | +5 |

#### PatTableSel ROM Table Locations

Each object group's PatTableSel table is at offset +0x144 within its PRG bank:

| Group | PRG Bank | File Offset | Object ID Range |
|-------|----------|-------------|-----------------|
| 1 | PRG001 | 0x02154 | 0x00–0x23 |
| 2 | PRG002 | 0x04154 | 0x24–0x47 |
| 3 | PRG003 | 0x06154 | 0x48–0x6B |
| 4 | PRG004 | 0x08154 | 0x6C–0x8F |
| 5 | PRG005 | 0x0A154 | 0x90–0xB3 |

Raw byte encoding: `$00` = NOCHANGE, `$01–$7F` = page for slot +4, `$80–$FF` = `(val & $7F)` for slot +5.

Raw byte encoding: each byte is read by the object init routine. `$00` means
no bank switch (the object uses whatever CHR page is already loaded). For
non-zero values, bit 7 selects which CHR slot to load: clear = slot +4,
set = slot +5 (with the page number in bits 6–0).

Source: ROM PatTableSel tables, verified against Southbird disassembly.

#### Complete PatTableSel Dump (All 180 Object IDs)

Verified byte-for-byte against ROM at the five table offsets above. 36 entries
per group, one byte per object ID. This is the authoritative reference — the
partial tables in the sections above are subsets of this data.

**Group 1 — PRG001 (0x02154): IDs 0x00–0x23**

| ID | Raw | Page | Slot | Name |
|----|-----|------|------|------|
| 0x00 | $00 | — | NOCHANGE | ObjectEntry |
| 0x01 | $48 | $48 | +4 | MicroGoomba |
| 0x02 | $4C | $4C | +4 | QuestionBlock |
| 0x03 | $48 | $48 | +4 | Poof |
| 0x04 | $48 | $48 | +4 | DVPlatform |
| 0x05 | $48 | $48 | +4 | DVPlatform2 |
| 0x06 | $00 | — | NOCHANGE | ObjectEntry06 |
| 0x07 | $00 | — | NOCHANGE | ObjectEntry07 |
| 0x08 | $93 | $13 | +5 | FireChomp Flame |
| 0x09 | $B7 | $37 | +5 | FireChomp Flame2 |
| 0x0A | $48 | $48 | +4 | MicroGoomba (alt) |
| 0x0B | $00 | — | NOCHANGE | IceBlock |
| 0x0C | $00 | — | NOCHANGE | FireChomp Fire |
| 0x0D | $00 | — | NOCHANGE | ChainChompFree |
| 0x0E | $00 | — | NOCHANGE | Koopaling |
| 0x0F | $00 | — | NOCHANGE | EndLevelCard (unused) |
| 0x10 | $00 | — | NOCHANGE | Podoboo Ceiling |
| 0x11 | $00 | — | NOCHANGE | WoodenPlat FLR |
| 0x12 | $00 | — | NOCHANGE | WoodenPlat FR |
| 0x13 | $00 | — | NOCHANGE | PSwitchDoor |
| 0x14 | $00 | — | NOCHANGE | GoldenCoin |
| 0x15 | $00 | — | NOCHANGE | MovingCoin |
| 0x16 | $48 | $48 | +4 | Poof (alt) |
| 0x17 | $1A | $1A | +4 | Airship Propeller |
| 0x18 | $3A | $3A | +4 | Bowser |
| 0x19 | $00 | — | NOCHANGE | Bowser Fire |
| 0x1A | $00 | — | NOCHANGE | RecBrickFloor |
| 0x1B | $00 | — | NOCHANGE | TreasureBox |
| 0x1C | $00 | — | NOCHANGE | DonutLift |
| 0x1D | $48 | $48 | +4 | DVPlatform (alt) |
| 0x1E | $00 | — | NOCHANGE | DVPlatform Drop |
| 0x1F | $00 | — | NOCHANGE | DVPlatform3 |
| 0x20 | $0A | $0A | +4 | DVPlatform Drop3 |
| 0x21 | $00 | — | NOCHANGE | DVBigPlatform |
| 0x22 | $00 | — | NOCHANGE | BoltPlatform |
| 0x23 | $00 | — | NOCHANGE | AirLift |

**Group 2 — PRG002 (0x04154): IDs 0x24–0x47**

| ID | Raw | Page | Slot | Name |
|----|-----|------|------|------|
| 0x24 | $0E | $0E | +4 | PlatformDrop |
| 0x25 | $00 | — | NOCHANGE | PipeWayController |
| 0x26 | $0E | $0E | +4 | TiltPlatform |
| 0x27 | $0E | $0E | +4 | Seesaw |
| 0x28 | $0E | $0E | +4 | PlatformClockwise |
| 0x29 | $0A | $0A | +4 | Spike |
| 0x2A | $0A | $0A | +4 | Patooie |
| 0x2B | $0B | $0B | +4 | Goomba in Shoe |
| 0x2C | $0E | $0E | +4 | ChainChomp |
| 0x2D | $1A | $1A | +4 | BigBertha |
| 0x2E | $93 | $13 | +5 | WoodBlock |
| 0x2F | $12 | $12 | +4 | Boo |
| 0x30 | $12 | $12 | +4 | HotFoot (shy) |
| 0x31 | $12 | $12 | +4 | Stretch Boo |
| 0x32 | $12 | $12 | +4 | Stretch Boo Diagonal |
| 0x33 | $0A | $0A | +4 | Nipper |
| 0x34 | $05 | $05 | +4 | Boss Fireball |
| 0x35 | $05 | $05 | +4 | Boss Fireball2 |
| 0x36 | $0E | $0E | +4 | ScalePlatform |
| 0x37 | $0E | $0E | +4 | PlatformWFalls |
| 0x38 | $0E | $0E | +4 | PlatformWFalls2 |
| 0x39 | $0A | $0A | +4 | NipperHopping |
| 0x3A | $93 | $13 | +5 | RocketSled |
| 0x3B | $CF | $4F | +5 | FireJet Left |
| 0x3C | $0E | $0E | +4 | PlatformCircle |
| 0x3D | $0A | $0A | +4 | NipperFireBreather |
| 0x3E | $1A | $1A | +4 | PlatformULDR |
| 0x3F | $93 | $13 | +5 | Dry Bones |
| 0x40 | $0A | $0A | +4 | Buster Beetle |
| 0x41 | $00 | — | NOCHANGE | EndLevelCard |
| 0x42 | $CF | $4F | +5 | ObjectEntry42 |
| 0x43 | $CF | $4F | +5 | ObjectEntry43 |
| 0x44 | $0E | $0E | +4 | PlatformURLL |
| 0x45 | $12 | $12 | +4 | HotFoot |
| 0x46 | $0A | $0A | +4 | PiranhaSpikeBall |
| 0x47 | $00 | — | NOCHANGE | WaterCurrent Down |

**Group 3 — PRG003 (0x06154): IDs 0x48–0x6B**

| ID | Raw | Page | Slot | Name |
|----|-----|------|------|------|
| 0x48 | $1A | $1A | +4 | WaterCurrent Right |
| 0x49 | $36 | $36 | +4 | WaterCurrent Left |
| 0x4A | $13 | $13 | +4 | Boom-Boom |
| 0x4B | $B3 | $33 | +5 | Boom-Boom Fly |
| 0x4C | $B3 | $33 | +5 | Boom-Boom Split |
| 0x4D | $00 | — | NOCHANGE | FakeFloor Drop |
| 0x4E | $00 | — | NOCHANGE | ObjectEntry4E |
| 0x4F | $0A | $0A | +4 | ChainChomp (freed) |
| 0x50 | $36 | $36 | +4 | NipperSpawner |
| 0x51 | $12 | $12 | +4 | Rotodisc CW |
| 0x52 | $05 | $05 | +4 | NipperSunflower |
| 0x53 | $12 | $12 | +4 | Podoboo |
| 0x54 | $0E | $0E | +4 | Missile Bill |
| 0x55 | $0B | $0B | +4 | Bob-omb |
| 0x56 | $5A | $5A | +4 | ToadHouse Host |
| 0x57 | $5A | $5A | +4 | ToadHouse Chest |
| 0x58 | $0E | $0E | +4 | Fire Chomp |
| 0x59 | $0E | $0E | +4 | Wandering Hammer |
| 0x5A | $12 | $12 | +4 | Rotodisc CCW |
| 0x5B | $12 | $12 | +4 | Rotodisc CW2 |
| 0x5C | $CF | $4F | +5 | ObjectEntry5C |
| 0x5D | $00 | — | NOCHANGE | ObjectEntry5D |
| 0x5E | $12 | $12 | +4 | Rotodisc CW Fast |
| 0x5F | $12 | $12 | +4 | Rotodisc CCW Fast |
| 0x60 | $12 | $12 | +4 | Rotodisc CW 1.5 |
| 0x61 | $1A | $1A | +4 | Blooper w/ Kids |
| 0x62 | $1A | $1A | +4 | Blooper |
| 0x63 | $1A | $1A | +4 | Big Bertha |
| 0x64 | $CF | $4F | +5 | CheepCheep Hopper |
| 0x65 | $00 | — | NOCHANGE | WaterCheep |
| 0x66 | $00 | — | NOCHANGE | Jellyfish |
| 0x67 | $9B | $1B | +5 | ObjectEntry67 |
| 0x68 | $0B | $0B | +4 | Lava Flotsam Right |
| 0x69 | $0B | $0B | +4 | Lava Flotsam Left |
| 0x6A | $1A | $1A | +4 | Blooper Child Shoot |
| 0x6B | $CF | $4F | +5 | Piledriver |

**Group 4 — PRG004 (0x08154): IDs 0x6C–0x8F**

| ID | Raw | Page | Slot | Name |
|----|-----|------|------|------|
| 0x6C | $CF | $4F | +5 | Green Troopa |
| 0x6D | $CF | $4F | +5 | Red Troopa |
| 0x6E | $CF | $4F | +5 | Paratroopa Green Hop |
| 0x6F | $CF | $4F | +5 | Flying Red Paratroopa |
| 0x70 | $0B | $0B | +4 | Buzzy Beetle |
| 0x71 | $0B | $0B | +4 | Spiny |
| 0x72 | $CF | $4F | +5 | Goomba |
| 0x73 | $CF | $4F | +5 | Para-Goomba |
| 0x74 | $CF | $4F | +5 | Para-Goomba w/ Micros |
| 0x75 | $00 | — | NOCHANGE | Goomba Redirect |
| 0x76 | $CF | $4F | +5 | ObjectEntry76 |
| 0x77 | $00 | — | NOCHANGE | Green Cheep |
| 0x78 | $CF | $4F | +5 | Bullet Bill |
| 0x79 | $CF | $4F | +5 | Bullet Bill Homing |
| 0x7A | $3D | $3D | +4 | Big Green Troopa |
| 0x7B | $3D | $3D | +4 | Big Red Troopa |
| 0x7C | $3D | $3D | +4 | Big Goomba |
| 0x7D | $3D | $3D | +4 | Big Green Piranha |
| 0x7E | $3D | $3D | +4 | Big Green Hopper |
| 0x7F | $3D | $3D | +4 | Big Red Piranha |
| 0x80 | $CF | $4F | +5 | Flying Green Paratroopa |
| 0x81 | $4E | $4E | +4 | Hammer Bro |
| 0x82 | $4E | $4E | +4 | Boomerang Bro |
| 0x83 | $0B | $0B | +4 | Lakitu |
| 0x84 | $0B | $0B | +4 | Spiny Egg |
| 0x85 | $0B | $0B | +4 | ObjectEntry85 |
| 0x86 | $4E | $4E | +4 | Heavy Bro |
| 0x87 | $4E | $4E | +4 | Fire Bro |
| 0x88 | $CF | $4F | +5 | Orange Cheep |
| 0x89 | $0A | $0A | +4 | ObjectEntry89 |
| 0x8A | $12 | $12 | +4 | Thwomp |
| 0x8B | $12 | $12 | +4 | Thwomp Left Slide |
| 0x8C | $12 | $12 | +4 | Thwomp Right Slide |
| 0x8D | $12 | $12 | +4 | Thwomp Up/Down |
| 0x8E | $12 | $12 | +4 | Thwomp Diagonal UL |
| 0x8F | $12 | $12 | +4 | Thwomp Diagonal DL |

**Group 5 — PRG005 (0x0A154): IDs 0x90–0xB3**

| ID | Raw | Page | Slot | Name |
|----|-----|------|------|------|
| 0x90 | $CF | $4F | +5 | Moving Platform |
| 0x91 | $CF | $4F | +5 | Moving Platform 2 |
| 0x92 | $CF | $4F | +5 | Moving Platform 3 |
| 0x93 | $CF | $4F | +5 | Moving Platform Fall |
| 0x94 | $4C | $4C | +4 | Big ? Block 3-UP |
| 0x95 | $4C | $4C | +4 | Big ? Block Mushroom |
| 0x96 | $4C | $4C | +4 | Big ? Block Fire Flower |
| 0x97 | $4C | $4C | +4 | Big ? Block Super Leaf |
| 0x98 | $4C | $4C | +4 | Big ? Block Tanooki |
| 0x99 | $4C | $4C | +4 | Big ? Block Frog |
| 0x9A | $4C | $4C | +4 | Big ? Block Hammer |
| 0x9B | $00 | — | NOCHANGE | ObjectEntry9B |
| 0x9C | $00 | — | NOCHANGE | ObjectEntry9C |
| 0x9D | $B7 | $37 | +5 | Fire Jet Upward |
| 0x9E | $12 | $12 | +4 | Podoboo Fire Jet 2 |
| 0x9F | $0E | $0E | +4 | ObjectEntry9F |
| 0xA0 | $CF | $4F | +5 | Green Piranha |
| 0xA1 | $CF | $4F | +5 | Green Piranha (flipped) |
| 0xA2 | $CF | $4F | +5 | Red Piranha |
| 0xA3 | $CF | $4F | +5 | Red Piranha (flipped) |
| 0xA4 | $CF | $4F | +5 | Green Piranha Fire |
| 0xA5 | $CF | $4F | +5 | Green Piranha Fire (ceil) |
| 0xA6 | $CF | $4F | +5 | Venus Fire Trap |
| 0xA7 | $CF | $4F | +5 | Venus Fire Trap (ceil) |
| 0xA8 | $5A | $5A | +4 | Muncher |
| 0xA9 | $5A | $5A | +4 | Muncher (alt) |
| 0xAA | $36 | $36 | +4 | ObjectEntryAA |
| 0xAB | $36 | $36 | +4 | ObjectEntryAB |
| 0xAC | $B7 | $37 | +5 | Fire Jet Left |
| 0xAD | $36 | $36 | +4 | Rocky Wrench |
| 0xAE | $36 | $36 | +4 | ObjectEntryAE |
| 0xAF | $32 | $32 | +4 | ObjectEntryAF |
| 0xB0 | $36 | $36 | +4 | ObjectEntryB0 |
| 0xB1 | $B7 | $37 | +5 | Fire Jet Right |
| 0xB2 | $B7 | $37 | +5 | Fire Jet Upside-down (Down) |
| 0xB3 | $0B | $0B | +4 | ObjectEntryB3 |

All 180 entries verified byte-for-byte against ROM (2025-04-13). Matches
`sprite_bank()` in `enemies/sprite_bank.rs` with zero discrepancies.

#### Cannon Fire Family CHR Behavior (PRG007, verified 2026-07-12)

The cannon fire objects (`OBJ_CFIRE_*`, IDs 0xBC–0xD0) are special objects
with **no `PatTableSel` dispatch entry**, but they have real CHR effects
(southbird prg007.asm, CFire jump table at the `CannonFire_DrawAndUpdate`
DynJump):

- **`CFire_Cannonball`** — handles ALL cannonball cannons, BIG cannonball
  cannons, and the Bob-omb launchers (0xC2–0xCF). Its first instructions are
  `LDA #$36 / STA PatTable_BankSel+4`, executed **unconditionally every frame
  the cfire slot is loaded** — *before* its own fire-timer and off-screen
  early-outs. **`CFire_4Way`** (0xBF) does the same.
- CannonFire slots live in a dedicated 8-entry FIFO (`CannonFire_ID` etc.),
  spawned by scroll (PRG005 `Level_ObjectsSpawnByScroll` shifts all slots up
  and drops the oldest). Slots are **never freed by scrolling away** — once
  spawned, a cannon keeps re-asserting slot +4 = $36 until eight newer
  cfires push it out or the level ends. Effectively a level-wide slot-4 pin.
- **`CFire_GoombaPipe`** (0xC0/0xC1) — no PatTable write; spawns `OBJ_GOOMBA`
  (0x72), whose own PatTableSel demands $4F/+5.
- **`CFire_BulletBill`** (0xBC/0xBD) — no PatTable write; spawns the bullet /
  missile bill objects 0x78/0x79 ($4F/+5). Placing 0x78/0x79 directly in
  level data leaves them uninitialized — only the cannon sets their state.
- **`CFire_RockyWrench`** (0xBE) — spawns `OBJ_ROCKYWRENCH` (0xAD), which
  needs $36/+4 (same page as the cannonballs).
- **`CFire_Laser`** (0xD0) — no PatTable write, no spawned bank need.

Vanilla level data respects the pin: **no vanilla enemy segment mixes a
cannonball-family cfire with a non-$36 slot-4 enemy** (checked across all
240 segments via rom_map.json), and the two segments mixing pipes/bills
with $37/+5 fire jets keep them >16 tiles apart. The randomizer mirrors
this in `sprite_bank()` (cfire arm) and `CHASER_IDS` (cannonball family =
level-wide pin).

---

## Gameplay Mechanics (ROM Offsets)

### Enemy Behavior

| File Offset | Description |
|------------|-------------|
| 0x00F22 | Shell behavior code (replace byte with A9 to modify) |
| 0x0133C | Shell stay duration |
| 0x09368 | Enemy left speed |
| 0x09369 | Enemy right speed |
| 0x0A837 | Venus Flytrap cycle time |
| 0x0BDC3 | ParaBeetle right flight speed |
| 0x0BDCD | ParaBeetle left flight speed |
| 0x0FD75 | Goomba generator output sprite |
| 0x080A4 | Koopa Paratroopa de-wing sprite |
| 0x080AE | Para-Goomba de-wing sprite |
| 0x06EA9 | Boom-Boom drop sprite |

### Piranha Plant Visibility (PRG004 / PRG005) — REMOVED, kept for reference

> **Status:** these patches were **removed** in the piranha-rework branch. The
> piranha randomizer no longer dumps piranhas into the global wild pool (it
> swaps within piranha-kind plus Rocky Wrench instead), so piranhas no longer
> land in arbitrary non-pipe slots and the visibility/hitbox issues these
> thunks addressed no longer arise. The byte-level writeup below is preserved
> verbatim in case the approach is needed again; the free space it used
> (`0x09E66`, `0x0BFD6`, `0x0BFDD`) is now available.

Piranha plants use `Objects_Var4` (zero-page `$7F`) as their state machine:
`0=HideInPipe`, `1=Emerge`, `2=Attack`, `3=Retract`. Init routines do **not**
write `Var4`, so it starts at 0 and the first frame of `ObjNorm_Piranha` skips
the draw call entirely — the plant is invisible until a per-object timer +
"Mario not too close" gate transitions it to state 1.

That hide-on-spawn is correct for pipe-mounted piranhas (vanilla placement),
but when wild-shuffle drops a piranha into a non-pipe slot the player sees
nothing and the plant pops into view unfairly. The randomizer fixes this by
priming `Var4 = 1` (Emerge) at the end of each piranha init via two small
thunks. The fix is gated on `piranhas == Wild` **and** at least one other
enemy class also Wild — outside that case the wild pool can't put piranhas
into foreign slots, so vanilla hide-then-emerge is preserved.

**Small piranhas (0xA0–0xA7) — PRG005:**

All eight small-piranha init routines share a tail at CPU `$A63A`…`$A654` ending
in `LDA <$91,X / CLC / ADC #$08 / STA <$91,X / RTS`. The patch replaces the
last 3 bytes with a JMP to a 7-byte thunk in PRG005 free space.

| Item | Value |
|------|-------|
| Patch site (file) | **0x0A662** (CPU `$A652`) — bytes `95 91 60` → `4C C6 BF` |
| Thunk (file) | **0x0BFD6** (CPU `$BFC6`), 7 bytes: `95 91 A9 01 95 7F 60` |
| Effect | Re-do displaced `STA <$91,X`, then `LDA #$01 / STA <$7F,X / RTS` |

**Big piranhas (0x7D / 0x7F) — PRG004:**

Both `ObjInit_GiantGreenPiranha` and `ObjInit_GiantRedPiranha` converge on a
shared tail at CPU `$B75A`…`$B776` ending in `STA $0679,X / INC $7FF7,X / RTS`
(the `Objects_IsGiant` flag bump). The patch replaces the last 4 bytes with a
JMP + dead-byte filler so the timer reload table at `$B777` stays put.

| Item | Value |
|------|-------|
| Patch site (file) | **0x09783** (CPU `$B773`) — bytes `FE F7 7F 60` → `4C 56 BE 60` |
| Thunk (file) | **0x09E66** (CPU `$BE56`), 8 bytes: `FE F7 7F A9 01 95 7F 60` |
| Effect | Re-do displaced `INC $7FF7,X`, then `LDA #$01 / STA <$7F,X / RTS` |

In both cases `$7F` is `Objects_Var4` — confirmed by the dispatch instruction
`LDA <$7F,X / AND #$03` at the top of `ObjNorm_Piranha` in both banks.

**Per-frame hitbox skip (distance-based gate around the hidden state):**

The visibility prime above fixes spawn, but the state machine cycles back to
HideInPipe every period. During that hide phase the sprite is skipped but the
per-frame `JSR Player_HitEnemy` keeps firing — for vanilla pipe placements
the hitbox is inside the pipe geometry so it never matters, but a wild
piranha in mid-level becomes an invisible damaging spot.

`ObjNorm_BigPiranha` (PRG004, `$B77B`) already short-circuits state 0:
`AND #$03 / BNE main / LDA #$FF / STA SprHVis,X / JMP $B79D`. The
`JSR Player_HitEnemy` at `$B79A` is unreachable from state 0, so no patch is
needed for `0x7D / 0x7F`.

`ObjNorm_Piranha` (PRG005, `$A661`) runs `JSR Player_HitEnemy` every frame
regardless of orientation or state. The thunk gates the call on the
piranha's distance from its hidden-position Var5: skip when
`|Objects_Y - Objects_Var5| < 10 px`. That window covers the fully-hidden
state plus ~10 frames of safety at each transition (Retract end /
Emerge start). `Piranha_Retract` (`$A7C4`) advances Y by `+1` per frame, so
10 px ≈ 10 frames. The piranha's emerge height is ~24 px so the Attack
state sits well outside the window — no risk of unintended skipping when
fully extended.

Distance is orientation-agnostic — upright piranhas have `Y < Var5` (large
positive wrap, ≥ $F6), ceiling piranhas have `Y > Var5` (small positive,
< $0A). The thunk uses a two-tail compare and needs no FlipBits dispatch.

| Item | Value |
|------|-------|
| Patch site (file) | **0x0A7A4** (CPU `$A794`) — bytes `20 BA D1` → `4C CD BF` |
| Thunk (file) | **0x0BFDD** (CPU `$BFCD`), 18 bytes: `B5 A3 38 F5 9A 18 69 0A C9 15 90 03 20 BA D1 4C 97 A7` |
| Effect | `LDA Y,X / SEC / SBC Var5,X / CLC / ADC #$0A / CMP #$15 / BCC skip / JSR $D1BA / skip: JMP $A797` |
| Math | Bias `Y - Var5` by `+10` so the window `[-10, +10]` maps onto `[0, 20]`; a single `BCC #$15` catches both upright (`Y < Var5`) and ceiling (`Y > Var5`) orientations. |

`Objects_Y = $A3,X`, `Objects_Var5 = $9A,X` — verified from `Piranha_Retract`
at `$A7C4` (`LDA $A3,X / ADD #$01 / ... / CMP $9A,X`).

Same wild+other-wild gate as the visibility patch above.

### Sprite Priority: Who Draws Behind the Background

The NES gives a sprite one priority bit (`SPR_BEHINDBG`, `$20`). Set, the
sprite shows only through background pixels of colour index 0 — in SMB3, the
sky. Any background tile with drawn pixels hides it, and that includes the
**water body**: the light sky strip above the waves is the backdrop colour, so
the different blue below must be opaque tiles. So is a waterfall.

**How an object gets the bit:** only through `Objects_FlipBits`.
`Object_ShakeAndCalcSprite` (PRG000) copies it into `Temp_Var3`, which the
draw routines build the OAM attribute from. `Level_PrepareNewObject` zeroes
`Objects_FlipBits` on spawn, and `Objects_SprAttr` takes only the palette
(`Object_SetPaletteFromAttr`), so nothing inherits the bit — an object's own
code has to set it. The complete list of setters:

| Object | When | Where |
|---|---|---|
| Rocky Wrench `$AD` | every frame (`ORA #$20`; `RockyWrench_FlipBits` is `$60/$20`) | PRG005 `$A9B1`, `Rocky_Draw` `$AB47` |
| Giant piranhas `$7D` / `$7F` | set at init, never cleared | PRG004 `ObjInit_GiantGreenPiranha` tail |
| Sideways piranhas | always (`$20` / `$60`) | PRG003 `SidePiranha_Draw` |
| Vine | always | PRG001 `ObjInit_Vine` |
| Angry Sun `$AF` | while `Var7 = 0` (idling) | PRG005 `Sun_Draw` |
| Anything sinking in quicksand | until deleted | PRG000 `Object_DoKilledAction` |
| Buzzy/Spiny group with `Var1 > 0`, Bullet Bill leaving a cannon | one draw, then restored | PRG004 |
| Player fireballs / poofs, and Mario | while `Player_Behind` (white block) | PRG007, PRG029 |

**Small piranhas never set it.** They hide with a **masking sprite**: the
plant draws in front, moves its own `Object_SprRAM` up two sprites, and puts
two opaque `$77` tiles with attribute `$22` (behind-BG + palette 2) at the
pipe mouth in the freed, lower OAM slots (`ObjNorm_Piranha`, after
`PRG005_A738`). The earlier sprite wins an overlap, and being behind-BG it
lets the pipe tile show — so the plant is clipped exactly at the rim against
any background. Every object gets 6 sprites (`SprRamOffsets` is `$18` apart):
a piranha is 4 body + 2 mask. A giant piranha's body is already 6 (24×32), so
it has no room for a mask and uses the priority bit instead, which only works
over sky; Rocky (2 body + held wrench) relies on the bit the same way.

**The randomizer consequence:** Shuffle/Wild can deal Rocky and the giant
green into ordinary piranha slots. Where that pipe stands in water they are
invisible for their whole cycle (only Rocky's wrench, a special object without
the bit, shows). Fixed by placement, not by patching: `BEHIND_BG` in
`enemies/tables.rs` is excluded at the underwater piranha slots in
`protections.rs` — 4-1's reservoir Venus, β2's low pipe, 6-6's screen-8 pair
(found by checking every piranha level's water against the wiki and
playtesting, 2026-10-29). Clearing the bit outright was tried with
`testrom --poke` and rejected: Rocky's buried half then draws over the deck.

### Stompability: `OA3_NOTSTOMPABLE` and the in-water gate (PRG000)

Whether landing on an object stomps it or hurts Mario is bit 5 (`$20`) of its
`ObjectGroup_Attributes3` byte. Group N (IDs `N*$24 ..`) lives in PRG00(N+1),
and every group bank `.org`s the table at `$A120`, so the file offset is
`0x10 + (N+1)*0x2000 + 0x120 + id % $24`.

The shared stomp test (`prg000.asm` `PRG000_D253`, ~CPU `$D253`) runs the
height band and fall checks first, then tests **`Player_InWater` before the
attribute bit**: a swimming Mario is hurt by everything, whatever the bit says.
So clearing the bit only changes dry-land contact. Kuribo's shoe and the statue
bypass both checks.

`water_stomp.rs` clears it on `$48 $61 $62 $63 $6A $77 $88`. Playtested
2026-09-30: Bloopers and the baby Cheep do go through this shared path (no
private hurt routine), and all seven kick off-screen via
`OA2_NOSHELLORSQUASH`. Lava Lotus (`$67`) keeps the bit by choice.

### Koopaling Stomp Threshold (PRG001)

The Koopalings (object ID `$0E`) use `Objects_Var4` (zero-page `$7F–$83`, indexed by
object slot X) as a stomp counter. The handler `ObjHit_Koopaling` at CPU `$B185`
increments the counter and checks against a hardcoded threshold of 3:

```
$B185: F6 7F       INC $7F,X        ; stomp counter++
$B187: B5 7F       LDA $7F,X        ; A = new count
$B189: C9 03       CMP #$03         ; >= 3?
$B18B: B0 06       BCS $B193        ; yes → defeated
$B18D: A9 80       LDA #$80         ; no → invulnerability timer
$B18F: 9D 20 05    STA $0520,X
$B192: 60          RTS              ; survive
$B193: ...                          ; defeat sequence
```

| Item | Value |
|------|-------|
| PRG bank | PRG001 (file 0x02010–0x0400F, CPU $A000–$BFFF) |
| Patch site | File **0x03197** (3 bytes: `B5 7F C9` = `LDA $7F,X; CMP #$03`) |
| Threshold operand | File **0x03199** (single byte `$03`) |
| Survive path | CPU **$B18D** (sets `Objects_Timer2`, RTS) |
| Defeat path | CPU **$B193** (Koopaling death sequence) |
| Free space | 0x0382A (102 bytes), 0x03FC0 (80 bytes) |

Fireballs use a separate counter `Objects_HitCount` (`$7CF6–$7CFA`), initialized to
10 (`$0A`) during `ObjInit_Koopaling`. When it reaches 0, the code sets `Objects_Var4`
to 2 and jumps into the stomp-kill path, forcing defeat as if the third stomp landed.
Bowser uses only `Objects_HitCount` (initialized to 34), no stomp counter.

### Boom-Boom Stomp Threshold (PRG003)

Boom-Boom (object IDs `$4B` jumping / `$4C` flying) lives in PRG003 (file
0x06010–0x0800F, CPU $A000–$BFFF; **8 KB bank** — `file = 0x06010 + (cpu - $A000)`).
Unlike the Koopaling, its stomp count is **not** a standalone counter: `Objects_Var5`
(`$9A,X`) is simultaneously the hit tally **and** the state index dispatched by the
`DynJump` state machine (`LDA $9A,X; JSR DynJump` at `$AAD9`), whose 6-entry table is:

| Var5 | State |
|------|-------|
| 0 | `BoomBoom_Init` — stand still, wait for player |
| 1 | unused (falls through to 2) |
| 2 | `BoomBoom_PrimaryAttack` — run/flail |
| 3 | `BoomBoom_SecondaryAttack` — jump/fly |
| 4 | `BoomBoom_FinalAttack` |
| 5 | `BoomBoom_Death` — kaboom + crystal ball |

The stomp handler in `BoomBoom_HitTest` at CPU `$AE68` advances Var5 and defeats when
it reaches the Death state (Var5 starts the fight at 2, so 3 stomps kill it):

```
$AE68: B5 9A       LDA $9A,X        ; A = Var5 (pre-increment)
$AE6A: F6 9A       INC $9A,X        ; advance state / tally
$AE6C: C9 04       CMP #$04         ; pre-inc == 4 → Var5 is now 5 (Death)
$AE6E: F0 12       BEQ $AE82        ; defeat tail (sets death Timer, RTS)
$AE70: ...                          ; survive tail (clears state, Timer2=$30, RTS)
```

| Item | Value |
|------|-------|
| PRG bank | PRG003 (file 0x06010–0x0800F, CPU $A000–$BFFF, 8 KB) |
| `ObjInit_BoomBoom` | CPU **$A9EA** (file 0x069FA) — copies Y-byte ordinal `$88,X`→`$7F,X` (Var4), sets `Objects_HitCount`=37 |
| Crystal-ball handler | CPU **$A8F6** (file 0x06906) — `LDA $7F,X; STA $0745` (Map_DoFortressFX = fortress ordinal) |
| Stomp patch site | File **0x06E78** (CPU $AE68, 8 bytes) |
| Survive tail | CPU **$AE70** |
| Defeat tail | CPU **$AE82** |
| Free space | 0x07FCF–0x0800F (bank-end filler, 65 bytes, CPU $BFBF–$BFFF) |

**Why randomizing this is different from the Koopaling.** You can't just change the
`CMP #$04`: defeat requires Var5 to actually reach the Death state (5), and letting it
climb past 5 indexes off the jump table (crash). The randomizer therefore **decouples**
the tally from the state (`randomize_boomboom_hits`):

- `Objects_Var12` (`$7CD2,X`) — cleared to 0 on spawn by `Level_PrepareNewObject`
  (slots 0–4 branch, file 0x0150D) and never referenced anywhere in PRG003 — holds the
  real stomp tally.
- Var5 still advances (2→3→4) so the boss keeps cycling its attacks; when it would hit
  the Death state early it is bounced back to Primary (state 2) instead.
- Only when the tally reaches the per-fortress threshold is Var5 forced to 5 and the
  vanilla defeat tail taken.
- Threshold table: 16 bytes at CPU `$BFBF`, indexed by `(World_Num << 2 + ordinal) & $0F`
  where the ordinal (1–4, this fortress's number within its world) is `Objects_Var4`
  (`$7F,X`). That makes every fortress within a world distinct.

Fireball defeat (`Objects_HitCount`=37, a separate path) is left unchanged — only the
stomp count is randomized.

### Koopaling Softlock Fix (PRG001)

When airship levels are shuffled across worlds, Koopalings can softlock due to an
object init table value at file **0x02186** (CPU `$A176`). The vanilla byte `$05`
specifies a behavior state that breaks when the Koopaling loads outside its native
world. Changing it to `$09` prevents the softlock.

| Item | Value |
|------|-------|
| PRG bank | PRG001 (file 0x02010–0x0400F, CPU $A000–$BFFF) |
| Patch offset | File **0x02186** (CPU `$A176`) |
| Vanilla value | `$05` |
| Patched value | `$09` |
| Source | "SMB3 - Koopaling Softlock Fix.ips" |

### Hammer Vulnerable Koopalings (PRG000)

Koopalings are normally invulnerable to thrown hammers. The object attribute byte at
file **0x00312** (CPU `$8302`, PRG000) has bit 7 set (`$89`), which flags them as
hammer-immune. Clearing bit 7 (`$09`) makes hammers damage them like any other enemy.

**Bit 7 is `OAT_HITNOTKILL`, so clearing it does more than let hammers in.**
The invincibility check in PRG000 (`prg000.asm` ~5370: `LDA Player_StarInv` /
`BEQ` / `LDA Object_AttrFlags,Y` / `AND #OAT_HITNOTKILL` / `BNE`) kills, on
touch, every object *without* that bit. With the patch, a star-invincible
Mario kills a Koopaling by touching it. That is why airship ? blocks never roll
a star when the option is on (`items::powerups`, `no_airship_stars`), and why
Wild Suit Blocks never roll the star tile there either. (The suits are fine:
the Hammer Suit is the point of the option.)

| Item | Value |
|------|-------|
| PRG bank | PRG000 (file 0x00010–0x0200F, CPU $8000–$9FFF) |
| Patch offset | File **0x00312** (CPU `$8302`) |
| Vanilla value | `$89` (bit 7 = hammer invulnerable) |
| Patched value | `$09` (bit 7 cleared) |
| Source | "SMB3 - Koopaling Softlock Fix + Hammers Can Hit Koopalings.ips" |

### Coin Ship End-Pipe Bro Fight

When a wandering Hammer Bro overworld sprite transforms into a Coin Ship sprite
(triggered by specific coin/score conditions in `OBJ_BONUSCONTROLLER`, ID `0xD4`),
walking into the Coin Ship loads an autoscroll ship level in the Ship tileset
(PRG023). The end of that level contains a pipe junction whose destination is a
small sub-area with **two BoomerangBros** as the fight reward.

#### How the Coin Ship is loaded

Every step is a table read, and all of them are worth knowing because the coin
ship is the one level whose *entry path* changes what spawns inside it.

1. Stepping on a map object stores its ID: `Map_EnterViaID = Map_Objects_IDs[slot]`
   (`prg011.asm:3896`). For a coin ship that is `MAPOBJ_COINSHIP = $0B`.
   **Entering an ordinary level tile leaves `Map_EnterViaID = 0`** — `prg012.asm:641`
   branches on non-zero, and `prg002.asm:3712` calls a non-zero value "a Map
   Entry override."
2. `$0B` = index 11 of the dispatch table at `prg012.asm:681` → `MO_CoinShip`.
3. `MO_CoinShip` (`prg012.asm:917`) sets the layout and object pointers from
   `CoinShip_Layouts[World_Num]` / `CoinShip_Objects[World_Num]` and forces
   `Level_Tileset = 10`. Both tables are eight identical per-world words —
   the disassembly wonders aloud whether per-world coin ships were planned.

| Item | Value |
|------|-------|
| `CoinShip_Layouts` | file `0x19337` — 8 × `$BC15` |
| `CoinShip_Objects` | file `0x19347` — 8 × `$DA04` |
| Ship layout header | `$BC15` → file `0x2FC25` (PRG023) |
| Ship enemy data | `$DA04` → file `0x0DA14` — autoscroll, clouds, prop; no enemies |
| Junction | ship header bytes 0-3 = `B8 BC 0F DA` → alt layout `$BCB8`, alt objects `$DA0F` |
| Sub-area tileset | source header byte 6 low nibble (`0x2FC2B` = `$8A`) = **10** |
| Sub-area enemy pointer | CPU `$DA0F` (file `0x0DA1F`) |
| Enemy contents | 2× `0x82` (BoomerangBro) + `0xBA` `OBJ_TREASUREBOXAPPEAR` |

There is exactly **one** reward room: the sub-area header at `$BCB8` contains
zero junction commands, so the chain dead-ends there.

The sub-area has no world pointer table entry — it's reached only via the
in-layout junction — so the randomizer protects it via a `LevelProtection`
row in `LEVEL_PROTECTIONS` (enemy_ptr `0xDA0F`, `walker_segment:
WalkerSegmentRule::HammerBro`). This routes its enemy randomization through
the HB-wild path (stompable-only pool, optionally one shell-killable + one
shell partner).

The 8-Tank sub-area (`$DA29`) is the other room of this shape — a treasure box
reached through a non-bro map sprite — and carries the same rule.

**A treasure-box room is cleared to be left, so every enemy in it must be
permanently killable, not merely stompable.** That is the whole reason the
bro-fight pool splits in two: `STOMPABLE_ENEMIES` for anything a jump clears,
and `HB_NEEDS_SHELL_ENEMIES` for what needs a kicked shell, which the 2-enemy
path always pairs one with. Dry Bones (`0x3F`) is why the distinction is
load-bearing rather than pedantic: stomping it works and it revives, so it can
never be cleared by jumping, but a shell does kill it. It therefore sits in
`HB_NEEDS_SHELL_ENEMIES`, which also means it can only be dealt into a 2-enemy
room — the 1-enemy rooms (including the 8-Tank) draw from the stompable pool
alone and never see one.

### Bro Arenas Are Tileset Programs, Not Skins

A bro encounter is a pointer-table entry — tileset, layout pointer, enemy
pointer — and vanilla has arenas in six tilesets (1, 3, 9, 11, 12, 13). Two
facts decide what can be done with them:

- **The tileset picks the bank the layout pointer resolves in**
  (`PAGE_A000_ByTileset`). Changing the tileset byte alone keeps the layout
  only between tilesets that share a bank: 5/11/13 (PRG019), 4/12 (PRG017),
  6/7/8 (PRG018).
- **The generator tables are per bank**, so a layout copied into another bank
  is decoded by a different set of routines. The shared block-run generators
  (`32 07 16`, the brick rows most arenas carry) mean the same thing nearly
  everywhere; the floor and scenery commands do not.

Measured 2026-09-30 by copying 9 arenas into 13 tilesets and entering each on
an emulator (117 combos): 39 loaded with no floor, 20 reset the game, 15 hung
or failed a walk across the room, 11 did not fit their bank's filler, and of
the 32 that held a floor 9 were the untouched originals. A byte-only same-bank
swap keeps the arena's own graphics page, so it is a recolour with tile
glitches — only the W4 giant arena as tileset 5 came out clean. Reskinning an
arena means authoring one in the target tileset's own commands.

`testrom --place NAME@tsN` (copy) and `NAME@rawN` (byte only) reproduce any of
these.

#### The desert arena (`$B1F6`, tileset 9, file `0x29206`)

Eleven 3-byte commands after the header, 43 bytes with the terminator, and no
slack after it. The ground is not a command — tileset 9 preloads it, top at
row `$1A`.

| Offset | Bytes | Meaning |
|---|---|---|
| 9, 12, 15 | `11 04 0A` `11 0C 0A` `14 0A 0A` | clouds |
| 18, 21, 24 | `16 00 04` `16 05 04` `16 0D 04` | palm trees (top three tiles wide, centred one column right) |
| 27, 30, 33 | `79 00 20` `79 02 23` `79 07 20` | cactus runs |
| 36, 39 | `18 09 62` `19 09 62` | two stacked rows of three sand bricks |

Both enemy streams (`$D14D` one bro, `$D142` two) put slot 0 at column `$0B`,
row `$16` — on top of the sand bricks.

`qol::rebuild_desert_bro_arena` rewrites offsets 30-41 on every seed: a brick
row (`36 08 14`), and a three-block wood column at column 4 whose top block
holds a leaf (`39 04 40` `38 04 40` `57 04 05`), and moves slot 0 to `(0A, 14)`.
The desert tileset has no vertical block run, so each block of a column is its
own command; the two cactus runs are what pays for it. The top block is a
normal group-2 wood item block, so `powerups.rs` shuffles it among flower,
leaf and star.

### `BattleEnemy_ByEnterID` Overrun — a Hammer Bro is a Placeholder

**In any room with `Level_Event = 7` (i.e. whose enemy data contains
`OBJ_TREASUREBOXAPPEAR`, `$BA`), object `$81` is not a Hammer Bro.** It is a
placeholder meaning *"whichever bro's map sprite the player walked in
through"* — which is how one arena serves all four bro battles.

`ObjInit_HammerBro` (`prg004.asm:866`):

```asm
LDA Level_Event
CMP #$07
BNE  ...                 ; not a treasure-box room -> ordinary Hammer Bro
LDY Map_EnterViaID
LDA BattleEnemy_ByEnterID,Y
CMP #OBJ_HAMMERBRO
BEQ  ...                 ; already the right bro -> keep
STA Level_ObjectID,X     ; otherwise REWRITE this object's own ID
DEC Objects_State,X      ; and re-init as whatever that was
```

`BattleEnemy_ByEnterID` (`prg004.asm:851`, file **`0x08478`**) defines only
indices 0-9 — the disassembly says so outright: *"No definition for `$0A-$10`
map objects."* The bytes that follow it are the routine's own machine code
(`AD 66 05` = `LDA $0566`, i.e. `LDA Level_Event`), so any higher index reads
an opcode or an operand as an object ID:

| Entered via | Index | `$81` becomes | Result |
|---|---|---|---|
| `MAPOBJ_HAMMERBRO` `$03` | 3 | `$81` HammerBro | intended |
| `MAPOBJ_BOOMERANG/HEAVY/FIREBRO` `$04`-`$06` | 4-6 | `$82`/`$86`/`$87` | intended |
| ordinary level tile, HELP, airship, W7 plant, N-Spade | 0-2, 7-9 | `$00` | invisible, inert |
| `MAPOBJ_WHITETOADHOUSE` `$0A` | 10 | `$AD` RockyWrench | out of range |
| **`MAPOBJ_COINSHIP` `$0B`** | 11 | **`$66` WaterCurrentDown** | out of range |
| `MAPOBJ_UNK0C` `$0C` | 12 | `$05` | out of range |
| `MAPOBJ_BATTLESHIP` `$0D` | 13 | `$C9` | out of range |
| `MAPOBJ_TANK` `$0E` | 14 | `$07` `OBJ_WARPHIDE` | invisible |
| `MAPOBJ_W8AIRSHIP` `$0F` | 15 | `$D0` | out of range |
| `MAPOBJ_CANOE` `$10` | 16 | `$16` | out of range |

None of those can be killed, and the treasure box only appears once the room
is empty — so a `$81` in the wrong treasure-box room is an unescapable room.

**Vanilla observes the rule.** `$81` appears in exactly five treasure-box
rooms, all bro battles (`$C640`, `$C72B`, `$D0EA`, `$D142`, `$D14D`), and the
two treasure-box rooms reached by a non-bro map object — the Coin Ship
(`$DA0F`) and the 8-Tank sub-area (`$DA29`) — use a literal `$82` instead.

The randomizer enforces this generically in `rewrites_hammer_bro`
(`enemies/protections.rs`), keyed off the existing `HAMMER_BRO_OBJ_PTRS`. It replaced a
hand-curated `ForceTankBro` row on the 8-Tank sub-area that was labelled
"HammerBro fails to spawn in ts=10" — a misdiagnosis. The tileset was never
the cause; index 14 yields `OBJ_WARPHIDE`, which is invisible, and that is
what "fails to spawn" actually was.

> **Testing caveat.** `testrom --place CoinShip` parks the coin ship's
> layout/object pointers on a numbered tile, which reproduces the *level* but
> not `Map_EnterViaID` — entered that way it is 0, so a `$81` there becomes
> `$00` (invisible) instead of `$66` (a water current). Anything that depends
> on the entry path cannot be reproduced by placing the level on a tile.

### Enemy Stompability Classification

Used by the randomizer for Hammer Bro encounter constraints. Enemies are classified
by whether the player can defeat them by jumping on them (no powerups required).

**Stompable** (safe for single-enemy HB encounters):
Goomba (0x72), BigGoomba (0x7C), BobOmb (0x55), PileDriver (0x6B), GoombShoe (0x2B),
BusterBeetle (0x40), DryBones (0x3F), FireChomp (0x58), Spike (0x29),
GreenTroopa (0x6C), RedTroopa (0x6D), BuzzyBeetle (0x70), BigGreenTroopa (0x7A),
BigRedTroopa (0x7B), ParatroopaGreenHop (0x6E), FlyingRedParatroopa (0x6F),
Paragoomba (0x73), ParagoombaMicros (0x74), BigGreenHopper (0x7E),
FlyingGreenParatroopa (0x80), HammerBro (0x81), BoomerangBro (0x82),
HeavyBro (0x86), FireBro (0x87).

Note: Bullet Bill projectiles (0x78/0x79) are NOT used as HB enemies — they
are cannon-spawned objects whose movement state is only initialized by the
cannon firing routine. The Bullet Bill **cannons** (0xBC/0xBD) are handled
by the `bullet_bills` enemy class, which swaps regular ↔ homing in place.

**Non-stompable, killable with shell** (allowed in 2-enemy HB encounters with a shell partner):
Spiny (0x71), Patooie (0x2A), Nipper (0x33), NipperHopping (0x39), BigBertha (0x63).

**Not used in HB encounters** (water/ghost/piranha/thwomp/rotodisc/cannon classes, Boo, etc.):
These enemies are either unkillable by stomping, require specific level geometry (pipes),
or have behavior unsuitable for the flat HB encounter arenas.

### Shell-Protected Levels

Some levels require shell enemies for progression (breaking bricks to access paths).
Shell-class enemies at protected offsets always shuffle within the shell class regardless
of wild mode settings. Current protected levels:
- **2-Pyr** sub-area (0xC5BC): 11 Buzzy Beetles — shells needed to break brick barriers
- **2-3** (0xD1F0): 2 GreenTroopas at end — shells needed to break bricks
- **6-5** sub-area (0xC5EB): 1 GreenTroopa — shell needed for progression

### Hazard-Excluded Levels

Some enemies are unfair to *introduce* at a forced or narrow spot — unstompable
or continuous threats that block a path or can't be avoided. The randomizer
groups them into the `HAZARDS` exclusion group (6 ID lists, 18 IDs) and filters
them out of the swap pool at curated `Exclude(HAZARDS)` offsets:

| Category | IDs |
|----------|-----|
| Thwomp | 0x8A–0x8F |
| Lava Lotus | 0x67 |
| Patooie (spike-ball plants) | 0x2A, 0x46 |
| Nipper | 0x33, 0x39, 0x3D |
| Hot Foot | 0x30, 0x45 |
| Hammer Bro | 0x81, 0x82, 0x86, 0x87 |

**Additive-only (vanilla exception):** at an `Exclude` offset an enemy is
excluded *unless the vanilla enemy there sits in the same ID list*, so within-list
shuffle (e.g. Thwomp variants) still works and a designed-in hazard is never
stripped — only *introducing* one is blocked.

`Exclude` takes any `Group` (`enemies/tables.rs`): a group is either a list of
IDs or a union of other groups, so a rule can name `HAZARDS`, `ROTODISCS` (every
single and dual variant), a single ID (`Group::Ids(&[0x2A])`), or a mix
(`Group::Any(&[HAZARDS, ROTODISCS])`).

Current `Exclude(HAZARDS)` levels (`enemies/protections.rs`):
- **7F2** Boom-Boom sub-area (0xD45C): tight boss arena
- **7-5** sub-area (0xC171): open field — floor hazards unfair
- **β4** sub-area (0xC7A7): narrow corridor on the Buzzy Beetle path
- **4F1** (0xD528) + sub-area 1 (0xC968): narrow-hallway fort — any hazard blocks the only path
- **8-1** (0xC424): single Boo slot — a hazard there blocks a narrow pathway

Piranha-pipe slots are *not* listed: the piranha pools (`PIRANHAS_WILD` /
`PIRANHASC_WILD`) are self-contained and hold no hazards, so a pipe lip can't
become one through the pool. The `enemy_invariant_baseline` test verifies both
this and the `Exclude` filter over many seeds.

### Player Physics

| File Offset | Description |
|------------|-------------|
| 0x104F8 | Maximum running speed (must be >= 0x7F for flight) |
| 0x10CAA | Flight duration cap |
| 0x103F1 | Tanooki statue duration |

### Blocks & Tiles

| File Offset | Description |
|------------|-------------|
| 0x11618 | Coin tile identifier |
| 0x11634 | P-switch tile identifier |
| 0x11653 | P-switch duration (default: 0x80) |
| 0x11657 | P-switch music value (default: 0xA0) |
| 0x1167E | Ice block melt time |
| 0x118A5 | Multi-coin block max value |
| 0x118BA | Multi-coin time window |
| 0x11E6A | Magic block hold time |
| 0x11E6F | Magic block effect duration |

**Bumped block mechanism (RAM):**
- $036C: nametable address of bumped block (0 = no pending write)
- $036E: metatile data in NW-NE-SW-SE order
- On next VBlank, writes metatile to nametable; adds 32 to address for next row
- No scroll boundary adjustment is performed

### Misc

| File Offset | Description |
|------------|-------------|
| 0x309D5 | Debug mode: low byte of jump table entry (0x35=disable). GG code KKKZSPIU. Enable value uncertain — rom_map.py says 0xCC, earlier notes said 0xC5, neither worked as a ROM patch (broke title screen). GG code itself works but corrupts PRG030 since $89C5 is shared across banks. |
| 0x3509B | 1-Up coin threshold (coins needed for extra life) |
| 0x1451F | World spawn delay (frames before Mario appears) |

---

## RAM Map (Key Addresses)

### Game State

| Address | Description |
|---------|-------------|
| $0014 | Flag to return to map |
| $0015 | Frame counter (incremented each cycle) |
| $0376 | Pause flag |
| $0727 | World number (0-indexed) |
| $0726 | Current player (0=Mario, 1=Luigi) |
| $070A | Current Object Set / tileset |
| $0781 | RNG (72-bit LFSR) |

### Player State

| Address | Description |
|---------|-------------|
| $00ED | Current power-up form (0x00–0x06) |
| $00EF | Facing direction (0x40=right, 0x00=left) |
| $00BD | Horizontal velocity (signed) |
| $00CF | Vertical velocity (signed) |
| $00D8 | In-air flag |
| $0577 | Kuribo's Boot equipped (0/1) |
| $0736 | Mario lives (max 99 decimal / 63 hex) |
| $0737 | Luigi lives |

### Player Position (In-Level)

| Address | Description |
|---------|-------------|
| $0090 | Horizontal position |
| $00A2 | Vertical position |
| $074D | Horizontal subpixel (1/16 pixel) |
| $075F | Vertical subpixel (1/16 pixel) |

### World Map Position

| Address | Description |
|---------|-------------|
| $7976 | Mario's map Y position |
| $7977 | Luigi's map Y position |
| $7978–$7979 | Map X position high byte (Mario/Luigi) |
| $797A–$797B | Map X position low byte (Mario/Luigi) |
| $797E–$797F | Death respawn map Y (Mario/Luigi) |
| $7980–$7981 | Death respawn map X high (Mario/Luigi) |
| $7982–$7983 | Death respawn map X low (Mario/Luigi) |
| $0075–$0076 | `World_Map_Y` — **live** map row (zero page, Mario/Luigi) |
| $0077–$0078 | `World_Map_XHi` — live map page |
| $0079–$007A | `World_Map_X` — live map column, low pixel |
| $0722–$0723 | `Map_Prev_XOff` — primary camera-scroll backup (low) |
| $0724–$0725 | `Map_Prev_XHi` — primary camera-scroll backup (page) |
| $7986–$7987 | `Map_Prev_XOff2` — secondary camera-scroll backup (low); the afar-skid target |
| $7988–$7989 | `Map_Prev_XHi2` — secondary camera-scroll backup (page) |

**The two scroll-backup pairs are load-bearing, not curiosities.** `$7976/$7978/$797A`
is where the player *stands*; the `Map_Prev_*` pairs are where the *camera* goes
back to, and the engine keeps two of them — a near pair and an "afar skid" pair.
Both must be seeded together or a death/level-exit puts the player at the right
tile with the camera on the wrong screen. `world_persist.rs` (which restores a
world's position on re-entry) and `start_airship_swap.rs` both write all four;
their constants are the authority (`MAP_PREV_XOFF` `$0722`, `MAP_PREV_XHI`
`$0724`, `MAP_PREV_XOFF2` `$7986`, `MAP_PREV_XHI2` `$7988`). Live camera scroll
itself is `Horz_Scroll` `$00FD` / `Horz_Scroll_Hi` `$0012`.
| $0596 | `Map_MarchInit` — marching data initialized this cycle |
| $0597 | `Map_InCanoe_Flag` — player is in the canoe |
| $0598 | `World_8_Dark` — W8 darkness active; counts 0–7 while the effect sets up |

**`World_8_Dark` ($0598)** is the engine's single source of truth for "the map
is dark right now." Set on map load (PRG030, two sites: `STY $0598` at 0x3C5B5
and 0x3D1E1) from `World_Num == 7 && World_Map_XHi[player] == 2` — i.e. it
tracks the *player's* page, not any particular tile's. Three consumers gate on
it: `Map_W8DarknessFill` (blanket-fills the nametable with black tile `$FF`
starting at VRAM `$2880`, ~608 bytes, leaving map RAM untouched),
`FX_World_8_Darkness` (PRG011 $BB6D — the reveal-around-Mario animation, which
paints real tiles back into VRAM), and `Map_W8Dark_IntroCover`. Because the
darkness is *only* a VRAM overlay, anything that writes a tile to VRAM on that
page paints it lit over the black and it stays that way until reload — which is
why the randomizer's fortress lock-break FX has to gate its VRAM write on this
flag.

**Vanilla does not, and does not need to.** `MO_DoFortressFX` (PRG010 $C8B0)
never reads `$0598`; the only consumers anywhere in the ROM are the three above.
It queues the VRAM write into `Graphics_Buffer` at the top of the routine and
never reconsiders, and its baked address for the W8 dark-page slot ($0F →
`$2998`) sits inside the `$2880`+608 fill. Yet vanilla is visually correct on
the dark page — verified on hardware-accurate emulation, both for a plain
fortress clear and for a lock hammered open first (with the randomizer's
`hammer_breaks_locks` patch applied to an otherwise vanilla ROM, since the
vanilla hammer only matches rocks `$51`–`$52`).

So the gate compensates for something the randomizer's replacement routine
loses between its `$C8E6` hook and the buffer commit, rather than supplying
behaviour vanilla lacks. What vanilla does in that window to make the write
harmless is **not yet understood** — worth resolving before that patch grows,
since it may allow dropping the gate entirely. Measured 2026-08-03: disabling
the darkness gate alone reproduces the reveal; disabling the (since removed)
already-busted gate alone does not.

### Enemy / Object State

| Address | Description |
|---------|-------------|
| $007F–$0083 | `Objects_Var4` — per-slot variable (Koopaling stomp counter) |
| $0428 | Current enemy slot index |
| $0520–$0524 | `Objects_Timer2` — per-slot timer (Koopaling invulnerability) |
| $7CF6–$7CFA | `Objects_HitCount` — per-slot fireball HP (Koopaling=10, Bowser=34) |

### Physics Constants (RAM-accessible)

| Address | Value | Description |
|---------|-------|-------------|
| $A648 | varies | Initial jump velocity |
| $ACA2 | 0x05 | Falling gravity |
| $ACA6 | 0xE0 | Default upward jump velocity |
| $ACB3 | 0x01 | Jump gravity |

**Jump velocity calculation:** At $AC5A, horizontal velocity is loaded, divided by 16,
and used to index a subtraction table (`00, 02, 04, 08`) that reduces the default jump
velocity — faster horizontal movement = higher jump. Fall velocity is clamped at 0x40
(effective max 0x45 after gravity).

### P-Meter & Flight

| Address | Description |
|---------|-------------|
| $03DD | P-meter display (bits 0–5 arrows, bit 6 = P) |
| $0515 | P-timer |
| $056E | Flight duration timer (0xFF = unlimited) |
| $057B | Flight mode flag (1 when P-meter full + jumping) |

### Inventory

| Address | Size | Description |
|---------|------|-------------|
| $7D80–$7D9B | 28 bytes | Mario's items — 28 slots, 4 rows of 7, Global Item IDs. Packed from slot 0 with no holes; see "The Inventory Is a Compacted List" |
| $7DA3–$7DBE | 28 bytes | Luigi's items (same layout) |
| $7D9C–$7D9E | 3 bytes | Mario's goal cards (0=none, 1=mushroom, 2=flower, 3=star) |
| $7DBF–$7DC1 | 3 bytes | Luigi's goal cards |
| $7DA2 | 1 byte | Mario's coins |
| $7DC5 | 1 byte | Luigi's coins |
| $7D9F–$7DA1 | 3 bytes | Mario's score (÷10) |
| $7DC2–$7DC4 | 3 bytes | Luigi's score (÷10) |

### Level Completion

| Address | Size | Description |
|---------|------|-------------|
| $7D00–$7D3F | 64 bytes | Mario's level completion flags |
| $7D40–$7D7F | 64 bytes | Luigi's level completion flags |

**Completion flag byte format:** `0abbccc`
- a = player (0=Mario, 1=Luigi)
- b = page/screen (0–3)
- c = column (0–15)

**Row indexing within each byte:** bits 7–1 = rows 0–6; bit 0 = row 8 (row 7 is skipped).
Each entry represents a 16x16 metatile column on the world map.

---

## Sound & Music

### Music Trigger Addresses (RAM)

| Address | Description |
|---------|-------------|
| $04E4 | `SndCur_Music1` — fanfare currently playing (0 = none) |
| $04E5 | `SndCur_Music2` — theme currently playing (0 = none). Read this to ask "is music audible right now"; `Music_StopAll` zeroes it. |
| $04F1 | Sound effect trigger 1 (jump, blocks, swimming) |
| $04F2 | Sound effect trigger 2 (coins, power-ups, items) |
| $04F3 | Sound effect trigger 3 (bricks, fire, airship) |
| $04F4 | Fanfare music trigger (death, victory). `0x80` = `MUS1_STOPMUSIC`, the engine's own "stop all music". |
| $04F5 | Music change (world maps, themes) |
| $04F6 | Sound effect trigger 4 (map movement, level entry) |
| $04F7 | Pause control (0x01=pause, 0x02=resume) |

### Music Values ($04F5)

| Value | Music |
|-------|-------|
| 0x01–0x08 | World 1–8 map music |
| 0x09 | World 9 / Coin Heaven |
| 0x0A | Star power |
| 0x0B | Warp whistle |
| 0x0C | Music box |
| 0x0D | Wand return |
| 0x10 | Plains |
| 0x20 | Underground |
| 0x30 | Water |
| 0x40 | Dungeon |
| 0x50 | Boss battle |
| 0x60 | Doomship |
| 0x70 | Hammer Bros stage |
| 0x80 | Mushroom house |
| 0x90 | Hilly theme |
| 0xA0 | P-switch |
| 0xB0 | Bowser fight |

### Title Menu Music

Vanilla SMB3 leaves the 1P/2P select menu silent (the only title-screen music is the brief intro cutscene snippet, which the seed-hash patch skips). To add menu music, the intro-skip routine in PRG031 free space appends `LDA #music / STA $04F5` after setting `Title_State = 6`. The music engine picks up the change on the next frame and loops the track for as long as the player stays on the menu; pressing Start advances to the world map, which queues its own music as normal.

**The hook must sit on Luigi's lives store, not Mario's** (fixed in 3.2.1). The title init sets both players' lives at file `0x308E0`: `LDA #lives / STA $0736 / STA $0737 / LDA #$FF`. The routine returns with `A` = the music track. Hooked on `STA $0736` (as until 3.2.1), the vanilla `STA $0737` after it stored the track into `Player_Lives+1`. Tracks `$80`/`$90` are negative, which is game over: `PRG030_879B` skips a player whose lives are negative, so Luigi never got a turn. The hook is now `JSR $E955` over `STA $0737` (`0x308E5`), and the routine replays that store first. The `LDA #$FF` that follows reloads `A`.

The track is chosen deterministically from the seed via a curated 16-entry table (world map themes 1–9, plus level themes 0x10/0x20/0x30/0x40/0x60/0x80/0x90). See `src/randomize/cosmetic/title_screen.rs::MENU_MUSIC_TRACKS` and `pick_menu_music`. When `starting_items` is active it overwrites the lives-init hook, so `qol::write_starting_items` mirrors the same `STA $04F5` inside its own trampoline.

### Title Menu Input Loop (PRG024) — and the B-to-mute hook

`Title_Do1P2PMenu` (CPU $AC35, file 0x30C45) is the per-frame handler for the
1P/2P screen, and it is where every title-menu input is read. PRG030's title
entry point maps **page 24 to $A000 and page 25 to $C000** before calling
`Do_Title_Screen` (CPU $A8AF), so both banks are live for the whole title screen.
The handler reads `Pad_Input` (zero page **$18**, newly-pressed-only; `Pad_Holding`
is $17) — Select at CPU $AC55 toggles `Total_Players`, Start at CPU $AC86 begins
the game. Button bits are `A=$80, B=$40, Select=$20, Start=$10, Up=$08, Down=$04,
Left=$02, Right=$01`.

| Offset | CPU | Vanilla | Note |
|--------|-----|---------|------|
| 0x30C62 | $AC52 | `JSR $B78E` | `Title_Menu_UpdateKoopas` |
| 0x30C65 | $AC55 | `LDA $18 / AND #$20` | Select — 1P/2P toggle |
| 0x30C93 | $AC83 | `JSR $AA7D` | `Title_3Glow` — the mute hook site |
| 0x30C96 | $AC86 | `LDA $18 / AND #$10` | Start — begin the game |

**Mute toggle.** The randomizer replaces the `JSR $AA7D` at 0x30C93 with a `JSR`
into a 22-byte routine in PRG025 free space (CPU $D519, file 0x33529), which
tail-jumps back to `Title_3Glow` — so the '3' still glows, its `RTS` returns to
the menu, and Start is untouched. The routine tests B via `BIT $18` (B is bit 6,
which `BIT` copies straight into V), then reads `SndCur_Music2` ($04E5) to decide
direction: non-zero means a Set-2 track is audible, so it queues `MUS1_STOPMUSIC`
($80) to `Sound_QMusic1` ($04F4); zero means silence, so it re-queues the seeded
track to `Sound_QMusic2` ($04F5). Because `MUS1_STOPMUSIC` runs through
`Music_StopAll`, which zeroes `SndCur_Music2`, the engine's own state *is* the
mute flag and no RAM byte is spent on it. The two queues being adjacent is what
lets a single `STA $04F4,X` with X as a 0/1 selector serve both paths.

The mute persists because the attract-mode patch below holds `$E1` at 0 — without
it the menu would reset roughly every 20 × 96 frames (~32 s) and the intro-skip
routine would re-queue the track. See `title_screen.rs::mute_routine`.

### Attract-Mode Demo Trigger (PRG024)

While the 1P/2P menu sits idle, a two-stage countdown decrements each frame:
`Title_Do1P2PMenu` (CPU **$AC35**, file **0x30C45**) does `DEC $E0` at CPU $AC42
(low byte, reloads to 0x60) and, on rollover, `DEC $DF` (high byte, seeded to
0x14 at CPU $AC28 / file 0x30C38). When `$DF` hits zero it runs
`LDA #$FF / STA $E1` at CPU $AC4E — the `#$FF` operand is at file **0x30C5F**. A
later check at CPU **$A979** (file 0x30989) reads the flag:

```
$8979:  A5 E1        LDA $E1
$897B:  F0 03        BEQ +3
$897D:  4C AF A8     JMP $A8AF   ; start recorded demo playback
```

`$E1` is written only at the timer site and read only here. Patching the operand
at 0x30C5F from `0xFF` to `0x00` keeps `$E1` clear, so the `BEQ` is always taken
and the demo never starts — the menu holds indefinitely. Applied by
`title_screen.rs::write_seed_hash` (`DEMO_TRIGGER_OPERAND_OFFSET`).

---

## Autoscroll Disable

Disabling autoscrollers requires far more than removing the D3 autoscroll objects. The reference patch `patches/Super_Mario_Bros_3_NoAutoscrolls(Except 5-9).ips` (65 records, 662 bytes) makes changes across five ROM regions:

### 1. Enemy/Object Data (0x0BFD8–0x0E00D)

**D3 autoscroll removals** — 14 offsets set to 0x00:
`0x0CA74, 0x0CB63, 0x0CC44, 0x0CD28, 0x0CDD3, 0x0CF51, 0x0D6B7, 0x0D72D, 0x0D768, 0x0D7A9, 0x0D878, 0x0D92D, 0x0D980, 0x0DA15`

**NOT removed:** Level 5-9 parabeetle ride at `0x0CECE` (required for level to function — no ground without autoscroll).

**Airship enemy data rewrites** — enemies repositioned/replaced for free-scroll play. Large multi-byte patches at: `0x0CC6C` (4B), `0x0CDE7` (7B), `0x0CE9A` (10B), `0x0D6DB` (9B), `0x0D6EA` (18B), `0x0D789` (6B), `0x0D7B3` (5B), `0x0D7CA` (45B), `0x0D7FD` (5B), `0x0D825` (18B), `0x0D849` (6B), `0x0D858` (6B), and others. These provide new cannon, fire jet, and enemy configurations designed for player-controlled scrolling.

**Autoscroll type change:** `0x0D8DF` changed to `0x50` (converts one airship-path autoscroll to horizontal).

**Segment terminators:** `0x0CFE3`, `0x0D038`, `0x0D103` — restructure enemy data segments.

### 2. Level Pointer Table Redirects (PRG012: 0x18010–0x1A00F)

Each W1–W7 airship gets three pointer table changes (ByRowType, ObjSets, LevelLayouts) to load the rewritten enemy/layout data:

| World | ByRowType | ObjSets | LevelLayouts |
|-------|-----------|---------|--------------|
| W1 | 0x19449 = 0x8A | 0x19484 = [0xEA, 0xD6] | 0x194AE = [0xB7, 0xAD] |
| W2 | 0x194DE = 0x6A | 0x19560 = [0x1C, 0xD7] | 0x195BE = [0xAB, 0xAE] |
| W3 | 0x19609 = 0x8A | 0x196A2 = [0x57, 0xD7] | 0x1970A = [0x09, 0xB0] |
| W4 | 0x1971A = 0x6A | 0x19764 = [0x98, 0xD7] | 0x197A8 = [0x3A, 0xB1] |
| W5 | 0x19807 = 0xAA | 0x1987E = [0xA6, 0xD6] | 0x198D2 = [0x97, 0xAC] |
| W6 | 0x19919 = 0x6A | 0x199C0 = [0xE5, 0xD7] | 0x19A32 = [0xB3, 0xB2] |
| W7 | 0x19A69 = 0x9A | 0x19AF0 = [0x14, 0xD8] | 0x19B4C = [0x89, 0xB4] |

### 3. Level Layout Data (Pipe/Water region)

New tile generator data written for reworked airship geometry:
- `0x24DE0` — 28 bytes: repeated metatile pattern (airship deck sections)
- `0x24E6A` — 85 bytes: platform/geometry data (repositioned platforms and structures)

### 4. Airship Level Headers (Ship data: 0x2EC07–0x30005)

For each W1–W7 airship, byte4 (Y-start) and byte5 (X-start) are patched:

| World | Offset | byte4→ | byte5→ | Notes |
|-------|--------|--------|--------|-------|
| W1 | 0x2ECAD | 0xAA | 0x0A | Y-start=5, X-start=0 |
| W2 | 0x2EDCD | 0xAA | 0x0A | |
| W3 | 0x2EEC1 | 0xAA | 0x0A | |
| W4 | 0x2F01F | 0xAA | 0x0A | |
| W5 | 0x2F150 | 0xAA | 0x0A | |
| W6 | 0x2F2C9 | 0xAA | 0x0A | |
| W7 | 0x2F49F | 0xAA | 0x0A | |

**Extra headers:**
- `0x23162` = 0xAC, `0x23B00` = 0xAC — fortress sub-area byte4 (set Y-start bit 5)
- `0x2F62E` = 0x0A, `0x2FC2C` = 0x0A — ship sub-area byte5 (clear X-start bits)

### 5. PRG030 Code Patch

`0x3D7AD` = 0x80 — disables scroll-path camera logic in the game engine.

### Key Insight

Simply removing D3 objects and patching headers is insufficient. Without the enemy data rewrites and pointer redirects, airship levels exhibit broken behavior: the camera scrolls right with no Mario on screen and visual glitches occur. The header patches (byte4/byte5) only work correctly in conjunction with the full set of enemy repositioning and level layout changes. W8 auto-scrolling levels (tanks, battleship, airship) work with D3 removal alone because the PRG030 code patch at `0x3D7AD` handles their scroll behavior separately.

---

## Pipe Destination Tables & Pipe Shuffle

### Pipe Destination Tables (PRG002)

Four parallel tables of 24 bytes each, used by `OBJ_PIPEWAYCONTROLLER` (enemy object 0x25) to determine where Mario exits a pipe transit level on the overworld map.

| Table | ROM Offset | Contents |
|-------|-----------|----------|
| MapXHi | `0x046AA` | Screen number (packed nibbles) |
| MapX | `0x046C2` | Column within screen (packed nibbles) |
| MapY | `0x046DA` | Row nibble = grid_row + 2 (packed nibbles) |
| MapScrlXHi | `0x046F2` | Scroll screen (packed nibbles); bit 3 = center flag (adds 128px to `Horz_Scroll`). Vanilla: A=0, B=1 always. Pipe shuffle sets equal to MapXHi (no center) — the 128px offset assumes hand-tuned positions and causes camera misalignment when pipes land at screen boundaries |

Each byte packs **two** endpoint values as nibbles:
- **Upper nibble** = "A" endpoint (left pipe in transit level)
- **Lower nibble** = "B" endpoint (right pipe in transit level)

The game selects which nibble to use based on Mario's position within the pipe transit level (left half → upper nibble, right half → lower nibble).

### Dest Index → World Mapping

| Dest | World | Dest | World | Dest | World |
|------|-------|------|-------|------|-------|
| 0x01 | W2 | 0x08 | W7 | 0x0F | W8 |
| 0x02 | W6 | 0x09 | W7 | 0x10 | W8 |
| 0x03 | W6 | 0x0A | W7 | 0x11 | W8 |
| 0x04 | W7 | 0x0B | W7 | 0x12 | W3 |
| 0x05 | W7 | 0x0C | W8 | 0x13 | W3 |
| 0x06 | W7 | 0x0D | W8 | 0x14 | W3 |
| 0x07 | W7 | 0x0E | W8 | 0x15-0x16 | W4 |
| | | | | 0x17 | W5 |

Pipe pair counts: W1=0, W2=1, W3=3, W4=2, W5=1, W6=2, W7=8, W8=6.

### Pipe Transit Levels

Pipe transit levels use **tileset 14** and are identified by `entry.tileset == 14` in the pointer tables. Each transit level is a single-screen underground passage. The pipe controller object is stored in enemy data as: `01 25 02 XX FF` where XX = dest index.

Transit level layout data is chained: entry A's area2 = entry B's area1, creating a bidirectional connection. Layout byte5 bit 6 controls pipe direction (0x04 = left-to-right, 0x44 = right-to-left).

### Pipe Shuffle Algorithm

The pipe shuffle randomizes where pipe endpoints appear on each world's overworld map while ensuring all critical locations remain reachable.

**Progressive placement:**

1. **Open gaps**: Simulate post-fortress state by replacing gap tiles (locks → $46, bridges → $45, water gaps → $B3, sky gaps → $45)
2. **Remove pipes**: Replace all pipe tiles with junction tile ($47)
3. **Walk**: BFS from START tile to find initial reachable nodes
4. **Place pairs**: For each pipe pair (in random order):
   - If all nodes reachable → place both endpoints randomly among available reachable positions
   - Otherwise → place one endpoint in a reachable position, the other in an unreachable position (prioritizing components containing must-reach positions like airships and Bowser's castle)
5. **Re-walk** after each placement to update reachable set

**ROM patching:**

After placement, the algorithm patches the ROM:

1. **Entry swaps**: For each pipe that moved, swap its pointer table entry (ByRowType, ByScrCol, ObjSets, LevelLayouts) with the entry at the target position. The tileset nibble stays with its entry (travels with the level data); only the row/screen/col position is swapped.
2. **Dest table updates**: Write new endpoint positions as packed nibbles to all 4 destination tables.
3. **Pointer table re-sort**: Re-sort all entries by (screen, row_nib, col) because the game's lookup scans entries sequentially from `InitIndex[screen]`, matching row first then column. Also rebuilds the InitIndex table with correct per-screen offsets.

### InitIndex Table

The InitIndex master table at `0x193DA` contains 9 word pointers (8 worlds + warp zone). Each points to a per-world sub-table stored just before ByRowType in ROM. Each sub-table has one byte per screen, giving the offset into ByRowType where that screen's entries begin.

To compute the InitIndex file offset for a world:
```
init_ptr = read_word(rom, 0x193DA + world_idx * 2)
init_file = 0x18010 + (init_ptr - 0xA000)
```

**Important:** PRG012 is loaded at CPU `$A000-$BFFF` during the map screen, so the CPU addresses in the master table are in the `$A000+` range. The file offset formula uses `- 0xA000`, NOT `- 0x8000`. Each sub-table is always 4 bytes; unused screens (beyond the world's actual screen count) should be set to N (entry count) as a sentinel.

### Map Walker Movement Model

The game moves the player 2 tiles at a time on the overworld: from a **node** tile, through an intermediate **path** tile, to the next **node** tile. The path tile must be valid for the movement direction:

- **Horizontal** (left/right): `{$45, $B2, $B3, $AC, $B7, $B8, $DA, $B9, $E6}`
- **Vertical** (up/down): `{$46, $B1, $AA, $AB, $B0, $DB, $BA}`

Background tiles `{$B4, $FF, $02}` block movement to the destination node.

Pipes create **bidirectional teleport edges** between two node positions, bypassing the path tile check.

### Two-Player Map Battle Trigger (PRG010)

In 2-player mode both players share one loaded map, with each player's position held
in parallel per-player arrays (`World_Map_Y` `$75,X`, `World_Map_XHi` `$77,X`,
`World_Map_X` `$79,X`, where X is the player index). When the current player presses A
while standing on the **same tile** as the other player, the game launches the
two-player Battle Game (a Mario Bros. style versus stage).

**Trigger routine `PRG010_CE78` — CPU `$CE78`, file `0x14E88` (byte-verified):**

```
PRG010_CE78:
  LDA $F5 / ORA $F6 / AND #$80 / BEQ ...   ; either controller pressed A?
  LDX $0726          ; X = Player_Current (0=Mario, 1=Luigi)
  TXA / EOR #$01 / TAY   ; Y = the OTHER player
  LDA $0736,Y / CMP #$FF / BEQ ...   ; skip if other player is dead (lives $FF)
  LDA $77,X / CMP $0077,Y / BNE ...   ; XHi match?
  LDA $75,X / CMP $0075,Y / BNE ...   ; Y match?
  LDA $79,X / CMP $0079,Y / BNE ...   ; X match?
  LDA #$12 / STA $1D    ; Map_Enter2PFlag = $12 (enter 2P Vs)
PRG010_CEA7:            ; CPU $CEA7, file 0x14EB7
  LDA #$10 / STA $0729  ; Map_Operation = $10 (begin "enter level" effect)
```

Sits immediately after the level-entry gate at `$CDF8` (file `0x14E08`).
`Map_Enter2PFlag` (`$1D`) = `$12` tells the level loader to spawn the versus stage
instead of a normal level.

**Downstream (from southbird disasm `prg009.asm` / `prg010.asm`, not byte-verified):**
the battle resolves in PRG009's Vs-mode code (`Vs_EndGame` ~CPU `$B3D1`, coin-race win
condition) and records the loser in `Map_PlayerLost2PVs`. On return to the map the
loser is bumped back to their prior tile via the **skid-back** mechanic
(`Map_Player_SkidBack,X`, driven by `Map_Operation = $0F`); turn ownership is
`Player_Current` `$0726`.

**Softlock note:** this can *only* fire when both players occupy the same tile, so it
is **not** a rescue for a player stranded across water (e.g. a mis-parked `8s are Wild`
canoe) — the two players cannot be on the same tile across the gap. It does confirm the
map view + its map objects (including the shared canoe) are common to both players, not
per-player.

---

## Big ? Block Bonus Rooms

### Vanilla Behavior

When Mario hits a Big ? Block (objects 0x94–0x9A), the game transfers to a bonus room
via `LevelJct_BigQuestionBlock` at ROM **0x349F9** (PRG026, CPU $A9E9). This routine
uses `LDY World_Num` to select from per-world bonus room pointer tables.

**Per-world bonus room tables (PRG026, 8 entries each, indexed by World_Num 0–7):**

| Table | ROM Offset | Contents |
|-------|-----------|----------|
| Layout pointers | 0x3491B | 8 words: level layout CPU addresses per world |
| Enemy pointers | 0x3492B | 8 words: enemy data CPU addresses per world |
| Tileset IDs | 0x3493B | 8 bytes: tileset for each world's bonus room |

### Problem with Level Shuffle

When levels are shuffled across worlds, the Big ? Block bonus room selection breaks.
A level originally from W3 that gets shuffled into W6 will load W6's bonus room instead
of W3's, because the game indexes by the current `World_Num` ($0727), not by the level's
identity.

Two complications:
1. `Level_ObjPtrOrig` ($7EBB/$7EBC) gets overwritten by `Level_JctInit` during sub-area
   junction processing. By the time `LevelJct_BigQuestionBlock` runs, the original entry
   obj_ptr is gone.
2. PRG030's level init at $8948 checks `CPY #$07` (W8) and for W8 specifically overwrites
   `$65/$66` and `$7EBB/$7EBC` with a hardcoded `$C033`, destroying the real obj_ptr
   before any bank-specific save code can run.

### Two-Part Patch

**Part A — Save entry obj_ptr to scratch RAM (PRG030, fixed bank)**

During level init in PRG030 (always loaded), save the real obj_ptr from `$65/$66` to
scratch RAM at $7EB4/$7EB5 before the W8-specific overwrite can destroy it. Using the
fixed bank ensures this fires for ALL entry paths — normal tile entry, army sprite
encounters, and any other mechanism.

Hook point: ROM **0x3C955** (CPU $8945) — replaces `STA ClearPattern` (3 bytes)
with `JSR $9F2C`. The `CPY #$07` that follows is the Toad House test
(`Level_Tileset == 7`), whose branch overwrites the object pointer with TOADO;
an earlier version of this hook sat over that test and called it the W8 check.

Subroutine at ROM **0x3DF3C** (PRG030 free space, CPU $9F2C), 20 reserved, 19 used:

```
STA ClearPattern   ; (displaced)
LDA $65            ; real obj_lo (before the Toad House overwrite)
STA $7EB4          ; scratch: saved entry obj_lo
LDA $66            ; real obj_hi
STA $7EB5          ; scratch: saved entry obj_hi
LDA #$00
STA BigQBlock_GotIt ; the Big ? mask lasts one visit, not one world
RTS
```

**Part B — Two-pass lookup replaces World_Num indexing (PRG026)**

Hook point: ROM **0x349F9** — replaces `LDY $0727` (3 bytes) with `JSR $B5AD`.

Lookup routine at ROM **0x355BD** (PRG026 free space, CPU $B5AD), 106 bytes. (Moved
off the old 0x35530/$B520 slot — the 66-byte single-pass version couldn't grow, as
`mystery_anchor` sits immediately after it.)

The room a bonus pipe opens is a property of the *area you're standing in*. The
routine scans the obj_ptr table against two sources, in order:

1. **`Level_ObjPtrOrig` ($7EBB/$7EBC)** — the obj_ptr of the current area.
   `Level_JctInit` writes each area's `Level_AltObjects` here on every junction,
   so under lobby (antechamber) shuffle — where you reach 5-2/6-9's content
   through a *foreign lobby* — the bonus pipe still resolves by the room you're
   actually in, not the entered tile. **This is the lobby-shuffle-aware pass.**
2. **Frozen map-entry ptr ($7EB4/$7EB5)** — saved by Part A before the W8 code
   clobbers `Level_ObjPtrOrig` to $C033. Covers 8-1 and any pipe hit in a
   sub-area whose obj_ptr isn't in the table but whose *entry* is.
3. **`LDY $0727` (World_Num) fallback** — vanilla default, last resort.

Pass order matters: under lobby shuffle the frozen ptr is the *lobby's*, so
scanning it first would drop to World_Num and load a garbage room.

**Obj_ptr → room index mapping table (13 entries):**

| Area | Obj Hi | Obj Lo | Room | Notes |
|------|--------|--------|------|-------|
| 3-5 | $CD | $EB | 2 | W3 |
| 3-9 | $C3 | $8F | 2 | W3 |
| 4-F2 | $D5 | $08 | 3 | W4 |
| 5-2 (entry) | $C8 | $BE | 4 | W5 — its block is here |
| 5-5 | $CB | $0A | 4 | W5 |
| 6-3 | $CA | $8E | 5 | W6 |
| 6-9 (entry) | $CD | $2D | 5 | W6 |
| 6-10 | $CC | $E8 | 5 | W6 |
| 7-F1 | $D4 | $E4 | 6 | W7 |
| 7-8 | $C3 | $2D | 6 | W7 |
| 8-1 | $C4 | $24 | 7 | W8 |
| 5-2 (sub-area) | $CE | $4B | 4 | belt-and-suspenders |
| **6-9 (interior)** | **$C6** | **$0E** | **5** | 6-9's block lives here, not its entry — needed so lobby-shuffled 6-9 resolves via `ObjPtrOrig` |

Room indices are 0-indexed (= World_Num 0–7). W1/W2 have no Big ? Block rooms, so
they use the World_Num fallback. The last two rows are the antechamber levels
whose content is reachable through a foreign lobby: they must resolve by the
current area (pass 1), because the frozen entry (pass 2) is the lobby, not them.

**The other half of the lobby-shuffle fix lives in `antechambers.rs`:** the shuffle
must NOT rewrite a junction command that seeds a bonus room's arrival slot. 5-2's
slot-4 command `0x1A807` is that slot, so it's excluded from 5-2's rewritten
junctions (only its front door `0x1A804` is rewritten). Without that, a hosting 5-2
drops you into its bonus room at a corrupted position (a void), independent of the
room-*selection* table above.

### Bonus Room Enemy Data (PRG006)

The 8 per-world bonus room enemy/object data segments are stored **inside** the main
enemy data region (PRG006, file offsets 0x0BFD8–0x0E00D). The enemy pointer table at
0x3492B contains CPU addresses in the $C9xx range (PRG006, CPU $C000–$DFFF), which map
to file offsets in the 0x0C9xx range.

**Per-world bonus room enemy data offsets:**

| World | CPU Addr | File Offset | Notes |
|-------|----------|-------------|-------|
| W1 | $C976 | 0x0C986 | |
| W2 | $C978 | 0x0C988 | |
| W3 | $C97D | 0x0C98D | |
| W4 | $C988 | 0x0C998 | |
| W5 | $C990 | 0x0C9A0 | |
| W6 | $C998 | 0x0C9A8 | |
| W7 | $C9A3 | 0x0C9B3 | |
| W8 | $C9AB | 0x0C9BB | |

Each bonus room's enemy data contains Big ? Block IDs (0x94–0x9A) that determine the
powerup the player receives. The visual block ID placed in the level is cosmetic only —
the actual powerup comes from this bonus room data.

**Critical**: The entire range 0x0C986–0x0C9C2 must be excluded from Big ? Block
randomization. If the randomizer scans the enemy data range for Big ? Block IDs to
shuffle, it will find and corrupt these bonus room entries, scrambling which powerup
each world's bonus room gives.

---

## Sources

- [Data Crystal ROM Map](https://datacrystal.tcrf.net/wiki/Super_Mario_Bros._3/ROM_map)
- [Data Crystal RAM Map](https://datacrystal.tcrf.net/wiki/Super_Mario_Bros._3/RAM_map)
- [Data Crystal Notes](https://datacrystal.tcrf.net/wiki/Super_Mario_Bros._3/Notes)
- [Southbird SMB3 Disassembly](https://sonicepoch.com/sm3mix/disassembly.html)
- [captainsouthbird/smb3 GitHub](https://github.com/captainsouthbird/smb3)
- [esc0rtd3w hacking_notes.txt](https://github.com/esc0rtd3w/nes-rom-tools/blob/master/super-mario-bros-3/docs/hacking_notes.txt)

### World-map graphics: CHR banks and unused metatiles

*(Measured 2026-09-05 by scanning the ROM, for the world-maze wand gate.)*

**The map's BG CHR is the same for all eight worlds.** `PRG030`'s map entry
("Load world map graphics") sets `PatTable_BankSel = $14` and `+1 = $16`, so
metatile quadrant index `i` resolves as:

| index | 1KB CHR page | file offset |
|---|---|---|
| `$00-$3F` | `$14` | `0x40010 + 0x14*0x400 + i*16` |
| `$40-$7F` | `$15` | … |
| `$80-$BF` | `$16` | … |
| `$C0-$FF` | `$17` | … |

Per-world variation on the map is **palette only** (`Map_Tile_ColorSets`); no
per-world BG bank swap exists. Map object *sprites* are a different set, pages
`$20-$23`.

**The lower half of that CHR animates.** *(Measured 2026-10-02.)* The table
above is only frame 0. `Map_DoAnimations` (`prg011.asm:4894`) rewrites
`PatTable_BankSel` (the 2 KB bank behind CHR indices `$00-$7F`) on a per-world
timer (`Map_AnimSpeeds`). It cycles through `Map_AnimCHRROM`: `$14, $70, $72,
$74`. The upper half, `$80-$FF` (`PatTable_BankSel+1 = $16`), never changes.

- **111 of the 128 lower-half tiles differ between frames.** That includes every
  quadrant of the spiral `$5F` (`$60-$63`), the large fortress `$6A`
  (`$64-$67`) and W8's `$61` (`$50-$53`). The 17 that hold still across all
  four banks include `$68-$6B` (measured by comparing the four banks byte for
  byte).
- **World 5 and the W8 final screen are frozen on frame 0**: `Map_DoAnimations`
  loads Y = 0 for both and skips the timer.
- **A new metatile built from lower-half CHR animates whether you want it to or
  not**, and one that mixes halves animates only in those quadrants.
  `patch_metatile_6a_freeze` exists because `$6A` needed to stand still. When
  composing a tile from borrowed quadrants, prefer `$80-$FF`.

**Map palette 0 is the same in every world: `$0F $0F $30 $3C`.** The first
four bytes of every `PalSet_Maps` row (`prg027.asm:1460`) are identical, so
page `$00-$3F` tiles (the level panels) do not take a world's colours.
**Index 1 is `$0F`, the same black as the background**, which leaves three
visible colours: black, white and light cyan. Art painted in index 1 (fort
walls, the castle base `$C9`) goes solid black in page 0. A page-0 copy of a
page-1 or page-3 building therefore reads as a silhouette, not a recolour,
which ruled page 0 out for the away-fortress variant (2026-10-02).

**Palette 0 is not spare, and index 1 is its busiest slot** (probed
2026-10-23 with `testrom --map-color`, screenshots from the headless Mesen
core). Every `PalSet_*` set in the ROM, not just `PalSet_Maps`, carries `0F 30
3C` in indices 1-3 of sub-palette 0, because it is also the status bar's
palette (`prg026.asm:843`, "Ensure status bar color in there!"). What each
slot paints on the map screen:

| Slot | Paints | Measured how |
|---|---|---|
| index 1 (`$0F`) | the level panels' black body (about 140 of 256 pixels per panel; index 0 is almost unused there), the whole band around the status bar, the border of the "WORLD N / MARIO × N" popup | set to `$24`, screenshot |
| index 2 (`$30`) | the panels' white frame and digit | CHR pixel count only |
| index 3 (`$3C`) | the flag on every level panel, the status bar's box outlines and the three card slots | set to `$2A`, screenshot |

Paths, nodes and scenery are unaffected. While the item menu opens, a capture
showed vanilla colours in both probes, so the menu loads palette 0 from
another source; a recoloured palette 0 would likely flash back to vanilla
there. That is one captured frame, not traced.

**What this did to the "page-0 path variant" idea (2026-10-23, parked).** A
path tile needs no new CHR to move to page 0: `$45` paints its ground in index
3 (the world's colour, from page 1), its stripe in index 1 (`$36`, every
world) and its edges in index 0; index 2 is unused. So a page-0 copy of
`$45`/`$46` on a free index (`$16`-`$3F`, outside `ML_RANGE`, unclaimed by the
lock allocator) would blend in if page 0 held the world's ground in index 3 and
a new stripe colour in index 1. The cost:

- **Index 3 = ground** tints the panel flags and the status bar outlines with
  the ground colour.
- **Freeing index 1** means repainting index 1 to index 0 (both black, so
  visually identical) in the panel CHR (`$8C`-`$8F`, `$BF`, the digits), the
  popup border CHR, and whatever tile fills the status bar band, whose bank was
  not identified. Of the panel CHR only `$BE` is shared with other pages
  (`$C2`-`$D6`), and it is solid index 2, so unaffected. The digit glyphs may
  also be nametable text; not checked. The alternative is to accept a per-world
  tint on the status bar band and the panel bodies.
- **The horizontal walk lists are full.** `Map_Object_Valid_Left/Right` are
  `45 B2 B3 AC B7 B8 DA B9 E6`, no duplicates. `Down/Up` are
  `46 46 46 B1 AA AB B0 DB BA`, so `$46`'s two extra copies are two spare
  vertical slots. A new horizontal path byte needs a relocated list or a lost
  entry.
- Not verified: that the page-0 threshold `$03` never matters for a path byte
  (it should not, since a path cell is never stood on).

**Unused capacity, measured against all eight world grids:**

- 139 of the 256 tile bytes appear in some world's grid; **117 are unused**.
- 215 of the 256 CHR indices are referenced by some metatile; 41 are drawn but
  referenced by none — and those 41 are the alphabet, the digits, and a few
  fragments (`4E`, `6A`, `6B`, `80-83`, `A0-A3`, `FB`). They are drawn by
  nametable text, not by metatiles, so they are **not** free CHR slots without
  a further check.
- Of the unused tile bytes, 28 carry a 2x2 graphic no used tile shares. Two of
  those are complete authored graphics replicated at all four palette pages and
  used nowhere: `0x00/0x40/0x80/0xC0` (CHR `88 89 8A 8B`) and
  `0x01/0x41/0x81/0xC1` (CHR `DC DD DE DF`). Both are cut *terrain* pieces — a
  diagonal and a corner-with-blocks — not the unused skull the wiki documents,
  which is not present in the map BG bank at all.
- **An unplaced metatile does not free its CHR** (checked 2026-09-07). Those
  same eight patterns are `Map_PanelCompletePats` (`prg011.asm:1650`): `88 89
  8A 8B` is the Mario-complete panel and `DC DD DE DF` the Luigi one, written
  straight into `Graphics_Buffer` by the level-clear FX without ever going
  through a metatile. Freeing CHR in this bank requires checking direct pattern
  writes and nametable text, not just metatile references.

**`0xE2` — the Dark Land wall.** Palette page 3, CHR quadrants `6C 6D / 6E 6F`,
blocks all four movement directions, member of no behavior registry, used 155
times in World 8. Cloning its four quadrant entries onto an unused page-3 byte
yields a pixel-identical wall with a distinct identity — which matters because
`Map_Removable_Tiles` membership is what makes a cell *completable*, and hence
what sizes the world-maze packed completion store.

## The King and Toad rescue screen (PRG027)

### The king's appearance is indexed by `World_Num`, not by the Koopaling

`TAndK_DrawKingAndToad` loads `X` from `World_Num` (`$0727`) once and uses it
for everything about how the king looks (`prg027.asm:777`):

| Table | `prg027.asm` | What it selects |
|---|---|---|
| `KingPatternTable_ByWorld` | 632 | CHR page into `PatTable_BankSel+4` |
| `KingPatIndexOff_ByWorld` | 640 | offset into `King_Patterns` (`W1K_Pat`..`W7K_Pat`) |
| `KingAttr_ByWorld_Top` | 636 | sprite attribute, top half |
| `KingAttr_ByWorld_Bottom` | 637 | sprite attribute, bottom half |

Nothing about the Koopaling reaches this. Which king you see is a property of
the world you are standing in.

**Three lookups share that one byte, in the same frame.** The king's sprite
(above), the king-quote select hook (`LDY $0727`, see `king_quotes.rs`), and the
per-world Koopaling stomp threshold table (`LDY $0727`, see
`randomize_koopaling_hits`) all index `World_Num`. They therefore cannot
disagree with each other, whatever `world_order` or the world maze does to the
progression — which is what lets `king_quotes` bake a per-world line at
generation time and still have it arrive in the right king's mouth, with no
runtime state and no tracing of the world-number remap.

`ORACLE_WORLD` in `king_quotes.rs` relies on exactly this: pinning the world is
what pins the sprite.

### The letter is level data; its font is the status bar's CHR

`TAndK_FadeOutAndGetItem` notes it outright (`prg027.asm:142`):

```
; Set scroll up high (the letter is actually level data)
```

The king's letter text is drawn with tile values from `encode_char` in
`king_quotes.rs`: `'A'..'Z'` → `$B0..$C9`, `'a'..'p'` → `$D0..$DF`,
`'q'..'v'` → `$CA..$CF`, then `w x y z` at the scattered `$81 $88 $8C $8F`, and
punctuation at `$9A , $E9 . $AB ' $EA ! $EB ?`. **There are no digits**, and the
scattered tail suggests the set was scavenged from whatever glyphs existed
rather than read off a proper font block.

**Located 2026-11-04:** the glyphs are in 1 KiB CHR pages `$5E`–`$5F`, the
pair `StatusBarMTCHR_0800` loads for tiles `$80`–`$FF` (see the status-bar
section below). A text byte `b` is CHR tile `$5E*64 + (b & $7F)`, at file
offset `0x40010 + tile*16`. Letter pixels are colour 0 on a colour-3 box. The
web app's `renderText` (`web/chr.js`) draws the page header from it, and found
the location by rendering all of CHR to sheets and looking, not by tracing
banks. `$9F` is a `3`, drawn one pixel lower than the letters. No other digit
has been checked yet; rendering page `$5E` answers that.

The four approaches that failed on 2026-09-13 stay recorded so they are not
repeated:

1. *Assume a flat BG pattern table.* Rendering tile `$B0` at `page*4096 + 0xB0*16`
   for every 4 KiB CHR page gives no letterform.
2. *Assume MMC3 2 KiB granularity.* Tile `$B0` would sit at `+0x300` inside the
   2 KiB bank mapped at `$0800`; scanning every 2 KiB-aligned candidate gives no
   letterform either.
3. *Follow the banks the screen actually loads.* `TAndK_WaitForA`
   (`prg027.asm:190`) sets `PatTable_BankSel+3/+4/+5` to `$05`/`$24`/`$25`, and
   every byte `encode_char` emits falls in tiles `$80..$FF`, which banks `$24`
   and `$25` should cover at 1 KiB granularity. Rendering them shows level
   tileset graphics, not letters.
4. *Brute force.* Scanning all 8192 CHR tiles for a run of ≥ 26 consecutive
   font-shaped glyphs (2-colour, plausible ink density) finds only a filler `X`
   pattern at CHR offset `0x16940`.

Approach 3 looked in the wrong banks: the font comes from the status bar's
pages, not the letter screen's own.

## World-map tile behavior registries

*(Measured 2026-09-07 while scoping hint-bearing lock variants. Every address
here was read back out of the ROM, not taken from the disassembly alone.)*

A world-map tile byte has no single "type". Its behavior is **membership in
several independent registries**, and unlocking an unused tile byte for a new
role means adding it to the ones that role needs and keeping it out of the rest.

| registry | location | governs |
|---|---|---|
| metatile quadrants | PRG012, 4 planes of 256 from `0x18010` | the 2x2 graphic; order is UL, LL, UR, LR |
| palette | top 2 bits of the tile index | fixed by the index — not separately editable |
| `Map_Object_Valid_Left/Right/Down/Up` | `$D248`, file `0x15258`, 4 × 9 bytes | walkability per direction |
| `Tile_Attributes_TS0+4` → RAM copy | see below | "enterable", and whether a clear FX plays |
| `Tile_Attributes_TS0+0` | ROM `$A400`, file `0x18410` | M/L flip on map reload |
| `Map_Completable_Tiles` | `$A447`, file `0x18457`, 5 bytes | re-admits below-threshold tiles to the M/L flip |
| `Map_ForcePoofTiles` | `$A9D5`, file `0x169E5`, 5 bytes | re-admits them to the clear FX |
| `Map_Removable_Tiles` / `Map_RemoveTo_Tiles` | `$A437`/`$A43F`, files `0x18447`/`0x1844F`, 8 + 8 | obstacle → what it becomes |
| `Map_CompleteTile` | `$A9CA`, file `0x169DA`, 11 bytes | the immediate clear replacement (M/L panels, fortress rubble) |
| `Map_NoLoseTurnTiles` | PRG011 | 2P turn behavior |

### `Tile_Attributes_TS0` is two rows, and they live in different storage

`$A400` holds eight bytes: `03 67 BF E9 03 67 BF E9`. Four thresholds indexed by
`tile >> 6`, twice. The duplication looks redundant and is not — the two rows
answer different questions, and are **read from different places**:

- **`+0`, straight out of ROM.** One consumer: `prg012` at `$A545`
  (file `0x18555`), `DD 00 A4 B0 26` = `CMP $A400,X` / `BCS`. This is the
  reload's "flip this completed tile to an M/L marker" test.
- **`+4`, via the RAM copy at `$7E94-$7E9B`** (`Tile_AttrTable`, filled by the
  per-tileset copy loop at `prg030.asm:3597`). Four consumers read
  `$7E98,Y`: PRG010 `$CDF8` (file `0x14E08`), PRG010 `$CEDC` (file `0x14EEC`,
  the "press A enters a level" test), PRG011 `$AA14` (file `0x16A24`, which
  clear FX plays), and PRG011 `$B425` (file `0x17435`, purpose not identified).

So the M/L rule and the enterable rule are cleanly separable: changing ROM
`$A400..$A403` cannot affect level entry, because entry reads the RAM copy of
the other row.

The thresholds also explain why every *undefined* metatile index is above one:
those ranges were free precisely because nothing below the threshold was left.

**Free indices, per page (all four quadrants `$FF` and absent from all eight
vanilla grids):**

| page | palette | threshold | last real tile | undefined indices |
|---|---|---|---|---|
| 0 | 0 | `$03` | `$15` (unused panel variants) | `$16`–`$3F` (42) |
| 1 | 1 | `$67` | `$6A` `TILE_LARGEFORT` | `$6B`–`$7F` (21) |
| 2 | 2 | `$BF` | `$BF` `TILE_POOL` | none |
| 3 | 3 | `$E9` | `$EB` `TILE_ALTFORT` | `$EC`–`$FF` (20) |

Above its page threshold, vanilla places only: `$67` fort, `$68` 2-Pyramid,
`$69` 2-Quicksand (both real pointer-table entries — W2 entry 32 and 42), `$6A`
(unused), `$E9` W5 star, `$EA` Dark Land fill (67 uses), `$EB` alt fort. A tile
being above a threshold is often accidental — `$68`/`$69`/`$EA` are unwalkable
or non-completing, so the classification never fires.

**Turning a threshold into a range** unlocks the undefined tail of a page for
the *obstacle* role. `$A545`'s test is exactly five bytes, so
`JSR helper / BCS` splices in at the same size, and a helper of the form
`CMP UPPER,X / BCS no / CMP $A400,X / RTS` (11 bytes + a 4-byte bound table)
generalises it to all four pages. It changes only the M/L test, so nothing that
reads the RAM copy is affected. Shipped as `lock_keys::ML_RANGE` with bounds
`16 6A C0 E9`: **page 3's window is empty** (2026-10-18). `$E9` and `$EA` are
scenery, never a node, and `$EB` reaches the removable scan by name before this
test — but the maze's packed completion store owns a bit for every cell the
window admits, and a generated W6 with `$EA` ground overran its 48-byte plane
reserve (W7/W8 progress lost on a world swap). Not sufficient for a *node* tile (a warp pad,
say): a node is stood on, so it must also be non-enterable, which means either
a below-threshold index — what `TILE_TELEPAD` `$DF` does — or splicing the RAM
consumers, of which there are four.

### The removable pair

```
$A437  Map_Removable_Tiles   51 52 54 67 EB E4 56 9D
$A43F  Map_RemoveTo_Tiles    45 46 46 60 E3 DA 45 B3
$A447  Map_Completable_Tiles 50 E8 E6 BD E0
```

Index-paired, keyed by tile byte and not by lock instance — so several
obstacles may share a replacement (`$51`/`$56` both → `$45`), and a new obstacle
variant is a new row rather than a per-instance field.

- **Every pair preserves the top two bits.** `$54`→`$46`, `$E4`→`$DA`,
  `$9D`→`$B3` and so on all stay inside their palette page. This is load-bearing:
  the fortress FX queues only the four pattern bytes into `Graphics_Buffer` and
  never writes an attribute byte, so a pair that crossed pages would draw the
  revealed tile in the old palette until the next map reload.
- **The replacement must also match the corridor's orientation** —
  `Map_Object_Valid_*` decides whether the revealed tile is walkable in the
  direction the path runs.
- **The three tables are contiguous**, so none can be extended in place;
  expanding means relocating. Only three instructions in the ROM name the
  removable pair (`prg012.asm:342`, `:361`, `:368`), and the world-maze fortress
  FX reads a PRG011 mirror rather than these bytes at all, so the relocation is
  cheap. `LDX #$07` at file `0x1855A` sizes the vanilla scan.
- **All three lock tiles are the same graphic.** `$54`, `$56` and `$E4` share
  CHR quadrants `B6 B7 B8 B9`; `$54` and `$56` are pixel- *and* palette-identical
  and differ only in what they reveal. `$E4` differs only by palette page.

### What locks actually stand on, and why the lock tiles are allocated per seed

*(Measured 2026-09-30, #309.)* The tile under every lock the overworld writer
stamped, over 200 seeds of each mode (3,400 locks per mode):

| under the lock | standard | maze | page |
|---|---|---|---|
| `$45` / `$46` ground | 2,129 | 2,157 | 1 |
| `$B3` bridge | 776 | 758 | 2 |
| `$DB` sky vertical | 131 | 115 | 3 |
| `$B7` `$AA` `$AC` `$AB` `$B0` `$B8` `$B9` `$BA` | 277 | 253 | 2 |
| `$E6` hand trap path | 45 | 50 | 3 |
| `$DA` sky horizontal | 42 | 67 | 3 |

Vanilla's four obstacle rows can reveal only `$45`, `$46`, `$DA` and `$B3`, so
about 13% of locks used to open into the wrong tile — a bridge or an island
path became plain ground. `lock_keys::LockTiles` now allocates one byte per
distinct `(path, colour, digit, marked)` from page 1 `$6B`–`$7F` (tan) and page 3
`$EC`–`$FE` (sky; `$EB` is the away fortress, `$FF` a background
tile), and each allocated byte reveals exactly the path it stands on.
Allocation can never run out: a seed places at most 17 locks, and the smaller
pool has 19 bytes.

- **Page 2 has no free index for a lock**, so a lock on a page-2 path takes
  the colour it asked for in page 1 or 3, and the revealed path draws in that
  palette until the next map reload. `$80`/`$81` are the runtime completion
  panels, and `$B6` is the island blank tile (`THEME_ISLAND`), not a leftover.
- **A completable tile must never be revealed.** Opening a lock sets its cell's
  completion bit, so a revealed tile in `Map_Completable_Tiles` or a page's M/L
  window would come back as a Mario/Luigi panel on the next map load. `$E6` is
  the one that occurs; its locks reveal the plain `$45` instead.

### The away nub, and the fortress-clear tile pick

*(2026-10-02; `$EB` itself since the hints unification, 2026-10-05.)* With
hints on, every away fortress is `$EB` wearing CHR `$CD` in its lower-right
quadrant: the path-end nub vanilla draws in the lower-right of `$44`, `$66`
and seven more. Its lock wears the same nub unless a world digit owns that
corner (`away_family.rs`). Writing the nub into `$EB`'s own metatile is one
byte and needs nothing else: vanilla already crumbles, reloads and gates `$EB`
as a fortress. `$EB` keeps vanilla art whenever hints are off, because there it
is only a cosmetic pick.

**The retired `$EC` design, kept for its findings.** The nub first lived on a
separate tile, `$EC` (`$EB`'s quadrants plus the nub), which had to be taught
everything `$EB` gets for free:

- **Enterable and gating** come free: page 3's `Tile_AttrTable+4` threshold is
  `$E9`, so any tile at or above it behaves like `$EB` at `$CDF8`, `$CEDC`,
  `$AA14` and `$B425`. The last of those, unidentified before, is in the
  **hammer-bro march landing test** (`PRG011_B415` onward): a bro whose
  landing tile is enterable and whose `Map_March_Count` is `$20` has it raised
  to `$40` (more marching) instead of landing straight away.
- **Reload** of a byte past page 3's M/L window (`ML_RANGE_UPPER[3]` = `$EC`)
  goes through the removable table, so `$EC` needed its own row `$EC → $E3`,
  as `$6A` needs `$6A → $60`. Retiring it returned that row and gave `$EC` back
  to the sky lock pool.
- **The clear itself** is a hardcoded pick at `PRG011_AA8D` (file `0x16A9D`),
  26 bytes after the tile's `PLA`: `CMP #$67`/`#$6A` → X = 8 (rubble `$60`),
  `CMP #$EB` → X = 9 (alt rubble `$E3`), each with its own copy of the crumble
  sound store (`LDA #$01 / STA $04F3`); anything else keeps the quadrant/player
  X and becomes an M/L panel via `Map_CompleteTile`. Nothing else in the ROM
  branches into it. It fits a fourth fortress tile in place: send all of them
  to one tail that derives X from the tile's top bit (`ASL A / LDA #$04 / ROL A
  / TAX` → 8 or 9) and store the sound once, which frees exactly the four bytes
  a `CMP #$xx / BNE` needs. (`$EC` shipped that rewrite; it is vanilla again.)

### Duplicated and dead entries

- **`Map_ForcePoofTiles` (`$A9D5`) is byte-identical to `Map_Completable_Tiles`
  (`$A447`)**: `50 E8 E6 BD E0`. Two copies in two banks for two questions
  (PRG011 forces the clear FX, PRG012 forces the M/L flip), neither aware of the
  other. All five are *below* their page threshold, which is why the lists exist:
  without them a toad house would change tile with no FX at all.
- **`Map_CompleteTile[10]` is unreachable.** The 11 bytes at `$A9CA` are
  `00 01 40 41 80 81 C0 C1 60 60 E3`; the only `LDA Map_CompleteTile,X` in the
  ROM (`prg011.asm:1845`) is reached with X = quadrant/player (0-7), `#$08` for
  mini and large fortress, and `#$09` for alt fortress — never `#$0A`, so the
  `$E3` alt rubble entry is dead. Harmless in vanilla: `$60` and `$E3` have
  identical CHR quadrants, the attribute is not rewritten mid-effect, and the
  reload re-derives `$EB`→`$E3` from `Map_RemoveTo_Tiles`.
- **`$6A` `TILE_LARGEFORT` has no completion path.** `prg011` gives it the
  fortress crumble sound and `$60` rubble (`:1823`, `:1832`), but `prg012`'s
  reload special-cases only `TILE_FORT` and `TILE_ALTFORT` (`:348`), and `$6A`
  is in neither `Map_Removable_Tiles` nor `Map_Completable_Tiles` — so it takes
  the threshold branch and reloads as an M/L panel. Vanilla never places it;
  this randomizer does (`FORTRESS_TILES`). **Fixed** — `lock_keys.rs`'s
  `REMOVABLE_PAIRS` carries the row pairing `$6A` → `$60` (large fortress →
  rubble).

---

## The status bar as a drawing surface (PRG026 / PRG030)

*(Measured 2026-09-17 while building the world-maze wand readout. Every offset
here was read back out of the ROM or rendered from its CHR; where a claim comes
from the disassembly alone it says so.)*

The world map's bottom bar is the only always-visible surface on the map, which
makes it the natural home for a readout. It is also more tangled than it looks:
two copies of its template, a mid-frame CHR swap, and a set of RAM buffers that
overwrite the templates immediately after they are drawn.

### Its CHR is not the map's CHR

The map loads BG pages `$20`-`$23`, but the bar is drawn during the MMC3 raster
split with **pages `$5C`-`$5F`**, from `prg031`:

```
; Set of pages "normal" IRQ sets when tileset is 0 (World Map) or 7 (Toad House)
StatusBarMTCHR_0000:	.byte $5c	; tiles $00-$7F
StatusBarMTCHR_0800:	.byte $5e	; tiles $80-$FF
```

Decoding bar art out of the map's own banks yields garbage; this is the mistake
to avoid. In `web/chr-viewer.html` the whole space is **page `0x17`** (CHR file
`0x57010`), and its intra-page tile numbers are exactly the bytes that appear in
`InvItem_Tile_Layout` — so the viewer's click preview, which renders
`(t, t+1, t+16, t+17)`, shows an inventory icon directly.

### Glyph inventory

Rendered from the ROM unless noted:

| Tiles | Glyph |
|---|---|
| `$F0`-`$F9` | digits 0-9. Every counter in the bar builds a digit as `$F0 + n` |
| **`$FA`** | **a slash.** Makes an "N of K" readout possible with no new CHR |
| `$FB` | `×` (per disassembly comment) |
| `$FC` / `$FD` / `$FE` | solid fills, colors 1 / 2 / 3. `$FE` is the blank |
| `$EC` / `$ED` | coin symbol / timer clock |
| `$EE` / `$EF` | power-meter arrow, glowing / dark (`StatusBar_Fill_PowerMT`) |
| `$70`-`$73` | "WORLD" as four packed tiles |
| `$74`-`$77` | the `<M>` and `<L>` pairs |
| `$78`-`$79` | "1UP" art. `$7A`, right after it, is solid colour 0; nothing has checked whether anything draws it, so it is **not** known to be free |
| `$E9` / `$EA` / **`$EB`** | `.` / `!` / **`?`** — the dialog-box font's punctuation (Wandom tried `$EB` and settled on `$FB` `×`, which matches the digits) |
| `$B0`-`$C9`, `$D0`-`$DF`, `$CA`-`$CF` | **a full dialog-box font**: A-Z, a-p, q-v (w/x/y/z scattered at `$81`/`$88`/`$8C`/`$8F`). `king_quotes::encode_char` is the authoritative map |

**Correction (2026-11-07): there *is* an alphabet in this page.** The earlier
claim here ("no alphabet; WORLD and M/L are word-glyphs, not a font") was made
from the bar's own art and missed that the dialog-box font shares the page —
rendering all 256 tiles of pages `$5C`-`$5F` shows it plainly. Two caveats
before spelling words on the bar: the font glyphs are drawn in **colour 0 on
colour 3**, where the bar's digits are colours 1/2 on 3, so they do not match
the digits and may be dim against the bar; and the letters are scattered
(see `encode_char`), so a word costs a lookup per character.

### Two template copies, and neither owns its cells

| Copy | File | VRAM | Used by |
|---|---|---|---|
| `Flip_MidTStatCards` | `0x34203` | `$2B20` | PRG026 item-box flip (map only) |
| `Flip_MidBStatCards` | `0x34227` | `$2B40` | ditto |
| `StatusBar` macro | `0x3C0C4` | `$2720` | `Video_DoStatusBarV`, vertical levels |
| `StatusBar` macro | `0x3C143` | `$2B00` | `Video_DoStatusBar` — **levels *and* the map** |
| `StatusBar` macro | `0x3C1C2` | `$2320` | `Video_DoStatusBarHM`, horizontal mirroring |

The map's entry path runs the `$2B00` expansion (`LDA #$02` / `JSR
Video_Do_Update`) and then **calls `StatusBar_UpdateValues`**, whose fills
overwrite the cells the template just painted. So editing a template is close to
useless for anything dynamic, and editing the `$2B00` copy is actively dangerous:
it is the typical *level* status bar as well as the map's.

> **A naming trap worth stating outright.** Every `JSR StatusBar_UpdateValues`
> lives in `prg030.asm`, which reads like "level code only". It is not —
> `prg030.asm` holds the world-map init too (`prg030:761`, immediately after the
> map's own `Video_Do_Update`). **A file or bank name in the disassembly is not a
> context**; trace the calling routine instead.

The map loop calls it again at `prg030:958`, but gated on `Map_Operation >= 2`
— when the map is *doing* something, not every frame. Anything wrong in those
cells therefore persists visibly until the player's next action.

### The lever: RAM buffers, not templates

`StatusBar_UpdateValues` runs five fills, each writing a small RAM buffer that is
then committed:

| Buffer | RAM | VRAM | Filled by |
|---|---|---|---|
| `StatusBar_PMT` | `$7F3E`-`$7F45` | `$2B28`-`$2B2F` | `StatusBar_Fill_PowerMT` — **no world-map branch**, always writes from `Player_Power` |
| `StatusBar_Score` | `$7F4A`-`$7F4F` | `$2B48`-`$2B4D` | `StatusBar_Fill_Score` |
| `StatusBar_Time` | `$7F50`-`$7F52` | `$2B51`-`$2B53` | `StatusBar_Fill_Time` |

`StatusBar_Fill_Time` (`$AF9D`, file `0x34FAD`) opens `LDA Level_Tileset` /
`BEQ Timer_NoChange` — commented "no timer on map EVER" — but that skips only
the **countdown**. `Timer_NoChange` (`$AFF0`, file `0x35000`) still runs
`LDX #2 / LDA Level_TimerMSD,X / ORA #$F0 / STA StatusBar_Time,X`. So the map's
clock digits are live output from stale level state, not leftover template data.

`StatusBar_Fill_Time` has **exactly one caller ROM-wide**, the last of the five
fills, at file `0x35466` — which makes a three-for-three `JSR` swap there total.

### Graphics_Buffer indexing

`Graphics_Buffer` is `$0301`; `Temp_Var9` (`$08`) holds the base index of the row
being drawn. For a copied template stream, **buffer index = payload index + 3**
(the two-byte VRAM address plus the length byte). Confirmed against vanilla:
lives are payload 5 → `Graphics_Buffer+8`, and vanilla's bytes there are
`$FE $F3`, a blank and a "3" — the three lives a new game starts with.

The item-box flip patches only some of the row it copies:

| Frame | Routine | Patches |
|---|---|---|
| 4 | `InvFlipFrame_DrawWorldCoins` | world number, coins at `+$15`/`+$16` |
| 5 | `InvFlipFrame_DrawMLLivesScore` | lives at `+8`/`+9`, six score digits at `+11`-`+16` |

Everything else in the row keeps whatever the template said — **including the
timer cells at `+$13`-`+$16`**. A value that lives in `StatusBar_Time` therefore
survives a map update but *not* an item-box flip, unless something carries it.

`InvFlipFrame_DrawMLLivesScore` sits at `$A3CD` (file `0x343DD`); its `JSR
StatusBar_Fill_Score` is at file `0x343F8`. That call is **inside vanilla's
opening-frame gate** (`LDA InvFlip_Frame / AND #$08 / BNE rts`, bytes
`29 08 D0 13`), which matters for anyone hooking it: while the box is opening,
`$2B52`/`$2B53` are the lower half of item slot 4.

### The item box is a poor drawing surface

| Table | CPU | File | Shape |
|---|---|---|---|
| `InvItem_Tile_Layout` | `$A27C` | `0x3428C` | 14 × 4 bytes (UL, UR, LL, LR) |
| `InvCard_Tile_Layout` | `$A2B4` | `0x342C4` | 4 × 4 bytes |
| `InvItem_Hilite_Layout` | `$A84C` | `0x3485C` | 14 × 2, the 8×16 highlight sprite |
| `InvItem_Pal` | `$A514` | `0x34524` | 14 × 1 |

Item `$0C` (warp whistle) is `04 05 14 15` — a vertical recorder with finger
holes, occupying the middle six columns and straddling both quadrant columns, so
it has no spare quadrant to hang a digit in.

Two findings that rule the box out for anything but static art:

- **Per-item color applies only to the highlighted slot.** `InvItem_Pal` feeds
  `Palette_Buffer+30` (`$07DF`, sprite palette 3) for the icon under the cursor.
  Every unhighlighted icon is a BG metatile in one shared palette, and the
  inventory's own video-update streams write only nametable bytes in
  `$2B00`-`$2B7F`. Recoloring one item means recoloring the whole bar.
- **There is no free art.** Every 2×2 in `$00`-`$7F` of page `0x17` that the item
  and card tables do not claim already holds something (`$26/$27/$36/$37`
  included), and the page is shared with the in-level status bar — so anything
  overwritten appears in every level too.

### Cells that cannot be reclaimed

The clock icon at `$2B50` is static in both template copies, but PRG030's
`$2B00` expansion is the level status bar as well, and `StatusBar_UpdTemplate`
(the stream `StatusBar_UpdateValues` commits, `vaddr $2B28` and `vaddr $2B45`)
is likewise shared. Blanking the icon in any of them removes it from every
level. A readout placed in these cells wears the clock whether it wants to or
not.

## The map→level entry transition, and the JP "box out" the US build removed

Entering anything from the world map runs a closing-box wipe before the level
loads. `Map_EnterLevelFX` (`$20`, zero page — shared with `Map_IntBoxErase`,
`Map_ClearLevelFXCnt` and `Map_ScrollOddEven`) is its state:

| value | meaning |
|---|---|
| 0 | not in a transition |
| 1 | boxing **in** — live in the US release |
| 2 | boxing **out** — Japanese version only, unreachable in the US build |

The two halves are split between the main loop, which computes what the border
should look like, and the NMI, which blits it:

* **Driver** — `PRG030_87BD` onward. It is reached from `PRG030_873F` when
  `Map_Operation >= $F` and `Map_Player_SkidBack` is zero, and it jumps
  **straight** to the box-in with no `Palette_FadeOut` first (the fade belongs to
  `PRG030_874F`, the skid-back / `Map_Operation = 4` path). Setting
  `Map_Operation = $10` is therefore what commits to the transition; that store
  lives at `PRG010_CEA7`.
* **Renderer** — `Map_EnterLevel_Effect`, PRG026 `$ACCB`-ish, called from the
  NMI's Update_Select "Normal" path at PRG031 `$F610`. The NMI banks PRG026 into
  `$A000` itself before the call, so the renderer is reachable regardless of what
  the main loop has mapped there.

### Pacing and geometry

`PRG030_87BD` initialises, at CPU `$882A` for the count:

```
Map_EntTran_Cnt   = $30   ; $0450 — 49 loop iterations, one WaitVSync each (~0.82s NTSC)
Map_EntTran_TBCnt = $1F   ; top/bottom strip, 32 tiles wide
Map_EntTran_LRCnt = $17   ; left/right strip, 24 tiles tall
Map_EntTran_BVAddrH/L[0..3]   ; per-edge VRAM address: top, bottom, right, left
```

`Map_EntTran_BorderLoop` (`$044F`) cycles 0-3, so **each edge is drawn and
advanced once every four frames** — about 12 steps per edge over the 49 frames.
The loop tail is `DEC Map_EntTran_Cnt` at CPU `$88A5` (file 0x3C8B5, exactly
three bytes), falling out at `PRG030_88AD`, "Completed the entrance transition".

The advance is `Border_Do` (PRG026), and it is **diagonal, not orthogonal**:

| edge | delta | note |
|---|---|---|
| top | `+33` | one row down, one column right |
| bottom | `−31` | one row up, one column right |
| right | `+31` | |
| left | `+33`, and `LRCnt -= 2` | marches right *and* down while shrinking |

So the left/right edges are not column strips and cannot be turned into a
straight left-to-right wipe by reparameterising — the constants are shared by
every level entry.

**The init comments in `PRG030_87BD` have "left" and "right" swapped.** The
source labels `BVAddrL+2` as left, but it initialises to `$1F` (column 31) and
`Border_Do`'s jump table is `Top, Bottom, Right, Left`. Slot 2 is the right edge,
slot 3 the left. The table is the authority.

The last six frames stop animating and pump in a fixed fill instead: when
`Map_EntTran_Cnt < 6` the renderer writes 32 black tiles at `$2B00 |
PRG026_ACCB[Cnt]`, where `PRG026_ACCB = $40, $40, $20, $00, $00, $00` — only
three distinct rows near the bottom, a patch-up rather than a full-screen
backstop. Shortening `Map_EntTran_Cnt` therefore leaves the box visibly
unclosed.

### What the US build removed, and what survives

`PRG030` skips the box-out init with a single unconditional `JMP PRG030_8CB8`,
leaving roughly **260 bytes of dead driver** between it and that label, plus the
dead helpers `BoxOut_SetThisBorderVRAM`, `BoxOut_PutPatternInStrip`,
`BoxOut_CalcOffsets`, `BoxOut_CalcWhich8x8` and a 30-byte LUT
(`BoxOut_ByVStart`, `BoxOut_InitVAddrH`, `BoxOut_InitVAddrL0..3`). Note
`Map_Clear_EntTranMem` sits among those helpers and **is** still live, so the
dead region is not one contiguous run. None of it is `$FF`, so `--free-space`
counts none of it.

**The renderer half was never removed.** PRG031 still dispatches
`Map_EnterLevelFX = 2`:

```
0x3F63E:  20 F1 AD    JSR $ADF1   ; Level_Opening_Effect (PRG026), plus BorderOut_Do
```

That makes the `FX = 2` arm a ready-made hook for any second map-entry effect:
one word at 0x3F63F repoints it, and the dead PRG026 code underneath is space in
the bank the NMI already maps. `prg030.asm` even carries the maintenance note
that a revived box-out "needs to sync with `BoxOut_ByVStart`".

The box-out reads **level** tile memory to restore what it uncovers
(`Level_Tileset` → `TileLayout_ByTileset` → `[Map_Tile_AddrL],Y`). That is not
map-specific in principle — `TileLayout_ByTileset` entry 0 is literally
`Tile_Layout_TS0 ; 0 - Map`, and PRG010's own map scroll-draw uses the identical
chain — but the driver assumes a level's geometry: it omits the
`INC Map_Tile_AddrH` that PRG010 applies ("Map is always on the *lower* tile
memory"), ignores the map's four-screen base and scroll, reads `Level_7Vertical`
and `Level_SizeOrig`, and indexes `BoxOut_InitVAddrH` off `Vert_Scroll` against
`GamePlay_VStart`, whose row-0 entry is `$21` where the map's nametables are
`$28`/`$2A`.

### Where the warp zone diverges

World 9 is the one entry that runs the box-in and then does *not* load a level.
`PRG030_892A`, **after** the zero-page wipe at `PRG030_88C8` and after
`Map_PrepareLevel`:

```
	LDA World_Num
	CMP #$08
	BNE PRG030_893F
	LDA #MUS1_STOPMUSIC / STA Sound_QMusic1
	LDA Map_Warp_PrevWorld / STA World_Num
	JMP PRG030_84A0
```

`Map_PrepareLevel` is why that branch cannot be borrowed for an arbitrary tile.
Its position search (`PRG012_B150` / `B17D`) is **unbounded**: on no match it does
`INC Temp_Var2 / JMP` and advances a whole pointer page, retrying until some
byte's high nibble happens to match. For a tile with no pointer-table entry it
reads arbitrary ROM. Anything wanting "box in, then go to `$84A0`" should divert
at `PRG030_88AD`, before both the wipe and that search — which is what
`world_persist`'s `PAD_BOX_DONE` does.

Also note `PRG030_87BD` stamps `Map_Entered_XHi,X` from `World_Map_XHi,X` on the
way in (along with `Map_Entered_Y`/`X` and `Map_Prev_X*`), so that byte cannot
carry anything across the transition.

Relevant addresses gathered here: `Map_EnterLevelFX` `$20`, `PPU_CTL2_Copy`
`$16`, `Map_EntTran_Cnt` `$0450`, `Map_EntTran_BorderLoop` `$044F`,
`Map_Operation` `$0729`, `PPU_CTL2` `$2001`.
