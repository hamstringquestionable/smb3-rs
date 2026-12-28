# Changelog

All notable changes to SMB3-RS are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
New work accumulates under **[Unreleased]** and is moved into a new versioned
section when a release is cut — a merge to `main`, which bumps the version and
deploys.

## [Unreleased]

### Added

- Maze Lite (World Maze → Maze Size): the worlds come in small groups along
  the route, mostly pairs, with World 8 on its own. Warp pads and locks only
  join worlds in the same group, and the airship out of a group's last world
  is the only way on to the next. Every group takes at least a few levels to
  get through. One or two of World 8's fortresses can turn up early in an
  earlier world; beat one there and it opens a lock or bridge in World 8.
  With Hints on, they wear the beta fortress tile.
- World Maze: Power-up Gates. Each power-up stays locked until you beat its
  key level, marked by a dancing flower. Until then its blocks give a coin, Big ?
  suit boxes give 1-ups, and suit blocks only give what you've unlocked. Find
  the Mushroom first: without it, small Mario gets a coin from flower and leaf
  blocks and a 1-up from Wild suit blocks (not with Modern Power-Ups). Beating a
  key level plays the 1-up sound and shows what you unlocked in the middle card
  box. The levels you can't finish without a power-up (6-5, 7-7, 7-F1 and 8-F)
  never come before their keys. 3-9 joins them as a Frog level: a current at
  its exit pipe pushes back everyone but the Frog, and its Big ? box always
  holds one. Toad Houses, chests and Hammer Bros still hand out power-ups.
  Special Suits are off with it. The old Item Gates option is
  now called Anchor Gate; flag keys keep their meaning.

### Fixed

- Anchor Gate: the canoe now waits out on the water, clear of every dock.
  On generated maps it could end up somewhere odd, such as beside another dock.

## [3.4.0] - 2026-12-15

### Added

- Special Suits: new suits for Wild Suit Blocks, in the slot that otherwise
  repeats a suit, and for Big ? Blocks, in place of the Mushroom box (it
  comes out upside-down). Needs either of the two. The first is the Shell
  Suit: the Hammer Suit in green that still ducks under fireballs, stomps like
  a Kuribo's Shoe and walks on munchers, but throws no hammers. Koopas and
  Buzzy Beetles still drop their shells, and it still kicks them.

### Changed

- Generated World 3 maps have fewer, bigger pipe islands, so fewer of its
  pipes are spent just reaching islands and the spare ones give more route
  choices.
- Fortresses now often sit on pipe islands that would otherwise hold
  nothing, so more pipe trips lead somewhere worth going.
- Wandering Hammer Bros more often start where no other Hammer Bro can
  march to them, pipe islands included, so they bunch up less.

### Fixed

- A Tanooki statue that grabs a Frog or Hammer Suit no longer stays a gray
  statue for good, unable to enter pipes (the vanilla 7-8 softlock).
- Blowing the warp whistle while standing at the very left or right edge of
  the map screen (the canoe can reach it in World 7) no longer loops the
  tornado forever.

## [3.3.0] - 2026-11-24

### Added

- Random Power Up locations: a power-up in a row or small pattern of matching
  blocks (? blocks, bricks, note blocks) can come out of any of them, so it
  stays near its original spot without being in the exact same block.
- Boom-Boom Room: the floating blocks in fortress boss rooms are dealt new
  places and widths, and the 1-F and 8-F1 boss rooms get some. With Suit
  Blocks on, 8-F1 gets one, so 8-F keeps the raised spike that lets a Frog
  Suit through the tunnel before Boom-Boom.
- Suit Blocks: blocks can now hand out a Tanooki, Frog or Hammer Suit. A
  suit comes out as a colour-cycling mushroom, and which suit it is shows
  only when you take it. With it on,
  flower, leaf, star and the three suits each come out of about 1 in 6 ?
  blocks, and a star from a brick, note or wood block can be any of the
  three suits or still a star. Needs Power-ups on. Protected blocks (7-7's
  stars, 6-5's leaf, the blocks that must make you big) and Big ? blocks are
  unchanged.
  Suit Blocks Wild: every power-up block becomes a mystery mushroom that
  can be a Fire Flower, Super Leaf, Tanooki, Frog or Hammer Suit (one of the
  three suits, picked per seed, comes up a bit more often), or about 1 in 6
  is a plain star instead. Small Mario gets a mushroom (with Modern Power-ups,
  the mystery item itself), so the blocks that must make you big are mystery
  blocks too; only 7-7's stars and 6-5's leaf stay fixed.
  Both Max Chaos presets use Wild.
- Tricky Spots: three enemy placements players have found beatable but hard
  to pass without getting hit (a dropping Thwomp at 8-B's Hot Foot, a Lakitu
  in 7-9, a Nipper at the last Spiny in beta stage 1) are now kept out unless
  this is on. The Challenging presets turn it on.

### Changed

- The Japanese Damage System checkbox is now a three-way Damage System
  option: Standard, Japanese, or the new One-Hit KO, where any hit kills you
  whatever you are wearing, Kuribo's Shoe included. Flag keys made with
  Japanese damage on still load as Japanese.
- Starting Lives: the Small setting now starts you on your last life (0
  extra lives), so the first death is Game Over. It used to give one spare.
  Flag keys that chose Small now mean 0.
- Poison Mushrooms now decide each 1-Up block on its own. Before, every
  1-Up on the same screen of a level gave the same result. Picks also change
  between copies of a level when Deja Vu repeats it. Seeds give different
  results from before.
- The three ? blocks that gave a single coin through a duplicate coin block
  in 2-1 and 7-1 give a coin, or a star if you are already
  invincible, when Suit Blocks is on.
- The faster arrow lifts in 7-6 are now an option, Faster Arrow Lifts, on by
  default. Beginner Friendly turns it off. Flag keys made before the option
  existed keep the faster lifts.

### Removed

- Random Fire Flower is replaced by Suit Blocks. Flag keys made with it on
  now turn Suit Blocks on.

## [3.2.1] - 2026-11-21

### Fixed

- Two-player games: Luigi now starts with the same lives as Mario. On about
  one seed in eight he started the game already out, so every turn went back
  to Mario; on the others his lives were a number taken from the title
  screen's music instead of the Starting Lives setting. Seeds with Starting
  Items were not affected.

## [3.2.0] - 2026-11-14

### Added

- World Maze: Wandom. Pick `?` for Wands To Enter and the seed needs a secret
  number of wands, from 2 to 6 unless you pick your own range: with `?` lit,
  click a number for the fewest it can be and another for the most, anywhere
  from 0 to 7. The map shows how many you hold over a `×`
  until you beat the obelisk level, an optional level a few worlds into the
  maze: then a 1-up chimes and the number appears. The oracle king says which
  world the obelisk is in.
- World Maze: Hidden World Numbers option. Every world number shows `×` — on
  the card when you arrive, on the map and in levels — until you beat a second
  obelisk level, placed the same way as Wandom's. With both options on, the
  oracle king tells you where one of the two obelisks is.
- World Maze tracker: drag a world by its number onto another slot and the
  two swap, keeping everything logged in them — for when hidden world numbers
  are revealed. Each world also has an Obelisks row, for marking what an
  obelisk turned out to reveal.

### Changed

- World Maze presets use the new options, and all four now draw Generated
  Overworld maps. Recommended: Wandom 2-6 and Full hints. Challenging: Wandom
  4-7, Most hints, world numbers hidden. Max Chaos: Wandom 0-7, Some hints,
  world numbers hidden.
- Generated Overworld no longer forces Piranha Shuffle on. Off keeps both
  piranha plants in World 7, guarding their own levels, as on the original
  maps; On and Wild work as before.
- Hammer Bros can use one more map-object slot in each world, and World 8's
  tank is stored in a slot the game left unused, so worlds have a little more
  room for map sprites. Seeds roll differently.
- The arrow lifts in 7-6 move faster: a little more than twice their
  original speed.
- Q-block randomization now reaches the brick in 5-2's Big [?] room, which
  holds a flower or a leaf so small Mario can get big for the Big [?] Block.
  8-F's first brick flower can now be a leaf as well. Random level music now
  covers the Big [?] rooms too.
- Enemy randomization now reaches the Boos and Dry Bones in 5-F2's podoboo
  corridor and the Dry Bones in Bowser's castle; they used to be put back
  after every roll. The two upward water jets 5-F2's corridor had in place of
  its Boos are gone: with enemies off they are Boos again, as in the original.

### Fixed

- The oracle king's hint is no longer replaced by the suit joke when you
  meet him as Frog, Tanooki or Hammer Mario.
- Beta stage β6 (the vertical underwater pipe level): Frog Mario can no
  longer get stuck in the narrow gap below the exit pipe.
- With beta stages on and Q-block randomization off, 3-5's first Q-block
  gives its vanilla fire flower again instead of a leaf.
- 8-F's sub-area Q-block always gives a flower or a leaf, so small Mario can
  get big there; it could roll a star.
- Far fewer enemies drawn with the wrong graphics (garbled sprites), most
  noticeably piranha plants and fire jets with Wild enemy classes. Two
  enemies close enough to be loaded together now get graphics that can share
  the screen, including when one of them could not be randomized.
- One Hammer Bro battle spot in World 3 loaded a garbled arena, from a wrong
  value in the original game's data. It loads a normal arena now.
- World 5's two Hammer Bro arenas were never used: a rule meant to skip the
  garbled World 3 arena skipped them as well. Bro battles now draw from them
  too. Which level and which arena sit on each map tile rolls differently;
  the maps themselves are unchanged.
- Enemy randomization no longer puts an unjumpable hazard under a low
  ceiling in two places: the Dry Bones at the start of Bowser's castle's
  second half, and two of the Buster Beetles in 5-2's underground.
- Enemy randomization no longer turns an enemy into a Rotodisc where the
  disc would swing over the spot Mario appears at, before he can move: in
  1-2, 2-1, 3-3, 4-6, 5F1, 4F2 (the hidden door) and Bowser's castle.
- Enemy randomization no longer puts a hazard on a narrow landing between
  two gaps Mario has to land on, the way 4-1's giant troopa platforms
  already worked: in 4-2, 7F2 and Bowser's castle.
- Enemy randomization no longer puts a hazard right beside a pipe in 1F,
  3-9 and 8F1, where small Mario, who can't defeat it, would have no way
  into the pipe.

## [3.1.2] - 2026-11-11

### Fixed

- Random level music: on seeds where 7-3 is not on any map (common with Deja
  Vu), the World 1 Hammer Bro arena could be widened from one screen to as
  many as eleven, so the screen kept scrolling right during the fight. The
  arena's size is never touched now. With random level music on, the songs a
  seed deals differ from 3.1.1; nothing else does.

## [3.1.1] - 2026-11-10

### Fixed

- World 8: with 8s are Wild off, about 1 seed in 12 drew open water where the
  tank sits on the first screen. That cell is on the only way from the start to
  the pipe above it, so the way on looked cut off, though Mario could still
  walk across. It is land again. Seeds that had the water play differently
  now; every other seed is unchanged.

## [3.1.0] - 2026-11-07

### Added

- World Maze: Telepad Reach option (Standard / Uncapped). Uncapped, telepads may
  join any two points in the maze rather than places a similar distance into
  the run. It allows big jumps rather than forcing them, but they become
  common: routes run about a level shorter, and a telepad from the first
  worlds into World 8 turns up on about half of seeds.
- Random level music option (cosmetic, not in the flag key). Each level gets
  its own mix of songs: overworld, underground, water, fortress, airship,
  athletic and sky music trade places, and a bonus room that sounded different
  from its level still does. Boss, battle, Toad House and throne room music
  stay put.

### Changed

- The princess has something new to say at the end of the game.
- Web app: once your ROM is loaded, the page dresses itself in the game's own
  art. The title is written in SMB3's font, three status-bar cards (dealt at
  random) sit under it, and the two panels become islands on the map.
- World Maze: every seed gets one long telepad from World 2 or 3 into a world
  four airships further along. Seeds with only one or two ways through become
  rare, there are more different routes, and long seeds keep more of their
  variety. Runs are about a level shorter on average, and a telepad from the
  first worlds into World 8 turns up more often (about 1 seed in 5).
- World Maze: telepads are paired by how far into the run each end is, so a
  telepad rarely skips a large part of the game, and they prefer worlds two
  or more airships apart over the next world along. An occasional bigger jump
  still turns up. Runs are longer, seeds generate faster, and there are about
  as many telepads as before.
- World Maze: a telepad on the approach to Bowser's castle only stands on its
  first two nodes, so the bridges are still between it and the castle.
- World Maze: the length check now counts every wand airship a seed needs, so
  seeds with several wands are no longer thrown away for looking short and
  generate faster.

### Fixed

- 6-7's bonus room could play the wrong song: the powerup randomizer misread
  where 6-7's main area ends and rerolled the room's song as if it were a
  block.
- Big ? Rooms: a Big ? block could already be opened the first time you
  reached it, when another level in the same world had a room on the same
  screen (for example one reached through a shuffled lobby). Each level's
  block now starts fresh every time you enter the level from the map.
- Bowser's Castle: a statue fireball could still appear right on top of you
  as you came through the door into the lower corridor. The 2.2.2 fix guarded
  the wrong spot; the screen you arrive on is now kept clear.

## [3.0.1] - 2026-10-29

### Fixed

- Rocky Wrench and the giant Piranha Plants no longer replace the piranhas in
  underwater pipes (the 4-1 reservoir, 6-6, β2), where they were invisible
  behind the water and only Rocky's wrenches could be seen.

## [3.0.0] - 2026-10-27

### Added

- **Generated Overworld.** Every world's map is drawn from scratch each seed:
  new paths, islands and scenery, in each world's own style. Turns on Hammer
  Bro, Piranha and Spade shuffle, and turns off 8s are Wild and More Hammer
  Rocks. Swap Start / Airship still decides whether a world may start on the
  airship's side.

### Changed

- **The Map options are grouped** under World Layout, On the Map, Levels and
  Map Conveniences, with Generated Overworld first. "Shuffle HammerBro
  Locations" is now **Wandering Hammer Bros**, and Oops all Anchors moved to
  Items & Pickups.

### Fixed

- **Boom-Boom killed by a shell before his fight starts** now drops the orb.
  Before, he fell off the screen and the fortress could not be finished.
- **White Toad House and Coin Ship** never appeared in a world that starts
  away from the left edge of its map, with Start/Airship Swap on and the World
  Maze off.
- **Hammer Bros next to a World 7 piranha plant** could walk onto it after
  you beat it and pull you back into the level. With Piranha Shuffle off,
  vanilla's two World 7 plants were never protected.
- **8s are Wild:** World 8's Hammer Bro can no longer land on a node with
  nothing behind it.
- **A telepad or pipe on the right edge of a world's last screen no longer
  shifts the view off the map.** World 1 never scrolls now, wherever you
  arrive.

## [2.5.0] - 2026-10-13

### Added

- **Most hints.** A new setting between Some and Full: away locks show their
  fortress's world number as on Full, except in World 8, where they wear the
  nub as on Some.

### Changed

- **Full hints colour the map like Some.** A lock and fortress in the same
  world are tan, and an away pair wears the odd colour, with the nub on the
  fortress. Away locks still show their fortress's world number, World 8
  included.
- **World Maze seeds are never shorter than 10.** The maze's length check now
  measures the quickest way to beat the game, counting levels, fortresses and
  airships. Short seeds still turn up, but only about 1 in 8 is under 14 with
  no wands required (1 in 30 with three), and none are under 10.
- **The Hammer suit takes your player colour.** Its white parts become a light
  tint of your colour and its black parts a dark tint.
- **World colours give each kind of level one whole colour scheme.** Each map
  and level style now gets a single scheme (classic, Recolored or Tuscan) and
  its own small hue shift. Before, every group of four colours picked its
  scheme separately, so one screen could mix all three, and the shifts were
  grouped by guessed palette regions.

### Fixed

- **Paths run into breakable rocks.** A map node next to a rock you can break
  with a hammer now draws its path leading into the rock, so the rock reads as
  a shortcut rather than a wall.
- **Player colours no longer recolour the Hammer suit's face.** The face is
  kept, as it is for every other suit.
- **World colours no longer mix two palettes in one colour group.** Every
  swapped group of four colours was offset by two, so one group could end up
  half vanilla and half Recolored.
- **Player colours now show on the map and in the bonus games.** Before, the
  map drew Mario in vanilla or world-shifted colours whatever you picked.
- **Luigi keeps his colours on the map with World colours on.** The world
  shift could turn Luigi into Mario on the map.
- **World colours no longer scramble the map's suit palettes.** They could
  change which palette a suit used on the map, and could give the P-Wing
  garbage colours.
- **World 4's empty island spots are land again.** The spot two nodes below
  the start and the Toad House spot on the bottom row drew as water when
  nothing was placed there.
- **World 5's first fortress no longer drops a Thwomp on screen 1.** With
  Rotodiscs and Thwomps both on Wild, the first Rotodisc could become a
  standard dropping Thwomp; the other Thwomp kinds can still appear there.

## [2.4.0] - 2026-10-05

### Added

- **Stompable water enemies.** A new pill beside Wild on the Water enemies row
  lets you stomp Bloopers and Cheep Cheeps when you're out of the water. In the
  water they still can't be stomped, and Lava Lotus still hurts.
- **Fireball hearts.** A new Cosmetic toggle turns every fireball into a heart:
  yours, the enemies', and the Fire Chomp's tail (MaCobra52's patch). Picked
  with Dr. Mario, it replaces that patch's fireballs.
- **Away locks wear a nub on Some hints.** Every away lock, and every
  odd-colour fortress, now has a small round nub in the corner, so you can
  tell a pair is split across worlds by shape as well as by colour.
- **A ? block in the browser tab.** Once your ROM is loaded, the randomizer
  and the World Maze tracker use a ? block from it as their tab icon.
- **A world map behind the page.** Once your ROM is loaded, the page background
  shows one of its world maps, a different world and a different part of it
  on each visit, scaled up to fill the window.

### Changed

- **The Enemies section explains Off, Shuffle and Wild.** Piranhas, Cannons
  and HB Encounters move to a new Protected Pools section below it: their Wild
  never mixes with the other classes, and their tooltips say why.
- **World 2's bro arena is rebuilt.** The block of sand bricks on the right,
  which enemies could end up inside and out of reach, is replaced by a floating
  row of bricks and a short column of wood blocks with an item in the top one.
  On every seed.
- **Desert wood and note item blocks are shuffled.** They were skipped by
  mistake; the four in World 2's levels and the new one in the bro arena now
  roll flower, leaf or star like everywhere else.
- **World Maze tracker — a lock aimed at Dark Land is marked W8, not handed to
  the Battleship.** Nothing on the map says which of the four opens it, so it
  stays a free lock until you beat one and place its lock. Pinning more than
  four locks on Dark Land is flagged.

### Fixed

- **No Rotodiscs in place of 3F1's later Dry Bones.** The Dry Bones on
  screens 5 and 7 of World 3's first fortress can no longer become a Rotodisc.
- **No unfair hazard in place of a 6-6 Cheep Cheep.** The Green Cheep near
  the bottom of screen 8 in 6-6's main section can no longer become a
  hazard such as a Lava Lotus, Patooie or Thwomp.
- **Koopalings jump normally after their third stomp.** With Random Koopaling
  Stomps, a Koopaling that needed four or five stomps read its jump height and
  how often it jumps from the wrong part of the ROM after the third one, so it
  jumped far too often and sometimes "jumped" straight down. It now keeps its
  third-stomp jumps (Fred's fix).
- **A lock opens back into the path it was blocking.** Locks on sky paths
  running up and down, island paths and bridge variants used to open into a
  plain dirt path. A lock on an up-and-down sky path is also sky-coloured now,
  rather than wearing the ground lock (#226).
- **The ending montage draws World Maze hint locks as locks.** Numbered and
  alternate-colour locks were drawn as trees on the credits mini-maps.
- **World Maze tracker — a second lock opened from the same world no longer
  vanishes.** Aiming a lock at a world that already had a fortress opening a
  lock in that same world deleted the lock; it now adds the second fortress.
- **World Maze tracker — + on Locks adds to the end of the row**, as it does
  for fortresses and pads, rather than ahead of the fortresses' locks.

## [2.3.1] - 2026-09-30

### Added

- **World Maze tracker — art from your own ROM.** With a ROM loaded on the
  randomizer page, the tracker draws its fortresses, locks, warp pads, Dark
  Land's army and held wands from it, each named world's card is tiled with
  that world's scenery, and the HELP balloon is the game's own sprite. Without
  a ROM it is the text board it was.
- **World Maze tracker — a lock works like a fortress chip.** A lock you have
  not pinned on a fortress starts unknown; click it to cycle Here / Away, the
  way Some hints colour it, and tick it to strike it out. An Away lock can be
  aimed at a world when the hint names one.
- **World Maze tracker — tick a world off.** Click a world's number to put a
  check over it, and again to take it off.

### Changed

- **World Maze tracker — a blank board no longer assumes a fortress in every
  world.** A fortress can be moved out of its world, so worlds 1-7 now start
  with one unpinned lock each (Dark Land with four) and no fortress. Marking
  where a fortress's lock is takes one of those rather than adding a second.
- **World Maze tracker — the "Keys placed" counter is now "Locks"**, and every
  counter in the header has an icon. A gap in a bridge counts as a lock.

## [2.3.0] - 2026-09-28

### Added

- **Web app — option icons drawn from your own ROM** for most map, maze and
  enemy options: overworld tiles (toad houses, pipes, locks, fortresses, telepads,
  each world's scenery), map sprites (Hammer Bros, airships, World 8's army),
  the Bros' projectiles, and the enemy classes. Icons that pick a random variant
  change on each page load, and every icon now sits in the same size slot.
- **New option — Mariomon.** Off by default. A permadeath challenge: nothing in
  the game hands out a 1-Up any more — not the green mushroom, not 100 coins,
  not the end-of-level cards, not the Toad House minigames — so the lives you
  start with are every life you get. When they run out the Game Over popup no
  longer offers a way back onto the map, and its first entry says CONCEDE
  instead of CONTINUE to say so. Bundles MaCobra52's "No Extra Lives" and "No
  Continues" patches behind one flag.

- **New option — Item Gates (World Maze).** Off by default. A way forward can be
  locked behind an item you have to find first, and every seed is guaranteed to
  put that item somewhere you can reach without it. Maze only: in a fixed world
  order you cannot go back to a world you have left, so the key would have to
  sit in front of its own lock.
  - **Right now that means the boats.** Canoes sit one tile offshore, and the
    only way to call one over is to use an Anchor while standing on a dock. The
    water is a door and the Anchor is its key — so an Anchor is worth hunting
    rather than shrugging at, and a stretch of water you can see across is a
    reason to go looking. The Anchor is never used up, so once you have one
    every boat in every world answers you. **Toad Houses can hand you one** too,
    roughly one house in nine, on top of the Hammer Bros, Princess letters and
    chests. And **a second Anchor is no longer handed over** — one is permanent
    and does everything, so you watch the reveal and simply do not collect
    another; a Toad House gives a power-up instead of nothing, the same one all
    run.
  - Leave it off and boats wait at their docks with the usual "press A on a
    dock" summon, and the Anchor stays the surprise power-up it has been.

### Changed

- **World Maze: stepping onto a telepad plays the map's entry animation.** The
  screen boxes closed the way it does when you enter a level, sound and all,
  instead of the new world snapping in with no transition. A pad hop was the
  only way into anything in the game that skipped it.

### Removed

- **The two-player Vs Challenge.** Pressing A while standing on the other
  player no longer starts a minigame — the tile you are on just does whatever it
  normally does, which for a level your partner has already beaten is nothing.
  It went for two reasons: it decided "you are on the same tile" by comparing
  coordinates alone, which is wrong now that two players can be in different
  worlds and was starting battles out of nowhere; and it was the one thing on
  the world map that could enter a tile without checking whether that tile can
  be entered at all. Retiring it also hands 339 bytes back to the ROM's most
  crowded bank.

### Fixed

- **World Maze, two players: each player stays in their own world, on their own
  tile.** Take a telepad and your partner no longer gets dragged along — hand
  the turn over and the map changes to wherever they were standing, with their
  own progress and their own position waiting for them. Nothing you do moves
  them: clear an airship or a castle and you move on alone, blow a whistle and
  you travel alone, run out of lives and they carry on undisturbed. It is still
  one shared maze — a fortress one of you clears is cleared for the other when
  they get there. A partner in another world also stops showing up as a marker
  stranded on your map. One-player games are unaffected.
- **World Maze, two players: Luigi arrives where a telepad aimed him.** Pads
  only ever placed Mario, so the second player landed on the world's start tile
  instead — and overwrote Mario's saved position on the way.
- **World Maze, two players: your partner's map is still framed on them after
  you beat an airship.** The wand-return scene reset both players' cameras, so
  the turn came back to a partner standing in the right place on a map scrolled
  to the wrong screen.
- **World Maze, two players: Luigi starts with a whistle too.** He had an
  empty item panel and no way to leave a world — the whistle only ever landed
  in Mario's bag.
- 5-4's pipe no longer gets blocked by an immovable enemy. Under a wild enemy
  flagset the paratroopa beside it could become a Ptooie or Nipper, planted in
  the pipe mouth on a one-tile cloud with nowhere to stand — the only way past
  was to take a hit.

## [2.2.2] - 2026-09-24

**The Anchor is worth picking up again.** It has been a per-seed surprise
power-up since April — use one and it becomes whatever that seed decided —
but nothing in the game ever handed one out, so hardly anyone ever saw it.
Hammer Bros, Princess letters and treasure chests now deal them.

The oracle king also moved to your starting world, so his airship prediction
arrives while you can still act on it, and Bowser's Castle stopped putting a
statue fireball where it could block the basement door.

Old flag keys still decode — the key version is unchanged at 29, and this
release adds no options.

### Changed

- The oracle king is now the king of your starting world, so his airship
  prediction arrives while it's still useful.

### Fixed

- Anchors are dealt again. The Anchor has been a per-seed mystery power-up for
  some time, but nothing ever handed one out — no Hammer Bro, letter or chest
  could contain one, so the surprise almost never happened. They now turn up in
  all three. Toad Houses are unchanged.
- Bowser's Castle no longer spawns a statue fireball on or beside the
  basement door, which could make the spawn unwinnable.

## [2.2.1] - 2026-09-22

**A Frog Suit from a Fire Flower no longer strands you.** Random Fire Flower
can hand out the Frog Suit, and two spots in the game cannot be cleared in it.
Both now can. With Random Fire Flower off, nothing in gameplay changes.

Old flag keys still decode — the key version is unchanged at 29, and this
release adds no options.

### Fixed

- Random Fire Flower no longer strands a player it handed a Frog Suit to. In
  8F the first spike of the run before Boom-Boom sits one tile higher, giving
  the frog a way into the tunnel; the rest stay at vanilla height (edit by
  MaCobra52). In 7-5 a brick run sits one tile higher. With the fix, the
  Boom-Boom room's backdrop is fortress brick instead of black, and one
  breakable brick early in 8F is gone.

## [2.2.0] - 2026-09-20

**World Maze polish.** The wand gate now tells you where you stand against it —
the world map carries an `N/K` wand count — and the approach to Bowser's castle
is treated as the climax it is: no Toad Houses or spade panels on that last
screen, and a telepad onto the bridge has to be fed from behind a fortress
somewhere else. Alongside them, the gate is built out of Dark Land's own
masonry, the oracle king has more than one thing to say, and telepads no longer
land on a tile a map sprite is already standing on.

Old flag keys still decode — the key version is unchanged at 29, and this
release adds no options. Seeds are not comparable with 2.1.0's, as across any
version: the same seed and flags build a different ROM.

### Changed

- **Nothing breaks the walk to Bowser's castle.** Toad Houses and spade panels
  no longer place on World 8's last screen — the bridge approach is the climax,
  not a place to stop for a free item.

- **A telepad onto Bowser's bridge has to be earned.** In the world maze, a pad
  that lands on World 8's last screen is now fed from behind a fortress in
  another world, so the shortcut to the castle is something you go looking for
  rather than something you trip over.

- **The wand gate is built out of Dark Land's own wall.** The barrier on
  Bowser's bridge now wears World 8's skull block instead of a plain lattice, so
  it reads as masonry the castle put there rather than a tile from somewhere
  else.

### Added

- **The world map says how many wands you hold.** In the world maze, the status
  bar shows `N/K` where the level timer sits — how many of the seven wands you
  have against how many Bowser's bridge wants. Always on when the gate is, since
  a wall you cannot measure your progress against is just a wall.

- **The oracle king has a repertoire.** The king who read the Koopaling stomp
  counts now picks at random from whichever of them he can speak to this seed.
  He can predict which world the airship will take you to next (world shuffle
  and the world maze only — in vanilla order it is not a prediction), and he
  will tell you whether the chest in 1-F is worth the detour and which world
  that fortress ended up in, for the items he has an opinion about.

### Fixed

- **Telepads no longer land on an occupied map tile.** In the world maze a pad
  could be stamped onto the cell a wandering Hammer Bro or a piranha plant
  already stands on. Most likely with Shuffle Hammer Bros off, where it reached
  one pad in eight.

## [2.1.0] - 2026-09-13

**Rev 0 ROMs are accepted.** The other USA dump no longer has to be hunted down
and converted by hand — hand it over and the randomizer converts it to Rev 1
itself, says so, and carries the conversion in an emitted patch. Alongside it: a
fourth starting-item grouping, a Random pill for the visual patches, and a king
who reads the Koopaling stomp counts instead of telling a joke.

Old flag keys still decode — the key version is unchanged at 29. A key minted
with Random - No Suits decodes on 2.0.x with that item slot empty rather than
failing, since the grouping is a new item id inside the slots that already
existed. Seeds are not comparable with 2.0.1's, as across any version: the same
seed and flags build a different ROM.

### Added

- Rev 0 (PRG0) ROMs are accepted. They are converted to Rev 1 automatically
  before randomizing, with a notice saying so; a patch generated from one
  includes the conversion, so it applies to that same Rev 0 ROM and produces
  the same result as the seed run on Rev 1.
- A **Random** pill on the visual patch row picks one of the bundled re-skins
  at generate time — a fresh one per ROM, and it never touches the seed.
- A fourth starting-item grouping, **Random - No Suits**: rolls Cloud,
  Starman, Hammer or Music Box, plus Whistle if the seed hands whistles
  out at all. The inverse of Random - Suit Only.
- **Three new king rescue quotes** join the pools — two standard and one
  frog-suit.
- One king always remarks on the Koopaling stomp counts instead of telling a
  joke. It is the same king every seed, so he reads as a recurring oracle. If
  the thresholds have a shape worth noticing he comments on that; otherwise he
  reports his own world's count. With random stomp counts turned off he notices
  the thresholds are all identical and asks whether this is even randomized.

### Fixed

- `--toad` and `--sprite-patch` were rejected with "not a recognized SMB3 (USA)
  dump". They patched the raw bytes before validation, which moved the payload
  CRC; they now go through the randomizer like the web app's visual patches do,
  and are tagged in the write log so collisions are attributable.
- The beta site publishes its flag-key version. `/beta/versions.json` was a 404,
  so the seed bot could not validate a beta flag key at all — and beta is the
  only place its number can disagree with the release site's.

## [2.0.1] - 2026-09-12

A patch release for two ROM-write bugs found while researching a future mode.
Neither was player-visible, so nothing that worked before behaves differently —
but both wrote outside the data they meant to. Seeds are not comparable with
2.0.0's: the toad-house fix draws six fewer random numbers, which shifts every
roll after it.

### Fixed

- **Toad-house item randomization no longer writes past its table.** It wrote 21
  bytes over the 15-byte `ToadHouse_Item2Inventory`, overwriting the start of
  `ToadHouse_ItemOff` — the table of base indices the engine adds to a random
  draw. The clobbered byte the game actually reads belongs to the two World 7
  "random super suit" houses, and because the item table is itself randomized
  the result stayed a plausible random item, which is why it was never noticed.
- **The mystery-anchor patch no longer writes into the sound engine.** Its
  trampoline ended with `STX $07F5`, commented as a fix for power-up animation
  state; `$07F5` is `Music2_Hold`, which holds a song for the sound engine to
  restart. The store did no work — the item substitution travels in `X` — so it
  is gone, and the routine is 3 bytes smaller.

## [2.0.0] - 2026-09-11

The major number is for **World Maze**: a mode in which the eight world maps
stop being a sequence and become the rooms of one Metroidvania. Everything
else here is an ordinary release's worth of work alongside it.

Old flag keys still decode — the key version is unchanged at 29, and
`maze_wands` only spends key space when the mode is on. Seeds are not
comparable with 1.3.0's, as across any version: the same seed and flags now
build a different ROM.

### Added

- **The presets come in two sections, Standard and World Maze.** Standard holds
  Recommended, Beginner Friendly, Vanilla Randomizer, Challenging, Max Chaos and
  a new **W8 Sprint** — one world, straight into Dark Land, with a hammer to open
  the way. World Maze holds a Recommended, Beginner Friendly, Challenging and
  Max Chaos of its own, tuned for the mode: Beginner gets full lock hints,
  Challenging gets none, and the two hardest open Bowser's castle from the start
  rather than asking for wands. League Season 7 is retired now the season is
  over, and Jet goes with it — W8 Sprint is the short game now.

- **A World Maze tracker page.** Linked from the World Maze section, and a
  paper aid rather than anything the ROM knows about: eight world slots, the
  fortresses and locks in each, and the warp pads between them, which you link
  by dragging one onto another world. Because a pad is half of a pair, linking
  one draws its partner on the far side too. It knows the seed's own budgets —
  seventeen fortresses and their locks, eight pad pairs, one map per slot — so
  it counts down what is still out there and stops you writing in more than the
  game can contain. It also joins things up: telling it which world a lock's key
  is in puts that fortress on the board, and if that world has no fortress that
  could open the lock and no room for one, it says so rather than accepting a
  map that cannot exist. Each world wears the king's HELP balloon until you
  cross it off, which counts your wands for you. And when the board says something the game could not have built — more locks in a world than it has room for, a lock whose key is in a world with nothing that could open it — it says so, and keeps saying so until you fix it. Filling in a fortress fills in the lock it opens, wherever that lock is: plain where it stands in the same world, tinted where its key is a world away. It fills itself in as you explore and keeps what you typed
  in your browser. A size slider at the top scales the whole board, for sitting
  it beside an emulator at whatever size the screen has room for.

- **Deja Vu counts fortresses.** A fourth pill on the Deja Vu row, toggling on
  its own rather than as a fourth mode. Fortresses are then dealt the way levels
  are: Double gives every fort a second copy in the deck, so some turn up twice
  and others sit the seed out, and Wild lifts the limit. 1F is the exception in
  both — always exactly once, because it is holding the warp whistle and its
  secret exit is the one that skips Boom-Boom.

- **World Maze.** A new mode in which the eight world maps stop being a sequence
  and become the rooms of one big maze. Warp pads link them, a fortress can bust
  a lock in a *different* world, and — the part none of it works without — the
  progress you made in a world is still there when you come back to it. The warp
  whistle stops being a warp zone and becomes fast travel between worlds you
  have already set foot in. Bowser's castle stays shut until you are carrying
  enough wands, which is the new **Wands To Enter** setting (0-7, default 3).

  Turning it on also turns World Order on, keeps map progress through a game
  over, and leaves whistles in the game whatever "Remove Whistles" says — the
  whistle is how you get around, and it can never take you anywhere new.

### Changed

- **A Discord invite sits beside the GitHub link**, and the "early access — you
  may encounter bugs" line it replaces is gone.

- **World Maze: a game over sends you back to World 1.** Vanilla drops you at
  the start of whatever world you ran out of lives in, which in a maze can be a
  world you were pad-hopped into and whose only way onward is a lock you have no
  key for. Continuing now returns you to the world the run started in, where
  everything you have not done yet is still reachable. Nothing else about a
  game over changes: every world keeps the progress it already kept, and your
  whistle and wands come with you.

- **World Maze: a world no longer has as many fortresses as it has locks.** One
  or two fortresses a seed change places with a level in another world, so a
  world can hold three locks and one fortress, or locks with no fortress of its
  own at all. Counting the locks in front of you stops telling you how many
  fortresses are behind you. Nothing about the run gets harder or longer — the
  same fortresses open the same locks at the same points — you just walk
  somewhere else to find the key. Dark Land is left alone: its locks are the
  bridge to the castle, and moving a fortress there would change the endgame
  rather than the map.

- **World Count goes down to 0 — start the game in Dark Land.** It becomes the
  whole game, and displays as World 1. There is no airship before Bowser's
  castle at that count, so no wand exists in the run.

- **The page says which settings your mode is actually using.** World Maze is
  now the first section, because it is a mode rather than a flag: it decides
  what several settings below it mean. Ones it takes over — World Order, Remove
  Warp Whistles, No Game Over Penalty — show the value the mode will use, greyed
  out and labelled "Forced on by World Maze", and go back to what you had when
  you turn it off. Ones it has no use for, like World Count, grey out and say
  "Standard only"; Wands To Enter and Hints say "Maze only" the rest of the
  time. Before this, a greyed-out control still fed the generator — a maze could
  take its world count from a row the page had greyed out — and greying a row
  did not visibly grey anything.

- **World Maze: the warp whistle goes in world order, and gets there faster.**
  Blowing it used to walk the worlds in an order that looked like nothing at
  all; now it steps World 1, 2, 3 and so on, skipping the ones you have not set
  foot in yet and wrapping at the end, so you can count whistles instead of
  guessing. The wind that carries you sweeps four times faster too, and the
  "WORLD n" card that stars you onto the tile — which you see on every arrival,
  by whistle, warp pad or beaten airship — sits there half as long. Arriving
  somewhere went from about five and a half seconds to two and a half.

- **World Maze: no more two-level seeds.** A maze that could be finished in a
  handful of levels now gets thrown out and dealt again. Nothing about how long
  a *typical* seed runs has changed — fast seeds are still fast, and the longest
  ones are untouched — but the bottom of the range is gone: with Wands To Enter
  at 0 the shortest run went from 2 levels to 14. Worth having because 0 wands
  is a setting people pick on purpose, and it should be a scramble rather than a
  walk to the door.

- **Worlds with islands are less samey, and less linear.** A pipe used to join
  the starting island straight to the one holding the world's goal in almost
  every seed, which is the shortest possible route through a world and left the
  least room for alternatives. Pipes now link islands in a different pattern
  each seed. World 7 and World 8 change the most — they have the most islands —
  and both got measurably more route choice out of it. As a side effect a ROM
  generates about 15% faster, because the maps need less fixing up afterwards.

- **Generating a ROM is faster again**, by about another 5%. Same output, same
  maps — the map walker was working out whether the canoe was usable by walking
  the whole world a second time, and now answers it on the way through.

- **Generating a ROM is about 30% faster.** In the browser a seed went from
  ~98ms to ~70ms with the default settings, and from ~123ms to ~87ms in World
  Maze. Part of that is a build setting and changes nothing at all; the rest is
  a faster route finder, which does mean **a given seed produces a different map
  than it did in the last release**. Seeds have never carried across versions,
  and the maps are the same quality by every measure we track.

- **Friendlier Levels drops 7F2 and 8F1 for real.** They used to be made
  *optional* — still on the map, still beatable, just parked behind a lock the
  world could be finished without. That was a workaround for not being able to
  take a fortress out of the deck at all. Now they are held out the same way the
  blocked levels are: not on the map, and their tiles go to a second visit to a
  fortress that stayed — two of them, on every seed.

- **World Maze: a fortress now shows where its lock is.** The three fortress
  designs used to be picked at random for variety; now the one a fortress wears
  tells you whether the lock it opens is in this world, in another one, or in
  World 8 — the ones that open the way to Bowser. Worth knowing before you
  decide a fortress isn't worth the detour.

- **World Maze: Hints, a setting.** Off, Some or Full, defaulting to Some. Off
  says nothing and goes back to giving fortresses their design at random. Some
  marks each fortress with the design for where its lock is, and tints a lock
  whose key is in another world. Full also stamps that lock with the number of
  the world to go to. Only affects World Maze, and with the mode off it leaves
  your flag key alone.

- **World Maze: a lock now tells you which world its key is in.** A lock opened
  from another world wears that world's number; a lock with no number is opened
  by a fortress in the world you're standing in. So a locked path is no longer a
  question, it's a destination. A missing bridge does the same, though it and the
  bridge it becomes are the wrong color until you leave the map and come back —
  there was no room left in that palette, and the number seemed worth more.

  This replaces the marker that briefly sat on locks a world could open itself.
  The number says everything the marker did and then says where, so the map gets
  its sprites back.

- **World Maze: World 8 loses its wandering Hammer Bro.** Dark Land is the only
  world whose map is already crowded with tanks, a battleship and an airship,
  and the mode needs that room to show you things on the map. The encounter
  isn't lost — it moves to a world with space. Standard mode is unchanged.

- **World Maze: a lock's key is now far more often in another world.** The maze
  used to decide which fortress opens which lock by shuffling an assignment it
  inherited, which meant it could only ever trade one crossing for another —
  and the trade was usually rejected. It now picks each key deliberately, from
  the fortresses you can already reach when the gate goes down. Cross-world
  locks go from about half to about three quarters, and the locks guarding
  Bowser's bridge — the ones most worth sending you elsewhere for — from a third
  to nearly three quarters. Maze maps will feel noticeably less self-contained.

### Fixed

- **The Title Hash panel no longer appears empty.** It showed its heading and
  the mute hint from the moment the page loaded, before there was any ROM or
  seed to draw icons from. Two other things meant to wait their turn were doing
  the same: the randomizer-version picker and the ending sign-off at the bottom
  of the page.

- **World Maze: a seed that could not be finished can no longer be handed out.**
  Nothing was known to produce one, but nothing checked either — the game worked
  out whether a maze was winnable and then threw the answer away. It now deals
  again for a finishable maze rather than merely a long one, and says so loudly
  instead of staying quiet if it ever runs out of ways to make one.

- **World Maze: the same airship could be beaten for a second wand.** Nothing
  marks an airship as beaten, so a world you walk back into still has one — and
  each clear counted, which meant seven trips through one airship could open a
  castle set to seven wands. A wand is now recorded per world, so beating the
  same airship again is worth nothing.

- **World Maze: the HELP bubble stayed forever.** The bubble over a world's
  castle kept calling for help long after you had rescued that king, every time
  you came back through. It now goes away once you have beaten that world's
  airship. (Not with "Keep Autoscrolling Levels" on, where the game still needs
  it.)

- **Sky locks looked wrong outside World Maze.** Hints are a World Maze feature —
  they say which world holds a fortress's lock — but the setting was being read
  on every seed, and with the default "some" it recoloured every sky lock to the
  variant that means "your key is nearby". Hints are now ignored unless World
  Maze is on, so a sky lock outside it looks like a sky lock again.

- **World Maze: the hammer could not break a numbered lock.** The breakable-tile
  table was built from vanilla's three lock bytes, so every lock the hint system
  had renumbered or recoloured was immune — "Hammer Breaks Locks" quietly
  stopped working on most of the locks in the game.

- **World Maze: a fortress tile could reappear under a World 8 tank or
  battleship.** The cell under an army sprite is deliberately left blank so the
  sprite is what you see; the fortress recolour pass painted a fortress back
  onto it.

- **World Maze: map objects could follow you into a world they had nothing to do
  with.** An N-Spade, coin ship or white mushroom house lives in a runtime slot
  the game does not clear when you enter a world, so one could turn up in the
  next world along, drawn at the coordinates it had in the last one.

- **World Maze: warp whistles stopped cluttering chests.** The mode already
  gives you a whistle you can never lose or use up, but it was also forcing
  "Remove Warp Whistles" off — putting whistles back into the chest, Hammer Bro
  and Toad House pools, where each one was a duplicate of an item you already
  had, taking up an inventory slot. Measured about 1.6 wasted whistles a seed.
  The setting is now always on in the maze, and your own choice is no longer
  quietly ignored.

- **World Maze: taking 1-F's secret exit could end a run.** 1-F's secret exit
  hands you an item and leaves the lock shut, so the game deliberately picks a
  lock you can afford to leave shut. The maze then re-paired every fortress with
  a different lock, so the lock 1-F actually opened was one nobody had checked —
  and in about one seed in eight it was a lock the run could not continue
  without. 1-F now keeps its checked pairing, and the check is made against the
  whole maze rather than a single world.

- A fortress on World 6 opened its lock onto a cloud path in the middle of plain
  ground. Vanilla's table stored the sky tile for a lock nowhere near the sky —
  the value looks copied down a row when the table was written — and the wrong
  graphic showed until you next entered the world.

- **World Maze:** the fortress that opens a lock is now the one the maze
  actually chose. A third of the locks that stayed in their own world were
  opened by a different fortress than the generator had planned, and a fortress
  could end up breaking two locks at once — one of them a lock it was never
  meant to touch. The map you played was not the map the generator checked was
  solvable.

- **World Maze:** a fortress in another world now really is the only way to
  open a cross-world lock. Those locks kept their original fortress as a second
  key, sitting a few tiles away in the same world, and you would always find
  that one first — so every cross-world lock in the game was decoration. Found
  by playing World 2: three fortresses, three locks, all three opening locally.

- **World Maze:** the warp whistle you start with no longer costs you a
  starting item, and is somewhere you can actually reach it. It went into the
  third inventory slot, so asking for three items meant getting two and a
  whistle; moving it to the fourth slot then put it out of reach entirely,
  because with slot 0 empty — which it is by default — the item panel is dead:
  no cursor, no way to use anything. The whistle owns slot 0 now and your own
  items sit above it.

- **World Maze:** warp pads have their own tile, so one no longer looks exactly
  like an N-Spade card game. They used to share the spade panel: on one seed
  there were 28 spade tiles and only 9 were pads, so walking into one was a
  coin flip between a warp and a card game.

- **World Maze:** warp pads come in pairs and always take you to their partner.
  They used to drop you wherever — on a blank patch of map about half the time,
  or on a pipe in a world you'd never seen, and one could even put you back on
  the tile you were already standing on.

- **World Maze:** beaten Hammer Bros stay beaten. Leaving a world and coming
  back used to bring every map object it had lost straight back, because the
  game rebuilds them from scratch every time you enter a world — which never
  mattered before, since you could never return.

- **World Maze:** you start with a warp whistle and you keep it for good. It is
  the mode's fast travel, so it is yours from the first frame rather than
  something to go and find, and blowing it no longer uses it up. It can still
  only take you to worlds you have already set foot in, so it can never skip
  you ahead.

- **World Maze:** the decorative corners on the map's boxes are no longer
  scrambled. The skull that was meant to block Bowser's castle was drawn over
  the four corner pieces; the castle is now blocked by a piece of World 8's own
  masonry instead, which reads as a wall rather than as a lock you have missed
  the key for.

## [1.3.0] - 2026-09-05

### Added

- **King quotes** (new option, on by default). The kings' rescue dialogue is
  randomized, as it always has been; turn this off and they say what they say in
  the original game instead. Cosmetic, so it is not carried in the flag key —
  and the seed is unaffected either way, so two players on the same key get the
  same game whichever way each of them sets it.

- **Deja Vu** (new option, off by default; MaCobra52's idea). Lets the same
  level show up on more than one tile. *Double* puts a second copy of every
  level in the deck, so some appear twice and others sit the seed out. *Wild*
  deals with replacement — a level can turn up any number of times, or never.
  Levels that hand out a one-off item (the chest levels and the World 8 hand
  rooms) still appear exactly once in both modes.

- **Bro Battle Timer** (new option, off by default). Walking into a Hammer,
  Boomerang, Heavy or Fire Bro starts the clock at 10 instead of the arena's
  usual 200 — and with the clock fix in this release, ten really is ten
  seconds. Miss it and the fight takes the life instead. Only encounters
  entered through a bro sprite are affected; every other level, including
  World 8's full-length Hammer Bro entry, keeps its own time.

- **Limit Hazards** (new option: Off / Some / All, off by default). Stops enemy
  swaps from dropping a hazard into a level that wasn't built for one — nippers,
  Ptooies, thwomps, Hot Foots and Bros. Hazards Nintendo placed are always kept,
  and a slot that held one can still shuffle within its own kind, so this only
  ever removes surprises the randomizer added. **Some** allows the occasional
  one so you still learn to handle them; **All** allows none. Measured over 250
  seeds of the Max Chaos preset, the unfiltered game gains ~140 hazards a seed
  with as many as 25 in a single stretch of level; Some cuts that to ~52 and
  never more than one.

  Only in-level enemies are affected. Hammer Bro mini-battles keep their own
  curated pools, and Wild Injections are unchanged.

- **Friendlier Levels** (new option, off by default). Keeps the roughest levels
  out of the shuffle — 2-3, 5-3, 6-6, 7-5, 7-8 and 8-1. Their slots go to beta
  stages when those are on, and otherwise to a second visit to a level already
  in the seed, so the map is exactly as full as it always was.

  With lobby shuffle on, the held-back levels sit that out too. Blocking a level
  removes its *front door*, and the lobby shuffle moves *interiors*
  independently — so a blocked level left in that pool would have its interior
  donated to a door you can still open, while whatever was donated to the
  blocked door became unreachable, quietly costing you an unrelated level.

  It also makes two fortresses — 7F2, then 8F1 — optional rather than absent.
  They stay on the map and stay beatable, but land behind a lock the world can
  be finished without, so you can walk past them. Forts can't be held out of the
  pool the way levels can (every fort needs a lock, and the full roster is an
  invariant), and there has to be a spare bypassable lock going: 1-F always
  claims the first one, since its secret exit can leave a lock shut forever.
  Measured over 300 seeds, 99% have room for both; in the rest 8F1 stays
  required.

- **Shuffle Big ? Rooms** (new option, off by default). Every level with a Big ?
  pipe draws from a pool of 19 rooms instead of always opening its own — the 11
  vanilla rooms plus 8 from "Unused Level 5", a complete set of eight bonus
  rooms left in the ROM and reachable by nothing. Vanilla's 15 rooms are only
  10 distinct layouts, so this roughly doubles what you can walk into. 7-F1's
  block is still always a flight suit, whichever room it draws, because the
  level needs one.

  Flag keys shared during the beta, when this ran unconditionally, now decode
  with it **off** — tick the box to get those seeds back.

- **Three new king rescue quotes** join the pool the kings draw from.

- The version manifest now publishes the **flag-key format version**, which lets
  the racetime seed bot reject a stale key *before* it posts the seed link.
  Previously it could only check a key's shape, and keys older than the current
  format carry no checksum — so a leftover key from an older randomizer sailed
  through, the bot posted the link, and every racer's browser then refused the
  key and fell back to whatever settings they happened to have. Racers in the
  same race could end up playing different rulesets with nothing on screen to
  say so. The bot now answers with which version the key is from.

### Changed

- **Fortresses no longer sit where you cannot walk around them.** A fortress in
  the middle of the only road is a wasted lock — you play it because it is in
  the way, and the lock it opens was never a decision. Fortresses now take a
  spot you could have walked past, so going to find one is a choice you make.
  Measured across 1000 seeds, unavoidable fortresses went from 22% to under
  0.5%, and worlds came out with slightly more routes rather than fewer.

- **The level clock now counts real seconds.** Vanilla steps the timer every 41
  frames, so a unit was 0.68 s and the clock ran about 47% fast — a "300" level
  was really about 3:25, not five minutes. The divider is now 60 frames, giving
  a measured 0.998 s per unit, on every seed.

  The reason is less about the clock than about what it lets us build: a timer
  that reads seconds is a unit other options can use. **Bro Battle Timer**
  says ten seconds and means ten seconds, and anything timed added later gets
  that for free.

  Worth being straight that the fast clock was a *choice*, not a bug — the
  stored divider is 40, exactly 2/3 s at 60 Hz, and the PAL release uses the
  same value, so it was never scaled to a refresh rate. Levels are therefore
  more generous in real terms than Nintendo shipped, though running the clock
  out was already a rare way to lose a seed.

- **Beginner Friendly** preset now uses Limit Hazards (All) and Friendlier
  Levels, and has its Ghosts class turned back on. The class was previously
  disabled outright just to stop Boo → Hot Foot; blocking that directly brings
  Boo ↔ Dry Bones variety back.

### Fixed

- Levels, fortresses and locks no longer land on the map cell whose completion
  bit is already taken by scenery. Rows 7 and 8 of a world map share one bit
  per column, and the game checks row 7 first — so World 2's oasis, which sits
  on row 7 and counts as scenery rather than a level, quietly swallowed the bit
  for anything placed directly below it. A level there could never show beaten,
  a fortress never crumbled, and a lock grew back every time you re-entered
  the world.

- Wandering Hammer Bros are spread further apart on the world map. They were
  being placed as close as two tiles, which is exactly one of their marching
  steps — a bro could land on top of another, and the game makes both of them
  march again, so a crowded world could keep marching for a very long time
  before handing you back your turn.

- One of the new Big [?] Block bonus rooms could take your powerup and give
  nothing back. Its block sits across the room from where the pipe drops you,
  reachable only by steering mid-fall; miss that and you land in a pit with
  nothing to climb and no way to try again — the room is spent. Two coins in
  the shaft are music blocks now, so the floor is a setback instead of a dead
  end. Only affects seeds with Big [?] room shuffle turned on.

- A randomized Hammer Bro encounter can no longer trap you in the floor. The
  flying red Paratroopa ignores level geometry and sinks about seven tiles
  below where it starts, so on a Bro's ground row it spent half its cycle
  inside the floor — and hitting it as it climbed back out could leave you
  stuck in the ground, in a room whose exit only appears once it is cleared.
  It now starts high enough that the bottom of its dive lands *on* the floor.

- Travelling through a pipe no longer kills you when the screen scrolls at the
  same time. The game's "crushed against the left edge" check only looks at how
  far left Mario's sprite has been pushed, and a pipe transition that squished
  the view could push him far enough to trip it — a death with nothing on
  screen to cause it. Pipe travel is now exempt, the same way vertical levels
  and a finished level already were. (MaCobra52's "Pipe Screen Squish Fix".)


## [1.2.1] - 2026-08-26

### Fixed

- The **Super Princess Peach** visual patch drew a band of garbage tiles across
  the title screen. Peach's title logo needs room in the ROM bank the title
  screen runs from, and took it from the same stretch of empty space the B-to-
  mute toggle was written to; the randomizer applies the visual patch first, so
  it landed on top of the logo data. The toggle moved to the far end of that
  bank, and a test now checks every bundled visual patch against the whole
  free-space registry.

- With autoscroll removal on, the **two Big Berthas in 4-1's underwater room
  and the two para-troopas in 5-4** were left vanilla in every seed. Removing
  an autoscroller writes a stream terminator into the enemy data, and the range
  that tells the randomizer where to pick the parse back up was one byte long,
  so it read that whole stretch out of step and skipped past both levels'
  enemies. Nothing was ever written to a wrong byte; those four simply never
  randomized. (#181)

## [1.2.0] - 2026-08-22

### Added

- **Lakitu Stays Down** (off by default). Beat a Lakitu and it stays down,
  instead of drifting back in from behind you a few seconds later. Vanilla
  never lets one die, and while it's alive it also never despawns — so it
  permanently occupies one of the five slots the game has for enemies, and
  every Spiny Egg it throws takes another. That starves the rest of the level,
  and can leave a pick-up-able ice block refusing to lift at all.

- **Press B on the title screen to mute the menu music**, and B again to bring
  it back. Handy when you are generating and verifying seeds back to back, or
  streaming with the title screen up. Start still begins the game as normal,
  and the world map queues its own music either way.

- The web app now shows the seed's **title hash** under the Generate button as
  soon as a seed is entered — the same five icons the title screen will show,
  drawn from your own ROM's graphics (and from the selected visual patch, if
  one is chosen). Racers can compare icons before generating instead of after
  booting. Hidden while the seed box is empty, since a blank seed is rolled at
  generate time, and while ROM validation is off, since the hash isn't applied
  then.

- A "The End" sign-off in the web app's footer, drawn from the ending
  sequence's own graphics.

### Changed

- **World 8's bridges to Bowser's castle now vary.** How many of the five
  spans are out is rolled per seed — usually one or two, sometimes three,
  occasionally none at all, and about one seed in five thousand takes out
  four. Which spans go is drawn fresh each time. Previously it was almost
  always exactly one, and almost always the same one: the third span won the
  builder's ranking by a single tile every seed, and once it was taken the
  others had nothing left to gate.

- **World length varies more between worlds.** Every world used to guarantee
  the same minimum amount of play before its goal, which made the cheapest
  route recognisable once you knew the number to look for. Each world now gets
  its own minimum — a level's worth below, at, or above the old one — rolled
  per seed and different every time. Some worlds are dealt no variation at all.
  The overall amount of play across the eight worlds is unchanged.

- The web app's option icons are now decoded from your own ROM's graphics
  instead of bundled sprite sheets, so a selected visual patch re-skins them
  too. They appear once a ROM is loaded. Several options that never had an
  icon now have one — Boom-Boom Stomps, Cannons, Ghosts, Shell, Rotodiscs,
  Faster Frog, Swap Start / Airship, Shuffle Spade Games and Remove N-Cards.

- The 8-Tank treasure room now draws from the same enemy pool as the other
  bro-fight rooms, so its enemy follows Hammer Bro encounter randomization
  along with the rest.

### Fixed

- **Treasure-box rooms could be made unwinnable.** A room whose exit is a
  treasure box only opens once you have cleared it, so anything in it that
  cannot be killed traps you there. Two ways that happened:

  A Hammer Bro in such a room is not really an enemy — the game treats it as
  "whichever bro's map sprite you walked in through", and in a room you did not
  reach through a bro sprite it turns into something unkillable. This is what
  players hit in the Coin Ship's reward fight, and it could also reach the
  8-Tank and White Toad House reward rooms. Hammer Bros are now kept out of
  every such room.

  Dry Bones could also appear there. Stomping one works but it gets back up, so
  in a room you have to clear it is a dead end. It is now only ever placed
  alongside a Koopa shell, which does kill it for good.

  Both are unchanged everywhere else in the game.

- **The title hash no longer changes colour when you use a visual patch.** It
  used to encode part of itself in the icons' colour, drawn from Mario's
  palette — which every character re-skin rewrites, so the same seed showed red
  on a vanilla ROM, green under Luigi and cyan under Toad. Two racers on
  different skins saw different colours for the identical game, and there was no
  way to tell that apart from a genuinely different seed. The colour is now
  fixed and means nothing; the icon set grew from 15 to 20 instead, which more
  than replaces what the colour was worth (3,200,000 combinations, up from
  1,518,750). **Your title hash icons will differ from 1.1.0's for the same
  seed**, as they do on any version change.

- Option icons are no longer squashed. Every sprite was being forced into a
  24x24 box, which scaled 16x16 art by 1.5x and distorted the taller sprites;
  pixel art is now only ever scaled by a whole number.

## [1.1.0] - 2026-08-08

### Added

- **Random Boom-Boom Stomps** now has a toggle in the web app, under Bosses. It
  was already part of the randomizer and already carried in the flag key, but
  with no control on the page the web app always ran it on — and a shared flag
  key that turned it off was silently ignored. The setting is on by default, so
  nothing changes unless you turn it off.

- The beta stage β4 now joins the Antechamber Shuffle pool when beta stages
  are enabled. Like the vanilla antechamber levels, its 8-screen interior can
  be swapped behind another level's entry pipe (and vice versa). With beta
  stages off, output is unchanged. Note: turning on both beta stages and
  antechamber shuffle now produces a different result for a given seed than
  before (the shuffle covers one more level).

- The Visual Patch pills in the web app now show a preview sprite of what each
  patch gives you — the same standing pose rendered from each patch's own
  graphics, so you can see Luigi, Peach, Toad, Dr. Mario or Baldman before
  generating. The "+ Viruses" pill shows one of its viruses instead, since its
  player graphics are the same as plain Dr. Mario.

- Modern Power-Ups option (MaCobra52's "Easy Power-up System"): power-ups work
  like the newer Mario games — Small Mario grabbing a Fire Flower or suit gets
  its power without turning Big first. Off by default; on in the Beginner
  Friendly preset.

- Poison Mushrooms option (after MaCobra52's "All 1UPs are Poison Mushrooms"):
  every 1-Up block becomes a coin flip. Each one independently hands out either
  a real 1-Up or an upside-down poison mushroom that hurts you, decided by the
  seed — so a run keeps some real 1-Ups mixed in with the traps, and you can't
  tell which a block holds until you hit it. Off by default; on in the Max
  Chaos and Challenging presets.

- Beta site is now visually distinct from the main site: the `/beta/` deploy
  shows a hazard-striped "BETA BUILD" banner, a violet frame, and a BETA badge
  in the header so it can't be confused with the stable release page.

- Canoe "call the boat" rescue: stand on any dock and press A to summon the
  canoe to the water beside you, then board as usual. Prevents canoe softlocks
  where the boat was left out of reach, in both 1- and 2-player games.
- Two-player "warp to partner" escape hatch: on the overworld map, the active
  player can press Start+Select to jump to the other player's tile. This
  prevents softlocks where one player moves a shared map object (such as the
  `8s are Wild` canoe) out of the other's reach. No effect in 1-player games.

### Changed

- The presets have been refreshed to take in this release's new options, and
  there's a new **League Season 7** preset.

- **Flag keys have been rebuilt, and keys from earlier versions no longer
  work.** This is the last time they break: the new format has room to grow, so
  from here on adding an option leaves existing keys valid — the new option is
  simply off in a key made before it existed. Two other things come with it:

  - **A mistyped key is now caught.** Previously a single wrong character
    produced a valid key for *different* settings about nine times out of ten,
    with nothing on screen to say so. A key now carries a check byte, so a typo
    or a truncated paste is rejected instead of quietly changing the ruleset —
    which matters most in a race, where everyone is pasting the same key.
  - **Keys got a little shorter** (26 characters instead of 27 for the default
    set), and only carry as much as the settings need.

- "Wild Injections" now lets you pick which chasers get dropped into levels,
  and adds a third one. The option is four pills — Off, Sun, Lakitu, Bass —
  where the three chasers toggle independently and Off clears them, so you can
  ask for any combination. Picking fewer doesn't make them rarer; every
  combination drops about the same number per seed.

  **Boss Bass is new to the pool**: a leaping Big Bertha that follows you
  through a level that never had one, dry ground included. It was meant to be
  available when the option first shipped, but with water enemies shuffled it
  was quietly turned back into an ordinary fish before it ever reached the ROM.

  Saved web settings carry over (an old "on" becomes Sun + Lakitu, the pool as
  it stood then), and the CLI flag takes a set now: `--wild-injections sun,bass`,
  or `all`, or `off`.

- World 1 has a new rock sitting between the middle of the map and the
  bottom-right. With "More hammer rocks" on you can break it, opening a real
  second way around a world that otherwise runs as one long lap. With the
  option off the rock is solid — and it looks exactly the same either way, so
  you have to swing a hammer at it to find out.

- **The overworld builder was rebuilt around route choice.** Maps are no
  longer rolled and rerolled until one looks acceptable. Each world is laid
  out plainly first — bridge the cut-off parts with pipes, then place levels,
  fortresses and locks — then measured for how many roughly-equal routes
  reach the goal, then shaped by targeted moves: a fortress re-prices a
  shortcut, a lock forces that fortress's cost onto it (the classic "beat the
  fort or take the long way round"), a pipe opens an alternative. A world
  that still won't fork redeals its whole pipe web and tries again.

  What that means to play: **worlds with only one reasonable way through are
  now about 7% of seeds**, where before the rebuild the same measure sat in
  the twenties, and a typical world offers roughly two and a half distinct
  routes. Worlds whose terrain genuinely can't fork stay honestly linear —
  World 7 is still the most stubborn at ~20%, while World 6 now forks
  essentially always.

  Structures the shaping can build, which you may notice by name:

  - a **gated shortcut** — a pipe whose approach is locked behind a fortress,
    so taking it means beating that fort first, rather than a free skip;
  - a **loop** wired between a world's islands, so it has two arms tied at
    similar cost instead of one spine — the shape vanilla World 7 ships;
  - **rock trades** — smashing a hammer rock now counts as a genuinely
    different route from walking around it, not a detour of the same one.

  Two guarantees hold everywhere: the cheapest way through a world always
  costs at least about five levels' worth of effort, and every world still
  ships its full vanilla pipe count. Deterministic as always — the same seed
  still produces the same maps.

- The World 5 spiral-castle pipe no longer always draws the castle on the far
  endpoint — the castle and the pipe mouth are now coin-flipped between the
  pair's two cells, so the castle can appear on either side.

### Fixed

- A flag key the app can't read is now refused out loud instead of being
  quietly ignored. Previously the key stayed in the box, the options kept
  whatever they already were, and Generate stayed clickable — so a key from a
  different version of the randomizer looked accepted while your own leftover
  settings were used instead. That mattered most in races, where everyone
  pastes the same key and each person could end up on different settings with
  nothing on screen to say so. Now the key is marked as rejected, Generate is
  held until it's sorted out, and the message says whether the key is from an
  older version, from a newer one, or just isn't valid.

- Landing on an enemy that is jumping up at you now counts as a stomp instead
  of hurting you. Vanilla decides "stomp or damage" once per frame, so an enemy
  rising into you could close the gap faster than the check could resolve and
  the hit landed on you — most visibly with hopping Cheep Cheeps and with
  Koopalings at their higher jump speeds. The stompable range now cancels out
  the enemy's own upward speed, so the verdict no longer depends on how fast it
  was moving. Collisions vanilla already judged correctly are unaffected.

- Breaking a fortress lock in World 8's dark area no longer lights up the tile.
  The lock-break effect used to paint the replacement tile over the darkness,
  leaving it permanently visible. Now the poof plays where the lock was, and a
  lock out in the dark stays hidden until your light reaches it, while a lock
  already inside your light simply disappears as it should. Either way the lock
  is gone for good. As part of the same fix, beating a fortress whose lock you
  had already smashed with the hammer no longer redraws that tile — in the dark
  area that redraw gave away which lock belonged to which fortress, which is
  meant to be the risk you take when you swing the hammer blind.
- Map nodes no longer show up in the wrong scenery. An empty node sitting in
  World 5's sky region could be drawn as a green land tile, and nodes on the
  island strips in Worlds 3, 4 and 7 could get land tiles instead of sand —
  most visibly a green square floating in the middle of the clouds. Roughly
  3-4 tiles per seed. Nothing moved; only the artwork of those tiles changed.
- The beta site's "Share URL" button now shares a beta link. It was building a
  `/v/<version>/` link, but only main releases are archived there, so the link
  either 404'd or opened a different build with the same version number.
- Levels no longer pile up back-to-back in one corner of the map: level
  placement (and the shaping moves that relocate levels) now avoid putting
  a level next to another whenever the map allows. Worlds with 4+ levels
  chained in a row drop from ~1 in 6 to ~1 in 50, and route choice
  improved as a side effect (spread levels fork more).
- The "call the boat" canoe summon (press A on a dock) could drop the canoe on
  a land tile *inside* an island instead of on the water beside the dock,
  leaving it unboardable. Its tile check read one map row too low, so a path
  tile below the water could be mistaken for water. It now reads the correct
  cell (World 3's middle island dock was the visible case).
- The eight Dry Bones and the Roto-Disc in World 4's second fortress are now
  hazard-protected, so they can't be swapped for a Thwomp/Ptooie/nipper-style
  hazard sitting on the walking path.

## [1.0.7] - 2026-07-31

### Fixed

- Lobby (antechamber) shuffle could drop you into a void when you entered a
  Big ? Block bonus room inside 5-2 or 6-9, in two ways, both fixed:
  - **5-2's bonus room landed you in a garbage spot.** 5-2's bonus room reads
    its arrival position from the same pipe the shuffle was rewriting to relink
    the lobby — so it flung you into the room at a corrupted position. The
    shuffle now leaves that pipe alone.
  - **The bonus room itself was the wrong (void) one.** The fix that keeps these
    rooms working when a level moves worlds keyed on the map tile you entered —
    which, under lobby shuffle, is a *different* level's tile. It now keys on the
    room you're actually standing in, so 5-2 and 6-9 open their own bonus rooms
    even when reached through another level's lobby.

## [1.0.6] - 2026-07-27

### Fixed

- 7-1: the two Green Troopas near the start now always stay in the shell pool,
  so the enemy shuffle can no longer replace them with something unsafe there.

## [1.0.5] - 2026-07-25

### Changed

- The main site's tab title is now "SMB3 Randomizer" (previously carried a
  "(beta)" tag). The `/beta/` deploy is now visually distinct from the main
  site: it shows a hazard-striped "BETA BUILD" banner, a violet frame, and a
  BETA badge in the header, keyed on the URL path so it can't be confused with
  the stable release page.

## [1.0.4] - 2026-07-24

### Removed

- The "Pipe Shuffle" option (web checkbox and `--no-shuffle-pipes` CLI flag).
  It has been a no-op since the overworld builder took over pipe placement —
  pipes are always placed by the builder. Flag keys bump to v26; old keys
  encoding the dead bit are no longer accepted.

## [1.0.3] - 2026-07-21

### Fixed

- Archived version pages (`.../smb3-rs/v/<version>/`) were shipping without their
  WASM bundle, so they loaded a blank shell with no options. The snapshot step
  now force-includes `pkg/`, which `wasm-pack`'s generated `.gitignore` had been
  causing `git add` to skip.

## [1.0.2] - 2026-07-20

### Added

- Every version of the web app is now archived at a permanent URL
  (`.../smb3-rs/v/<version>/`). The site root keeps serving the latest build;
  each merged version is also frozen at its own path so it never changes. The
  "Share URL" button now points at the exact version that generated the seed, so
  a shared link keeps producing the same seed even after newer versions ship. A
  version picker in the footer lets players open any older build.

## [1.0.1] - 2026-07-20

### Changed

- The 7-Fortress 1 ? block that gates the Tanooki area now randomizes 50/50
  between a Fire Flower and a Super Leaf instead of always being a Fire Flower.
  It can never roll a star, so small Mario always gets a power-up that lets him
  break the bricks to reach the area.

## [1.0.0] - 2026-07-19

### Changed

- The title-screen seed-verification icons now depend on the randomizer version
  in addition to the seed and options. Two builds with different randomization
  logic no longer show identical icons for the same seed. (CI now requires a
  version bump on every merge to `main`, so each release is a distinct version.)

## [0.12.9] - 2026-07-18

### Fixed

- The title screen no longer rolls the attract-mode demo. Sitting on the 1P/2P
  menu now holds indefinitely instead of timing out into the recorded demo
  playback.

## [0.12.8] - 2026-07-18

### Fixed

- The final Big Green Troopa in 4-1 is now covered by the level's hazard
  protection, like the Big Red Troopas earlier in the stage. Each troopa sits on
  a small platform Mario must land on to progress, so a hazard enemy there could
  force an unavoidable hit.

## [0.12.7] - 2026-07-17

### Fixed

- Randomized enemies no longer place a Dry Bones in the Coin Ship reward fight.
  That room is enclosed and never scrolls, so a Dry Bones — which revives after
  every stomp and has nowhere to wander off — could never be cleared.

## [0.12.6] - 2026-07-17

### Changed

- Overworld shortcut pipes now vary how much they skip: each pipe rolls a random
  cap on how many forced levels it may bypass (usually 1–2, occasionally more)
  instead of always grabbing the largest possible skip. Big skips still happen,
  just less often — so a single pipe no longer routinely trivializes a short
  world like 2 or 6, while the overall maps stay less linear.

## [0.12.5] - 2026-07-17

### Changed

- The ending credits montage now presents the eight world scenes in the same
  order the player traversed the worlds when World Order randomization is on
  (Dark Land still closes the sequence). Each world's picture, sprites,
  palette, and graphics keep their original pairing — only the order changes.
- The credits mini-maps are redrawn from the randomized overworld: each world's
  little top-down map now shows a (randomly chosen) page of that world's actual
  randomized map — real terrain, paths, and level / fortress / pipe / toad-house
  markers — in the world's own palette. The picture frame, sprites, and colors
  are untouched; only the map inside each frame is regenerated. World 8 is framed
  on Bowser's castle (the finale), showing its randomized dark-world approach.
- Each credits scene's "WORLD n" caption is renumbered to match the new
  progression order, so the first world shown reads "WORLD 1", the second
  "WORLD 2", and so on (the world's name and theme are unchanged).
- Credits mini-maps now draw hand-trap slots with a ring node marker (the
  spade/bonus-game tile) instead of a stray straight path segment.

## [0.12.4] - 2026-07-17

### Added

- New shipped visual patch **Baldman Bros** by Dr. Trash Panda
  (<https://www.twitch.tv/doctor_tp>), selectable in the web app's Visual
  Patch picker.

## [0.12.3] - 2026-07-16

### Added

- **Remove Flashing** (MaCobra52): a Visual option that suppresses the
  full-screen palette flash/fade animation for photosensitive-safe play. On by
  default; not encoded in the flag key and consumes no RNG. Turn it off with
  `--keep-flashing` on the CLI.

### Fixed

- **Fire enemies stay dead** (MaCobra52's "Tail Enemies don't respawn", always
  on): Fire Chomp and Fire Snake no longer respawn after you defeat them and
  scroll them off-screen and back. ("Tail" in the patch name refers to these
  fire-trail enemies — nothing to do with the Raccoon/Tanooki tail.)

## [0.12.2] - 2026-07-16

### Changed

- Wild injections reworked to be level-centric (driven by the node catalog
  instead of raw enemy pointers). Chasers are now placed into real action
  levels only: **fortresses, airships and Bowser are excluded by type**, so a
  chaser can no longer turn up in a boss room. A level is never given a chaser it
  already has (fixes a second Angry Sun stacking onto 2-Quicksand and breaking
  it), shared enemy sets inject at most once, and injections now write to the
  correct enemy-data location (the old path was offset by 0x10, which could
  corrupt a level). Suns still spawn on screen 0. **Boss Bass is dropped from the
  injection pool** — it's a water-class enemy, so the enemy shuffle reshuffled an
  injected one away; injections are now Lakitu + Angry Sun, weighted ~2:1 toward
  the sun since Lakitu is the harder chaser. An injected Lakitu's height is
  randomized between the replaced enemy's spot and a raised height, so it isn't
  always at the harder low position.
- Wild injections roll more often (~15% → ~40% per level) so a seed lands
  noticeably more Lakitu / Angry Sun chasers.

## [0.12.1] - 2026-07-15

### Changed

- Wild injections (Lakitu / Angry Sun / Boss Bass) are no longer placed in any
  level segment that contains a Boom-Boom, so a level-wide chaser can't turn up
  in a fortress boss room.

### Fixed

- Wild-injected Angry Suns no longer get stuck idling in the background (which
  could also stop a level's goal card from spawning, making the level
  uncompletable). Injection used to leave the sun at the replaced enemy's
  position — usually deep in the level — but with Early Sun on, the sun only
  attacks if it spawned on the first screen. Injected suns are now seeded at the
  vanilla screen-0 spawn so they engage as intended.
- The "Oops all Anchors" (`anchor_visuals`) toggle is now encoded in the
  shareable flag key, so turning it on/off actually changes the key and the
  option round-trips when a key is loaded. Previously it was silently dropped
  from the flag key (flag-key version bumped to 25). Also fixed the web UI so
  applying a flag key with the toggle off actually clears it — the option was
  marked as not-in-flag-key, so `applyOptions` skipped it and left a
  previously-enabled checkbox on.

## [0.12.0] - 2026-07-12

### Fixed

- Lobby Shuffle no longer crashes when a level whose interior is a vertical
  shaft (7-1, 7-6) or a door room (2-Pyramid) is entered through another
  level's front pipe. Those interiors carry an out-of-range pipe-exit
  direction that vanilla only ever reaches by falling in or through a door;
  the shuffle now normalizes the donated direction to a valid pipe exit so
  the player lands correctly instead of crashing.

### Changed

- Overworld level placement is less linear: the weight biasing levels onto the
  main start→airship route was halved (1.5 → 0.75), so fewer forced levels get
  glued back-to-back along the critical path. Average run of consecutive
  must-play levels drops from ~2.1 to ~1.8 (in line with the reference SMB3
  randomizer) while levels still favor the route over dead-end spurs.
- Overworld pipe routing in multi-island worlds now grows a chain outward from
  the start, bridging the nearest unreached island each step, instead of always
  piping the start island straight to the goal island. Worlds like 7 and 8
  (5-7 islands) now route the player through the intermediate islands as
  intended rather than collapsing the journey into one jump; connectivity is
  still guaranteed (a direct link to the goal is used only as a last-pipe
  fallback).
- Overworld "spare" pipes (those beyond what island connectivity requires) are
  now placed after levels are laid out, so each one is aimed to skip a run of
  forced levels instead of being scored on spatial spread alone. Fewer pointless
  pipe loops, more genuine shortcuts (pipes now skip ~60% more levels), and a
  shorter average forced-level run (~1.8 → ~1.4). Every world keeps its vanilla
  pipe count; connectivity pipes are unchanged.
- World 8's showcase bridges are gated out (as a fortress lock) more often: at
  least one bridge is out in ~99% of seeds (was ~80%) and two in ~30% (was ~6%),
  with a rare ~0.08% chance all four are out at once. Pure lock-placement bias;
  connectivity and beatability are unaffected.
- Lobby Shuffle pool grows to 11 with the 2-Pyramid bonus rejoining (its
  pipe-exit crash is fixed above).
- Garbled enemy sprites in levels with player-chasing enemies: Lakitu, the
  Angry Sun, and the Big Berthas (vanilla, wild-picked, or wild-injected)
  now pin their graphics page across the whole level instead of just their
  own screen, and wild injections check the entire enemy segment (including
  levels that share its data).
- Garbled enemy sprites in levels with cannons and spawner pipes: the cannon
  fire family now counts toward graphics-page compatibility — cannonball and
  bob-omb cannons force their page level-wide (matching how the game engine
  reloads it every frame), goomba pipes and Bill cannons account for the
  page their spawned enemies need, and cannon shuffle picks respect the
  pages already committed around them.

## [0.11.2] - 2026-07-10

### Added

- **Lobby Shuffle** (off/on/maybe, `--antechamber-shuffle`) — the ten
  levels that open with an entry area whose pipe leads into the level
  itself (4-3, 5-2, 5-3, 6-6, 6-9, 7-1, 7-4, 7-5, 7-6, 7-7) get their
  interiors randomly permuted, so one level's entrance can drop into
  another's interior. The level then plays out through that interior's
  vanilla ending; map completion still credits the tile you entered from.
- 34 new king rescue quotes: 26 suit-specific (9 frog, 8 raccoon, 9 hammer)
  plus eight standard quotes.

### Changed

- Wandering map bros now avoid stepping onto hand-trap tiles entirely
  (previously they stepped on and immediately marched off again).

### Fixed

- Wandering Hammer Bros can no longer land on beaten piranha-plant or W8
  army map nodes, which let the player replay the beaten level by touching
  the bro.

### Removed

- The no-op `--shuffle-pipes` and `--shuffle-airships` CLI flags — both
  features are on by default; use `--no-shuffle-pipes` /
  `--no-shuffle-airships` to disable them.

## [0.11.1] - 2026-07-09

### Added

- **Piranha Shuffle** (off/on/wild, `--piranha-shuffle`) — frees the two W7
  piranha plant levels (7-P1/7-P2) into the level shuffle pool. On: their
  plant sprites travel with them, guarding whichever slot they land on
  (auto-starts on step, poofs when beaten, vanilla style). Wild: the plants
  scatter instead — one lands on a random level slot in each world. The
  plant levels' treasure chests now carry their own item (randomized with
  chest items), so they reward correctly no matter how they're entered.

## [0.11.0] - 2026-07-08

### Added

- **Player color picker** — choose Mario's color from a NES palette grid in
  the web app (or `--player-color <hex>` in the CLI); Luigi and the power-up
  suits get matching colors derived from the pick, keeping the vanilla
  brother contrast and natural skin tones. Random (the default) now rolls a
  random color through the same matching-wardrobe scheme instead of the old
  fully-independent byte picks. Composes with the visual re-skin patches:
  the scheme anchors on the character's current colors, so picking works
  the same on Luigi-35th, Peach, and Dr. Mario re-skins.

### Changed

- **Palette options reorganized into "Player colors" and "World colors"** —
  the old Palettes / Themed per-tileset / Player color trio is now two
  independent toggles: Player colors (the wardrobe: off = vanilla outfits,
  random, or a picked color) and World colors (themed level/enemy/map
  recoloring). Themed world colors no longer require player colors to be
  on, and turning them on no longer re-rolls the wardrobe.
- **Themed palettes: context-aware color themes + wider coverage** — themed
  palette randomization now applies subtle, context-aware hue shifts on top
  of the variant swap: each context (plains, water, fortress, desert,
  lava, maps, ...) rolls its own small shift (at most 2 steps on the NES
  hue wheel) from a per-context allowed set, so water stays watery, lava
  stays warm, and skies never go magenta. Brightness is never changed, so
  visibility is preserved. Coverage extended to the W6/W7 overworld maps,
  the slot-table tail (lava/Bowser quartets), the 0x36E20 palette pool,
  and stragglers past slice 4 — 118 new curated positions plus 324
  rotate-only positions that previously stayed vanilla.

## [0.10.3] - 2026-07-07

### Fixed

- **Airship-lock patch corrupted 4-4's sub-area** — removed a dead always-on
  write (`A9 01 EA` at `0x1FABC`) that was intended to keep the airship from
  moving. The offset actually landed in the middle of level 4-4's sub-area
  layout data, so entering that sub-area black-screened. The write did nothing
  for airship behavior — the mobile airship is a live map-object the builder
  never spawns (the airship is placed as a static tile), so there is nothing to
  lock — and removing it fixes the crash with no behavior change.

## [0.10.2] - 2026-07-05

### Fixed

- **Hold-left airship entry** — holding Left while entering an airship no longer
  spawns Mario out over the pit and kills him (seen with autoscrollers disabled).
  Applies MaCobra52's "Hold left fix" as an always-on bugfix.

## [0.10.1] - 2026-07-05

### Fixed

- **Start↔Airship swap — death respawn** — in a swapped world, dying with lives
  remaining in a level on a different overworld page than the swapped start no
  longer strands Mario on a blank tile with the map drawn on the wrong screen.
  The engine's "skid back from afar" restores the camera from a secondary scroll
  backup the swap scaffolding never seeded, so it scrolled to page 0; it is now
  seeded (at both Map Init and the game-over finalize) so the skid scrolls to the
  real start page.

### Changed

- **Start↔Airship swap — start framing** — a swapped start on a non-zero screen
  is now centered half a screen back instead of pinned at the left edge of its
  page, so the surrounding map is visible and the camera no longer auto-pans on
  arrival. Page-0 / unswapped worlds are unaffected.

## [0.10.0] - 2026-07-01

### Added

- **Randomized Boom-Boom stomp counts** — each fortress's Boom-Boom now takes a
  random 1–5 stomps to defeat (per-fortress, distinct within each world) instead
  of the fixed 3. On by default; disable with `--keep-boomboom-stomps`. Fireball
  defeats are unaffected.
- **β9 Tornado** — when beta stages are included (`--include-beta-stages`), one of
  the β9 beta stage's three Fire Chomps is randomly turned into a Tornado (borrowing
  the World 2 quicksand Tornado's height).

## [0.9.5] - 2026-07-01

### Fixed

- **Randomized Koopalings — ring graphics** — the moved ring attack now loads
  its own sprite CHR page on whichever body carries it, so the ring no longer
  renders as garbled tiles. Also fixes the reverse case where the (no-longer-
  ring) Wendy identity drew a garbled wand blast.

## [0.9.4] - 2026-06-30

### Changed

- **Randomized Koopalings — ring attack** — with random Koopalings on, Wendy's
  ring attack (ring projectile + firing cadence + straight aim) now rides a
  random Koopaling identity's body instead of always Wendy. There's still
  exactly one ring boss; only which body carries it is randomized.

## [0.9.3] - 2026-06-30

### Changed

- **Randomized Koopalings — heavy physics** — with random Koopalings on, the
  heavy-physics effect (enhanced gravity, floor-shake, player paralysis) is now
  reassigned to two random Koopaling identities instead of always Roy and
  Ludwig, so a differently-shaped boss can carry the crushing feel.

## [0.9.2] - 2026-06-28

### Fixed

- **4-1 hazard placement** — the three Big Red Troopas each sit on a small
  platform Mario must land on to move forward; in Wild enemy mode they could be
  swapped to a hazard (Thwomp/Ptooie/nipper/lotus/hotfoot), forcing an
  unavoidable hit. Those spots are now hazard-protected.

## [0.9.1] - 2026-06-27

### Changed

- **Level spread across worlds** — levels are distributed by compressed capacity
  (`capacity^0.5`) instead of straight proportional, so the densest worlds (Ice,
  Desert) no longer hoard levels and the emptier ones (Giant, Pipe, Dark) fill
  out, without forcing every world to the same count. The leftover from rounding
  is now placed in random worlds for a little per-seed variety. The old
  World 6-specific level cap is gone — the level-spread scoring's density penalty
  handles clumping, and measured clumping is actually lower at the new spread.

### Fixed

- **Overworld connectivity** — pipe placement could occasionally strand a
  world's airship/Bowser behind an unreachable region (most often Giant Land),
  producing an unbeatable world. The island-connect step now refuses to spend a
  pipe on a dead-end that doesn't lead toward the target, and will lift the
  start-adjacent no-pipe restriction when that's the only way to keep the world
  completable. This also subsumes the old World 3 start↔airship-swap pipe
  special-case, which has been removed.

### Removed

- **Remove Rocks** is no longer an option — path-blocking rocks (W2 secret path,
  W3 boat dock, W4 pipe shortcut) are always cleared, since the overworld builder
  depends on those tiles being open for connectivity. (Adding extra
  hammer-breakable shortcut rocks remains a separate option.)

## [0.9.0] - 2026-06-25

The first cut: a baseline of notable changes since the project began. It
summarizes feature areas rather than every commit — see `git log` for the
full history.

### Added

- **Shuffle HammerBro Locations** (`--no-shuffle-hammer-bros` to disable; on by
  default, issue #20) — the wandering Hammer Bro encounters are spread across all
  worlds (random 1-3 per world, 15 total, with light anti-clustering) instead of
  their fixed vanilla spots, and each carries its reward item. The Dark World
  keeps at most one, and a couple of map-object slots stay free in every world so
  level-triggered white mushroom houses can still appear. A feature-dense world
  with no spare path tile may get fewer, with its share spilling elsewhere.
- **Random Fire Flower** (`--fire-flower off|on|wild`, issue #22) — an in-level
  Fire Flower still looks the same but grants a power state derived
  deterministically from a seed salt (the shuffled starting world), the current
  world, the level, and the flower's screen, instead of always Fire. `on`
  substitutes among Fire/Frog/Tanooki/Hammer; `wild` also allows the Small/Big
  downgrades. Same seed always gives the same suit for a given flower; the
  mapping rotates per seed when world-order shuffle is enabled.
- **Overworld builder pipeline** — the core randomization system. A
  four-phase pipeline (catalog → pickup → build → write) that re-lays each
  world: assigns levels to map slots via BFS-ordered placement, places
  fortresses with locks, distributes pipes, and tags hammer-bro slots while
  enforcing connectivity.
- **Start ↔ airship swap (SAS)** — per-world option that swaps the start tile
  with the airship, including engine scaffolding, death-respawn handling, and
  game-over finalize.
- **Troll-pipe level slots** — disguise level slots as pipe tiles (`0xBC`),
  one candidate per world W2–W8.
- **Hand-trap level slots** — visible grabbing-hand tiles (`0xE6`) with a 100%
  grab.
- **Cross-world shuffles** — Toad Houses and spade games shuffled across
  worlds; world progression order shuffle.
- **Segment composers** — `segment_writer` foundation plus the Bowser-castle
  and 5-F2 podoboo-gauntlet composers for safe, X-sorted enemy-segment edits.
- **Enemy randomization** — within-class enemy swapping, a Wild piranha pool
  (self-contained, with Rocky Wrench and directional fire jets), and an
  expanded hazard taxonomy.
- **Quality-of-life flags** — Faster Frog, Limit Bro Movement, MaCobra
  tail-attack patches, and lives/drawbridge tweaks.
- **More hammer rocks** (`--more-hammer-rocks off|on|maybe`) — adds
  hammer-breakable rock shortcuts by the W1 toad house and in W8. (Replaces the
  earlier W1-only "W1 hammer rock" flag.)
- **8s are Wild** (`--eights-are-wild off|on|maybe`) — opens up World 8 (Dark
  World) with a canoe on screen 0 and extra paths on screen 2. The W8 screen-3
  water/bridge approach is now always present, independent of this flag.
- **Tri-state (off/on/maybe) flags** — seed-hidden options that resolve via a
  dedicated RNG substream.
- **Cosmetic options** — palette randomization, "Oops all Anchors" anchor
  visuals, title-screen seed-hash icons with seeded menu music, randomized
  king rescue quotes, and bundled visual patches (Super Princess Peach,
  Super Toad, Dr. Mario Bros 3, and others).
- **Web app** — browser frontend with grouped options
  (Map/Enemies/Bosses/Items/Player/Cosmetic), Off/On pills, presets, and
  sprite-sheet icons.
- **Tooling** — `tools/rom_map.py` ROM map generator with diagnostic modes,
  plus `/level`, `/tile`, and other lookup helpers; ROM Rev 1 CRC
  fingerprint and upload-time validation.

### Changed

- Airship lock is now always on (the **Remove Anchor** / `--no-airship-lock`
  option is removed): anchors always become random power-ups and airships always
  stay put after a loss instead of moving. Flag-key version bumped to 20.
- Fortress FX visibility checks use Mario's position and the real per-world
  FX slot (derived from `FortressFX_W1_W8[...]`) rather than `$0745`
  directly.
- Bullet-bill class points at cannon IDs (`0xBC`/`0xBD`) with asymmetric Wild
  counts that never exceed vanilla.
- Pipes are forbidden adjacent to start/target tiles to eliminate
  trivial-bypass worlds.
- Option tooltips show contributor credits on their own line, linked to the
  contributor (MaCobra52 credited across the features he authored).

### Fixed

- Level-data walk no longer overruns the PRG bank into the desert metatile
  table.
- Canoe edges are scoped to their own world in the overworld walker, with a
  stateful required-progression analyzer.
- SAS game-over continue softlock when the start is on a non-zero overworld
  page; W3 fixed-pipe partner biased so the SAS start can reach the airship.
- Wild piranhas keep their hitbox/visibility correct when shuffled into other
  slots; piranhas are never replaced by upward-firing hazards.
- Numerous per-level enemy protections (4-F1 narrow hallway, 7-F2 boss room,
  7-5 walkways, 8-1 Boo, 8F Roto-Discs) so randomized hazards can't block
  required paths.

[Unreleased]: https://github.com/hamstringquestionable/smb3-rs/commits/main
