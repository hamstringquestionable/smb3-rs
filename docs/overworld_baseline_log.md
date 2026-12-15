# Overworld baseline — recapture log

`tests/overworld_baseline.rs` holds one committed constant: a hash of the bytes
that describe the overworld, for the first 20 seeds. Every regeneration of that
constant gets an entry here, dated, saying **what moved and how that was
established**. No entry, no recapture.

The rule the entries exist to enforce: **regenerate only for a change intended
to alter output, and say so explicitly in the commit — never to make a red test
green.** An unattributed recapture is indistinguishable from papering over a
bug, which is the whole reason the guard exists.

Whole-ROM byte identity is a separate instrument with no committed baseline at
all — see `tests/rom_identity.rs`.

## Why the log starts over on 2026-09-08

Until that date the baseline hashed the **entire ROM**, so it moved for any byte
anywhere: version bumps, king quotes, a title routine changing address, an
always-on splice that touched no gameplay. Twenty recaptures in five weeks, each
one paid for with a paragraph of manual attribution proving the difference
landed somewhere harmless — and twice it silently went stale instead, which is
worse than having no guard at all (see the 2026-08-31 entry, which had to
untangle its own change from PR #205's inherited drift).

The hash now covers the overworld alone — terrain, where each tile leads, the
sprites on it, pipe destinations, lock keys — so it moves for a real topology
change or an RNG-stream shift, and for very little else.

**The entries below the divider are the whole-ROM era.** They are kept because
they are the record of what actually changed in the ROM over those five weeks,
and several of them are the only written account of a change's attribution. The
hashes they describe are gone; the reasoning is not.

## Entries

### 2026-12-14 — Hammer Bro sprites spread to unreachable pockets first (feature/hb-spread-pockets)

**Intended: the starting tile of wandering Hammer Bro sprites moves; map
terrain and slot contents unchanged.** `march::pick_spread_positions` now
tries, before its leg-distance tiers, the tiles no already-chosen sprite can
march to at all (a pipe island, a pocket walled off by levels). The default
options shuffle Hammer Bros, so 18 of the 20 seeds move; seeds 10 and 11 pick
the same tiles as before.

Established by census, 1000 seeds, `CENSUS_HB=1` topography census: sprites
starting on a pipe island rise where islands are scarce (vanilla W3 3% ->
11%, generated W3 9% -> 18%, W4 3% -> 7%, W6 0.5% -> 5%), W7 and W8
unchanged; useless pipe stops fall slightly (generated W3 0.51 -> 0.49, W6
0.72 -> 0.66). `all_world_targets_reachable` passes at 500 seeds.

### 2026-12-06 — forts prefer empty pipe islands (feature/topography-census)

**Intended: where forts land moves on every seed; map terrain unchanged.**
The forts phase now gives each fort a 50% chance (`ISLAND_FIRST`) of going
to a pipe island with nothing on it, when one is open. The coin flip draws
from the build stream, so every later draw in that world shifts too: all 20
seeds move. The default options use vanilla terrain, so the W3 generator
change in the same branch (`island_share` 4-10% -> 5-13%) does not reach
this hash.

Established by census, 1000 seeds, both terrains: route-census linearity
unchanged within noise (vanilla 5.61% -> 5.56%, generated 8.26% -> 7.88%;
W1 identical), `all_world_targets_reachable` passes at 500 seeds, and the
topography census shows the share of forts on pipe islands rising where
islands were empty (generated W3 10% -> 32%, W6 1% -> 13%).

### 2026-11-12 — World 5's arenas join the Hammer Bro pool (fix/3hb18-tileset)

**Intended: the writer deals from a 16-arena pool instead of 14; map shape
unchanged.** `HB_EXCLUDE_ENTRIES` was added to keep 3HB18 out of the pool, but
it keyed on `(objects, tileset)` = `($C640, 3)` without the layout, so it also
dropped World 5's two hill arenas (`$ACB5`, used by 5HB1-5HB9, and `$B422`,
5HB10), which are real rooms. No seed ever dealt them. With 3HB18 corrected in
the previous entry the exclusion only matched those two, so it is removed.

The pool feeds `interleave_hb_by_obj_ptr` and `shuffled_obj_groups` in the
writer, which draw before the writer deals 1-F and the level pool, so with two
more arenas the main stream diverges there: which level and arena sit behind
each tile changes on every seed.

**How that was established.** Whole ROMs from the previous commit and this
one, `--no-palettes --patched-rom`, seeds 1-60 at the defaults,
`--world-maze` and `--deja-vu double`: every differing byte (about 437 per
seed) lies in the pointer tables (`0x19434..0x19C4B`), none in the map tiles or
anywhere else, so every map's shape is unchanged. Over 40 default seeds the
World 5 arenas are dealt to 381 (`$ACB5`) and 337 (`$B422`) entries, and no
entry loads tileset 3 with `$B3E7`. No census run: the censuses build from the
catalog, pickup and builder and never call the writer, the only reader of the
pool (`unique_hammer_bro_levels`), so no census figure can move.

### 2026-11-12 — 3HB18 loads its siblings' arena (fix/3hb18-tileset)

**Intended: one byte per ROM, and nothing else.** `qol::fix_3hb18_tileset`
writes tileset 1 over vanilla's 3 in World 3's pointer table entry 41 (3HB18),
so its layout pointer `$B3E7` resolves to the arena its 17 siblings load
instead of the middle of 7-3. The byte is in the pointer tables, which the
fingerprint covers, so all 20 seeds move.

**How that was established.** Whole ROMs from `origin/beta/next` and from this
commit, `--no-palettes --patched-rom`, seeds 1-60 for each of: defaults,
`--world-maze`, `--world-order`, `--deja-vu double`, `--deja-vu wild
--deja-vu-forts`, and `--world-maze --generated-overworld`. Every pair differs
in exactly one byte, the entry's row/tileset byte (`$73` → `$71` at its
written position). With `--level-music` the music deal also moves (the W1
arena's header no longer overlaps 3HB18's, so it is dealt again); every other
differing byte there is a song nibble. `HB_EXCLUDE_ENTRIES` is kept in this
commit so the Hammer Bro pool is unchanged; its removal is the next entry.

### 2026-11-10 — enemy CHR groups: re-roll and a 20-tile gap (feature/chr-group-reroll)

**Intended: no overworld change; an RNG shift from the enemy pass, which runs
upstream of the builder.** Two changes to how the pass picks enemies within a
CHR proximity group:

1. When an enemy that could not be replaced clashed with an earlier pick, the
   group is picked again with that enemy's page committed first
   (`MAX_CHR_REROLLS`). On its own this moved no baseline seed: at the default
   flags no group inside the 16-tile gap ever needed a retry.
2. `CHR_GROUP_GAP` went from 16 to 20, because two stationary objects up to
   ~20 tiles apart are both live and both rewrite their page every frame.
   Groups change shape, so the picks, their candidate counts and now the
   default-flag retries change too, and the main stream diverges from there.
   16 of the 20 seeds moved (all but 1, 3, 4 and 16).

**How that was established.** No builder, catalog or writer code changed; the
diff is `enemies/` only. `enemy_invariant_baseline` passes, and the new
`enemy_pass_adds_no_chr_clash_within_a_group` holds over 50 seeds at the
defaults and at all-Wild. `chr_clash_stats` (200 seeds) and `chr_page_stats`
measured the enemy side: rooms with a new clash went 3.2 → 0 per seed at the
defaults and 17.7 → 2.1 at all-Wild, with all 58 wild-pool IDs still placed.
No census run, by the reasoning of the 2026-10-29 entry.

### 2026-11-09 — enemy pass on the level index (feature/enemies-level-index)

**Intended: no overworld change; an RNG shift from two passes upstream of the
builder.** Three commits, recaptured once at the end:

1. `level_index::every_level` learned the eight Big [?] room slots and Unused
   Level 5. Powerups (on the main stream) now rerolls one more block, BigQ5's
   brick flower; music draws from its own salted stream, so only powerups
   shifts the main sequence. Seeds 12 and 15 moved.
2. The enemy pass found its streams through the index instead of a block-wide
   walk, while still visiting the segments no level loads: byte-identical
   across every `rom_identity` arm, so no recapture.
3. Those unreferenced segments are no longer visited (the 29 southbird
   `_XXXX` blocks and Unused Levels 12/13, plus the airship streams that
   autoscroll removal repoints away from). About 200 fewer swaps' worth of
   draws. All 20 seeds moved.

**How that was established.** No builder, catalog or writer code changed.
Before step 3, the walker and the index were compared on the ROM the enemy
pass receives: every object entry the index traces is parsed by the walker at
the same offset, no entry is shared between two object pointers, and every
area begins its own `$FF` segment, so the streams the pass now skips are whole
segments no level loads. `every_loaded_object_stream_was_visible_to_the_enemy_pass`
checks that, on finished ROMs across five flag arms (defaults, all-off, all-on,
beta stages with Big [?] room shuffle, all-on with beta stages), every stream
the game loads was visible to the enemy pass; dropping Unused Level 5 from the
index fails it. `enemy_invariant_baseline` passes; `chr_stats`' wild-pool
shares move only for IDs common in the skipped segments (Green Troopa `0x6C`
+1.6 points), the vanilla bytes it now counts there; its wild-injection
visibility figure reads 0% both before and after (a broken instrument, due its
own fix). No census run, by the reasoning of the 2026-10-29 entry.

**Merged with 3.1.1.** Recaptured again on 2026-11-10 after `beta/next`
brought in the W8 tank-cell fix (entry below); the hashes here are both
changes together. Of the 20 seeds only 11 moved: under this branch's RNG shift,
seed 9 no longer puts a node on the tank cell.

### 2026-11-10 — W8's tank cell is an ordinary blank (fix/w8-tank-cell-water, 3.1.1)

**Intended: an overworld change on the seeds that had the bug, and only
those.** W8 (5,8), the vanilla tank, was a `BLANK_TILE_OVERRIDES` row forcing
open water `$8D`. That is right only when `8s are Wild` has drawn the canoe
lake there; the row predates the flag (`ff54c74`, gated by `23c7405`) and was
never gated with it. Pickup keeps the cell's own `$AF` (an island blank), but
when a builder rung puts a node on the cell and later moves it off,
`blank_tile_for` restored water. 3.1.0 seed 3290458290178928 was passed on as
unbeatable (second-hand, not seen first-hand), and the cell looks like it cuts
the start off from the pipe at (3,8). It does not: `Map_CheckDoMove` checks
only the path tile between two nodes, never the landing tile, and a playtest of
that ROM walked across the water into the pipe. So the bug was what the map showed, not what it allowed.
The row is gone: the cell is chosen like any other blank, and the one general
rule added is that pickup keeps water the map source drew (which is how the
canoe lake survives with the flag on).

**What moved.** 2 of the 20 seeds: 9 and 11. Over seeds 1-1000 at the
defaults (`--no-palettes`, so the comparison is exact), 82 ROMs differ from
3.1.0, and all 82 are seeds where 3.1.0 wrote `$8D` to the cell (file
0x18E89). The other 918 are byte-identical. With `8s are Wild` on, all 1000
are byte-identical. On an affected seed the rest of the ROM moves too, because
the builder's walks see different terrain and draw a different RNG stream from
that point on.

**On `beta/next`.** Merged in from `main` after 3.1.1 shipped, over the
2026-11-08 sprite-slot baseline below. The same two seeds move, 9 and 11, and
no other.

### 2026-11-08 — sprite slots, phase B (feature/sprite-budget)

**Intended: the map-object slot each sprite occupies moves; nothing a player
walks does.** `overworld::sprite_slots` (phase A, byte-identical, the commit
before) became the only writer of the map-object tables; phase B changes what
it deals: slot 1 is sprite capacity with autoscroll removal, so Hammer Bros —
which fill from the bottom — start at slot 1 instead of slot 2; and World 8's
level tank moves from slot 2 into slot 0, where vanilla parks an unused HELP.
(The World 7 plant reservation, also phase B, applies only to generated maps
with Piranha Off, which the baseline's default options do not use.)

**What moved.** All 20 seeds.

**How that was established.** Each seed's patched ROM under the baseline's own
options, phase A against phase B, byte for byte: **every** differing byte is
inside the map-object tables (file `0x16010`-`0x161D7`) — 90 to 101 per seed —
and **none** is anywhere else. So no RNG draw moved: under the default options
the Hammer Bro caps never bind, so the extra slot changes no world's Bro count,
only the indices they are written to. No census run: the route censuses build
with `BuildFlags::default()`, which leaves slot 1 closed, and Hammer Bros are
dealt after routes are shaped. `map_object_slot_budget` (30 seeds) is
unchanged, and `all_world_targets_reachable` was re-run at 500 seeds.

### 2026-11-03 — powerups reads its blocks from the level index (feature/random-music)

**Intended: no overworld change; a powerups rewrite that shifts the shared
RNG.** `items::powerups` stopped walking each `LEVEL_DATA_REGIONS` range from
its start and now rerolls `level_index::every_power_block`: every block of
every level the pointers reach (plus the beta stages and the Coin Ship), once
each, in file order.

**What moved.** All 20 seeds. Two things change the stream at once: the walk
used to reroll 15 header-shaped bytes that no level loads (all outside every
traced area), so powerups draws 226 words where it drew 241; and the blocks
are visited in file order rather than region order, so even an equal count
would hand out different values.

**How that was established.** On the ROM powerups actually receives (after
stage 1 and the autoscroll and beta-stage patches), under the defaults,
all-on and all-off option sets, the old walk and the index find the same 232
blocks, and the old walk's only extras are those 15 bytes. The rerolled set,
the pools and the protected offsets are unchanged, and no builder, catalog or
writer code changed. No census run, by the reasoning of the 2026-10-29 entry.

### 2026-11-03 — junction commands are always 3 bytes (feature/random-music)

**Intended: no overworld change; a powerups fix that shifts the shared RNG.**
`LevelDataRegion::command_size` sized a junction command (`b0 >= $E0`) through
the tileset's dispatch table, where `LevelLoad` (PRG030 `$98EE`) always reads
it as 3 bytes. In Ice/Sky (dispatch 112 is 4-byte) the powerups walk swallowed
the `$FF` after `E7 12 80` and read the next header as commands, rerolling the
song byte of 6-7's bonus room (`0x23CC8`, sometimes to the undefined song
`$0B`) and a byte of the unreferenced header-shaped data after 6-2's main area
(`0x2323A`, which no level loads). Those two draws are gone: the
walk now consumes 241 words where it consumed 243, on every seed.

**What moved.** 6 of the 20 seeds: 5, 6, 15, 18, 19 and 20. Every seed's
enemies moved, but the enemy pass draws a variable number of words (its picks
retry), and on 14 seeds it happens to end at the same stream position under
both rules — seed 1 reaches word 1378 either way — after which ChaCha's output
is identical and so is the map. Seed 5 ends at 1378 before and 1370 after, and
never falls back into step.

**How that was established.** The word positions above were printed at each
stage boundary for seeds 1 and 5 under both rules. On vanilla, the old and new
walks find the same blocks except those two song bytes (248 vs 246). No
builder, catalog or writer code changed, so the map distribution cannot move.
No census run, by the reasoning of the 2026-10-29 entry.

### 2026-10-29 — underwater piranha slots exclude Rocky and giant piranhas (fix/behind-bg-underwater-slots)

**Intended: no overworld change; an enemy-pass change that shifts the shared
RNG.** Four piranha slots (4-1's reservoir Venus, β2's low pipe, 6-6's
screen-8 pair) gained `Exclude(BEHIND_BG)`. An `Exclude` slot picks from the
flat pool instead of the piranha category buckets, so it draws a different
number of values, and `level_data` runs before the overworld on the one
pipeline RNG (issue #321).

**What moved.** 1 of the 20 seeds: 11. It is the only one whose enemy pass
reaches one of those slots in a way that changes the draw count.

**How that was established.** No builder, catalog or writer code changed —
only the stream position the builder starts from — so the map distribution
cannot move; seed 11 simply deals a different map, as a different seed
would. The clean `beta/next` tree passes the old baseline, and the full
`cargo test` passes with the new one. No census run, by the reasoning above.

### 2026-10-26 — W8's army homes freed; rowless blanks kept from the bros (feature/w8-rowless-page)

**Intended: two changes.** W8's army sprites (`$0D`-`$0F`) no longer reserve
their vanilla cells: the writer deals each one a level or fortress node, so the
vanilla map source leaves them out of `WorldMap::sprites`
(`read_parked_sprite_positions`) and their four blanks join the build. And when
a world has more blanks than pointer-table rows, `HammerBroFill` leaves one
march area without Hammer Bro slots (`rowless_area`), so no bro can spawn
where it could march onto a blank with no row. Before, 8s are Wild drew about
8 such blanks in W8, scattered across its pages, and the one bro the shuffle
puts there reached them on every seed (122 hits over 50 seeds). The army
home at (3,20) was one of them whenever W8 had no spare rows.

**What moved.** All 20 seeds: W8's build sees four more blanks on every seed,
which shifts the RNG stream from there on.

**How that was established.** `test_route_census` at 1000 seeds, old tree
against new: every world within noise (W8 2.36 → 2.36 routes, C1 26.3 → 26.4;
overall 2.588 → 2.598 routes, linear 5.44 → 5.61%, below-floor 0.30 →
0.22%). `CENSUS_SEEDS=500 all_world_targets_reachable` passes. The new
`every_blank_a_sprite_reaches_has_a_row` passes at 50 seeds on six arms,
8s are Wild included, and W8 still gets its bro on 100 of 100 seeds with
8s are Wild off and on.

### 2026-10-18 — page 3's M/L window closed (fix/page3-ml-window)

**Intended: `$E9` (W5 star) and `$EA` (tall rock) stop counting as
completable.** `lock_keys::ML_RANGE_UPPER[3]` went `$EC` → `$E9`, the page's
own threshold, so page 3's M/L window is empty. Neither tile is ever a node
(`the_ml_window_holds_no_scenery_that_could_complete`), so no completion
changes; the reason is the maze's packed completion store, which owns a bit
for every completable cell and overran its 48-byte plane reserve on generated
W6's `$EA` ground (player report, seed 8200103366211660: W8's rebuilt bridge
lost on a world swap).

**What moved.** 4 of the 20 seeds: 4, 6, 8 and 11. `is_completion_unsafe`
follows the window, so vanilla W5/W6 stars and tall rocks on rows 7/8 stop
claiming the shared row-7/8 bit, and more Hammer Bro slots there pass
`is_row78_conflict`. `promote_hb_slots` deals Toad Houses and spades across all
eight worlds from those candidates, so a moved seed moves in every world
(confirmed by grid diff, seed 4: W1 node tiles change).

**How that was established.** `test_route_census` at 1000 seeds, which builds
without the promotion pass: W1-W4 and W8 identical in every column, W5/W6/W7
within noise (overall routes 2.591 → 2.588, linear 5.51 → 5.44%; generated
2.635 → 2.626). `CENSUS_SEEDS=500 all_world_targets_reachable` passes.

### 2026-10-11 — blank nodes draw their path stub into a breakable rock (fix/rock-path-stubs)

**Intended: a breakable rock counts as a connection when a blank node picks
its tile.** `pickup::blank_tile_from_neighbors` draws a stub to the left when
that neighbour is a horizontal path and up when it is a vertical one. Rocks
were in neither list, so a node beside one drew no stub into it and the rock
read as a wall. Now `$51` to the left counts as horizontal and `$52` above
counts as vertical, as the W1 shortcut's hand-placed `$4A` already does. The
decorative `$53` is still a wall. Reported from a playtest of a generated W1.

**What moved.** 11 of the 20 seeds: 1, 2, 4, 6, 9, 11, 14, 15, 17, 19 and 20,
the ones where pickup re-blanks a level cell beside a rock.

**How that was established.** Byte diff, `--patched-rom --no-palettes`, old tree
against new: 30 default seeds, 30 with `more hammer rocks`, 10 with `8s are
Wild`. Every changed byte is one of:

- a blank node with a breakable rock to its left or above, gaining the stub
  (76 bytes across 50 of the 70 ROMs). On default seeds 1–20: W2 (6,14)
  `44 → 47`, W3 (8,8) `48 → 4A`, W4 (4,22) `47 → 4A`, W6 (6,26) `48 → 4A`.
  With `more hammer rocks` also W1 (6,6) `44 → 47` and W8 (3,38) `44 → 47`;
- the ending montage's mini-maps of those cells (`0x3218C`–`0x32468`, inside
  `credits` `BUFFER_REGION`), only in seeds whose map changed.

The seeds the baseline flags are exactly the default seeds whose ROM changed.
`test_route_census` is not rerun: nothing but these tiles moved in 70 seeds,
so no placement or lock decision changed, and the walker treats every
blank variant the same.

### 2026-10-06 — island-edge blanks: W4's cells under `0xAB` (fix/w4-island-blank)

**Intended: a blank takes the island theme only when the strip path's edge
facing it is water.** `pickup::ISLAND_PATHS` treated each strip path as island
on every side; it is now `ISLAND_BELOW` / `ISLAND_RIGHT`, one per edge, pinned
to the quadrant art by `island_edges_match_the_art`. `0xAB`, the strip's end
piece, has shoreline along its bottom, so the cell under it is land. In vanilla
that is always a node: W4's pipe at (6,2) and Toad House at (8,20), which used
to blank to island water `0xB5` whenever the randomizer left them empty.

**What moved.** 15 of the 20 seeds: 1, 2, 3, 6, 8, 9, 10, 11, 12, 14, 15, 16,
17, 18 and 19 — the ones that leave one or both of those cells empty.

**How that was established.** Byte diff, `--patched-rom --no-palettes`, old tree
against new, all 20 seeds, measured both before and after rebasing onto the
unified-hints change below (the same bytes either way). Every changed byte is
one of:

- `0x1897F`, W4 (6,2), `B5 → 48` (11 seeds);
- `0x18A31`, W4 (8,20), `B5 → 48` (10 seeds);
- the ending montage's W4 mini-map (`0x3232D`–`0x3235E`), the same cells'
  mini-tile `4C → 63`.

`test_route_census` is not rerun: `0xB5` and `0x48` are both vertical blanks
with the same walk behaviour, and no other byte moved.

### 2026-10-05 — unified hints: the nub moves onto `$EB` (feature/unified-hints)

**Intended: the sky lock pool starts at `$EC` again, the exact inverse of the
2026-10-02 entry below.** Some and Full hints now share one colour scheme, so
every hinted away fortress is the nubbed one and the nub is drawn into `$EB`
itself (`away_family.rs`). `$EC`, its removable row and the PRG011 crumble-pick
rewrite are retired, and `lock_keys::SKY_POOL` is `$EC`–`$FE`. In standard
mode, where the baseline runs, nothing is hinted; the only change is that every
allocated sky lock tile is renumbered down by one byte.

**What moved.** 11 of the 20 seeds: 1, 2, 4, 9, 10, 11, 13, 14, 16, 18 and 20,
the same 11 the 2026-10-02 entry moved. The other nine hashes are unchanged.

**How that was established.** Byte diff, `--patched-rom --no-palettes`, old tree
against new, all 20 seeds in standard mode. Each moved seed changes exactly 11
bytes: one grid cell `$ED → $EC`, the four art planes at `$EC` and `$ED` (8
bytes), one `FS_MAP_REMOVABLE` row and one `FS_LOCK_MIRROR` row.

The world maze on Some and on Full was diffed the same way over seeds 1–10.
Every changed byte is in PRG012 (grids, metatile art, the removable table), the
lock mirror at the end of PRG011, the 26-byte crumble pick at `PRG011_AA8D`
(now back to vanilla) or the ending montage's redrawn maps
(`credits::render_world_maps`, `0x32126`–`0x325E9`).

`test_route_census` is not rerun: nothing the builder reads changed, the
hints draw no RNG, and `is_completion_unsafe` treats `$EC` as an obstacle
either way (a removable row before, a pool tile now).

### 2026-10-02 — away fortress families on Some hints (feature/away-fort-families)

**Intended: the marked away fortress takes `$EC`, so the sky lock pool starts
one byte later.** Under some-hints every other away fortress becomes `$EC` and
its lock wears a corner nub (`away_family.rs`). `$EC` was the first byte of
`lock_keys::SKY_POOL`, which is now `$ED`–`$FE`. In standard mode, where the
baseline runs, nothing is marked. The only change is that every allocated sky
lock tile is renumbered up by one byte.

**What moved.** 11 of the 20 seeds: 1, 2, 4, 9, 10, 11, 13, 14, 16, 18 and 20,
the ones with an allocated sky lock.

**How that was established.** Byte diff, `--patched-rom --no-palettes`, old tree
against new, all 20 seeds in standard mode. Every changed byte falls in one of
four lock-owned regions:

- 11 grid cells, each going from `n` to `n + 1` within the old pool;
- the metatile art at those indices (88 bytes);
- `FS_MAP_REMOVABLE` (11 bytes);
- `FS_LOCK_MIRROR` (11 bytes).

No pointer table, lock entry, level, enemy or item byte moved.

The world maze on Some was diffed the same way over seeds 1–10. Every changed
byte is in those four regions, the 26-byte crumble pick at `PRG011_AA8D` (file
`0x16A9D`), or the ending montage's redrawn maps (`credits::render_world_maps`,
`0x32126`–`0x325E9`). The grid changes are the intended ones: 37 `$EB → $EC`
fortresses, and locks renumbered or newly nubbed (three plain `$E4` sky locks
became allocated nubbed tiles).

`test_route_census` is not rerun because nothing the builder reads changed:
`stamp_into`'s alternation draws no RNG, and `is_completion_unsafe` answers the
same for every byte. `$EC` left the pool but joined `REMOVABLE_PAIRS`, so it is
still an obstacle.

### 2026-09-30 — lock tiles are allocated per seed (#309, feature/lock-tile-allocator)

**Intended: lock tile bytes move; no map, pointer or pipe byte does.** The
fixed lock-tile tables in `lock_keys.rs` are replaced by a per-seed allocator,
and a lock now opens into the exact path it stands on. In standard mode that
changes every lock on a vertical sky path (`$DB`, #226) and on a page-2 path
(`$AA`/`$AB`/`$AC`/`$B0`/`$B7`/`$B8`/`$B9`/`$BA`). Each of those used to wear
`$54`/`$56` and reveal a plain ground path, and now takes an allocated byte that
reveals itself. That is about 13% of locks (200-seed census of the tile under
each lock), so most seeds have at least one.

**What moved.** 19 of the 20 seeds. Seed 12 has no such lock, and its hash is
unchanged.

**How that was established.** Byte diff, `--patched-rom --no-palettes`, old tree
against new, seeds 1, 8, 12 and 16 in standard mode and 1, 8, 12 and 16 in the
world maze. Every changed byte falls in one of four lock-owned regions: the lock
cells of the tile grids, the metatile art at the allocated indices, the
removable table (`FS_MAP_REMOVABLE`) and its PRG011 mirror (`FS_LOCK_MIRROR`).
Seed 12 is byte-identical across the whole ROM, and no level, enemy, item or
king-quote byte moved in any seed, so the RNG stream did not shift.

In the maze the ending montage also changed: `credits::render_world_maps` now
draws an allocated lock as the padlock or water gap whose art it copies. Before,
every hint tile fell to the `$3F` terrain entry of its lookup table.

`test_route_census` at 1000 seeds is unchanged figure for figure. The only
builder-visible change is `is_completion_unsafe` treating the whole of both
pools as obstacles, which adds `$7C`–`$7F`, bytes no map places.

### 2026-09-30 — desert note/wood item blocks join the shuffle (feature/desert-bro-arena)

**Intended: an RNG-stream shift, not a builder change.** `LEVEL_DATA_REGIONS`'
desert row had `randomize_note_wood: false` on a misreading of the tileset's
generator table (see `docs/smb3_rom_reference.md`, "Group 2 Fixed-Size"). It is
now `true`, so `powerups::randomize` makes five more draws on the main stream —
four vanilla blocks in World 2's levels and the item block in the rebuilt bro
arena — and it runs ahead of the overworld builder.

**What moved.** 11 of the 20 seeds (1, 4, 5, 6, 11, 15-20). The other nine keep
their overworld.

**How that was established.**

- The always-on arena rebuild landed in the same branch first and left this
  baseline green; the test went red only when the region flag flipped.
- `rng.get_word_pos()` probed with the flag on and off, seeds 1 and 2: the
  position after `powerups` is 243 against 238 in both seeds — the five draws.
  At the builder's entry seed 1 is at 1379 against 1370 and is re-dealt; seed 2
  is at 1375 both ways, the stages in between having drawn five fewer words,
  and its map is untouched.
- Byte diff of the same two seeds (`--patched-rom --no-palettes`): seed 2
  differs only in level data from the desert region onward and in enemy data,
  773 bytes, none of them map, pointer-table or pipe bytes. Seed 1 differs in
  those and in its map grids and pointer tables, as a re-deal does.

Why the intervening stages re-align in some seeds was not pursued; it is how
the stream already behaved, not something this change introduced.

**The route census cannot see this change**, and was not used as evidence for
it: `test_route_census` drives the builder directly from its own per-seed
generator and never runs `powerups`. Run on this tree at 1000 seeds it reads
2.591 routes/world, 5.51% linear, 0.30% below floor.

### 2026-09-24 — the item tables roll before the overworld (feature/anchor-canoe)

**Intended, and a re-capture of a re-capture.** The reorder landed first on the
parked item-keys branch and carried its own baseline; rebasing it onto a
`beta/next` that had meanwhile gained the Anchor pool fix put both changes in
one tree, so neither side's hashes described it. This entry replaces both.

**What moved.** The four item tables — Hammer Bro rewards, Princess letter
rewards, Toad House treasures, in-level chests — are rolled ahead of
`overworld_pickup` now, from a dedicated `ITEM_SALT` substream. The substream
is what keeps the main sequence untouched: the builder's draw count is
invariant, because the Hammer Bro pool's *length* keys on the sprite id rather
than the reward value.

The reason the fingerprint moves at all is that it hashes `MAP_OBJ_REWARDS`,
and those bytes now hold the builder's own distribution instead of a re-roll
laid over the top — before the reorder, `items::randomize` ran 160 lines later
and overwrote every reward the builder had just placed.

**Attribution — byte diff, `beta/next` vs this branch, seeds 1-3,
`--patched-rom --no-palettes`. Every changed byte is named:**

| region | what it is |
|---|---|
| `0x16190+72` | Hammer Bro rewards |
| `0x360DE+7` | Princess letter rewards |
| `0x3B14B+15` | Toad House treasures |
| 7 chest offsets | in-level chests |
| `FS_KING_QUOTES` + the three suit-quote sites | king quotes |
| `FS_KOOPA_HITS_TABLE` `0x03837+7` | Koopaling hit counts |
| `FS_BOOMBOOM_HITS_TABLE` `0x07FCF+16` | Boom-Boom hit counts |
| `FS_MYSTERY_ANCHOR+8` (1 byte) | the mystery anchor's chosen power-up |

Zero bytes outside that set, on all three seeds. The last four rows are the
passes that used to sit downstream of the old call site and so read a shifted
main stream; they are the same four the original commit named.

**No map byte moved** — no terrain, tile destination, pipe table or lock key.

### 2026-09-24 — the Anchor joins the item pools (fix/anchors-never-dealt)

**Intended, and it is a bug fix.** `write_mystery_anchor` runs unconditionally
on every seed: it repoints the Anchor's `Inv_UseItem` vector so an anchor gives
a per-seed random power-up instead of holding an airship in place, which is
dead weight once the wand cutscene is skipped. That behaviour shipped without a
supply. No table in the ROM held an anchor — vanilla puts none in the Hammer
Bro, letter or chest tables, and `GOOD_ITEMS` / `GOOD_ITEMS_WITH_WHISTLE`
excluded `0x0A` as well — so the only anchor a player could find came from the
one Toad House treasure type that indexes out of bounds past
`ToadHouse_Item2Inventory` into its neighbour's `0a 0a 0a`. Five generated ROMs
held zero anchors between them across every table those pools feed.

Adding `0x0A` to both pools gives the feature its supply: over eight seeds,
9 Hammer Bro rewards, 6 letters and 3 chests. `TOAD_HOUSE_ITEMS` is deliberately
left alone.

**All 20 seeds moved, and the fingerprint covers the Hammer Bro reward bytes,
which is the whole reason.** Attribution is a byte diff rather than an argument
— same binary, seeds 1-3, `--patched-rom --no-palettes`, with and without the
two-line pool change:

| seed | changed | HammerBro | letters | chests | king quotes | unexplained |
|---|---|---|---|---|---|---|
| 1 | 101 | 6 | 4 | 3 | 88 | **0** |
| 2 | 10 | 4 | 4 | 2 | 0 | **0** |
| 3 | 100 | 4 | 3 | 3 | 90 | **0** |

The king-quote text is downstream and expected: the oracle king reads
`ONE_F_CHEST_ITEM` back to decide whether 1-F's secret-exit detour is worth
recommending, so a seed whose 1-F chest became an anchor gets a different line.
Seed 2's chests changed without moving the king, which is the shape that
confirms it — its 1-F chest was not one of them.

**No map byte moved.** Nothing in the terrain, tile destinations, pipe tables or
lock keys is touched; the fingerprint moved because it hashes the reward bytes,
not because the overworld changed.

### 2026-09-17 — Toad Houses and spades leave World 8's valley (PR #272)

**Late, and that is the first thing to say.** This recapture was owed by PR
#272 and is landing a commit after it, so `beta/next` carried a red baseline
between the two. The cause was mine and it was procedural: the change was
verified with `cargo test --lib`, which does not run `tests/`. Nothing shipped
wrong — the output was *meant* to move — but the guard was blind for a merge.

**Intended.** `capacity::promote_hb_slots` no longer promotes a HammerBro slot
to a Toad House or a spade panel on World 8's screen 3, the bridge approach to
Bowser's castle. Both promotions budget per world in proportion to each world's
*candidate count*, so removing candidates from the valley re-splits the budget
across all eight worlds — which is why a rule scoped to one screen of one world
moves nearly every seed's map.

**17 of 20 seeds moved. Seeds 11, 13 and 18 kept their previous hashes exactly**
(`0x12C446F2CE54AB4A`, `0x10A6499058D8AB92`, `0x1B5A89FD1AEFCFCD`), and that is
the attribution rather than a coincidence: those are the seeds whose valley
offered no promotion candidate in the first place — every cell there already
taken by content, standing under a Hammer Bro sprite, or barred by the row-7/8
rule — so their budget split was unchanged and nothing downstream re-dealt.
A change that re-splits a shared budget cannot leave a seed alone *except* by
contributing nothing to it, so the three fixed points are the expected shape.

**Established by** running the sweep at `47997b1` (the merge before #272, green)
and at `0f700d5` (the merge commit, 17 mismatches), then again with the wand
gate's tile change in the tree — same 17. That last run is the evidence the
tile change is *not* in this recapture: `Options::default()` has
`world_maze: false`, so the harness never writes a wand gate and `$D5` → `$E2`
cannot reach the fingerprint.

The same PR also required a maze telepad into the valley to be fed from a gated
site in another world (`graph::valley_earned`). That rule likewise cannot appear
here, for the same reason — it only runs in maze mode.

### 2026-09-10 — connectivity stops building a star through the start island

**Intended, and it moves every seed.** Pipe placement changed, so the pocket
graph changed, so the map changed. All 20 fingerprints differ, which is the
expected shape for a change to the first placement phase — unlike a tie-order
change, there is no subset of seeds it could miss.

**What changed.** Two things in `connectivity.rs`, both about *which islands* a
pipe joins rather than how many pipes are spent:

- The mainland endpoint is now drawn from a uniformly random **connected
  island**, then a cell within it. It used to be drawn from every legal blank in
  the whole reached blob — uniform over *cells*, so the island with the most
  blanks won, and that is nearly always the start's.
- Island order is random rather than goal-first-then-scan-order. Bridging the
  goal island on the FIRST pipe meant the only thing it could attach to was the
  start island, because nothing else was connected yet.

**Why.** Measured, 120 seeds: one pipe joined the start island straight to the
goal's in **~100% of seeds in every world that has islands**, and the pocket
graph came out a star. #231 filed this as a World 8 sameness bug; it was the
universal behaviour of the phase. A star is the shape with the least route
structure available — every cycle through it shares the start island, so both
arms overlap and no later phase can price them apart.

**The pocket graph, 120 seeds:**

| | start→goal before | after | distinct shapes before | after |
|---|---|---|---|---|
| W7 (7.3 islands) | 97% | **46%** | 17 | **25** |
| W8 (5.0 islands) | 97% | **41%** | 6 | **11** |

W8 lands almost exactly on the uniform-spanning-tree rate for 5 nodes (2/n =
40%). Two-island worlds stay at 100% and that is correct — two islands admit
exactly one tree.

**The distribution improved rather than merely moving.** `test_route_census`,
2000 seeds, before and after:

| | before | after |
|---|---|---|
| overall linear% | 6.23% | **5.64%** |
| mean routes/world | 2.589 | 2.591 |
| C1 | 19.2 | 19.3 |
| below dealt floor | 0.33% | **0.27%** |
| W7 | 19% linear, 2.02 routes | **16%, 2.15** |
| W8 | 4% linear, 2.28 routes | **3%, 2.37** |
| W1, W2 | — | identical |

No world regressed on linearity. W7 and W8 — the two with real island counts,
and the two this change can reach — improved on every column. W1 and W2 have one
island each, so nothing about them could move, and nothing did.

`all_world_targets_reachable` passes at `CENSUS_SEEDS=500` (8 arms). That is the
gate the goal-first rule existed to provide, and it is now the only thing
providing it — spanning k islands costs k-1 pipes whatever order they are taken
in, so the guarantee is the loop's, not the ordering's.


### 2026-09-09 — the route Dijkstra's frontier becomes a radix heap

**Intended.** `route_choice`'s `CostHeap` went from `BinaryHeap<Reverse<(u32,
PackedState)>>` to `radix_heap::RadixHeapMap<Reverse<u32>, PackedState>`, for
speed: WASM `generate_patch` 86.2 -> 69.5 ms with the maze off, 109.5 -> 86.7
with it on. A binary heap of `(cost, state)` broke ties on the packed state; a
radix heap orders by cost and says nothing about equal keys, so the pop sequence
moves and with it every decision downstream of it.

**Five of the twenty seeds moved** — indices 2, 3, 5, 9 and 15. The other
fifteen are unchanged, which is the shape a tie-order change should have: it
only bites where two routes actually cost the same.

**The distribution did not move, and that was checked rather than assumed.**
`test_route_census` at 4000 seeds, before and after:

| | before | after |
|---|---|---|
| mean routes/world | 2.591 | 2.589 |
| overall linear% | 5.95% | **6.24%** |
| C1 | 19.2 | 19.2 |
| below dealt floor | 0.33% | 0.33% |
| W1 (the sensitive one) | 2.38 / 4% / 18.2 / 1.7% | identical |

Three worlds (W4, W6, W7) each gain a point of linearity and none lose one, so
the overall rate rises ~0.3pp — about one world-instance in 350 becoming
single-route. Real, small, and accepted deliberately for a fifth of the run
time; the decision and its terms are `docs/seed_stability.md`. The move
reproduced in the same direction at 1000 seeds (6.19% -> 6.54%), which is why it
is recorded as systematic rather than sampling noise.

`all_world_targets_reachable` passes at `CENSUS_SEEDS=500` (8 arms), so nothing
about completability moved.


### 2026-09-08 — the fingerprint replaces the whole-ROM hash

First capture of the narrowed fingerprint, and it inherits real drift rather
than merely changing units. Both facts are separated here on purpose, because a
new instrument's first reading is the easiest place in the world to hide a bug.

**The instrument.** `overworld_fingerprint` is differential-tested rather than
argued for (`rom_data::fingerprint::tests`): flipping a byte in the
title-screen seed icons, the flag-key stamp, or the enemy data must leave it
unchanged — all three are places that forced a whole-ROM recapture at least once
in the log below — and flipping a byte in each of the six regions it claims
(map tiles, pointer tables, map-object ids, map-object rewards, pipe
destinations, lock entries) must move it.

**The drift, measured not assumed.** The last valid whole-ROM capture was at
`9694907` (2026-09-01, the Hammer-Bro march spacing). Seeds 1-20 were generated
from a clean checkout of that commit and from `beta/next` at `aaee028`, both
with `--no-palettes --patched-rom`, and both sets were fingerprinted with the
new code. **All 20 seeds differ in the overworld**, not merely in the ROM. So
the staleness was not the old instrument crying wolf — the maps really did move
and nothing recorded it. The world-maze merge (#215-#217) and the numbered-lock
and fortress-deck work (#218-#221) landed in between; between them they re-deal
the fortress deck, add lock tiles, and replace vanilla's fortress-FX slot tables
with the position-keyed lock table the fingerprint now reads.

Attribution stops at "the overworld genuinely changed, across that range of
merges". Splitting it further would mean bisecting sixty commits to apportion a
change nobody disputes was intended, and the log's purpose is to stop an
*unexplained* recapture, not to re-derive a month of intended work.

**Not from the maze-whistle fix in this same branch.** That change only writes
inventory slots, and only differently when `world_maze` is on, which the sweep's
default options leave off. It moves no byte here.

---

# Historical: the whole-ROM baseline (2026-08-03 – 2026-09-01)

Transcribed verbatim from the doc comment on the old `BASELINE` constant. The
entries were written in two blocks either side of the array and are not in
chronological order — that disorder is itself part of why this moved out of the
source file.


Captured 2026-08-03 before the `rom_data::tiles` migration; re-captured
2026-08-05 for the always-on stomp-fairness patch, which writes 31 bytes
into every ROM (`stomp_fairness::apply`). These hashes cover the whole
output, so all 20 seeds moved. Overworld topology is untouched by that
change — the ROM bytes differ, the maps do not.

Re-captured again 2026-08-05 for the Wild Injections sun/lakitu pool
(`FLAG_KEY_VERSION` 27 → 28). The version byte is stamped into every ROM,
so all 20 seeds moved for that reason alone: pinning the constant back to
27 reproduced the previous hashes exactly, which is the check that this
regeneration hides no real change. Default options leave the injection
mode Off, so no gameplay byte differs.

Re-captured again 2026-08-09 for the wider title-hash icon set: ICON_TILES
grew from 15 to 20 rows and the palette digit was dropped, so the 40-byte
sprite table at `FS_SEED_HASH_DATA` differs for every seed and all 20 moved.
Verified the same way as the v29 recapture — seeds 1-3 generated before and
after with `--no-palettes` (the player wardrobe is not seed-deterministic)
and diffed byte by byte. Every difference lands inside FS_SEED_HASH_DATA; no
overworld, level or enemy byte moved.

Re-captured again 2026-08-06 for the v29 flag-key re-layout (issue #158).
Same story, verified the same way but end-to-end rather than by pinning a
constant, since the whole format changed: seeds 1-3 were generated before
and after and diffed byte by byte. Every difference lands in one of the two
places that carry the flag bytes on purpose — the stamp block at 0x19DF0 and
the title-screen verification icons at `FS_SEED_HASH_DATA` (0x3E93D), whose
hash folds `to_flag_bytes()`. No overworld, level, or enemy byte moved.
Re-captured 2026-08-10 for the title-screen B-to-mute toggle, which writes
25 bytes into every ROM (`title_screen::mute_routine` plus its hook), so all
20 seeds moved. Verified the same way as the recaptures above: seeds 1-3
generated before and after with `--no-palettes --patched-rom` and diffed byte
by byte. Exactly 24 bytes differ per seed, in two places — the `JSR` operand
at the hook site 0x30C94 and the 22-byte routine at 0x33529, which was $FF
filler. No overworld, level or enemy byte moved.

Re-captured 2026-08-11 for the dealt C1 floor (`capacity::deal_c1_floors`).
This one DOES change overworld topology, on purpose: each world is dealt a
floor of 11 / 14 / 17 instead of a flat 14, so shaping resolves differently.
It also draws twice from the shared RNG (the pair count, then a shuffle),
which shifts every downstream stream position — so all 20 seeds move for
two reasons at once and a byte-level diff could not attribute them.
Verified by pinning instead, the way the v28 recapture was: making
`deal_c1_floors` return `[C1_FLOOR; 8]` with no draw reproduced the
PREVIOUS hashes exactly, which shows the difference is the deal alone and
that threading the floor through the shaping sites changed no decision.
(The `C1_FLOOR_FLAT` env arm cannot do this job — it is `cfg(test)`, and
this file links the library as an outside consumer.)
Re-captured 2026-08-17 for the treasure-box room rules. Two changes, both
deliberate, and every seed moves because both shift the shared RNG stream:

1. A `$81` in a `Level_Event = 7` room that is not a real bro battle is
   rewritten by `ObjInit_HammerBro` into an unkillable object, so it is now
   excluded from every such room (`rewrites_hammer_bro`).
2. Those rooms are cleared to be left, so they take the bro-fight pool:
   the 8-Tank treasure room joins the Coin Ship as a `HammerBro` segment,
   and Dry Bones moved from `STOMPABLE_ENEMIES` to `HB_NEEDS_SHELL_ENEMIES`
   (it is stompable but revives, so only a kicked shell clears it).

Attributed rather than assumed. Against the previous build at default flags
(`hb_encounters` Off): **no** enemy ID in any treasure-box room differs, and
`0x0DA3A` (the 8-Tank slot) now holds vanilla `$82` in every seed checked.
That is the whole story — with `hb_encounters` Off, `hb_modes` is all-Off, so
routing that room through the HB path means its single entry no longer draws
at all where the old `ForceTankBro` row drew once. One fewer draw, and every
downstream consumer (chest items, later segments, the overworld) shifts. The
pool changes themselves only bite with `hb_encounters` on, which this sweep
does not exercise — `treasure_box_rooms_never_get_a_hammer_bro` and the
shell-pairing invariant in `enemies::tests` cover that instead.

Re-captured 2026-08-20 for the W8 bridges-out deal
(`overworld_build::locks::deal_bridge_spans`). Every seed moves, and for
the usual two reasons at once: `capacity::roll_bridges_out` draws once
from the shared RNG before the worlds are built, shifting every downstream
stream position, and the deal itself changes W8's lock placement on
purpose. Attribution is by census rather than by byte, since a lock moving
re-prices the world: `w8_bridges_out_census` shows the count going from
11.5/62.3/18.0/8.2/0% to 3.0/46.1/40.2/10.8/~0.02% across 0-4 spans out,
the same-span rate from 78% to 33%, and `test_route_census` at 1000 seeds
shows W8 mean routes 2.27 -> 2.25 (linear 4% -> 5%), overall 2.548 -> 2.537
(linear 6.60% -> 6.91%), nothing below its dealt floor either way.

Re-captured 2026-08-24 for the `SPOILED_SEGMENT_RANGES` off-by-one
(issue #181). The middle row ended one byte past the next real stream's
page byte, so after autoscroll removal the enemy-data walker resumed
mid-entry and stayed out of phase for 18 slots. Attribution is by
pinning, as with the v28 and C1-floor recaptures: restoring the range to
`0x0D037..0x0D042` reproduces the hashes above exactly, so this one byte
is the whole difference. What it changes: the walker now sees the two
segments it was reading through, whose 17 entries were pinned to vanilla
in every seed before. They are unrelated levels that merely sit next to
each other in the block — `0x0D041` is 4-1's underwater sub-area and
`0x0D049` is 5-4. Only four of the 17 can move: the two Big Berthas at
`0x0D042`/`0x0D045` (water) and the two para-troopas at
`0x0D068`/`0x0D074` (flying). The other 13 are `$90`-`$93`, the tilting
and twirling platforms, which belong to no class pool and so never draw
at any flag setting. Those four extra draws shift the shared RNG stream,
which is why all 20 seeds move and the overworld moves with them.
Nothing was being written to a wrong byte before the fix — the 18
out-of-phase slots held X, Y and page bytes, all `$01..$19` and in no
class pool, so 500 seeds at all-Wild never wrote one. It was latent, and
`every_enemy_entry_point_is_a_walker_segment_start` keeps it that way.

Re-captured 2026-08-26 for the Super Princess Peach title-screen fix. The
B-to-mute routine moved from 0x33529 to 0x33FF0 — same 22 bytes, different
home, because Peach's title logo claims 0x33530..0x336A7 and the randomizer
writes last. Every seed moves because the ROM bytes moved. Attribution is by
byte diff, as with the recaptures above: seeds 1-3 generated before and
after with `--no-palettes --patched-rom` differ in exactly 46 bytes, in
three runs — the 2-byte `JSR` operand at 0x30C94, the 22 bytes at 0x33529
returning to `$FF` filler, and the byte-identical routine reappearing at
0x33FF0. The routine's seeded music byte is unchanged per seed, so no RNG
draw shifted; no overworld, level or enemy byte moved.

Re-captured 2026-08-26 for the 1.2.1 bump. A version bump alone moves every
seed: `compute_hash` folds `CARGO_PKG_VERSION`, which is the whole point of
the version-guard. Attribution is by round trip *and* by byte. Round trip:
1.2.0 on this same tree reproduces the previous array exactly and 1.2.1
reproduces this one, so the version string is the only cause. Byte: seeds
1-3 generated at each version with `--no-palettes --patched-rom` differ in
2-3 bytes, every one of them inside `FS_SEED_HASH_DATA` (0x3E93D+40) -- the
title-screen verification icons, which is exactly what is supposed to move.

One trap worth naming: `cargo` did NOT rebuild on a version-only edit to
`Cargo.toml` here, so the first recapture attempt printed a stale binary's
hashes. Force it (`touch src/lib.rs`, or `cargo clean -p smb3-rs`) before
trusting any number this test prints after a bump.

Re-captured 2026-08-30 for the pipe screen-squish fix: the always-on
MaCobra bundle gained a 9-byte splice at 0x10476 (PRG008 $A466) that exempts
pipe travel from the left-edge crush death. It consumes no RNG, so nothing
downstream shifted — verified rather than argued: for all 20 of these seeds
the pre- and post-fix ROMs were diffed byte for byte (`--no-palettes
--patched-rom`) and the diff is exactly 0x10476..0x1047F on every one of
them, with no second span. No map tile, pointer table or level byte moved.

Re-captured 2026-08-31 for the off-path fort rule (`Forts` may no longer
take a blank the player cannot walk around; `try_fort_lock` and
`try_pipe_move` hold the same line). Overworld topology changes on
purpose. TWO causes are folded into this recapture and both are named
here on purpose:

1. The baseline was ALREADY stale at HEAD — PR #205 (three new king rescue
   quotes) rewrites quote text in every ROM and did not recapture, so all
   20 seeds had already moved before this change was written.
2. This change itself, which moves fortresses and therefore locks, C1, and
   the shaping decisions downstream of them.

Verified by pinning, the way the v28 and dealt-C1-floor recaptures were:
neutralising all three guards (an empty forced set in `Forts` and in
`try_fort_lock`, `any_fort_forced` returning false) reproduced the HEAD
hashes EXACTLY, all 20 seeds. So cause 2 is the guards alone — the new
`WorldState::forced_positions` and the census columns that read it change
no output — and cause 1 is inherited, not created here.

Re-captured 2026-08-27 for the Big [?] bonus-room shuffle, which is always
on. Every seed moves, for two reasons that are both intended:

1. `qol::big_q`'s lookup routine grew from 106 to 207 bytes (slot seeding
   plus four new 13-entry payload tables), and the Big [?] exit path's
   `JMP PRG026_AA8A` at 0x34A84 now jumps into it.
2. `big_q_rooms::shuffle` draws twice from the shared RNG and rewrites the
   per-row area/arrival tables, and 7-F1's drawn block is forced to Tanooki.

**Overworld topology is untouched**, which is the thing worth checking here.
The pass runs after `write_overworld`, so it cannot move a map tile — and
that was verified rather than argued: the 8 map grids were hashed for all 20
seeds with the `shuffle` call live and with it stubbed to return an empty
vec, and the two sets are identical. The ROM bytes differ, the maps do not.

Amended the same week: Unused Level 5's screens 6 and 7 got new arrival
coordinates after playtesting showed the originals killed the player. Four
table bytes, so every seed that draws one of those rooms moves. No RNG draw
changed — the pool is the same size — so this is a pure byte difference.

Re-captured 2026-08-29 again, for `shuffle_big_q_rooms`. The room shuffle is
now an option and **off by default**, so the pass no longer draws its two
values from the shared RNG on a default build, which shifts every module
downstream of it (`credits`, `items`, `king_quotes`, `koopalings`).

The on-path was checked against the build this option was carved out of: for
seeds 1-12, `--shuffle-big-q-rooms` reproduces `beta/next` byte for byte
apart from `[stamp]` (0x19DF0..0x19E09) and `[title_screen]` (0x3E924..),
both of which are derived from the flag key — and the key necessarily grew
one bit. The randomization itself is untouched.

Re-captured 2026-08-29 for the 7-F1 return fix: the entry and exit halves of
the `qol::big_q` routine now share one `bq_lookup` subroutine, which moved
every label and table after offset $09 and shrank it from 207 to 199 bytes.
Again a pure byte difference, and again verified rather than argued — for
each of these 20 seeds the pre- and post-fix ROMs were diffed byte for byte,
and the only bytes that changed outside `FS_BIG_Q_LOOKUP`'s own 224-byte
allocation were the exit hook's operand at 0x34A85. No map tile, pointer
table or level byte moved.

Re-captured 2026-08-30 for `qol::level_clock`: the level clock's frame
divider is now 60 rather than vanilla's 41, so a unit is a real second. It
is two immediate operands (0x34FC6, 0x3C517) and is applied to every seed,
so every hash moved. Verified rather than argued, the same way as the
entries above: for each of these 20 seeds the generated ROM had those two
bytes reverted to `$28` and re-hashed, and all 20 then reproduced the
previous baseline exactly — so those two bytes are the entire diff. No map
tile, pointer table or level byte moved.

Re-captured 2026-09-01 for the **1.3.0 version bump** and nothing else. The
hash folds `CARGO_PKG_VERSION`, so 1.2.1 -> 1.3.0 rewrites every seed's
title-screen verification icons and with them all 20 whole-ROM hashes. That
is the version guard working as designed, not a randomization change.

Attribution is by byte diff, the same way as the entries above: seeds 1-3
were generated with `--no-palettes --patched-rom` at 1.2.1 and again at
1.3.0, and every differing byte in all three lands inside
`FS_SEED_HASH_DATA` (0x3E93D + 40) and nowhere else — 9 to 11 bytes per
seed, all within the icon payload. No RNG draw moved, so no module
downstream shifted; the flag-key stamp at 0x19DF0 is byte-identical, since
the key does not carry the release version.

Re-captured 2026-09-01 for the Hammer-Bro march spacing. Wandering sprites
were spread by Chebyshev distance with a floor of 2 — which is exactly one
march leg, so a bro could land on another and force both to march again.
Spacing now runs on the march graph (`overworld_build::march`) with a floor
of 3 legs, so the chosen tiles moved.

Attribution is by byte diff, the same way as the entries above: seeds 1-3
were generated with `--no-palettes --patched-rom` before and after. Every
one of the 71 / 27 / 66 changed bytes lands in one of two regions and
nowhere else — the per-world map-object sub-tables reached through
`MAP_OBJ_*_MASTER` (6 / 3 / 5 bytes, the sprite coordinates themselves) and
the world pointer tables inside `WORLDS[..].rowtype_offset` (65 / 24 / 61
bytes, because `assign` splits HammerBro slots into sprite slots and filler
slots and feeds the two different pools). No map tile grid byte, no
map-object reward byte, no level byte and no flag-key byte moved, and the
RNG draw count is unchanged, so nothing downstream shifted.

Re-captured 2026-09-08 for the map-hints gate. `hints` had no effect outside
the world maze by accident rather than by decision, and the accident did not
hold: `lock_keys::stamp_hint_locks` returns early only when hints are *off*,
so with the default `hints: some` and no away locks it fell through to
`move_local_sky_locks` with an empty remote set — which recoloured **every**
sky lock on the map to the maze's local-sky tile `$7B`. Standard mode has
nothing to hint at, so those locks were wearing a distinction that means
nothing there. `randomize_inner` now forces `HintMode::Off` without the maze.

Three of the twenty seeds moved: 8, 16 and 18 — the ones with a sky lock on
the finished map. `randomizer::tests::hints_change_nothing_without_the_maze`
pins the rule now, and fails by 33 bytes on seed 8 if the gate is removed.


Re-captured 2026-09-19 for the item-roll move. `items::randomize` (Hammer Bro
rewards, Princess letter rewards, Toad House treasures, in-level chests) used
to run late, *after* the writer had already stamped the rewards the builder
distributed — so the reward table had two authorities and the builder always
lost. It now runs ahead of `overworld_pickup`, which is what reads that table
to build the pool the builder reattaches, and it draws from a dedicated
substream (`ITEM_SALT`) so the main RNG sequence is untouched.

All twenty seeds moved, and **`MAP_OBJ_REWARDS` is the only fingerprint region
that did.** Attribution is by byte diff, seed 12345 in both a standard and a
world-maze arm, `--no-palettes --patched-rom` before and after: of the 910
(standard) / 819 (maze) changed bytes, exactly 17 / 16 land in
`MAP_OBJ_REWARDS`, and **zero** land anywhere else in PRG010-012. Every other
region this hashes — the eight tile grids, the eight world pointer tables, the
map-object masters and their slot sub-tables, the four pipe-destination tables
and `FS_LOCK_ENTRIES` — is byte-identical. No map moved; the rewards standing
on those maps are different items.

The remaining changed bytes are the other item tables (the seven chest offsets,
`0x360DE` letters, `0x3B14B` Toad House) and the four passes that used to sit
downstream of the old `items` call and therefore saw a shifted main stream:
the mystery-anchor target, Koopaling and Boom-Boom hit counts, and the king
quotes.
