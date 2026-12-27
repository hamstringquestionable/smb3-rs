# World Maze — design charter

*Shipped to `beta/next` 2026-09-07 (PRs #215/#216/#217) — the
`experiment/world-maze` branch is gone. **Never playtested end to end.**
Supersedes the parked `experiment/mega-map` fold. Sections written before
2026-09-06 predate the fortress-FX rework; where that matters they carry their
own SUPERSEDED banner — read those before trusting a mechanism described here.*

A mode in which the eight world maps stop being a sequence and become the rooms
of one Metroidvania. Every world keeps its own palette, music, king, tileset and
grid — so every "keyed to eight worlds" assumption in the codebase stays true —
and the worlds are linked by **telepads**, by the **airship/castle** one-way
edge, and by **cross-world locks**.

**The mode is built and playable** (2026-09-05). `--world-maze` /
`--maze-wands` are real options, flag-key encoded, and they work in the browser
build as well as the CLI. Phase 1 (persistence, arrivals, telepads) was
hardware-confirmed; phase 2 — the generator, the whistle, the wand gate and
cross-world locks — is complete, executed on an emulated 2A03 and verified end
to end against finished ROMs.

**What has NOT happened is a playtest.** Nobody has played the assembled mode on
hardware or in an emulator. This branch's own history is the reason to say so
plainly: two of the telepad bugs were found only by playing, and one of them
(the arrival trampoline) was invisible to every per-caller test because it was a
shared prerequisite filed under one caller.

This document is the design record. It keeps the decisions that were *wrong* as
well as the ones that held, because most of what follows was settled by a
measurement that contradicted the plan.

**Where phase 1 lives:** `world_persist.rs` (the `$84A0` hooks, the arrival
tables, `PAD_ENTER` and its position key) and
`completion_bits.rs` (the packed per-world store, the derived stencil, the pack
and expand routines). Both carry the mechanism detail in module rustdoc; this
document does not repeat it. The engine-level facts they rest on are in
`smb3_rom_reference.md` under "World transitions and per-world map state" and
"World-map graphics: CHR banks and unused metatiles". Playtest ROMs come from
`testrom`.

**Where phase 2 lives.** The generator is `src/randomize/maze/`:

| File | What |
|---|---|
| `mod.rs` | `GlobalState`, the global fixpoint, `generate` and its solvability fallback |
| `walk.rs` | the two cross-world walkers — reachability, and the level-cost Dijkstra |
| `graph.rs` | the world-graph pass: spine, pad budget, roles, the `Knobs` |
| `roles.rs` | what a pad is for, and which terrain can host it |
| `fill.rs` | the key assignment: a constructive forward fill, with the swap search as fallback |
| `metrics.rs` | how many levels a run beats, and how many it cannot avoid |
| `writer.rs` | converters to the specs the ROM side takes |

The ROM side is `world_persist.rs` (arrivals, `PAD_ENTER`), `completion_bits.rs`
(the packed store, the new-game signal), `maze_state.rs` (the SRAM map),
`world_travel.rs` (whistle fast travel, the visited marker), `wand_gate.rs` and
`lock_keys.rs` (every lock in the game, home and away, in one position-keyed
table — it absorbed what an earlier `foreign_locks.rs` did; see
`docs/fx_table_redesign.md`). Ordering between them is stated once, in
`pipeline::randomize_inner`.

## Settled decisions

- **Gate/key vocabulary already exists**: lock/fortress, rock/hammer, water
  gap/canoe, pipe (free edge), airship (one-way), castle/wands.
- **Locks do not have to sit in the fortress's own world.** The engine already
  has a data-only exit for an off-screen lock (`patch_fortress_fx_screen_check`),
  which is the same case one level up. Cross-world locks are the mode's headline
  feature, not an extra.
- **Goal is K of 7 wands, then the castle.** K is the difficulty dial and K=0 is
  a pure maze, so it is one mode rather than two. K is also the counterweight to
  the pads: without it a telepad chain to World 8 trivialises the game.
- **Hammers are shortcuts, never keys.** Formal invariant: the maze must be
  solvable with zero hammers — checkable by running the fixpoint with
  `has_hammer = false`. Avoids the consumable soft-lock.
- **Warp whistle is fast travel gated to visited worlds**, so it can never reach
  anywhere new and needs no modelling in the solver.
- **`world_order` loses its permutation meaning and keeps its table.** What
  survives is "which world does clearing this world's airship send you to", plus
  the display renumbering, so the player always knows how far along the spine
  they are. The maze **forces `world_order` on**, because that table *is* the
  spine and the wand counter chains through the routine it installs.
- **`world_count` keeps exactly the meaning it already has**, and it turned out
  to need no new definition. `world_order::randomize` with `world_count < 7`
  returns a shorter order; the worlds it leaves out are still built, still on
  the ROM and still full of content, but no airship leads into them. In maze
  mode that makes them **reachable only by telepad** — which is as close as the
  terrain gets to the pad-only island the charter wanted, and it costs nothing
  to support. Solvability is scoped to the worlds the spine names
  (`GlobalState::in_maze`), exactly as a shorter game means fewer worlds in
  standard mode.

  **No shipped maze run has a short spine any more** (2026-09-11). World Count
  greys out under the mode and the form sends its default, and `world_order_and_shuffles`
  pins `world_count` to 7 so a CLI run and a pasted flag key agree with the page.
  Everything below still holds and is still tested: the capability is intact, the
  censuses exercise it, and re-exposing it is a UI decision — un-grey the control
  and drop the pin — rather than a generator change.

  **They are not merely optional, and this section used to say they were.**
  `in_maze` scopes two things — which fortresses must be beatable, and what the
  spoiler log counts. It does *not* scope the lock list or the fill's pool of
  candidate keys, both of which span all eight worlds. So the fill can hand a
  lock on the spine a fortress in a world the spine never names, and that world
  becomes **required**, reachable only through a pad. That is arguably the best
  version of the mode rather than a bug — it is the shape the charter wanted —
  but "optional bonus content" is the wrong thing to tell a player deciding
  whether a world is worth the detour.

  It is safe because the fill only ever takes a key from a fortress already
  reachable from the global start at the moment it places the gate, and the
  fixpoint walks all eight grids. What is *not* covered is the other direction:
  a fortress stranded in an off-spine world is invisible to `solvable`, so
  nothing distinguishes "bonus content nobody can reach" from "bonus content
  nobody needs". Deliberate for short spines; still worth knowing.

  **Pinned by `a_short_spine_is_still_winnable`** (a cheap property test at
  three spine lengths x two K values) and `maze_spine_length_census` (the whole
  7x8 grid). This paragraph previously cited `a_short_spine_still_finishes`,
  which never existed — so until 2026-09-10 **no test covered a spine shorter
  than eight at all**, and every maze test used the full `IDENTITY_SPINE`.
- **`maze_wands` (K) is a player-facing option**; the two generator biases are
  not. See "Knobs".

## Topology

**The airship/castle spine.** Clearing a world's airship moves the player to the
next world in the renumbered order — `1→2→…→8`, one-way. That is one Hamiltonian
path through the worlds, and it is the reason a maze cannot become a set of
disconnected islands.

The target is the fixed dock/castle tile (`TILE_AIRSHIP` `$C9`, `TILE_BOWSER`
`$CC`), not a marching map object. Neither tile appears in
`Map_Removable_Tiles` or `Map_Completable_Tiles`, so **nothing in the engine ever
marks them** — the spine edge is repeatable, which is what keeps reachability
monotone and lets a fixpoint serve as the solver.

**Telepads are the chords.** 1–3 per world, the same roll everywhere, paired
by depth: a pad's two ends may lie at most 9 levels apart in how far into the
run they are, preferring worlds two or more airships apart, with an
occasional bigger jump on a roll (see "2026-10-31: pads
paired by depth" below). They may lead anywhere,
including into a region reachable *only* by pad — a pad-only island holding a
fortress for a required lock is a deliberate and desirable shape.

**Pads are PAIRS.** Two pad tiles, one link, traversable both ways: step on A,
arrive at B; step on B, arrive at A. There is no such thing as an unpaired pad —
an odd leftover site is not placed at all.

**The budget is 16 ids, so 8 pairs.** `PORTAL_MAX = 16` arrival rows, one per
pad *tile*, shared with (now unused) pipe portals. Each half of a pair owns a
row, so a pair costs two. The cap is both the id encoding and the table bytes
(six arrival tables plus three key tables). Raising it is possible in PRG011 at
9 bytes per row, but the design targets 16.

> **A note on "one-way", because this wording cost a rewrite.** An arrival row is
> one-way *as a mechanism* — it maps one pad tile to one destination — and that
> is all the sentence "a two-way link costs two ids" ever meant. It is not a
> statement about the feature. **Pads are bidirectional pairs; airships are the
> one-way edges.** The "one-way is what stops the graph collapsing into a
> corridor" line under Topology is about the airship spine and nothing else.

**Cross-world locks.** Forward locks (fort in an earlier spine world, lock in a
later one) are always safe. Backward locks are the interesting ones — they force
a revisit — and are safe exactly when the pad web provides a return path, which
the global fixpoint decides.

## The generator

> **The percentages throughout this section are dated snapshots.** Cross-world
> lock rates, bridge-key rates, fallback rates, the invariant-3 hold rate — each
> was measured on the date its passage carries, over the seed count it names,
> and nothing re-checks them: no test asserts a percentage, so none of them can
> fail. Several were taken before the constructive fill replaced the swap search
> and before the fortress-FX rework. Read them for shape and for *which lever
> moved what*; re-run the measurement before settling a decision on one, and
> re-measure the baseline in the same run rather than comparing a fresh number
> against one written here. `fill.rs`'s own doc comment carries the fill's
> current table and is the closer thing to a live figure.

`WorldState::completable_sealed` is already the solver: close all locks, walk,
beat every reachable fort, open its locks, repeat. Each iteration is a sphere.
Over eight grids with cross-world edges it becomes both the global verifier and,
run incrementally, the generator.

### The decomposition

> **REVERSED 2026-09-07 — read this before the paragraph below.** The swap
> search is no longer the producer; the constructive forward fill is, with the
> swap search kept only as the fallback for gates the fill could not place
> (`fill.rs`'s `assign_keys` calls `constructive()` first). The reason the
> reversal happened is in `fill.rs`'s own doc comment: **a swap has nothing to
> aim with.** Measured, the constructive fill reaches 72% cross-world locks
> neutral / 73% preferring cross, against the swap search's worse spread — and
> the bridge gain came from the algorithm, not the aiming. The structural
> objection below turned out to be answerable rather than fatal: a stalled fill
> keeps the builder's assignment for what it could not place, which is the same
> safety net the swap search started from. See also "Measured 2026-09-06: the
> key-assignment fill rests on a false premise" later in this document.

**The forward fill was replaced by a swap search, and the reason is structural.**
The forward fill's first step needs a fortress inside the start region with
every lock closed — and the per-world builder deliberately puts forts *off* the
forced path, so the start region frequently holds none. A stalled forward fill
has to fall back to an arbitrary assignment for the remaining gates, which is
the retry loop it was meant to avoid. `maze/fill.rs` instead starts from the
builder's own assignment — every lock opened by a fort in its own world, already
known completable — and swaps the forts of two locks, keeping a swap only when
the maze is still solvable *and* no world's start region became a trap. It
cannot fail (the worst case is the assignment it started from) and it preserves
the fort/lock bijection for free, because a swap exchanges two forts between two
locks.

The obstacle to solvability-by-construction is that `locks.rs` today does two
jobs in one pass: it **places** a lock *and* **pairs** it with a fort, because
the placement guard (`completable() && completable_sealed(li)`) can only be
evaluated once the pairing is known. In a maze the first job is per-world and
the second cannot be. So:

- **Terrain and slots — per world, unchanged.** Grid shaping, pipe web, blank
  pools, and *where* content sits: level slots, fort slots, lock positions, pad
  positions.
- **Key assignment — global, new.** Which placed fort opens which placed lock,
  and which locks are locked at all.

The second pass is an assignment problem over positions that already exist,
which is why it needs no retry: start with every lock open, run the fixpoint for
sphere 0, then repeatedly close a lock and assign it a fort **from the currently
reachable set**. Closing a lock can still strand content, but that is one cheap
fixpoint check per step, not a rebuild. The pass never moves content between
worlds — levels stay in their own world, forts stay where placed — so the level
deck model is untouched.

> **Superseded in part, 2026-09-11.** A third pass, `maze::relocate`, does move
> content between worlds: one or two fortresses a seed change places with a
> level slot in another world. The level deck model is still untouched — the
> exchange is 1:1, so no world's slot count moves and both decks are dealt
> globally anyway. It runs between the pads and the fill, and it is exact rather
> than checked: both ends of an exchange sit in the same sphere, which makes the
> fixpoint provably identical afterwards. See that module's header for the
> induction, and for the two relaxations (earlier sphere, later sphere) it
> declines. **World 8 is held out**: its locks are the dealt bridge spans to
> the castle and the wand gate stands on the same approach, so a fortress moved
> on or off that corridor changes the endgame rather than how the map reads.)

**Standard mode is not touched in v1.** There is no clean seam to extract from
`locks.rs`, and sharing the code would move the overworld baseline and put the
change on the hook for the deep censuses (500-seed reachability, 1000-seed
route). The maze gets its own assignment pass; the duplication is honest,
because the two modes want different things — standard wants "a lock that cuts
this world well", the maze wants "a lock whose fort is anywhere in the reachable
set". Unify later only if a census says the maze's assigner subsumes the other.

### Two gate kinds

1. **Progression gates** — forward fill, ordered, produces a tree. Keys are
   always placed inside the already-reachable set.
2. **Free gates** — extra pads and locks whose forts are already reachable.
   They cannot break solvability, and they are where loops, shortcuts and decoys
   come from. Preserves vanilla's "a lock is a recovery shortcut" intent.

Build a bounded number of progression gates and dump the rest as free gates.
**Bound the fill by sphere count**, with a gate cap as a safety valve — sphere
count is the player-facing quantity.

### Where a pad LANDS: on its partner, and nowhere else

Two playtest reports, one cause. First a pad dropped the player on a blank
cell; then one dropped them on a pipe in another world; then they walked into a
spade panel expecting a pad and got the card game.

The first cut let a pad land on any placed slot, which was wrong twice over.
`stamp_slots` leaves `SlotKind::HammerBro` slots as plain path tiles, so **45%
of landings were on a cell the map draws nothing on** — but even fixing that to
"land on visible content" was fixing the symptom. **A pad's destination is its
partner pad**, always, and then the player can always see they have arrived and
can always go back.

The rules, all measured:

- **Every pad is half of a pair**, mutually pointing. No pad points at itself,
  no pad is unpaired, and the count is even and at most 16.
- **A same-world pair spans at least 8 grid cells** (4 map moves). The minimum
  measured span before this rule was **0** — a pad that teleported the player
  onto the tile they were standing on. A pair that cannot reach 8 inside one
  world becomes a crossing instead.
- **Landing on a pad does not re-trigger it.** All three branches reaching
  `PRG010_CEA7` sit downstream of an A-button *edge* test, so the hook fires
  when the player commits to a tile, not when they arrive on one. This is what
  makes pad-to-pad safe at all, and it is re-confirmed rather than assumed.

Cost to the shape of the maze, 60 seeds/arm: spheres 5.96 → 6.27, sphere width
2.85 → 2.71, pads per seed 9.30 → 8.63 (the dropped odd site), 97% of pairs
cross worlds. Nothing moved enough to change what the mode is.

### The pad has its own tile — `$DF`, and NOT a byte above the threshold

A pad used to be a spade panel (`$E8`), inherited from the POC where pads *were*
existing spade panels. Once the generator started stamping its own, that stopped
being free: on one played ROM there were **28 spade tiles of which only 9 were
pads**, World 2 had three and all three were card games, and nothing on screen
told them apart. Two out of three "spades" were a disappointment.

Pads are now `TILE_ALTSPIRAL` `$DF`. Three things had to hold at once:

1. **Enterable**, or the hook never fires — via **membership in
   `Map_EnterSpecialTiles`**, exactly as `$E8` reaches it.
2. **NOT at or above its page's `Tile_Attributes_TS0` threshold.** This is the
   trap, and it is worth stating loudly because the obvious choice walks into
   it: a page-3 byte `>= $E9` *is* enterable by threshold — and the same
   threshold is the engine's **level gate**. `MO_NormalMoveEnter` will not let
   the player walk *off* such a tile until it is completed, allowing only a
   reversal back the way they came ("you're not allowed to take the path until
   you complete that level!", `prg010.asm`). A pad can never be completed, because
   diverting at enter time means `MO_DoLevelClear` never runs. **A pad on a byte
   `>= $E9` would permanently sever every path it stood on** — invisible on a
   dead-end cell, fatal on a corridor.
3. **No CHR written.** The four quadrants point at existing patterns
   `$80`/`$82`/`$81`/`$83`, which close into a bright rectangular ring on black:
   a lit hatch, the inverse of every filled badge the map otherwise uses. Those
   are the same four tiles the wand-gate skull tried to *overwrite* — pointing
   at them is free, writing them was the bug.

Two constraints picked the art. Quadrants below `$80` **animate** (`Map_DoAnimations`
swaps patterns `$00`-`$7F`), which is why `TILE_LARGEFORT` is documented as
going visually corrupt; and **World 6's palette page 3 has colour 1 and colour 3
both `$30`**, so anything drawn on colour 3 is invisible there. A colour-1 ring
on colour-0 black is legible in all eight worlds.

Two bonuses fell out. `$DF` is **not** in `Map_Completable_Tiles`, so a pad
takes no packed-store bit — the worst case drops from 43 of 48 to **41 of 48**,
and "a pad stays a pad" becomes structural rather than observational. And it is
in `Map_Object_Forbid_LandingTiles`, so a marching Hammer Bro cannot land on one.

### Pad roles are the per-world interface

The per-world builder never learns that a world graph exists. It is handed a
count and a set of roles:

- **Hub pad** — in the start region, zero-key reachable. How a world satisfies
  invariant 3 when its airship path is gated.
- ~~**Island pad**~~ — see "The island pad, and why v1 does not have one" below.
- **Shortcut pad** — reachable, but behind a lock. A shortcut that opens later.

All three are queries against machinery that exists: `islands.rs` knows island
regions, `forced_positions` knows cut vertices, `locks.rs` knows what is behind
a lock.

Two consequences:

- **Pads are placed after the per-world builder finishes**, not before it.
  `roles::classify` sorts a *finished* world — `pad_sites` filters against
  slots that are already standing. Placing them earlier is precisely what an
  island pad would require, and is most of what the next section costs: a pad
  arrival is the only thing that could make an island region eligible to hold
  content, and content is dealt before any pad exists.
- **The role allocator needs a fallback.** Not every world's terrain has an
  island — W1 does not. So a role is a request, not a contract, and the
  distribution of granted roles is a census output.

### The island pad, and why v1 does not have one

**Corrected 2026-09-05, because the first version of this section got its own
evidence wrong.** It said "0 island landings in 800 world-seeds" and concluded
the terrain offered nothing to build on. The number was real but it measured the
wrong thing, and the conclusion happened to survive for a different reason.

What is actually true, measured over the same 800 world-seeds
(`maze_terrain_pools_census`):

```
island sites   128 total, mean 0.16, by world [0, 0, 100, 22, 0, 0, 6, 0]
```

So cells no walk reaches **do** exist — 100 in World 3, 22 in World 4, 6 in
World 7, which are the canoe-and-water worlds. `Connectivity` bridges islands
with pipes up to a budget, and what is left over is this. A pad tile could stand
on one.

**And pairing made it mechanically possible for the first time.** When pads were
independent one-way edges an island pad was incoherent — you could arrive
somewhere with no way back. A pair puts one half on the island and one on
reachable ground, and the island is enterable and leavable by construction.

**It still is not worth building, and this is the honest reason:** an island
holds no *content*. `HammerBroFill` claims every reachable blank and the content
phases run before any pad exists, so an unreachable region is an unreachable
region full of nothing. Landing there gets the player an empty cell and a pad
home. To make it the charter's "pad-only island holding a fortress for a
required lock", the pad has to be placed **inside** the per-world pass, before
`Levels` and `Forts`, with `Connectivity` told to leave that island unbridged
and `Locks`/`Shaping` — which guard on `completable()` — taught to believe in
the pad as an edge.

That is the real cost, and it was always the real cost; the earlier "the pool is
empty" framing made it look cheaper to dismiss than it is. `WorldTerrain::island_sites`
is kept and measured so the number stays visible, and `all_sites()` excludes it
so the placer can never draw one by accident.

### Boundary conditions

**The per-world builder still runs.** What changes is `start → target` becoming
**`entries → exits`**: entries are the tiles you can arrive on (pad arrivals,
the world's start tile), exits the tiles you must be able to leave from (pads
out, the airship, the castle). Everything per-world — grid theme, pipe web,
blank pools, level deck, hammer bros, toad houses, spades, the march graph — is
unchanged.

Its guarantee drops to two local obligations, and nothing else:

1. The start region has an ungated exit (invariant 3).
2. Every content slot is reachable from *some* entry, with locks held open.

Global solvability is no longer a per-world property and must not be checked as
one. That is what lets a world be genuinely incomplete on its own, which is the
whole point of the mode.

### Knobs

There are **two**, and both are defaults-are-null: at their default value each
does nothing, so a census with defaults reproduces the null-model baseline and
any movement is attributable to a single dial.

**`fort_distance_bias`** is the main one. `-1.0` keeps a lock's fort near it
(local, vanilla-ish); `0.0` accepts any solvable reassignment, which is the
null; `+1.0` pushes keys as far along the spine as the graph allows, which means
into other worlds. Magnitude is a probability rather than a switch, so the dial
is continuous.

**`foreign_landing_bias`** decides how often a pad lands in a world other than
its own. `0.0` makes every pad a same-world hop (position keying gives those for
free); `1.0` makes every pad a crossing. This is what decides whether the eight
worlds are a graph or eight rooms with local shortcuts.

**`maze_wands` (K) is the one that reached the option screen**, and the sweep is
why. It is not a length dial, it is a **floor** (`maze_wand_gate_sweep`, 40
seeds per K, zero unwinnable at every K):

| K | mean levels beaten | min | median | max |
|---|---|---|---|---|
| 0 | 26.6 | **1** | 29 | 42 |
| 1 | 26.8 | 7 | 29 | 42 |
| 2 | 27.3 | 13 | 28 | 42 |
| **3** | **27.8** | **16** | **28** | 42 |
| 5 | 29.8 | 16 | 29 | 42 |
| 7 | 36.4 | 24 | 38 | 45 |

At K=0 a telepad chain can drop the player beside the castle and some seeds
finish in a **single level** — the charter's "a telepad chain to World 8
trivialises the game", at its worst. K=3 raises the floor to 16 while the
*median run is unchanged*: the degenerate tail costs nothing to remove. The
floor then plateaus at 16 through K=5 and only moves again at 6-7, by which
point the median has climbed to 33 and 38. **3 is where the dial stops buying
and starts charging**, and it is the default.

The two generator biases stay internal constants. They move the mean by about
one level where K moves the floor by fifteen, so by the same discipline they
have not earned a control the player has to understand.

**Two knobs that were considered and rejected**, both on the discipline that a
knob has to be earned:

- **Lock density** — "what fraction of lock sites are live gates". It cannot
  exist: every fortress must have exactly one lock (a lock breaking is the only
  feedback that says which fort did it, and a world's lock count is how the
  player deduces its fort count), so the assignment is a bijection and the count
  is not a free parameter. The bijection still holds and the knob
  still cannot exist, but **the deduction is gone as of `maze::relocate`**: a
  fortress can now stand in a different world from its lock, so a world's lock
  count says nothing about its fortress count. What replaced the deduction is
  the hint tiles — `LockHint` on the fortress, and the key's world number on
  the lock at `HintMode::Full`.
- **Key depth within a sphere** — the charter's proposed secondary dial. It is
  subsumed by `fort_distance_bias`: spine distance already orders keys from
  "same room" to "three worlds back", and a second dial over the same axis would
  need a census to tell the two apart before it earned its name.

### Choice survives at two scales

- **Local** — within a world, the existing route machinery works with
  entry/exit substituted. A world with two pads and an airship has *more*
  natural route choice than vanilla, because it has multiple exits. C1's
  definition survives; its calibrated baselines do not.
- **Global** — **sphere width**, the number of distinct gates openable in a
  given sphere. Width 1 is a corridor, width >= 2 is a real decision. This is
  the direct analogue of the existing "at least 2 routes in the choice band",
  one level up, and the spoiler log should report it per sphere.

New instruments to earn by census: sphere count, sphere-0 openness, sphere
width, bottleneck count, backtrack cost. The **per-sphere spoiler log** is the
primary debugging tool and should be generated *during* the fill, as a
first-class output like `BuildResult`, not reconstructed afterwards.

**The standing bill:** two sets of censuses forever, paid every time either
overworld mode is touched.


### How long is a maze game

`maze_game_length_census`, 60 seeds at the shipping K=3. The unit is content
beaten — a level tile cannot be walked past, so "how far is the castle" is
naturally measured in levels, and a fortress is a level you also have to play.

| | mean | min | median | max |
|---|---|---|---|---|
| **beaten on a completion** | **26.6** | 11 | 27 | 42 |
| strictly required | 12.9 | 2 | 12 | 21 |

Of 62 levels + 17 fortresses, **a run plays about 43% of the game and about 21%
of it is unavoidable**; ~11 of the fortresses beaten are detours the lock/key
structure forced rather than content on the way.

"Strictly required" is the cut-vertex sense: blocking that level makes the game
unwinnable. It is much smaller than what a run beats, and the gap is the size of
the choice the maze offers — a low required-count with a high played-count is a
map with real alternatives, not a short one. The two are measured by different
instruments on purpose (`required_levels` re-runs the global fixpoint 62 times
per seed; `completion_cost` simulates a player who beats exactly what they must),
so a bug in one does not move the other.

### The content floor — the length a seed will never fall below

`maze_game_length_census` above measures a *typical* run. It says nothing about
the bottom of the distribution, and the bottom was bad: without a floor, K=0
produced runs as short as **2 levels** and K=3 as short as **7**, against a
median of 23 for both.

**The wand gate does not fix this, and cannot be asked to.** K is a floor, not a
length dial (see [`DEFAULT_WANDS_REQUIRED`]) — it lifts the bottom of the
distribution and leaves the median alone, which is exactly why K=0 has the same
median as K=3. But K=0 is a setting players ask for, and telling them to raise K
to avoid a two-level seed is charging them a mode they did not want.

**The variance is in the maze layer, not in the terrain, and that is the whole
reason a redeal works.** Redealing the maze on the *same* eight worlds, 200
grids x 20 deals each:

| | K=0 | K=3 |
|---|---|---|
| sd BETWEEN grids | 2.95 | 2.49 |
| sd WITHIN one grid | 8.08 | 7.15 |
| share of variance that is the grid | **12%** | **11%** |

The median grid's twenty deals spanned **28 levels**, and the tightest grid in
the sample still spanned 16. A grid whose first deal came out under 14 has a
per-grid mean of 20.3 against 21.8 overall — **an ordinary grid that got a bad
deal, not a grid that cannot produce a long game.** No grid of 200 ever failed
to clear 14 in twenty deals.

So `generate` deals again when a maze prices below `CONTENT_FLOOR`, keeping the
longest deal it saw rather than failing. Measured over 300 seeds:

| K | redeal % | mean deals | worst | min | median | shipped under floor |
|---|---|---|---|---|---|---|
| 0 | 20% | 1.26 | 6 | **14** | 25 | 0 |
| 3 | 10% | 1.13 | 5 | **14** | 25 | 0 |
| 7 | 0% | 1.00 | 1 | 20 | 35 | 0 |

**Re-measured 2026-09-10, after the route Dijkstra became a radix heap** (PR
#234). Moving tie-breaks moves maps, so the floor's cost was re-checked rather
than assumed, and it came out slightly cheaper: K=0 redeals **18%** of seeds
(mean 1.22 deals, worst 4) against 20% / 1.26 / 6 before, K=3 **9%**, K=7 none,
and nothing ships under the floor. The floor-sweep table above predates that
change — read its 12 / 16 / 18 rows as relative rather than current.

The shape is preserved because a rejected deal is redrawn from the whole
distribution rather than conditioned to land just above the floor: K=0's minimum
moves 2 → 14 while its median moves only 23 → 25 and its maximum not at all.

**Two things were tried first and measured not to work.** Both moved the median
and left the minimum where it was, which is the trap this whole section exists
to record:

- *Ban a pad near the castle.* A pad two tiles from Bowser's door is real and
  worth fixing on legibility grounds, but as a length fix it is worthless: a
  sweep of "no goal-world pad within D of the castle" for D = 4..24 left the
  minimum at 7 at every threshold. One seed priced at 7 with its nearest pad 28
  tiles away.
- *Require the castle to sit N key-rounds deep.* `goal_sphere >= 2` and `>= 3`
  both leave the minimum at 8. Only `>= 4` moves it (to 18), and it keeps 21% of
  seeds — a rejection rate an order of magnitude worse than the floor's, for a
  worse result.

The lesson is that a short seed has several independent causes — a lightly
gated castle, a cheap route, a lucky pad — and each proxy catches one of them.
Pricing the thing itself catches all of them.

**Cost.** A deal is ~10 ms native / ~13 ms WASM, so the floor adds under a
millisecond to the mean (measured: WASM `generate_patch` with the maze on went
122.1 → 122.9 ms over 40 seeds) and about 45 ms to the rare six-deal seed.
`keep_n_sealable` is deliberately **outside** the deal loop: it is a third of
the generator's cost, one global fixpoint per lock, and a deal about to be
discarded does not need repairing. `MAX_DEALS` bounds the tail; because the loop
keeps the best deal seen, exhausting it degrades length rather than failing.

### 2026-10: the floor measures the shortest route, not a lazy run

Everything above priced a maze with `completion_cost`, a "lazy" player who beats
the **cheapest** reachable fort whenever the castle is locked off, needed or
not. `maze_route_census` (`maze/tests.rs`) can now measure the real thing — the
shortest route, as a minimal set of levels, forts and airships, proven exact on
most seeds — and the lazy number turned out to be mostly detours:

- over 1,000 seeds it tracked the exact shortest route only loosely (r ≈ 0.6),
  and a lazy score of 34 sat on a seed whose shortest route was 8;
- against 34 real beta maze races (racetime.gg, from 2026-09-14, regenerated
  with the current build) it predicted the winner's time at **r = 0.28**. The
  shortest route predicted it at **r = 0.69**; winners average ~1.3 minutes
  per item on it.

So the floor now prices a deal with `metrics::shortest_lower_bound`: an
optimistic estimate of the shortest route that is never above the truth. It is
a single Dijkstra in which a lock edge arrives at `max(cost so far, cost of its
fort)`, re-solved until fort costs settle, with K wand airships as a second
target. It tracks the exact shortest at r = 0.78 (K=3) / 0.84 (K=0), the
winner's time at r = 0.63, and costs **0.12 ms against the lazy run's 1.2 ms**.
`completion_cost` is test-only now.

**`CONTENT_FLOOR = 10`, counting levels, forts and airships** (airships take time
and have to be played). Being a lower bound, "estimate ≥ 10" guarantees no seed's
shortest route is under 10. The owner's target was the rest: short runs are fun
while they stay uncommon, about 1 in 10 under 14. Measured on 1,000 seeds each,
against the old floor:

| | K=0 old | K=0 new | K=3 old | K=3 new |
|---|---|---|---|---|
| shortest route < 14 | 23.6% | **13.4%** | 5.8% | **3.4%** |
| shortest route < 10 | 3.8% | **0%** | 0% | **0%** |
| shortest min / median | 4 / 17 | 10 / 18 | 10 / 18 | 11 / 19 |
| mean deals | ~1.22 | 1.53 | ~1.1 | 1.39 |

A projection from seeds dealt under the old floor said 10% under 14 at K=0; the
real 13% is higher because the lazy floor had been filtering some short deals
on its own. Accepted as is. The extra redeals cost nothing measurable: WASM
`generate_patch`, 100 seeds, maze on, median 76.2 → 75.4 ms at K=0 and
76.2 → 74.3 ms at K=3 — the cheaper check pays for them.

### 2026-10-30: pads rolled per world, rescue retired

*Items 1 and 3 were superseded the next day by "2026-10-31: pads paired by
depth"; the rescue pass (item 2) stays retired.*

Three changes on one branch, each measured with `valley_pad_census` (200 seeds
x K=0/3/7, vanilla and generated maps):

1. **A valley pad stays out of the opening.** A pad on W8's screen 3 (the
   bridge approach to the castle) was already "earned": its partner had to be
   a gated site in another world (`graph::valley_earned`). It now also may
   not stand in the start world, the world its airship leads to, or any world
   a pad links straight to the start world (`graph::Opening`). Before this,
   W1 and W2 hosted roughly a sixth of all valley partners.
2. **The post-fill rescue pass is gone.** See "Invariant 3 is RETIRED": it fired
   on ~99% of deals and supplied ~40% of every maze's pads.
3. **The pad roll is per world.** With rescue gone, one roll dense enough to
   restore the pad count pushed K=0 redeals to 32–48%, because planned pads
   shorten a run more than rescue pads did. Where a pad stands decides what
   it costs: pads in the opening are the earliest shortcuts and drive the
   redeal rate, and W8's tile count *is* the valley-pad rate (one W8 tile
   lands in the valley ~30% of the time). So `graph::OPENING_PAD_WEIGHTS`
   `[3,5,1,0]` covers the start world and its successor, `W8_PAD_WEIGHTS`
   `[3,5,1,0]` covers W8, and `MIDDLE_PAD_WEIGHTS` `[0,2,4,4]` the rest.

The owner's targets were pads near the rescue-era count, K=0 redeals at most
~15%, and valley pads on no more than about one seed in five:

| | maps | pad tiles | redeal % K=0/3/7 | valley pad % | content K=0 |
|---|---|---|---|---|---|
| before | vanilla | 14.7 | 30 / 26 / 3 | 20–22 | 14.4 |
| after | vanilla | 12.4 | 14 / 13 / 1 | 14.5–15.5 | 16.2 |
| before | generated | 14.7 | 34.5 / 30 / 7 | 17–24 | 13.9 |
| after | generated | 12.4 | 15 / 12.5 / 2.5 | 15–16 | 15.3 |

`maze_route_census`'s shortest-route figures in the table above were **not**
re-measured for this change.

### 2026-10-31: pads paired by depth

The per-world roll treated a symptom. A 10,000-deal K=0 study on the 3.0.1
generator (floor off, every first deal kept) asked which pads put a deal
under the content floor, and the answer was not a kind of pad:

- **The redeal rate tracked how many pad tiles W1 and W2 held**, ~9 points a
  tile (0 tiles: 0%, 5+: 46%). No single world pair or role stood out.
- **Removing one pad fixed 75% of rejected deals**, and the culprits were
  spread over every pairing; 43% of rejected deals had two or more, usually
  a chain (a W1 pad out, then a second pad on).
- **What a pad saves is its jump**: the depth of its far end minus its near
  end, depth being the bound's cost from the start with that pad removed.
  68% of pads saved nothing; pads spanning 8+ were 21% of all pads and
  carried half of every level saved; none spanning 5 or less saved 6+.
  Hub or Shortcut made no difference (1.3 vs 1.1 levels).

So pairing now reads depth (`metrics::ShortestBound::depths`, recomputed after
every pair) and prefers partners within `graph::PAD_JUMP_CAP` (8). A site with
nothing in reach takes its nearest partner on a roll of
`graph::PAD_JUMP_KEEP` (0.7) per level over, and is otherwise dropped. That
roll is the dial for the occasional big jump.

With that in place the earlier hand tuning came out:

- **One roll for every world**, `graph::PAD_WEIGHTS` `[0,2,4,4]`.
- **`valley_earned` is gone** (gated partner, other world, opening ban). With
  the cap, pads from W1/W2 into the valley ran 0.1% without it, and it moved
  K=0 redeals by under 2 points.
- **A valley pad stands on the first two nodes**, (5,50) and (5,52)
  (`graph::VALLEY_PAD_LAST_COL`). On 3.0.1 about 80% of valley pads were on
  (5,54/56/58), next to Bowser and past every bridge span. The cap does not
  touch these: a valley pad pairs deep with deep, a small jump.

2,000 seeds, `pad_pattern_census`, vanilla / generated maps:

| | pad tiles | redeal % K=0/4/7 | W1/2→W8 | valley pad | on 54/56/58 | content K=0 |
|---|---|---|---|---|---|---|
| 3.0.1 (rescue) | 14.5 / 14.3 | 30 / 20 / 4 · 35 / 26 / 7 | 33–38% | 26–31% | 21–25% | – |
| flat roll, no cap | 15.4 / 15.5 | 45 / 33 / 8 · 51 / 40 / 12 | 40–46% | 37–46% | 30–40% | 12.9 / 12.7 |
| **shipped** | 14.9 / 14.9 | **9 / 7 / 2 · 12 / 11 / 4** | 2.5–4% | **12% / 11%** | **0%** | 16.8 / 16.2 |

About one seed in six ships a pad past the cap, nearly all of them 9–10
levels; a fifth of the deals that roll one are redealt, against a tenth
overall. A world can now end up with no pad when all its sites are dropped:
0.14 such worlds a seed, the start world on ~7% of seeds. That is allowed —
every world still has its airship.

### 2026-10-31: neighbour hops (playtest)

A playtest of the cap-8 build found too many pads going to the same worlds.
The census agreed: depth climbs steadily along the airship chain, so "close
in depth" mostly means "the next world", and 60% of pairs joined worlds one
airship apart (uncapped: 24%). Raising the cap alone bought variety only at
the price of redeals (cap 12: 42% neighbours, 26% K=0 redeals); picking the
widest jump under the cap, or alternating widest and random, sat on the same
line.

What moved it was choice, not reach. Half of all pairing decisions had a
partner within the cap two or more worlds away, and a random pick took one
only a third of the time. `choose_partner` now prefers that partner (two
airships apart on the spine, `spine_positions`), and with the preference the
cap could widen to 9. A cycling deck of caps (12/10/8/6) measured the same as
a flat 9 and was not kept.

2,000 seeds, flat roll, vanilla / generated:

| | neighbour pairs | same-world | redeal % K=0 | redeal % K=4 | content K=0 |
|---|---|---|---|---|---|
| cap 8, random pick | 60% / 58% | 7.3% / 7.6% | 9 / 12 | 3 / 7 | 16.8 / 16.2 |
| cap 8, prefer 2+ away | 36% / 32% | 4.8% / 4.5% | 14 / 18 | 6 / 9 | 15.9 / 15.3 |
| **cap 9, prefer 2+ away** | **25% / 22%** | **3.4% / 3.5%** | **19 / 25** | **8 / 13** | **15.0 / 14.6** |
| no cap | 24% / 25% | 5.5% / 6.1% | 39 / 43 | 14 / 20 | 13.0 / 12.8 |

The owner's call on the cost: redeals are not player-facing beyond generation
time, and a deal is the cheap part (the worlds are built once), so a K=0 rate
near 20% is accepted for pads that go somewhere.

### 2026-11-01: the Uncapped Pad Jumps option

An opt-in flag (`Options::uncapped_pad_jumps`, maze only) sets
`Knobs::pad_jump_cap` to `u32::MAX`, so every legal site is a candidate
partner and the `PAD_JUMP_KEEP` fallback never fires. Nothing is forced: the
partner is still a random pick. The 2+-airships preference stays on, and
uncapped it can nearly always be met, which is what moves the last two
columns. 1,000 seeds, K=0, vanilla / generated (`PAD_UNCAPPED=1
pad_pattern_census`):

| | redeal % | deals a seed | content | neighbour pairs | W1/2 → W8 pad |
|---|---|---|---|---|---|
| cap 9 | 21 / 25 | 1.3 / 1.4 | 15.0 / 14.7 | 25% / 22% | 9% / 10% |
| uncapped | 43 / 48 | 1.9 / 2.0 | 12.6 / 12.4 | 3% / 3% | 50% / 46% |

K=4 redeals 16 / 21%, K=7 none. Valley pads unchanged (~12%). The
early-to-Dark-Land pad on half of seeds is the honest description of the
flag, and the tooltip says so. The owner chose to keep the preference rather
than pair at random uncapped, which would bring neighbour hops back.

Measured again over the anchor pair (below), which stays on under the flag:
K=0 redeals 43 / 48%, content 12.5 / 12.5, W1/2 → W8 48 / 49% — the flag
reaches the same place either way, so its own figures barely move. What
moves is the gap to the default, which the anchor narrowed: content 13.8 →
12.5 at K=0 rather than 15.0 → 12.6.

### 2026-11-01: the anchor pair

`graph::ANCHOR_SPAN`. Before any other pair, one site in the world at
airship-chain position 1 or 2 (game worlds 2-3) is joined to a site four
positions further along, past the cap; the cap then governs every other
pair. Which world, which site and which partner are all still rolled.

**How it was found.** The required-stage count (see "Required stages: the
linearity baseline") turned linearity into something cheap to measure, and
three probes narrowed down what drives it:

- **Redealing a maze on the same eight worlds** swings a 12-required seed
  anywhere from 3 to 23, and its families from 1 to 17. The worlds do not fix
  linearity; the deal does.
- **Re-rolling one layer of the deal at a time** (pads / fort relocation / key
  fill, the others held): the pad layer alone carries nearly all of a full
  redeal's spread (required sd 5.5 against 5.6), the key fill 3.4,
  relocation 2.0. Re-rolling the pads also re-fits the keys to them, so "the
  pads" means the pads plus the keys they make the fill choose.
- **Moving dealt pads within their worlds**, pairings and keys kept, moves
  required by only 1-3, mostly *lowers* families, and breaks 15-20% of seeds.
  Where a pad stands inside a world is not the lever; which places it joins
  is.

Over 45,000 pads, a pad's jump size predicts nothing on its own (mean jump
+0.04 against required). What does is a **big jump (6+) whose shallow end is
within 4 stages of the start**: seeds with none average 12.8 required, with
one 11.3, two 10.1, three 8.8, and the effect holds in the 90% of seeds with
no early pad into World 8 (13.2 → 11.1). A capped pairing deals no such pad
on 56% of seeds. One guaranteed early pad into the middle of the run is the
smallest rule that supplies it.

**Measured** (`pad_rule_census`, harness, 500 seeds a K at K 0/3/4, families
from 80 a K; vanilla / generated):

| | required | ≤14 | 20+ | families | long & varied | content | content 18+ | redeal | W1/2 → W8 |
|---|---|---|---|---|---|---|---|---|---|
| cap 9 alone | 11.9 / 12.1 | 71 / 69% | 9.3 / 8.6% | 4.5 / 4.2 | 5.4 / 3.8% | 15.1 / 14.8 | 25 / 23% | 14 / 18% | 12 / 12% |
| **anchor pair** | 10.0 / 10.7 | 84 / 82% | 2.0 / 2.8% | 5.3 / 4.6 | 10.8 / 4.6% | 13.9 / 13.7 | 16 / 11% | 21 / 23% | 22 / 24% |
| uncapped | 8.2 / 8.6 | 94 / 92% | 0.4 / 1.4% | 6.2 / 5.9 | 4.6 / 2.5% | 12.6 / 12.4 | 4 / 5% | 29 / 35% | 47 / 47% |

"Long & varied" is content 16+ with 5+ families. Uncapped buys the most
families but does it by making seeds short — it halves the long-and-varied
share and leaves 1 seed in 20 at content 18+. The anchor is the only rule
tried that *raised* the long-and-varied share. Redeals by K, cap / anchor /
uncapped: K=0 21 / 30 / 44%, K=3 17 / 24 / 35%, K=4 10 / 12 / 18%.

**The cost to know about: early pads into World 8 double** (12% → 22% of
seeds). The anchor itself never lands there — chain position 1-2 plus four
is 5-6 — but it pulls the deep worlds closer, so the cap then admits more
early → W8 pairs. Valley pads are unchanged (~11%), and neighbour pairs fall
25% → 13% (`pad_pattern_census`).

**Tried and not kept**, all on the same census:

- *Span 5* (2→7 / 3→8): worse than 4 on every figure, with W1/2 → W8 at 29%.
- *An early floor*: shallow sites choose first and prefer a jump of 6 to the
  cap. Mild on vanilla maps, nothing on generated ones; alone it halved
  early → W8 pads, but that vanished combined with the anchor.
- *Anchor plus floor*: vanilla families 6.0 (uncapped's 6.1) at a third of
  uncapped's extra redeals, but on generated maps half the family gain for
  nearly uncapped's redeals, and the long-and-varied share back at the cap's.

### 2026-10-31: the floor counts every wand airship

The bound read the larger of the castle path and the path to the K-th nearest
wand airship, which leaves out the other K-1 airships the run must also play.
Against exact shortest routes (40 seeds a K, floor off so rejected deals were
kept) it sat +4 under the truth at K=0, +8 at K=4 and +17 at K=7, and every
K=4/K=7 deal it rejected had a real route of 12 or more.

`ShortestBound::estimate` now also prices the wands by levels and forts only
(wand airships free), takes the K-th smallest, and adds the K airships: one
of the K the run plays is at least that far in levels, and an airship is
never shared between paths the way a level is. It never read above a real
route in that sample. Summing the K paths was tried too and rejected: the
paths share their early levels, and 39 of 40 K=4 seeds read above the real
route.

2,000 seeds, `pad_pattern_census`, vanilla / generated, redeal % K=0/4/7:
9.1 / 7.2 / 2.2 · 12.1 / 10.6 / 4.0 before, 9.1 / 3.2 / 0 · 12.1 / 6.7 / 0
after. K=0 does not move (no wands to add); at K=7 the bound now reads ~21
and nothing is redealt.

**Race fairness was looked at and deliberately left alone.** Route counts per
seed range from a handful to well over a thousand, and the typical random route
is usually 1–3 items over the shortest, but neither tracked the spread of
finishing times in a race; level length, travel and deaths dominate that. A
seed where the lazy run sits far above the shortest (gap ≥ 10) does show the
median finisher ~7 minutes behind the winner against ~2–3 otherwise — a weak
signal on a small sample, and not something the generator should steer.

### How the baselines get made

No knob below has a measured value, and none can until something exists to
measure. The way out is the one the current builder used: **measure a null
model first, then add one lever at a time.**

**The null model's instrument is gone; its numbers are the record.** The
uniform placer in `maze/pads.rs` was deleted once the real placer existed,
because it emitted *unpaired one-way* pads landing on arbitrary slots — a shape
the generator can no longer produce, and one the design doc itself records as a
playtest bug. A census over it measured a maze this code cannot emit, which is a
trap rather than a baseline. The table below stays: it is what every later lever
was argued against.

The null model was the crudest thing that is still a maze:

- eight per-world builds, unchanged (`overworld_build::build` as it stands);
- the spine assumed — world *i*'s airship goes to world *i+1*, which needs no
  ROM change to measure, only an edge the verifier believes in;
- pads placed **uniformly at random** on legal blanks, roles ignored, budget
  respected, destinations random;
- no fill and no assignment pass: every lock keeps a fort in its own world.

Run the verifier over N seeds and read off sphere count, sphere-width
distribution, how often invariant 3 holds by accident, and the solvable rate.
Those are the baselines. They are not a target — they are "what happens if we
connect eight worlds and change nothing else", and every knob afterwards is
argued as a delta against them.

The null model is *expected* to fail often. That failure profile is the
measurement: it says which levers are load-bearing rather than which sound
clever. If invariant 3 already holds in most seeds, the start-region rule is a
cheap guard rather than a placement phase; if sphere count is already 4 with no
fill, the progression-gate machinery is smaller than planned.

This mirrors `forts.rs`, which measured uniform placement (24% of forts forced)
before adding its single preference, and it is the ladder discipline: one lever,
measured, kept or discarded.

### The null-model baselines — MEASURED (2026-09-05, 200 seeds)

`maze_null_model_census` and `maze_pads_vs_spine_only`, over the same flag arms
the overworld census uses (50% base / 25% more-hammer-rocks / 25% 8s-are-wild,
start↔airship swap rolled per world):

| Quantity | Null model |
|---|---|
| solvable | **100%** |
| spheres | mean 6.01 (min 3, max 12) |
| sphere width | 0:17% 1:23% 2:17% 3:12% 4:10% 5:7% 6:5% 7:3% 8+:7% |
| sphere-0 openness | 18.7% of all content reachable with zero keys |
| goal sphere | mean 3.46 (max 11) |
| wands before goal | mean 5.76 of 7 |
| pads placed | mean 9.25, max 16 |
| **invariant 3** | **55.8%** (893 of 1600 world-seeds) |
| spheres, spine only (no pads) | mean 10.79 |
| pads shortened the game | **99.5%** of seeds |

Four findings, and they redraw the plan:

1. **Solvability is not the problem, and was never going to be.** The per-world
   builder already guarantees each world completable from its own start, and
   the spine deposits the player on exactly that start — so the null model is
   solvable by construction. `the_spine_alone_completes_the_maze` keeps that
   honest: a failure there means the maze walker or the fixpoint is wrong, not
   the map. The generator's job is *shape*, not *validity*.

2. **Invariant 3 as the charter worded it is a real placement obligation — but
   the charter worded it too strictly.** "An exit reachable with zero keys"
   holds barely half the time (55.4%), because the per-world guarantee is start
   → target *with locks openable* and the invariant asked for it *with every
   lock closed*. But a fortress inside the start region **is** a key the player
   can go and get, and the property that actually prevents a soft-lock —
   ungated exit **or** a fort that opens one — holds **100% of 800
   world-seeds**. The rule is a cheap guard; the pad budget stays free.

3. **Uniform pads are a pure shortcut, and they gut the game.** They cut the
   sphere count nearly in half (10.79 → 6.01) in 99.5% of seeds, and drop the
   wands collectable before the castle from 7 to 5.76. That is the charter's
   "a telepad chain to World 8 trivialises the game", now with a number on it.
   Roles are therefore load-bearing rather than a refinement: a pad web placed
   without them *removes* progression instead of adding it.

4. **The progression-gate machinery is smaller than planned.** Sphere count is
   already 6, not the 4 the doc guessed a fill would be needed to reach — the
   per-world lock chains supply it. What is missing is not depth but *width
   discipline*: 40% of spheres are width 0 or 1 (a corridor), and the tail runs
   to 8+ where a whole world opens at once.

### Build order — all five steps done

1. ~~**`GlobalState`, a directed cross-world walker, and the global fixpoint —
   as a pure verifier.**~~ **DONE** (2026-09-05) — `src/randomize/maze/`, with
   the cross-world walker beside `walk_reachable` in `map_walker.rs`. The
   spoiler log is `Spheres::spoiler`. Shipped with the crude uniform pad placer
   in `maze/pads.rs`, since **deleted** — see below.
2. ~~**Census the null model.**~~ **DONE** — the table above.
3. ~~**World-graph pass**~~ **DONE** — `maze/graph.rs`. Spine order, pad counts
   and roles per world, and the id budget spent in strict priority order:
   safety pads first, then shortcut, then free.
4. ~~**Pad placement** by role~~ **DONE** — `maze/roles.rs`. On finished worlds
   rather than in the per-world pass; see "The island pad" for why that is
   enough, and what it costs.
5. ~~**The key-assignment fill**~~ **DONE** — `maze/fill.rs`. Shipped first as a
   swap search, then reversed on 2026-09-07 to the charter's constructive
   forward fill, with the swap search kept as the fallback; see below.

### Step 1 in detail

**Its input already exists.** `build()` returns `BuildResult { worlds:
Vec<BuiltWorld> }`, and each `BuiltWorld` carries that world's `grid`, `slots`,
`locks`, `pipe_pairs` and `section_count`. `sources.rs` already constructs a
`WorldState` from one. So step 1 needs one `build()` call and eight state
constructions — no pipeline plumbing, no writer changes, and **no ROM writes at
all**.

What gets written:

- `GlobalState` wrapping the eight `WorldState`s plus the edge set — a struct
  and a constructor.
- **A global walker, written beside `walk_reachable` rather than replacing
  it.** It needs a world-indexed frontier and directed teleport edges; keeping
  it separate leaves standard mode's walker untouched, for the same reason the
  key-assignment pass does not disturb `locks.rs`.
- The global fixpoint: `completable_sealed`'s loop over eight grids instead of
  one, returning `Spheres` rather than a bool.
- The crude uniform pad placer, so a null model exists to point at.
- A census test in the existing `CENSUS_SEEDS` style.

Roughly 400-600 lines including tests; about half is the walker.

**Make the module `#[cfg(test)]` for now.** It is a measurement instrument and
nothing in the randomizer calls it. That also sidesteps the ungating trap: the
`cfg(not(wasm32))` gate on the existing maze modules exists precisely because
unreferenced code fails CI's wasm clippy pass, and `#[allow(dead_code)]` is what
CLAUDE.md forbids. The gate question only arises when the generator wires in.

**The one integration unknown:** whether eight `WorldState`s can be built
outside `build()`'s per-world loop without a small accessor — `WorldState` is
`pub(crate)` within `overworld_build` and its construction currently happens
inside that loop. A ten-minute problem, but it is the thing most likely to make
step 1 touch a file this document says it will not.

#### What step 1 actually cost (2026-09-05)

**The integration unknown was a non-problem.** `from_built` already wraps a
`BuiltWorld` back into a `WorldState`, so the maze is eight calls to it over
`BuildResult::worlds` — no accessor, no plumbing, and no file this document said
would be left alone was touched. The only change outside `src/randomize/maze/`
is the cross-world walker appended to `map_walker.rs`.

**The walker is a copy, and the copy is guarded.** `maze_reach_from` duplicates
`reach_from`'s 2-tile move expansion rather than sharing it, because sharing
means editing the walker every overworld census depends on. What stops the copy
drifting is `maze_walk_matches_the_per_world_walker`: over every world of every
census seed it asserts the maze walker, given the eight worlds and no links,
reproduces `walk_reachable` cell for cell — and reaches nothing at all in the
other seven. The oracle is the shipping walker, not a hand-written expectation.

Two semantics the walker had to get right, neither of which is in the sketch:

- **The target tile is a walk sink, but the spine edge leaves it.** `reach_from`
  refuses to expand out of `TILE_AIRSHIP` / `TILE_BOWSER` at all. The maze
  version skips only the *directional* moves and still fires outgoing links —
  an airship you cannot walk through is still an airship you can clear.
- **Canoes become a fixpoint, not a pre-pass.** `canoes_reachable` asks "can the
  player walk to a dock from the start, without canoes". Across worlds a pad can
  drop the player straight onto a dock in a world they have no other route into,
  so canoe activation is re-tested after each pass until it stops changing.
  Monotone, so it runs at most once per world with water.

## Invariant 3 is RETIRED (2026-09-07)

*"Every world's start-tile region must contain at least one exit reachable with
zero keys"* is no longer enforced, and `start_region_escapable` is no longer a
generation gate. Two independent reasons, and the second is why it is safe
rather than merely convenient:

1. **The constructive fill cannot strand anyone.** Every gate takes its key from
   a fortress already reachable *from the global start* at the moment it is
   placed, so every gate it writes is openable — strictly stronger than the
   rule. The rule also counts only a world's OWN fortresses as openers, so it
   rejected the mode's own formula: pad out, beat a fortress there, come back.
2. **The whistle is the escape hatch.** Never consumed, survives a game over
   (nothing on that path clears `Inventory_Items`), and the cycler always has
   the spine's first world to return to. A trapped start region costs a hop.

**What enforcing it cost, measured over 60 seeds:** 2.1 crossings per seed
forced back to local keys, 33% of seeds falling back to the swap search, and —
because `generate` answered one stranded world by discarding *everything* —
seeds shipping with no cross-world locks at all. Retired: cross-world locks
51% -> 76%, the World 8 bridge 37% -> 73%, nothing falling back.

**The replacement assertion is *sphere 0 must beat a fortress*** — the run has
to be able to begin. Three tests carry it.

**The whistle is now a safety property.** If the mode ever ships without one,
game over must return the player to the spine's first world rather than the one
they died in: set `World_Num` to the spine head on the continue path before the
map re-inits (vanilla lands them in place via `GameOver_AlignToStartY`). That is
also the transition signal the packed completion store already tests
(`World_Num != LIVE_WORLD`), so the persistence hooks fire correctly for free.

## Invariants

1. **Global completability.** The fixpoint reaches the castle and every fortress
   is beatable — no fort sealed behind its own lock, now across all worlds.
2. **Zero hammers.** Solvable with `has_hammer = false`.
3. **The start-region rule** — *a player who arrives in a world must be able to
   leave it again.* **Revised 2026-09-05, and weakened deliberately.**

   The charter asked for an exit reachable with **zero keys**. Measured, that
   holds only 55.8% of the time, and the target is ungated by terrain alone in
   just 7.8% of worlds — so as stated it is a placement obligation on every
   world, not a cheap guard.

   It is also stricter than safety needs. A fortress inside the start region is
   a key the player can go and get; what actually soft-locks is a start region
   with **no ungated exit AND no fortress that opens one**. `start_region_escapable`
   asks that instead, counting only the world's OWN forts (the worst case: a
   player arriving for the first time has beaten nothing here, and a lock the
   fill paired with a foreign fort can never be opened from the inside).

   The generator treats it as a hard invariant: hub pads are the first claim on
   the 16 arrival ids, the fill re-checks it on every swap, and anything still
   failing gets a rescue pad from whatever budget is left.

   *Retired 2026-10-30: the post-fill rescue pad.* Measured on the shipping
   generator it fired on ~99% of deals and supplied ~40% of every maze's pads,
   because after the fill most locks are opened by a foreign fortress, which
   this own-forts-only check reads as permanently shut. The safety it stood for
   is held by the fill, `GAMEOVER_RETURN` and the permanent whistle. The
   planned roll makes up the count now; see "2026-10-31: pads paired by depth".

   *Retired 2026-12-26: the hub-first claim.* The pre-fill half survived the
   rescue's removal: `graph::claim_sites` still gave a hub pad first to any
   world this check called trapped. It never fired. Pads are planned before
   the fill, while every lock is still opened by a fortress in its own world,
   and the builder makes each world beatable alone, so the check always
   passes there. Counted through the pipeline over 3,200 seeds (100 a arm,
   32 arms: Full / Lite x Standard / Uncapped reach x vanilla / generated
   maps x item gates x Hammer Bro shuffle, every redeal included): zero hub
   pads. Removing it left the output of every arm byte-identical. The check
   itself lives on in the fill's swap-search fallback, which is the last
   place it gates anything.

   **Measured, the correct form holds 800 of 800 world-seeds — 100%**, against
   55.4% for the charter's wording (`start_region_exit_rate`). So the
   start-region rule is a **cheap guard, not a placement phase**: the machinery
   stays because a safety property with no enforcement is a bug waiting for a
   rare seed, but it claims no pads in practice and the whole 16-id budget is
   free for maze shaping. The generator census confirms it from the other side —
   **0 hub pads requested** across every arm.

   This is the whole of the game-over and whistle safety story, and it is much
   narrower than "the pad island must be escapable". Dying on a pad-only island
   does not strand you there; it drops you at the world's start tile, and the
   island is re-enterable by its pad from the other side. The only thing that can
   soft-lock is a start-tile region with no way out.

   It is nearly free, because every world has an airship and the per-world
   builder already guarantees start → target. The maze version only strengthens
   that to "with all locks closed" — one ungated path. Everything else in the
   world may still be gated.

   The fill may satisfy it either way: leave the airship path ungated, or place
   a pad in the start region.

4. **Whistle: a world counts as visited only once its start tile is touched.**
   Game over, airship arrival and whistle travel all deposit the player on a
   start tile, so invariant 3 certifies all three destinations at once. A world
   only ever pad-hopped into an island of is correctly not whistle-able. Costs
   one bit per world plus a position compare on the map idle frame.

## Persistence and world transitions

The ROM-level mechanics — that a world map is never saved but recomputed from
PRG012 grid data plus the `Map_Completions` bitfield, that the bitfield walks
both halves, and who writes which half — are documented in
`smb3_rom_reference.md`, "World transitions and per-world map state". This
section records only what the maze adds.

### The store

Eight worlds of `Map_Completions` are packed one bit per completable cell into
`$7997`, two planes of `PLANE_RESERVE = 48` bytes (Mario's and the permanent
mirror; the split is a distinction the engine makes, not a copy).
`LIVE_WORLD` (`$7ABC`) names the world currently expanded over `$7D00`.

`LIVE_WORLD` exists because `World_Num` cannot answer "which world am I
leaving?" at the hook: **both of vanilla's paths into `PRG030_84A0` set
`World_Num` to the destination first** — `INC World_Num` on the airship,
`LDA Map_Warp_PrevWorld / STA World_Num` in the warp zone.

### The two hooks, and the bug they had — **FIXED 2026-09-05**

| Hook | Where | Fires when |
|---|---|---|
| pack (`WIPE_REPLACEMENT`) | the displaced wipe, early in `$84A0` | ~~`TRANSITION_FLAG` set~~ → `World_Num != LIVE_WORLD` |
| expand (`SWAP_AT_RELOAD`) | later in the same init | `World_Num != LIVE_WORLD` |
| new game (`NEW_GAME_INIT`) | the title screen's game-start init | always, once, when a game begins |

They used to be two different definitions of "a transition happened", and they
disagreed on exactly vanilla's own two world-change paths, neither of which
raised the flag.

Observed on `maze_J`: clearing an airship packs nothing (flag clear, pack
returns untouched, `LIVE_WORLD` still names the world being left), then the
expand hook sees the mismatch and lays the destination world's plane over
`$7D00`. **The outgoing world's progress is discarded having never been
packed.** The loss is one-directional and happens on every airship transition.

Note that the pack routine itself is already correct on this path — it packs
`LIVE_WORLD`, not `World_Num`. Only the trigger was missing.

### The fix: a new-game signal, then one transition test

Raising `TRANSITION_FLAG` at vanilla's two sites would work, but it costs bytes
in PRG030 (`FS_WORLD_ORDER` is 28 bytes and uses exactly 28) and preserves the
fragility — the bug was "we missed a path", and a flag guarantees there will be
another one.

Testing `World_Num != LIVE_WORLD` at the pack site cannot work on its own: with
the flag gone, a clear flag plus a world mismatch is ambiguous between a real
transition and a new game, because the title screen falls *through* into
`$84A0`. Disambiguating those is what the flag currently does.

So: **give the maze a real new-game signal, then both hooks can use the
compare.**

- The signal is the title screen's game-start init, `LDA #$00 / STA World_Num /
  STA Debug_Flag` at file `0x30CC2` (PRG024, CPU `$ACB2`). `world_order` already
  patches the `#$00` operand at `0x30CC3` and already NOPs the three bytes of
  `STA Debug_Flag` at `0x30CC7`. **A `JSR` is exactly three bytes**, so the call
  costs nothing new at the site.
- The routine lives in PRG025, which the title entry maps at `$C000` while
  PRG024 is at `$A000`, and which has ~2.7KB free. ~20 bytes: zero the packed
  store, zero `$7D00` (vanilla's wipe, performed in the one place it is
  correct), set `LIVE_WORLD = World_Num`.
- Both hooks then test `World_Num != LIVE_WORLD`. `TRANSITION_FLAG` is deleted,
  along with the requirement to have found every path that changes worlds.
  `PAD_ENTER` and the debug world jump hand back the bytes that raised it, and
  the airship path needs no PRG030 rent at all.

**As built (2026-09-05).** `NEW_GAME_INIT` is 25 bytes at `FS_NEW_GAME_INIT =
0x33FC8`, CPU `$DFB8` in PRG025, sited immediately *before* `FS_TITLE_MUTE`
rather than at the head of PRG025's free run — a bundled third-party title hack
writes from the first `$FF` it finds, which is `0x33529`, so the head of that
run is not a safe place to live. `WIPE_REPLACEMENT` shrank 33 → 31 bytes and
`PAD_ENTER` 114 → 111. `$7ABD`, which held `TRANSITION_FLAG`, is free SRAM
again.

**The routine had to do a fifth thing the plan did not list: zero `$7D00`.**
With compare-based hooks, the *first* `$84A0` of a new game compares **equal**,
so `SWAP_AT_RELOAD` never expands a plane over the live array either — and
vanilla's own wipe is gone, because that is the instruction the pack hook
replaced. Without the explicit zeroing a new game opens with the previous run's
completions lit in its starting world and packs them into the store at the first
transition.

**The test that would have caught the original bug now exists**:
`clearing_an_airship_packs_the_world_it_leaves` reads the engine's own `INC
World_Num` out of the ROM, executes it, then drives both hooks and asserts the
outgoing world's bit reached its packed plane. There was no test on the airship
path before, which is why a flag-versus-compare mismatch survived to a
playtest.

This also closes the standing "cold boot with dirty SRAM / game over into a new
game inherits the store" hole, since nothing can happen before Start is pressed.

Two preconditions, both already true:

- **Continue does not run the new-game init.** Vanilla Continue returns the
  player to the world they died in; that init sets `World_Num = 0`. If Continue
  ran it, vanilla would restart at World 1.
- **Attract mode is already disabled** on every build — `title_screen.rs` writes
  the demo-trigger operand to `#$00` unconditionally, not behind an option.

### Game over: force No Game Over Penalty on

MaCobra52's "No Game Over Penalty" (`qol/macobra.rs`) is currently an opt-in
option defaulting to false. **Maze mode should force it on.**

Its routine at `$BD40`/`$BD46` tests the map tile being considered for reset and
allows the wipe only for `$50`, `$E0` and `$E8` — the two toad houses and the
spade panel — skipping it for everything else. So with the patch on, a game over
makes toad houses and spade panels replayable and touches nothing else: level
clears, busted locks, cleared forts, bridges and removed rocks all survive.

That makes game-over semantics uniform across all eight worlds with no new code.
The live world keeps its progress because the wipe is skipped; the other seven
keep theirs because they sit packed in SRAM untouched. The asymmetry — losing
level clears only in the world you died in — exists only when the option is off.

Two couplings to remember:

- ~~**`$E8` is the telepad tile.**~~ **Resolved.** The patch clears completion for
  `$50`/`$E0`/`$E8` cells on game over, which used to be a live dependency
  between an imported IPS and the maze's tile choice. Pads are `$DF` now, which
  the patch skips — and skipping is harmless because `$DF` is not completable.
- **The patch's fourth write is at file `0x3D314` = CPU `$9304`**, about ten
  bytes from `PRG030_9314`, the game-over `AND` of the two completion halves that
  the packed-store design rests on. Two patches now edit the same short stretch
  of game-over code; check a seeded `--write-log` with both enabled.

### Two players, two worlds — BUILT (2026-09-27)

Vanilla cannot express "the players are in different worlds": `World_Num` is a
single global byte, and worlds only ever advance. The maze breaks both halves of
that, so a telepad used to drag the partner along — hand the turn over and they
were standing in a world that had been replaced, at coordinates belonging to a
map they never walked.

`player_worlds.rs` adds the one thing vanilla is missing: `PLAYER_WORLD`, two
SRAM bytes in `maze_state`'s run. **Everything else was already per-player** —
`World_Map_Y/XHi/X`, `Map_Entered_*` and `Map_Prev_XOff/XHi` are all two-byte
arrays indexed by `Player_Current`, and the map init restores both players' from
the backups.

**The whole feature is a choice between two entries the engine already has.**
`PRG030_8775` ends a turn, picks the next living player at `PRG030_879B` and
jumps to `PRG030_84D7` — the byte after the `Map_Completions` wipe inside
`$84A0`. So vanilla already re-runs the back half of the map init on every
hand-over, and that half redraws from `World_Num`. What it skips is the front
half: `Map_Init`, which rebuilds the world's nine map-object slots from ROM, and
the per-world flag clears. Skipping those is right when the world has not changed
and wrong when it has — a hand-over into another world would keep the previous
world's Hammer Bros standing on the new map. So the router sends a same-world
hand-over to `$84D7` exactly as vanilla, and a world-changing one to `$84A0`, the
full init. The two `completion_bits` hooks inside then pack the world being left
and expand the one being entered with no new code, because their trigger is
`World_Num != LIVE_WORLD` and nothing else.

**The rule, settled after the first playtest: only the live player is ever
repositioned.** Nothing either player does may move the other — not a telepad,
not an airship, not the whistle. That is a stronger statement than the first cut
made, and it is the one the mode wants: two private traversals of one shared
maze.

`Map_Init`'s player loop (`PRG011_A23E`) is what fought it. It walks *both*
player slots and resets each to `Map_Y_Starts[World_Num]` with X forced to `$20`,
wiping `Map_Entered_*`, `Map_Previous_*` and the scroll backups — so the first
cut, which routed a world-changing hand-over through the full `$84A0`, put both
players on the new world's start tile. **That loop is not a bug**: it is
vanilla's answer to a world change, where beating a world drags both players
forward and neither has a position in the new world worth keeping. So it is
gated, not removed, by a one-byte `HANDOVER` flag with three values:

| value | set by | `Map_Init` resets |
|---|---|---|
| `$00` | nobody — the resting value | the live player only |
| `$01` | the hand-over router | nobody |
| `$02` | the new-game signal | both, as vanilla |

`$00` covers the airship, the castle, the whistle, the warp zone and the
game-over return, and being the *default* is what makes a world change nobody
anticipated behave correctly. `$02` exists for one reason: vanilla leaned on the
two-player pass to give Luigi an initial position at all, and without it a new
game leaves his coordinates holding stale battery-backed SRAM.

Gating one loop takes two hooks, at `$A23A` and `$A271`, because the loop counts
`X` down from `Total_Players - 1` — without the tail, Luigi's pass would be
followed by Mario's and clobber him. Reimplementing the body instead would be the
same size and worse: `start_airship_swap` splices its own `JSR` over the body's
last store to re-stamp a swapped world's start column, so a private copy would
silently ignore swapped starts.

**Game over needs no code.** `GAMEOVER_RETURN` sends the player who ran out of
lives to the starting world, and because only the live player is repositioned the
survivor is untouched; when the turn reaches them the router restores their own
world and position.

Three more consequences worth writing down:

- **It stays one shared maze, not two games.** Completions are packed per
  *world* — both halves of `Map_Completions` — so a fortress one player clears
  is cleared for the other when they arrive. So are the wand table, the visited
  table and the map objects. Only *where you are* is per-player.
- **The four unbanked per-world flags** (`Map_Anchored`, `Map_WhiteHouse`,
  `Map_CoinShip`, `Map_Got13Warp`) are a known hole that two players in two
  worlds makes visible — one player's summoned canoe can be set when the
  other's map draws. Left alone deliberately (2026-09-27); fix it if it bites.
- **A telepad arrival was Mario-only.** `RESTORE_ARRIVAL` wrote the absolute
  `Map_Entered_*` addresses, so a pad taken by Luigi dropped him on the start
  tile and planted his coordinates in Mario's backup. Every store is indexed by
  `Player_Current` now; with one player that is the same address it hardcoded.
- **The wand-return cutscene zeroed both players' cameras.** `PRG030_9062`,
  which runs after an airship or castle clear and nothing else, loops over both
  player slots clearing `Map_Prev_XOff/XHi` — the bytes `PRG030_8634` restores
  `Horz_Scroll` from. Vanilla is right to: `Map_Init` then puts both players on
  the new world's start tile, where a zeroed camera is the correct framing. With
  independent worlds the partner's position survived and their camera did not, so
  the turn came back to them correctly placed on a map scrolled to page 0. Gated
  to the live player, in PRG027 — the cutscene has `PAGE_A000 = 27` throughout,
  so this costs none of PRG030's or PRG031's last always-mapped bytes.
- **The router has to live in PRG030**, and takes 24 of that bank's last 42
  bytes. The map loop banks PRG026 into `$A000` on its way to the hand-over, and
  `$84D7` opens by calling `SetPages_ByTileset` *because* it is entered with
  arbitrary banks — the death path at `PRG030_9130` jumps straight there out of a
  level. A jump into the map bank from that site would be a bet on the window.
  Its sibling — the marker gate — is hooked from PRG010's own `Map_No_Pan` and
  pays no such rent.
- **`Map_No_Pan` draws the inactive player's marker**, which in separate worlds
  is a partner stranded wherever their own map put them. The gate answers `$80`
  to the alive test — reads as "deceased", so vanilla's own `BMI` skips the draw
  — adding one new way to reach a branch that was already there.

What keeps the table true is `completion_bits`, not this module:
`WIPE_REPLACEMENT`'s world-changed arm is the single choke point for every world
change the live player can make (telepad, whistle, airship, warp zone), and
`NEW_GAME_INIT` seeds both entries with the starting world — which it must,
because `world_order` can start a game anywhere and zeroed bytes would tell the
second player they began in World 1.

One-player mode never reaches any of it: `Player_Current` never leaves 0, so the
router's compare is always equal and the marker gate sits behind vanilla's own
`Total_Players` test.

## Cross-world locks

> **SUPERSEDED by the fortress-FX rework (2026-09-06), one day after this was
> written.** Everything below reasons about vanilla's 17 FX slots
> (`FX_MAP_COMP_IDX`, `FortressFX_W1_W8`, `FortressFXBase_ByWorld`) and about
> budgeting cross-world locks against them. That whole chain is deleted: one
> jump-table word now points map operation 8 at a from-scratch, position-keyed
> routine, so there are no slots left to run out of and no separate cross-world
> mechanism — `lock_keys.rs` holds every lock in the game, home and away, in one
> table. **The current mechanism is `docs/fx_table_redesign.md` § "The design".**
> Kept because the engine facts it establishes (what `Map_Reload_with_Completions`
> replays, what an FX slot actually buys) are still true of vanilla and are what
> the replacement was designed against.

`Map_Reload_with_Completions` rebuilds the map from ROM and replays the
completion bitfield, swapping tiles via `Map_Removable_Tiles`. The lock tiles
are in that table, so **setting the bit is sufficient** — the FX system is not
involved in persistence at all. An FX slot buys the *animation* plus the bit
write at fort-clear time, nothing more.

Therefore:

- **Same-world locks need nothing new.** They already work; that is why phase 1
  works.
- **A cross-world lock needs one thing: the bit routed to the right world's
  storage.** The FX writes into `$7D00`, which is whatever world is loaded, so
  beating a fort in world 3 to open a lock in world 5 would mark the cell in
  world 3's array — the same aliasing that put a completed marker on a W2
  pyramid during the POC.
- **A cross-world lock consumes no FX slot.** There is no animation to play in a
  world you are not standing in.

The mechanism: a **"foreign locks busted" bitmask** in SRAM (one bit per
cross-world lock; 3 bytes covers 24), set on the fort-clear path, and applied at
map load — for each foreign lock belonging to the world being entered whose bit
is set, set its completion bit in `$7D00` before
`Map_Reload_with_Completions` runs. Simpler than writing into a packed plane,
which would need the target world's stencil derived while that world is not
loaded.

**The FX slot budget therefore constrains same-world locks and bridges only.**
There are 17 slots in the ROM (`FX_MAP_COMP_IDX`, 17 x 2 bytes), shared across
all eight worlds and already partly spent on W1's and W8's bridges. Cross-world
locks sit outside that budget.

Note for anything that reaches for the FX table directly: the engine resolves a
fortress's slot as `FortressFX_W1_W8[FortressFXBase_ByWorld[World_Num] +
$0745]`, so **slot selection is indexed by the current world** — a fort can only
ever name its own world's slice. Routing the bit around the FX system avoids
having to change that.


### The hook that sets a foreign bit

`Map_MarkLevelComplete` (PRG011), fortress branch at **`PRG011_BA7C`**. The
engine reaches it only when the tile the player is standing on is
`TILE_FORTRUBBLE` or `TILE_ALTRUBBLE` — i.e. a fortress was just beaten — which
is exactly the event a foreign lock needs, and it is a different path from
`MO_DoFortressFX`, so nothing about same-world lock FX is disturbed.

**The fort's identity is its position, and the position is already decomposed
into completion-array coordinates when we arrive:**

| register | holds |
|---|---|
| `Y` | column index — `(World_Map_XHi << 4) \| (World_Map_X >> 4)`, plus `$40` if the current player is Luigi |
| `X` | `Temp_Var13`, the completion row index (0-7), resolved through `Map_CompleteY` |
| `World_Map_Tile` | the rubble tile, already swapped |

So a foreign-lock table keys on `(World_Num, column & $3F, row)` — the same
"where is the player standing" key `PAD_ENTER` already uses, and no fort-id
numbering has to be invented or kept in sync. Mask `Y` with `$3F` to drop the
player half.

The routine lives in PRG011, which is mapped by definition since the hook is in
it. (This paragraph used to quote "390 bytes free, largest gap 277" — a
2026-09-05 measurement that the allocations made since have overtaken. Never
hand-copy those figures; run `smb3-rs <rom> --free-space`.)

**Two things to verify when building it:**

- Whether a fortress cleared by a *secret exit* still reaches `BA7C`. If it
  does, foreign locks open on a secret exit where same-world locks do not —
  strictly better than vanilla, and it would make the secret-exit question moot
  for foreign locks, but it must not be assumed.
- The exact splice. The three instructions in the block are all 3 bytes
  (`LDA/ORA/STA Map_Completions,Y`), and `BA89`'s `RTS` is shared with the
  non-fortress and skid-back paths, so the hook has to land inside the fortress
  branch and preserve `A`, `X` and `Y`.

## The wand gate

The goal gate is **not a lock tile**. A lock that no fortress opens teaches the
player the wrong rule about every other lock on the map, which is squarely the
legibility charter's problem.

It is a **wall**, cloned from World 8's own masonry:

- `0xE2` is the Dark Land wall — palette page 3, CHR quadrants `6C 6D / 6E 6F`,
  **blocks all four directions already**, and is in no behavior registry. As a
  barrier it costs nothing: no CHR work, no registry work, and it reads as
  castle masonry.
- **Do not add `0xE2` itself to `Map_Removable_Tiles`.** `IS_COMPLETABLE` tests
  a tile against `Map_Completable_Tiles` and `Map_Removable_Tiles`, and that is
  exactly what the packed store's stencil counts. Making `0xE2` removable would
  turn all **155** of W8's wall cells into completable cells — roughly 20 bytes
  of plane for W8 alone, against `PLANE_RESERVE = 48` for all eight worlds with
  a measured worst case of 42. The store would overflow into the mirror.
- **Clone the byte instead.** Take one of the 117 tile bytes unused in every
  world grid, in palette page 3, and write `6C 6D 6E 6F` into its four quadrant
  entries (four bytes of metatile data). Pixel-identical to the Dark Land wall,
  distinct identity, stencil grows by exactly one cell.

That also answers the hammer objection better than a lock tile would: a byte
that is neither a rock nor a lock is broken by nothing at all, so
`hammer_breaks_locks` cannot touch it. (That flag stays a player choice — a
player who enables it and hammers past something has chosen that, and the
zero-hammer invariant is unaffected either way.)

> **NOT WHAT SHIPPED (both paragraphs below).** The wand gate never joined the
> removable/completable tables: `wand_gate.rs` stamps `WAND_GATE_TILE` (`$D5`)
> into the grid directly and lifts it from its own routine, hooked on map reload
> and fill-attr. Its tests pin exactly that — `the gate byte is removable` and
> `the gate byte is completable` are both *assert-not*. The table relocation
> that did land (2026-09-07) was for the hint-locks feature's sky variant, and
> it used a 32-entry stride, not the 9-byte copies planned here. Kept for the
> costing, which is still a fair account of what growing those tables takes.

**Cost of the ninth removable entry.** The tables are packed and adjacent —
`Map_Removable_Tiles` (8) at `0x18447`, `Map_RemoveTo_Tiles` (8) at `0x1844F`,
`Map_Completable_Tiles` (5) at `0x18457` — and the loop bound is an `LDX #7`
immediate. Growing in place is impossible; relocate both tables to 9-byte copies
and repoint three absolute operands (`CMP Map_Removable_Tiles,X` and `LDA
Map_RemoveTo_Tiles,X` in PRG012, plus our own `IS_COMPLETABLE`, which reads the
same table) and two `LDX` immediates. PRG012 has 908 free bytes with a 576-byte
gap at `0x19DD0`, and PRG012 is mapped whenever this code runs. (Those two
figures are a 2026-09-05 measurement and are now well out of date — see
`--free-space`.) The gap still
needs the unreferenced check before it is claimed.

**Opening it** is then the same mechanism as everything else: when the wand
counter reaches K, set the gate cell's completion bit (both halves, so it
survives a game over). No FX slot, no animation — the map reloads on the way
back from the airship level anyway.

**Hazard to hold the line on:** map rows 7 and 8 share completion bit `$01`.
Today a stray bit landing on a wall cell does nothing, because no wall is
removable. With a removable wall on the map it would blow a hole in it. The
builder's shared-bit rule (#212) predates any removable wall, so the gate cell's
row/column pairing has to be held to it explicitly.

### Wandom: a hidden K (2026-11-07)

`maze_wands = 8` (`?` on the web page, `--maze-wands ?` on the CLI) rolls K
uniformly from the player's range — `maze_wands_min..=maze_wands_max`, default
2-6, any ends 0-7 — capped by the airships the spine offers, and hides it: the
readout shows `N/×` until the player beats one level drawn as a **pyramid**
(`$69`). Then a 1-up plays and the readout shows `N/K` for the rest of the game.
The oracle king always names the pyramid's world on these seeds. The code is
`maze::wandom`; what follows is the reasoning it rests on.

- **Which level.** Telepad depth from the start world, where the start world
  is depth 1 and a pad or the spine's airship hop is one step. Depths are
  searched in the order 3, 4, 2, 5, 1, 6, 7, 8; within a depth the candidates
  are shuffled and the first that qualifies wins. Qualifying means a plain
  level slot (no hand trap, no troll pipe), reachable at all, and **optional**:
  `spheres_with_blocked({cell}).solvable` — the same counterfactual the
  required-stage count asks. Measured over 200 seeds: depth 3 every time, no
  seed fell back, 0.43 ms per pick (release).
- **How the clear is noticed: by cell, not by level.** Every return to the map
  alive passes map operation 8 with the player on the cell just cleared (see
  the ROM reference, "Op 8 runs after every return to the map alive").
  `lock_keys::install_on_clear` swaps the first 35 bytes of the op-8 effect so
  the cell key is built before the orb test and the no-orb exit jumps to
  `FS_ON_CLEAR` instead of advancing. Nothing at or past offset 35 moves.
  Keying on the cell is what makes Deja Vu, chest endings and secret exits all
  correct for free: none of them changes which cell the player stands on.
- **The on-clear hook is general.** `FS_ON_CLEAR` is a 14-byte trampoline that
  maps PRG026 in and runs `maze::on_clear`'s dispatcher over a table of
  4-byte rows — cell key, flag address, value to `ORA` in. Wandom is its first
  row; a later "beat this level, do that" feature adds a row and never touches
  map-bank code. 32 rows reserved.
- **The reveal byte is the digit.** `maze_state::WANDOM_REVEAL` (`$7ADD`; two
  free maze bytes remain after it) holds `$00` or `$F0 + K`, so the readout draws it
  directly and holds no K of its own. Shared by both players: one screen, one
  castle.
- **The writer keeps sprites off it.** The W8 tank and piranha plants blank the
  cell under them to a path node, which would erase the pyramid; both pickers
  skip a pyramid slot.
- **The hidden K is `×` (`$FB`), not `?`.** The dialog font's `?` (`$EB`) was
  tried first. It is drawn in colour 0 and sits a pixel above the digits, and
  moving it would take a CHR edit that also moves every `?` in the king's
  letters. `×` uses the bar's own colours.
- **Players see an obelisk.** The king, the web tip and the changelog call it
  an obelisk; the code says pyramid, after the tile.
- **The range (2026-11-08).** The player picks K's ends on the web page: with
  `?` lit, number clicks alternate low end / high end, a high end below the low
  one swaps them, and equal ends turn Wandom off and make that number the
  fixed K. Clicking the lit `?` turns it off too. The flag key carries the low
  end in `maze_wands` (which a Wandom key otherwise leaves free) and the high
  end in a new 3-bit field, **both XOR their defaults**, so every key minted
  before the range existed still reads as 2-6. The default range draws exactly
  what the fixed 2-6 did, so those seeds are unchanged.

### Hidden world numbers: a second obelisk (2026-11-08)

`Options::hidden_worlds`, maze only, independent of Wandom. Every "WORLD n"
reads `×` until a second obelisk is beaten (`maze::hidden_worlds`).

- **Why.** The maze lets a player work forward from wherever a telepad drops
  them, and the world number says where they are in the run — which world's
  airship leads into World 8, and which world a Full-hints lock digit means.
  Worlds 1-7 are shuffled, so their maps do not give the number away; World
  8's map is the same every seed, so it is the one world a player can always
  name.
- **Placement is Wandom's rule**, through `wandom::pick_pyramid` with a
  `taken` list: never Wandom's cell, and Wandom's stays walled off while this
  one is tested, so both obelisks are optional *together*. Its own substream
  (`HIDDEN_WORLDS_SALT`), so turning it on moves nothing else. Same tile.
- **The trigger is an `on_clear` row** setting `maze_state::WORLDS_REVEAL`
  (`$7ADE`). After it, **one** maze SRAM byte was left (`$7ADF`), and the
  power-up gate's unlock bits (`maze_state::POWERUPS_FOUND`) took it in
  2026-11. The maze's own run is full; `$7ADE` is a zero/non-zero flag that
  could become a spare bit of `$7ADF` if a byte is ever needed.
- **Two draw sites, three screens.** `world_order` already rewrote both
  "WORLD n" draws to read its display table: `Map_ConfigWorldIntro` (PRG010,
  the arrival banner) and `StatusBar_Fill_World` (PRG026, map *and* level
  status bars). Each now `JSR`s a 14-byte copy of the same routine in its own
  bank (`FS_WORLD_DIGIT_MAP`, `FS_WORLD_DIGIT_BAR`) rather than one copy in
  always-mapped PRG030, which neither caller needs. `$FB` is `×` in the map's
  CHR (page `$16`) as well as the bar's (`$5E`).
- **The oracle.** With only this obelisk on he names its world; with both on
  he names one of the two at random — one extra draw, on those seeds only.

## Data model

Sketch, not a signature list — the point is that the maze's state is a thin
wrapper over eight existing `WorldState`s plus a small edge set.

```rust
struct GlobalState {
    worlds: Vec<WorldState>,   // the existing per-world state, untouched
    edges:  Vec<MazeEdge>,     // pads and spine edges, all directed
    locks:  Vec<MazeLock>,     // global: a lock's fort may live anywhere
    start:  (usize, Pos),      // starting world's start tile
    goal:   (usize, Pos),      // the castle cell
    wands_required: u8,        // K
}

enum MazeEdge {
    // Repeatable, one-way. A two-way link is two Pads and two arrival ids.
    Pad { from: (usize, Pos), to: (usize, Pos) },
    // Repeatable, one-way, grants a wand. One per world, spine order.
    Airship { from_world: usize, to_world: usize },
}

struct MazeLock {
    world: usize,
    pos:   Pos,
    fort:  Option<FortRef>,    // None until the fill assigns it
}
// foreign == fort.world != lock.world; it is derived, not stored.

struct PadSlot {
    id:   u8,                  // 0..15 — the arrival row it owns
    pos:  Pos,
    role: PadRole,             // Hub | Island | Gated
    dest: (usize, Pos),
}
```

**Everything is monotone**, which is what makes a fixpoint a sound solver:
pads are permanent, forts are permanent, and the spine is repeatable because
`TILE_AIRSHIP` and `TILE_BOWSER` are in neither `Map_Removable_Tiles` nor
`Map_Completable_Tiles`, so nothing ever marks them.

**The walker changes in exactly two ways:** the frontier becomes
`(world, row, col)`, and teleport edges become *directed*. `pipe_pairs` are
already teleport edges in `walk_reachable`; a maze edge is the same thing with a
world index on the far end and no implied reverse.

The fixpoint's output is the spoiler log, not a bool:

```rust
struct Spheres {
    solvable: bool,
    spheres:  Vec<Sphere>,
}
struct Sphere {
    reached: Vec<(usize, Pos)>, // newly reachable this round
    opened:  Vec<usize>,        // lock indices whose forts became beatable
    width:   usize,             // gates openable on entry — the choice metric
}
```

## Acceptance criteria

What a build has to prove, and where. The rows marked **exists** landed with
the verifier (step 1) and run in `src/randomize/maze/tests.rs`.

| Check | Statement |
|---|---|
| `maze_is_solvable` | the global fixpoint reaches the goal **and** every fortress is beatable, over N seeds — **exists** as `the_spine_alone_completes_the_maze` / `every_placed_slot_is_reached` |
| `maze_needs_no_hammer` | the same with `has_hammer = false` — **free**: the map walker reads rocks as walls, so every run above already IS the zero-hammer run |
| `every_start_region_has_an_exit` | invariant 3, per world per seed, with all locks closed — **exists** as `start_region_exit_rate`, and currently *measures* 55.8% rather than asserting; it becomes an assert when a placement phase owns it |
| `wands_are_collectable` | at least K airships reachable without passing the goal gate — **exists**, and the guarantee test asserts a lazy player actually collects exactly K at K = 0, 3 and 7 |
| `a_maze_rom_puts_a_pad_tile_under_every_arrival_key` | **end-to-end**: decode every pad key row out of a finished ROM and demand a **telepad** tile there. The pad tables and the map are written by different modules, and one row of disagreement leaves either a pad tile that does nothing or a teleport out of a cell with no pad drawn on it — the exact failure that cost a playtest session. Mutation-tested: stamping one row low fails it |
| `the_pads_still_fit_the_packed_store` | the pad tile `$DF` is **not** completable, so pads no longer grow the packed planes at all: 41 of 48 at the worst measured seed, against 43 when pads were spade panels |
| `every_pad_is_half_of_a_pair` | every pad's destination is another pad's tile and that pad points back; none points at itself; the count is even and at most 16; every same-world pair spans at least 8 cells. Subsumes the old `pad_ids_fit` — **exists** |
| `packed_planes_fit_their_reserve` | **exists today**, and neither the wand gate nor the pads cost it anything any more — the gate does not join `Map_Removable_Tiles`, and `$DF` is not in `Map_Completable_Tiles`. Worst case **41 of 48**, seven bytes of margin. The failure mode is silent, which is why it is asserted: the planes would run into the arrival variables sitting immediately after them |
| `the_maze_leaves_every_pipe_alone` | **exists today** — pipe tables and world pointer tables stay byte-identical |

Census outputs, none of which have a measured baseline yet: sphere count,
sphere width distribution, sphere-0 openness, backtrack cost, granted-vs-
requested pad role distribution.

## Answered (2026-09-05)

- **Where the wand state lives, and the hook that records it.**
  `maze_state::WANDS_TABLE` at SRAM `$7AC9`, eight bytes in the `$7AC1-$7ADF`
  run the maze owns; marked by a 14-byte routine in PRG030 chained through
  `world_order`'s `INC World_Num` replacement, which is the one site an airship
  clear always passes.

  **CORRECTION (2026-09-08): it was a counter, and a counter was wrong.**
  Nothing marks an airship beaten, so the spine edge is repeatable by design —
  and a counter bumped on every clear made a repeat clear a second wand, with
  seven trips through one airship opening a K = 7 gate. It is now a byte per
  world (`LDA #$01 / STA WANDS_TABLE,X`, idempotent), and the *gate* sums the
  table on each map load instead of comparing one byte. That is 11 more bytes
  in PRG012, which has room, and 2 fewer in PRG030, which does not — the
  16-byte gap the marker sits in cannot grow.

  The generator never needed a change: `spheres` already counted *distinct*
  reachable airships (`wand_tiles.filter(reach.contains).count()`), so the ROM
  now enforces what the model always assumed.
- **The player starts holding the whistle, and keeps it.** It is the mode's
  fast travel, so it is granted at the first frame rather than hidden: an
  earlier cut pinned one into a toad-house chest to guarantee it existed, which
  made the mode's core tool something to go and find. `completion_bits`'
  new-game init writes it into **inventory slot 0**, and `qol::starting_state`
  is told to start the player's own items at slot 1, so three requested items
  still fit and none of them is displaced.

  Slot 0 is not arbitrary. The inventory is a **compacted list**, not an
  addressed array: the engine gives every item the first free slot, and using
  one memmoves the tail down over it. Its panel handler reads slot 0 first and
  returns immediately when it is empty (`PRG026_A4A1`) — no cursor, no use — so
  a hole at the bottom is a dead panel, not a blank square. Two earlier cuts
  fell into this. Merging the whistle into the starting-items list ate one of
  the three the UI offers; moving it clear of them, to slot 3, meant that with
  the default of *no* starting items the whistle sat above three empty slots
  and could never be reached at all. The rule the two writers now share: fill
  from slot 0 up, never leave a gap, and the whistle takes the bottom because
  it is the one item the player is guaranteed to be holding.
- **The whistle is not consumed.** Vanilla's `Inv_UseItem_WarpWhistle` ends
  with `JSR Inv_UseItem_ShiftOver`, which deletes the item — correct for a
  one-shot warp, fatal for fast travel: one whistle would buy exactly one trip,
  and the mode's promise is that using it again takes you on to the next world.
  Those three bytes are NOPped in maze mode. It is safe to give away because a
  maze whistle **can never reach anywhere new** — the cycler only visits worlds
  whose `VISITED` byte is already set — so an unlimited whistle is unlimited
  *backtracking*, not a sequence break. That is the same argument
  `remove_whistles` rests on.
- **The whistle's picker** — no picker. It cycles: each use advances to the next
  world whose `VISITED` byte is set, wrapping, and with one visited world it is
  a no-op that puts you back on your own start tile. The warp zone is not reused
  and is now unreachable: the hook replaces `WWFX_WarpDoWind`'s
  `World_Num = 8` outright.
- **The cycle runs in play order, and the first cut got this wrong.** It stepped
  the *internal* world index, which `world_order` has already decoupled from the
  number the player sees — so the whistle visited the worlds in a sequence that
  looked arbitrary and changed shape every seed. A cycler you cannot predict is
  one you have to step through blind, which is most of the friction the mode's
  backtracking was supposed to remove. Fixed by emitting a per-seed successor
  table (`internal -> next internal`) laid out along the airship spine, with any
  off-spine world (`world_count < 7`) appended in internal order so it is still
  reachable. It costs 8 bytes of table and saves one byte of code. The table
  must be a **single eight-cycle**: the scan's "eight steps come home" exit —
  and with it the whole nowhere-to-go case — is false for a permutation with two
  cycles, and false in a way that surfaces as the whistle settling on a world it
  already passed rather than as a crash.
- **The "WORLD n" card is halved, and it is not the whistle's card.** Entering
  a world is three phases and only two of them move: the card sits motionless
  for `Map_Intro_Tick` = 128 frames, then the stars open out (~24) and close
  onto the player (~24). Nearly three quarters of the ~2.9 s is a still image,
  and the maze pays it on *every* entry — whistle, telepad and beaten airship —
  where vanilla pays it eight times a run. `WorldIntro_BoxTimer_NoSym`'s
  `LDA #$80` goes to `$40`, taking the sequence to about 1.6 s and leaving both
  star sweeps alone; they are the part that is actually a transition. Not
  shorter than that on purpose: this card is where the player is told which
  world the whistle landed them in, which in this mode is information rather
  than a formality. All three entry paths reach it through `$84A0`, whose init
  zeroes `Map_Intro_Tick`, so the card always re-seeds itself there and that one
  operand is the whole dial — `Map_Intro_Tick` is a shared scratch counter and
  patching its other writers would hit unrelated timers.
- **The wind sweep is four times faster.** `Map_WW_DeltaX` goes from ±2 to ±8,
  turning a 120-frame sweep into a 30-frame one; with the flash in front of it a
  hop costs about a second rather than two and a half. Vanilla priced that
  animation for a once-a-game warp, and this whistle is blown over and over. 8
  is not arbitrary: `WWFX_WarpDoWind` erases the player's map sprite on an exact
  `CMP` against their screen X, map positions are multiples of 16, and a delta
  that does not divide 16 would step straight past them. The flash is left alone
  on purpose — `WarpWhistle_Flash` is shared with the hand trap.
- **Does hammer-breakability key off `Map_Removable_Tiles`? No.** Vanilla's
  hammer tests `$51`/`$52` by range (`SUB #TILE_ROCKBREAKH / CMP #$02`), and the
  randomizer's `hammer_breaks_tiles` builds its own explicit table. **The wand
  gate is hammer-proof by construction**, flag on or off — it does not depend on
  a flag being off.
- **The `0x19DD0` gap in PRG012 — unreferenced check PASSED.** `prg012.asm` ends
  with "Rest of ROM bank was empty" after the unlabelled block at
  `$BC4A-$BDBF`; the run is `$FF` with no exceptions; an operand scan across
  PRG010/011/012/030/031 for absolute references into `$BDC0-$BFFF` found 83
  hits, every one a misaligned read inside a data table. The preceding 374 bytes
  at `$BC4A-$BDBF` are unclaimed but are NOT filler — they need their own check.
  Note the gap's head is **not** free in a randomized ROM: `FS_SEED_STAMP` (the
  flag key + seed stamp) sits at `0x19DF0` and had no registry row until now.
- **Does a secret-exit fortress clear reach `PRG011_BA7C`? Yes** — and that
  makes foreign locks behave *better* than same-world ones. On return with
  `Map_ReturnStatus == 0` the path is `PRG030_90C4` → `MO_Wait14Ticks` →
  `MO_DoLevelClear` → `Map_MarkLevelComplete`, and the fortress branch tests
  which map tile was beaten, not how the level ended. `Map_DoFortressFX` is set
  by Boom-Boom's defeat ball in PRG003, which is precisely what a secret exit
  skips. **So a foreign lock opens on a secret exit where an FX lock does not**,
  and `ensure_secret_exit_safe`'s reasoning does not apply to foreign locks.
  Read from the disassembly, not playtested.
- **The skull: there is none, and the attempt to draw one shipped a bug.**
  This is worth reading before anyone tries again.

  Every drawn pattern in map BG CHR pages `$14`-`$17` is terrain, panel art,
  masonry, the alphabet, digits or border fill, and no combination assembles a
  skull. So an attempt was made to *free* four tiles for one — `$80`-`$83` —
  on a three-legged argument: no metatile quadrant names them (all 1024 entries
  scanned), no `.byte` nametable stream on the map screen writes them (the three
  hits in the whole disassembly are the title logo and two level-font videos,
  all running a different pattern bank), and pages `$14`-`$17` belong to the map
  alone with the animation rotating `$00`-`$7F` only.

  **Every leg was true. The conclusion was wrong.** `$80`-`$83` are the four
  corners of the map's window boxes, drawn by a routine that *computes* the
  corner index — which no scan over declarative data can see. The first
  playtest came back with the corner deco shredded. Render the four tiles and
  it is obvious: `$80` turns right-and-down, `$81` left-and-down, `$82` and
  `$83` are the bottom pair.

  **The transferable lesson: a scan over declarative data cannot prove a tile
  unused, because code can compute a tile index.** Proving one free needs an
  emulator trace of what the map screen actually writes to the nametable, not a
  grep. The same caution applies to the "41 drawn but metatile-unreferenced
  tiles" figure recorded elsewhere — metatile-unreferenced is not unreferenced.

  The gate therefore wears `$D5`'s own vanilla art, the ornamental block, which
  reads as visibly *not* Dark Land wall. `wand_gate` now writes **no CHR at
  all**, and two tests hold that line: `the_box_corners_are_not_free_chr` pins
  the four corner patterns, and `the_gate_writes_no_chr` asserts the whole 128KB
  CHR region comes out untouched.

### Not every fortress can open a cross-world lock

> **SUPERSEDED by the fortress-FX rework (2026-09-06).** The constraint this
> section describes was a property of the old hook, and the code it names is
> gone — there is no `GlobalState::crumbling`, no `crumbling_forts`, no
> `FillReport::rejected_uncrumbling`, and no
> `every_cross_world_lock_names_a_crumbling_fortress` test. **A cross-world lock
> can be keyed to a tank now**, which the old hook forbade. Kept as the record
> of why the rework was worth doing.

A foreign lock fires from `Map_MarkLevelComplete`'s fortress branch, gated on
the tile under the player being `TILE_FORTRUBBLE` or `TILE_ALTRUBBLE`. Only
three tiles ever produce those — `Map_CompleteTile` indices 8 and 9, reached
from `TILE_FORT`, `TILE_LARGEFORT` and `TILE_ALTFORT`. Everything else completes
to a Mario/Luigi panel.

**World 8's tanks and battleships are the exception that matters.** They are map
object *sprites* floating over a cell the overworld writer deliberately blanks
to a path node — `write_tile_grid`'s sprite-mask pass, whose comment says so:
"W8 army sprites float on top of the grid; the underlying tile must be a plain
path node". Three of W8's four fortresses are like this in every seed.

A **same-world** lock does not care: it opens through `MO_DoFortressFX`, keyed
on an FX slot rather than on a tile. A **cross-world** lock keyed on one is
dead, and silently — the player beats the fortress and a lock in another world
simply never opens. Nothing in the game says why.

So `maze::crumbling_forts` reads the finished map (it must run *after*
`write_overworld`, or every fortress reads as blank) and `fill::assign_keys`
refuses any swap that would make such a fortress open a foreign lock. Rejecting
at assignment time rather than filtering the table later is the point: a lock
dropped from the table is a lock that never opens at all.

`every_cross_world_lock_names_a_crumbling_fortress` decodes the table out of a
finished ROM and checks each row's cell, because the generator cannot see map
tiles and the map tiles cannot see the assignment. It asserts sprite fortresses
are present too, so it cannot pass by the hazard disappearing; disabling the
gate fails it immediately.

## The state that must NOT persist

Two things looked like the Hammer Bro bug and are not. Both were investigated
after the first playtest and deliberately left alone; the first would have
broken the game.

### CORRECTION (2026-09-07): the HELP bubble is not load-bearing in a shipped ROM

The section below is true of **vanilla** and false of what we ship.
`autoscroll::disable_autoscroll` repoints every world's airship entry away from
the shared Toad-and-King object stream (`$D2AF`) to its own reworked level —
verified on a generated ROM, W1 `AF D2` -> `57 D7`. So the cutscene never loads,
`TAndK_WaitPlayerButtonA` never runs, the slot-0 token is never read, and nothing
writes the airship into slot 1. The spine edge works because the dock *is* the
airship level, not because the bubble came back.

`the_spine_edge_needs_the_help_bubble_back` asserted this only against vanilla
and so passed without ever looking at our output; it is now
`the_spine_edge_no_longer_needs_the_help_bubble` and checks both halves.

**The second consequence (2026-09-08): the bubble can be retired.** Because
nothing reads slot 0 any more, the maze clears it on entry to a world whose
airship has already been cleared — `map_objects::RETIRE_HELP_BUBBLE`, eleven
bytes on the tail of the restore, keyed on the same `WANDS_TABLE` byte that
holds the world's wand. It is written **only when autoscroll removal is on**,
exactly as the paragraph below demands: with `--keep-autoscroll` slot 0 is the
dock tile's token again and a permanently empty one would turn the spine edge
into a one-shot.

**The consequence is a budget.** Map-object slots 0 and 1 are free in a normal
seed — two per world — which is what makes a hovering marker over each lock
affordable. Measured (`pipeline::tests::map_object_slot_budget`, 30 seeds):
free slots go from ~2.8/0.0 to ~4.8/1.0 (W1-7/W8). It holds while autoscroll
removal is on, which is the default; `--keep-autoscroll` restores the vanilla
dependency, so any slot policy must key off that flag rather than assume.

### The king rescue, and why the HELP bubble has to come back

`TILE_AIRSHIP $C9` **does not enter the airship.** All seven `AIRSHIP_ENTRIES`
share one object stream, `$D2AF`, whose entire content is a single
`OBJ_TOADANDKING`. What happens next is decided by
`TAndK_WaitPlayerButtonA` (PRG024 `$A260`), and it branches on **slot 0**:

```text
LDA Map_Objects_IDs        ; the HELP bubble
BEQ standard_exit          ; gone -> dialog, back to the map
LDA #$03 / STA Level_JctCtl ; present -> "switch to airship"  <-- the spine edge
LDA #MAPOBJ_EMPTY  / STA Map_Objects_IDs
LDA #MAPOBJ_AIRSHIP / STA Map_Objects_IDs+1
```

So the HELP bubble **is** the switch that makes the dock tile the spine edge.
Persisting the rescue — keeping slot 0 clear across visits, which is what the
"the bubble came back, that looks wrong" complaint asks for — would make every
world's airship dock a **permanent dead end**. The airship would then be
reachable only by walking onto the marching object in slot 1, whose route comes
from `Map_Airship_Dest_YSets`/`XSets` in PRG011: **vanilla coordinates, which
nothing in the randomizer rewrites, on a map the randomizer redrew.** And
`maze/walk.rs` models the spine as an edge leaving `TILE_AIRSHIP`; it knows
nothing about a marching object. That is a solvability regression bought with a
cosmetic complaint.

`Map_Init` restoring the bubble is therefore **load-bearing**: it is what makes
the spine edge repeatable across visits, which is the property this document's
monotone-reachability argument rests on. The bubble is not claiming the king is
unrescued; it is saying "this world's airship edge is live", which is true, and
true of every world always.

`the_spine_edge_needs_the_help_bubble_back` pins it, and
`the_restore_can_only_ever_clear_an_id` decodes `RESTORE_OBJECTS` to prove the
module is *incapable* of conjuring or suppressing an airship.

**A pre-existing sharp edge found on the way**, which the maze mitigates rather
than causes: within one visit, dying on the airship leaves slot 0 already clear,
so re-entering `$C9` walks you straight back out and the vanilla-coordinate
marching airship is the only way in. Leaving the world and returning resets it —
which standard mode cannot do and the maze can.

### The four per-world flags — each declined on its own evidence

All four are cleared *before* the `$84CD` restore hook (`Map_WhiteHouse` and
`Map_CoinShip` inside `Map_Init` at `$84AD`; `Map_Got13Warp` and `Map_Anchored`
inline at `$84BB`/`$84BE`), so a restore there would work and a pack there could
not — the same shape as the objects. The machinery was not the obstacle; none of
them is worth the bytes:

- **`Map_Got13Warp` is not map state.** Its one reader is `ObjInit_WarpHide`
  (PRG001), which suppresses the hidden toad house **inside level 1-3**. Every
  other in-level item respawns on a replay, which this mode does constantly;
  persisting this one would make a single hidden door uniquely non-respawning.
- **`Map_Anchored` qualifies an object that does not exist.** It freezes the
  marching airship, and slot 1 is `MAPOBJ_EMPTY` on every world entry.
- **`Map_CoinShip` is already capped by the object fix.** `MapBonusChk_CoinShip`
  converts a slot holding `MAPOBJ_HAMMERBRO`; once a world's bros stay beaten,
  the scan finds nothing and no further coin ship can appear there.
- **`Map_WhiteHouse` is a slow faucet on an axis this mode does not ration.**
  Re-earning it needs a `Map_BonusType` arm, the coin count, and a world hop,
  for one item any toad house also gives — against ~30 bytes of PRG011 in a mode
  that already forces No Game Over Penalty and unlimited whistles.

## Measured 2026-09-06: the key-assignment fill rests on a false premise

Interrogating the cross-world lock system turned up one wrong fact holding up
one algorithm. Recorded here because the redesign it implies is larger than a
fix.

**`maze::fill` justified the swap search with a stall that cannot happen.** Its
header said the charter's constructive forward fill "needs a fortress inside the
start region with every lock closed — and the per-world builder deliberately
puts forts *off* the forced path, so the start region frequently holds none".

A lock is opened by beating its fortress, and reaching that fortress cannot
require opening the lock it opens, so the chain must bottom out at a fortress
reachable with everything shut. Measured: **480 of 480 worlds over 60 seeds**
have one, up to four. Off the *forced path* is not the same as behind a lock,
and the argument slid between them.

**And the fill does not stall under a policy that looks one step ahead:**

| | first-frontier | territory-ordered |
|---|---|---|
| stalled | 17/60 (28%) | **0/60** |
| mean keys to choose from | 4.17 | **6.04** |
| a cross-world key was available | 74% | **87%** |

**What the mistake costs is intent.** A swap search can only permute what it
inherits, so it has nothing to aim with — `Knobs::fort_distance_bias` defaults
to `0.0`, which the code calls a uniform random walk. A cross-world key is
available at 87% of a constructive fill's steps and nothing asks for one, so a
foreign lock is emergent rather than designed. Nothing measures whether one
actually **forces a crossing**, either: `FillReport` counts `foreign_locks` and
`foreign_span` (how far the key is), never "the player had to go there". A lock
whose fortress sits in a world the spine visits anyway gates nothing and is
counted as a success.

The formula the mode is after is the W8 multi-page shape one scale up: *a lock
in one world, no fortress reachable to open it, a telepad to another world, beat
a fortress there, come back.* A constructive fill produces that directly; a
random walk produces it by luck.

**What the swap search does buy is worth keeping**: it cannot fail, because it
starts from the per-world builder's assignment, which is known good. Any
replacement can keep that as a fallback.

### The deeper shape: the maze is a post-pass, not a build phase

Four of the five defects found on 2026-09-06 share one root — the maze mutates a
finished map rather than participating in building it:

| defect | root |
|---|---|
| `maze::writer` emitted only `is_foreign()` locks, so **33.1% of same-world locks were opened by the wrong fortress** (59/60 seeds) | two producers' views of one assignment, spliced |
| pad tiles and the wand gate written over grid cells the writer had committed | decide-after-write |
| `secret_exit_safe` is a per-world verdict computed before telepads exist | safety computed before the connectivity that decides it |
| the swap search itself | can only permute an assignment it inherited |

The proposed direction is to build all eight worlds as one problem — internal
connectivity (pipes) and external connectivity (pads) placed together, then
content, then locks against the graph that results — the way the standard-mode
builder already treats a single world. Pads become a connectivity phase instead
of a post-hoc addition, and a lock can be placed *because* a pad puts its key in
another world.

**Today's fortress-FX rework is what makes that possible.** The old per-world
caps (4 locks, 17 global slots) came from the Boom-Boom ordinal nibble; with
position keying a world can hold more locks than it has fortresses and take its
keys from anywhere. See `docs/fx_table_redesign.md`.

### 1-F, and what "safe" has to mean

1-F's secret exit hands out an item and skips the crystal ball: the fortress is
beaten and the lock stays shut. **That is a choice the mode keeps** — sometimes
the lock is worth more than the item — so the requirement is that it can never
end the run, not that it cannot happen.

`assign.rs` satisfies that in standard mode by parking 1-F on a lock the builder
marked `secret_exit_safe`, now pinned by
`one_f_lands_on_a_lock_that_can_stay_shut` (40/40). In maze mode the fill
permutes the pairing and the flag is a *per-world* verdict, so the question has
to be re-asked of the whole graph.

The right predicate is **weaker than `Spheres::solvable`**: castle reachable and
at least K airship docks reachable, with the lock held shut for the whole
fixpoint. `solvable` additionally demands every fortress be beatable, but a
fortress stranded behind a lock the player *chose* not to open is fine — they can
go back. Using the strict test would reject nearly everything.

A worry that did **not** survive measurement: a required telepad landing behind
the sealed lock. Pads are emitted as two directed halves, so a pad behind a
sealed lock still works as an entrance and extra connectivity only adds
reachability. **0 over-promises at every K.**

What does move is the size of the sealable pool, because the airship clause is
K-sensitive:

| K | locks sealable, of 680 |
|---|---|
| 0 | 554 (81%) |
| 3 (default) | 551 (81%) |
| 7 | **389 (57%)** |

So the check has to be made at the shipping K, and the risk concentrates at high
wand counts — which is also the hardest setting. Nothing asks today.

## Required stages: the linearity baseline

A stage is **required** when the walk cannot reach the castle with every
other stage beaten and that one walled off — the exact test
`routes::stage_tiers` uses. It costs one walk per stage, and it predicts how
much choice a seed has better than anything else measured (2026-11-01, 480
seeds with a full route census, Spearman against the required count):

| measure | rank correlation |
|---|---|
| best route length | +0.87 |
| route families (the set of worlds a route plays) | −0.76 |
| share of players in the commonest family | +0.68 |
| distinct routes | +0.03 |

"Distinct routes" measures nothing: a swap of one level counts as a new
route. Families fall off with two knees, not a cliff: ~10 families up to 5
required, about half that by 9, a majority with two or fewer from 14, and
effectively one route from 26. Families say nothing at K=7, where every route
visits all eight worlds.

**The baseline** (`required_sweep`, 500 seeds per arm, both of the owner's
flag keys, vanilla and generated maps). The anchor pair's rows are current;
the cap-9 rows are `beta/next` at be26241, kept to read them against:

| | K | mean | p10 | median | p90 | max | ≤14 | 20+ |
|---|---|---|---|---|---|---|---|---|
| **anchor pair (current)** | 0, 3, 4 | 10.5 | 5 | 10 | 17 | 31 | 82% | 3.7% |
| | 7 | 22.9 | 17 | 23 | 29 | 42 | | |
| cap 9 alone | 0, 3, 4 | 11.9 | 6 | 11 | 19 | 35 | 73% | 8.0% |
| | 7 | 23.6 | 18 | 23 | 30 | 42 | | |

Flag key, vanilla vs generated and K within 0-4 move the median by one at
most. A maze change that shifts this distribution owes an account of it, the
same as the content floor:

```sh
SWEEP_FLAGS=<maze key> SWEEP_K=3 SWEEP_SEEDS=500 SWEEP_TAILS=0 SWEEP_RANDOM=0 \
  cargo test --release --lib required_sweep -- --ignored --nocapture
```

Every type of seed exists today and that is wanted; the goal is more families
without losing the linear end entirely.

**The target is 14 or fewer** (the owner's call, 2026-11-01): the knee where
two families or fewer becomes the majority. About 73% of K 0-4 seeds met it
under the cap alone, and 82% do with the anchor pair (see "The anchor pair").
The breakpoints are recorded so the next maze change can be read against
them:

| required | families (mean) | ≤2 families | one family |
|---|---|---|---|
| 2–5 | ~10 | 0% | 0% |
| 6–7 | 7.3 | 6% | 0% |
| 8–9 | 5.1 | 21% | 0% |
| 12–13 | 3.7 | 40% | 8% |
| 14–15 | 2.9 | 49% | 16% |
| 18–21 | ~2.2 | 77% | 29% |
| 26+ | ~1.1 | 100% | ~85% |

The anchor pair and the Uncapped Pad Jumps option both move seeds down this
curve rather than changing it (cap alone / anchor / uncapped, harness): seeds
at 14 or fewer 71 / 84 / 94%, at 20+ 9 / 2 / 0.4%, on vanilla maps.

**Fewer families in longer seeds is structural, not a defect** (the owner,
2026-11-01): the more stages every route must play, the more routes overlap.
The thing to protect is that long seeds keep *some* variety, which is why
the long-and-varied share is tracked beside the families mean.

## Maze Lite (designed 2026-12-15, in progress on `feature/maze-lite`)

*Designed with the owner over one session. Status: being built; nothing
below is measured yet, so no figure here is a result.*

**The idea.** The maze, cut into small mazes played in sequence. Worlds are
grouped along the spine, and **nothing crosses a group boundary except the
airship**: a telepad joins two worlds of the same group, and a lock is opened
by a fortress of the same group. Beating the last world of a group is the only
way into the next. Each group is a two- or three-world maze; the run is a chain
of them.

**The groups.** Spine order, in the numbers the player sees — never the
internal index (see the whistle trap above). World 8 is always last and always
alone. The six worlds before it that are not Grass Land (internal world 0) are
paired off in spine order, and **Grass Land joins the pair it sits inside or
just before** — or the last pair when it is spine 7. So the triple is always
the one holding Grass Land:

| Grass at spine | Groups |
|---|---|
| 1, 2 | {1,2,3} {4,5} {6,7} {8} |
| 3, 4 | {1,2} {3,4,5} {6,7} {8} |
| 5, 6, 7 | {1,2} {3,4} {5,6,7} {8} |

Chosen for being easy to state ("pairs, and Grass doesn't count"), not for
any measured property. Full maze is the same code with one group holding
every world, so every Lite rule below is a filter that Full mode never trips.

**What is grouped, and how:**

| Piece | Rule in Lite |
|---|---|
| Telepads | Both ends in one group. A same-world pad is still allowed (World 8's only option). The **anchor pair** (`graph::ANCHOR_SPAN`) is off: it always spans four worlds, so it always crosses a group. |
| Lock keys | The fill draws a lock's key only from fortresses of the lock's group. The swap-search fallback only swaps between locks of one group. The spine-alone fallback (builder-local locks, no pads) is already group-valid. |
| Fortress relocation | Exchanges stay inside one group. |
| Item keys | `key_placement` draws from the gate's own group first, widening to the whole stalled reach only when the group has no free site. The stalled reach can never include a later group, so a key can never sit beyond its gate; the preference only stops it landing in an *earlier* group, which would mean a backtrack. |

**World 8's forts may leave World 8 — Lite only.** Up to two of its four
fortresses are exchanged with an **optional** level slot in any earlier world,
and that level takes the fort's W8 cell. World 8 always keeps at least two. No
optional slot, no move. A moved fort keeps World 8's group, so it opens a W8
lock or bridge, and wears the beta tile (`$6A`) that already reads "opens
something in World 8". The point is a fort the player can see early and choose
to play now or come back for.

- *Why it cannot strand a seed.* The key fill runs after relocation and draws
  every key from what is reachable at that moment, so wherever the fort
  lands, the lock it opens is assigned safely. A fort moved to an earlier
  world is only ever reached sooner. Skipping it costs a walk back (whistle,
  or game over to the start world), never the game.
- *"Optional" means* not a cut cell: with every lock open, treating the slot
  as a wall leaves everything else reachable — a spur or a side branch, not a
  corridor. One walk per candidate.
- *The army sprites stay in World 8.* They are cosmetic over the node beneath
  (the tank already sits on a level slot). With forts gone, World 8 has fewer
  fortress cells than fortress looks (the plain fortress tile and three fort
  sprites), so which looks keep a cell is drawn at random, and a sprite that
  loses out sits on a level cell. Placing the sprites first-come had always
  hidden the plain fortress, so every moved fort looked like World 8's own.
  `writer::sprites::pick_w8_sprite_positions` is the one place that changes.
- It lifts, in Lite only, the "World 8 keeps 4 and 4" rule `relocate`
  documents. That rule existed for W8's readability; the owner chose to drop
  it here.

**Telepad Reach.** Inside a group, Uncapped already has nothing far to reach,
so Lite keeps Uncapped meaning "no cap" and gives Standard a **smaller cap**,
`graph::LITE_PAD_JUMP_CAP` = 5 (owner-approved 2026-12-15 from the census
below: cap 9 and uncapped both priced at median 21, cap 5 at 26).

**Unchanged, on purpose:**

- **K stays a free option.** The three group-exit airships (the last world
  of each group before W8) cannot be skipped, so **K ≤ 3 plays identically in
  Lite**, and the web form defaults K to 3 under Lite. Above 3, the player
  must beat optional in-group airships — from a later group that means going
  back, which is never unwinnable since the airship edge repeats.
- **The whistle.** It still cycles in spine order, which already keeps a
  group's worlds adjacent. "Your own group first" from *every* world cannot be
  done with one successor loop, so it would need new 6502; declined. It must
  keep reaching every visited world, which K > 3 depends on.
- **The content floor** stays whole-run. Lite is a subset of layouts Full can
  already deal, so the bound needs no new idea — but shorter pads may raise
  the redeal rate.
- **Hints, Hidden World Numbers** stay live. In Lite W8's locks are always
  local, so Most and Full should play the same; that is accepted rather than
  greyed, since a greyed control reads as broken.

**What must be measured before this ships**, Lite against Full over the same
seeds: fill fallback rate, item gates dropped, content-floor redeals, and the
pad span distribution that picks Lite's Standard cap.

**Encoding.** A new `maze_lite` bool appended to the flag key (v29 keys append
for free), so every existing key still means Full maze. Written verbatim like
`item_gates`; only the maze reads it. The web form shows it as a **Maze Size:
Full / Lite** pill row inside the maze group, rather than turning the
page's World Maze mode switch into a three-way control.

**Measured, step 1 (2026-12-15, 200 seeds, K=3, shuffled spines,
`maze_lite_census`):**

| arm | redealt | fill fell back | shortest route min / p10 / median / mean | pad pairs |
|---|---|---|---|---|
| Full, standard | 20% | 0% | 10 / 10 / 13 / 14.1 | 7.54 |
| Full, uncapped | 28% | 0% | 10 / 10 / 12 / 12.7 | 7.73 |
| Lite, cap 3 | 0% | 12% | 17 / 24 / 31 / 30.1 | 5.50 |
| Lite, cap 5 | 0% | 10% | 14 / 20 / 26 / 25.8 | 6.17 |
| Lite, cap 7 | 0% | 8% | 11 / 17 / 22 / 22.8 | 6.54 |
| Lite, cap 9 (std) | 0% | 7% | 11 / 16 / 21 / 21.7 | 6.67 |
| Lite, uncapped | 0% | 7% | 10 / 15 / 21 / 20.7 | 6.64 |

Three readings. **Lite's runs are longer, not shorter**: no group-crossing
shortcut means the floor never redeals. **The key fill falls back to the swap
search on 7-12% of Lite seeds** against none in Full — a group can run out of
in-hand keys of its own before its gates are done. The swap search is still
group-valid and solvable, but its keys are the builder's local pairing lightly
permuted. Measured: at cap 5 a fell-back seed has **3.6** locks opened from
another world (of ~17), against **5.4** when the fill builds it — fewer
crossings, not a broken seed. (Full is 13.7, but Lite caps crossings at the
group by design.) permuted. **Cap 9 and uncapped barely differ under Lite**, so Lite's Standard
needs a smaller cap for Telepad Reach to mean anything.

**Step 2 (W8 forts out), same census:** 307 World 8 fortresses moved out over
200 seeds (1.5 a seed; an optional slot is almost always found). At cap 5
the fill falls back on 8% (was 10%), the median shortest route is 25 (was
26), and cross-world locks are 6.8 built / 4.8 fell back — up, because a
moved fortress opens a World 8 lock from an earlier world.

**Step 3: a per-group floor (2026-12-15).** The first playtest seed (4242)
had a first group that was a pad, a pipe and the airship, with no level at
all, while the whole run cleared the content floor easily. Through the
pipeline over 200 seeds, a group costing only its airship turned up in ~1% of
seeds per group, and 3 or fewer levels in ~10% for each of the first two.
`GROUP_FLOOR` = 4 (owner's pick) redeals a deal whose cheapest group before
World 8 costs fewer than 4 levels (`metrics::group_costs`, exit airship
counted), sharing `MAX_DEALS` with the whole-run floor.

| | redealt | deals/seed | all 8 used | shipped under 4 |
|---|---|---|---|---|
| Full (no group floor) | 20% | 1.28 | 0% | n/a |
| Lite, groups 1-3 floored | 25% | 1.36 | 0% | 0% |
| Lite, World 8 floored too | 77% | 4.6 | 36% | 34% |

**World 8 is not floored**, by the owner's decision: a redeal redraws only
pads and keys, and W8's short walk to the castle (3 or fewer levels on 65% of
seeds) is its own map's, so floored it burned every deal on a third of seeds
and still shipped short. W8 wants a review of its own, in the builder — and
probably in Full maze too, unmeasured. Floored groups after the change:
groups 1-3 at 3 or fewer on 0% of 200 pipeline seeds.

**Generated maps and item gates (2026-12-15).** Every figure above is on
vanilla maps. Re-run on Generated Overworld (`MAZE_GENERATE=1`, 200 seeds):

| arm | map | redealt | all 8 used | shipped with a group under 4 | fill fell back |
|---|---|---|---|---|---|
| Full, standard | generated | 28% | 1% | n/a | 0% |
| Lite, cap 5 (std) | vanilla | 25% | 0% | 0% | 8% |
| Lite, cap 5 (std) | generated | 25% | 0% | 0% | 13% |
| Lite, uncapped | vanilla | 50% | 4% | 3% | 8% |
| Lite, uncapped | generated | 48% | 9% | 8% | 8% |

Item gates, through the pipeline (`maze_item_gate_census`, 150 seeds): 8
installed a seed in every arm; none dropped on vanilla maps, and about 1% of
seeds drop one on generated maps, Full and Lite alike. Lite does not drop
more. On generated maps World 8 costs 3 or fewer levels on 73% of Lite seeds
(vanilla: 65%).

**Step 4: the shipped rules (2026-12-15) — superseding step 3's flat 4.**
Flat 4 made Uncapped pay: ~50% redeals, 17-18 ms a seed, and 3-8% still
shipped short. The owner wanted **one rule for Standard and Uncapped**, for
maintenance and for players. Two rules replace it, both Lite-only:

- **Per-group floor: one level per world in the group, plus one** (3 for a
  pair, 4 for the triple; `GROUP_FLOOR_EXTRA`), World 8 still excluded.
- **Entry-pad rule** (`graph::start_side_sites`): no pad in a group's first
  world where its start tile reaches it without beating a level (levels and
  forts as walls, locks shut). That is the start → pad → partner airship shape
  of seed 4242, and on its own (no floor at all) it took airship-only groups
  from 5-8% of seeds to **0%** at no redeal cost and no loss of pads. A world
  whose start region is sealed still gets its hub pad there.

Measured, 200 seeds, vanilla / generated (`maze_lite_census`):

| | redealt | ms a seed | a group before W8 at <=3 | at only its airship |
|---|---|---|---|---|
| Full, standard | 20% / 28% | 11 / 13 | n/a | n/a |
| Full, uncapped | 28% / 36% | 13 / 15 | n/a | n/a |
| **Lite, standard** | 10% / 6% | 10 / 9 | 14% / 14% | 0% |
| **Lite, uncapped** | 26% / 19% | 12 / 11 | 22% / 26% | 0% |

The <=3 seeds under Standard are pairs at exactly 3, which the rule allows.

Tried and dropped, with the knobs that ran them (they were census-only):
floor 2, floor 3, one level per world with no +1, no floor, flat 4 with the
entry-pad rule (Uncapped 15 ms, 40% redeals), and **one pad per world**,
which held flat 4 cheaply but halved the pads (6.7 → 3 pairs a seed, 2.4 at
Standard) and doubled the key fill's fallbacks (14-26%) — too big a change to
what Lite plays like.

Full-maze output is byte-identical to before this change (8 seeds, CLI,
`--no-palettes`): every Lite filter keeps everything when all worlds share one
group, and neither Lite rule runs outside Lite.

## Still open

- ~~**Per-world flags `$84A0` resets**~~ — **investigated and declined**, all
  four, see "The state that must NOT persist" below.
- **Whether K should scale with `world_count`** rather than being flat. It is
  currently clamped to the airships the spine offers, which is the safe half of
  the answer, not the interesting one.
- ~~**The water gap as a real key**~~ (repurposing the anchor into a boat snap)
  — **built**, as the `item_gates` option: maze only, off by default. It did
  change walker semantics rather than adding an item, exactly as feared, which is
  why the gate is *data* the walker reads (`walk::MazeWorld::canoe_locked`) and
  an empty gate list restores the old shape byte for byte. See `canoe_gate`,
  `key_sites` and `key_placement`.
- **Same-world locks through the foreign-lock table.** It would free FX slots at
  the cost of the crumble animation, but the 4-byte rows do not fit a store that
  would then need both the packed `(byte, mask)` and the live
  `(column, row bit)`. A bigger allocation and a change of ownership in the
  FX-assignment code.
- **Hardware playtest of the assembled mode.** Every piece is executed on an
  emulated 2A03 and the ROM is structurally verified, but the whole thing has
  not been played.

## Testing

Playtest ROMs must be built with `--no-walk --keep-locks --keep-gaps`, or the
engine records no completions at all and the test is vacuous.
