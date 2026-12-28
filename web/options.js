// Single source of truth for the options form. Drives:
//   - HTML rendering
//   - JSON serialization for the WASM API
//   - Flag-key apply (writing options back to the DOM)
//   - Settings persistence (localStorage)
//   - Live flag-key updates (universal change listener)
//   - Sub-option visibility (enabledWhen — a value, or a list meaning "any of";
//     a list of such objects means "any of these conditions")
//   - Pills that ride on another entry's group (pillOf)
//   - Mode-specific applicability (mode / forcedInMaze — see below)
//
// Adding a new option = one schema entry. The renderer, serializer,
// applier, and listener pick it up automatically. A load-time parity
// check against the Rust source-of-truth (default_options_json) flags
// drift in either direction via console.error.

import { NES_PALETTE } from "./chr.js";
import { W1_PAL0, W1_PAL1, W1_PAL2, W1_PAL3, HINT_TILES, MAZE_TILES, Q_BLOCK, TELEPAD, W8_MILITARY, WORLD_TILES, WANDS } from "./icons.js";

const ITEM_OPTIONS = [
	{ value: 0, label: "None" },
	{ value: 1, label: "Mushroom" },
	{ value: 2, label: "Fire Flower" },
	{ value: 3, label: "Super Leaf" },
	{ value: 4, label: "Frog Suit" },
	{ value: 5, label: "Tanooki Suit" },
	{ value: 6, label: "Hammer Suit" },
	{ value: 7, label: "Cloud" },
	{ value: 8, label: "P-Wing" },
	{ value: 9, label: "Starman" },
	{ value: 10, label: "Anchor" },
	{ value: 11, label: "Hammer" },
	{ value: 12, label: "Whistle" },
	{ value: 13, label: "Music Box" },
	{ value: 14, label: "Random" },
	{ value: 15, label: "Random - No Whistle" },
	{ value: 16, label: "Random - Suit Only" },
	{ value: 17, label: "Random - No Suits" },
];

// Starting-lives pill options — Mario power-up state names with the
// actual life count in brackets. Encodes to 2 bits in the flag key.
const STARTING_LIVES_OPTIONS = [
	{ value: 0,  label: "Small [0]" },
	{ value: 5,  label: "Super [5]" },
	{ value: 20, label: "Fire [20]" },
	{ value: 99, label: "Hammer [99]" },
];

const TRI = [
	{ value: "off", label: "Off" },
	{ value: "shuffle", label: "Shuffle" },
	{ value: "wild", label: "Wild" },
];

// Off / On / Maybe pill for player-hidden flags. "Maybe" lets the seed
// decide on/off at generation time — deterministic, but unreadable from the
// flag key so the player can't plan around it. Values match the Rust `Tri`
// enum's serde representation.
const ON_OFF_MAYBE = [
	{ value: "off", label: "Off" },
	{ value: "on", label: "On" },
	{ value: "maybe", label: "Maybe" },
];

// Wild Injections is a `toggles` pill: "Off" is exclusive and the chasers
// toggle independently, so the value is the list of lit ones (empty = off).
// Values match the Rust `WildChaser` enum.
const WILD_INJECTION_TOGGLES = [
	{ value: "off", label: "Off" },
	{ value: "sun", label: "Sun" },
	{ value: "lakitu", label: "Lakitu" },
	{ value: "bass", label: "Bass" },
];

// Off / Some / All pill for Limit Hazards. Values match the Rust `HazardLimit`
// enum's serde representation ("some" is the `Sparse` variant, renamed there
// only so it never reads as `Option::Some`).
const OFF_SOME_ALL = [
	{ value: "off", label: "Off" },
	{ value: "some", label: "Some" },
	{ value: "all", label: "All" },
];

const HINT_LEVELS = [
	{ value: "off", label: "Off" },
	{ value: "some", label: "Some" },
	{ value: "most", label: "Most" },
	{ value: "full", label: "Full" },
];

// Off / On / Wild pill (Piranha shuffle, Suit Blocks). Values match the
// Rust `PiranhaMode` and `SuitBlocks` enums' serde representation.
const OFF_ON_WILD = [
	{ value: "off", label: "Off" },
	{ value: "on", label: "On" },
	{ value: "wild", label: "Wild" },
];

// Special Suits pill. Values match the Rust `SpecialSuits` enum's serde
// representation. More suits join the list as they are made.
const SPECIAL_SUITS = [
	{ value: "off", label: "Off" },
	{ value: "shell", label: "Shell" },
];

// Damage System pill. Values match the Rust `DamageSystem` enum's serde
// representation.
const DAMAGE_SYSTEMS = [
	{ value: "standard", label: "Standard" },
	{ value: "japanese", label: "Japanese" },
	{ value: "one_hit_ko", label: "One-Hit KO" },
];

// Off / Double / Wild pill for Deja Vu. Values match the Rust `DejaVuMode`
// enum's serde representation.
const OFF_DOUBLE_WILD = [
	{ value: "off", label: "Off" },
	{ value: "double", label: "Double" },
	{ value: "wild", label: "Wild" },
];

// Categories rendered as <fieldset> sections, in order.
//
// **World Maze comes first because it is a mode, not a flag.** It decides what
// several of the sections below even mean — a row further down can be greyed,
// badged or replaced outright by it — and a switch that reaches that far has to
// be read before the options it governs, not found underneath them.
export const GROUPS = [
	{ id: "maze", label: "World Maze",
		note: "Maze settings. Turning the maze on forces some other settings; those are marked.",
		// Relative on purpose: the /beta/ deploy is a copy of this whole folder,
		// so the beta page links to the beta tracker and the root page to the
		// root one, with no build-time knowledge of which it is.
		link: { href: "maze-tracker.html", label: "Open the World Maze tracker →" } },
	// Map is the biggest section, so it reads in four runs under small
	// headings; each row names its run with `subgroup`, and rows draw in
	// schema order within it.
	{ id: "map", label: "Map",
		subgroups: [
			{ id: "layout", label: "World Layout" },
			{ id: "placement", label: "On the Map" },
			{ id: "levels", label: "Levels" },
			{ id: "conveniences", label: "Map Conveniences" },
		] },
	{ id: "enemies", label: "Enemies",
		// A small key instead of a `note`: three modes read better as rows.
		noteRows: [
			["Off", "Vanilla enemies."],
			["Shuffle", "Each enemy only swaps with others of its own class."],
			["Wild", "Every class set to Wild mixes into one shared pool."],
		] },
	// Classes whose Wild stays within their own family. Piranhas and cannons
	// are hidden until they pop up or fire, so in open ground they would hit
	// out of nowhere; Hammer Bro battle rooms are closed, so a wrong enemy
	// could leave the player stuck. See `build_wild_pool` in class_modes.rs.
	{ id: "enemies_protected", label: "Protected Pools",
		note: "These never join the shared Wild pool. Wild here only mixes within the same family." },
	{ id: "bosses", label: "Bosses" },
	{ id: "items", label: "Items & Pickups" },
	{ id: "player", label: "Player" },
	{ id: "cosmetic", label: "Cosmetic", note: "Cosmetic — does not affect the seed or flag key." },
];

// Reused icon sets — referenced from multiple SCHEMA entries.
// All seven Koopalings; bound to every boss option that doesn't have a more
// specific icon, randomized per-entry per-page-load for visual variety.
// CHR icons: tiles are absolute CHR ROM tile indices, listed row-major and
// `cols` wide; palette is four NES color indices, entry 0 always transparent.
// Decoded from the player's own ROM at render time — pick them with
// web/chr-picker.html rather than by hand.
// Map inventory items, all on CHR page $05. The suits and the mushroom are
// stored as a left half only and drawn mirrored, hence `flipRight`.
const FROG_SUIT = { tiles: [320, 320, 321, 321], cols: 2, palette: [0x0F, 0x16, 0x0A, 0x0E], flipRight: true };
const TANOOKI_SUIT = { tiles: [322, 322, 323, 323], cols: 2, palette: [0x0F, 0x36, 0x08, 0x0E], flipRight: true };
const MUSHROOM = { tiles: [324, 324, 325, 325], cols: 2, palette: [0x0F, 0x36, 0x16, 0x0E], flipRight: true };
const FIRE_FLOWER = { tiles: [326, 326, 327, 327], cols: 2, palette: [0x0F, 0x30, 0x0B, 0x1D], flipRight: true };
const HAMMER_SUIT = { tiles: [330, 330, 331, 331], cols: 2, palette: [0x0F, 0x30, 0x38, 0x1D], flipRight: true };
const PWING = { tiles: [336, 338, 337, 339], cols: 2, palette: [0x00, 0x30, 0x28, 0x1D] };
const HAMMER = { tiles: [344, 346, 345, 347], cols: 2, palette: [0x00, 0x30, 0x08, 0x1D] };
const WHISTLE = { tiles: [352, 354, 353, 355], cols: 2, palette: [0x00, 0x30, 0x28, 0x1D] };
const CHEST = { tiles: [362, 364, 363, 365], cols: 2, palette: [0x0F, 0x1D, 0x18, 0x08] };

// Other pages — see "Enemy Sprite CHR Bank Switching" in the ROM reference for
// which page holds which object's art.
// $0B holds most of the ground/shell roster.
const SPINY = { tiles: [704, 706, 705, 707], cols: 2, palette: [0x0F, 0x1D, 0x20, 0x06] };
const BUZZY_BEETLE = { tiles: [720, 722, 721, 723], cols: 2, palette: [0x0F, 0x1D, 0x20, 0x27] };
const KURIBO_SHOE = { tiles: [744, 746, 745, 747], cols: 2, palette: [0x0F, 0x1D, 0x20, 0x09] };
const BOB_OMB = { tiles: [756, 758, 757, 759], cols: 2, palette: [0x0F, 0x1D, 0x20, 0x27] };

// Which option an enemy belongs to comes from the class tables in
// src/randomize/enemies/tables.rs, not from intuition — Dry Bones is in
// GHOST_ENEMIES, alongside Boo and Hot Foot.
const DRY_BONES = { // $13, 16x32 stacked from two picks
	tiles: [
		1216, 1218,
		1217, 1219,
		1220, 1222,
		1221, 1223,
	],
	cols: 2,
	palette: [0x0F, 0x1D, 0x10, 0x20],
};
// $12, two rotation frames. In game the disc flashes through colors, so each
// page load also picks one: vanilla light blue, then red, green, orange, pink.
const ROTODISCS = [0x21, 0x16, 0x2A, 0x27, 0x24].flatMap((c) => [
	{ tiles: [1176, 1178, 1177, 1179], cols: 2, palette: [0x0F, 0x18, c, 0x20] },
	{ tiles: [1180, 1182, 1181, 1183], cols: 2, palette: [0x0F, 0x18, c, 0x20] },
]);
const START_TILE = { tiles: [1488, 1490, 1489, 1491], cols: 2, palette: [0x0F, 0x38, 0x20, 0x04] }; // $17
// Toad House 0x50 / 0xE0: same art ($90-$93), different palette page.
const TOAD_HOUSES = [
	{ tiles: [1424, 1426, 1425, 1427], cols: 2, clear: 3, palette: W1_PAL1 }, // 0x50
	{ tiles: [1424, 1426, 1425, 1427], cols: 2, clear: 3, palette: W1_PAL3 }, // 0xE0
];
// Hand trap 0xE6 ($26-$29), in World 8's palette 3 — the only world vanilla
// places it in. The hand itself is a sprite.
const HAND_TRAP = { tiles: [1318, 1320, 1319, 1321], cols: 2, clear: 3, palette: [0x0F, 0x35, 0x25, 0x17] };
// Pipe 0xBC ($E0 $EF / $E2 $FA). Its ground is already color 0.
const PIPE_TILE = { tiles: [1504, 1519, 1506, 1530], cols: 2, palette: W1_PAL2 };
// Dancing flower 0xBD ($2A-$2D): a power-up key level. Ground is color 3.
const DANCING_FLOWER = { tiles: [1322, 1324, 1323, 1325], cols: 2, clear: 3, palette: W1_PAL2 };
// Rock 0x51 ($0C-$0F).
const ROCK_TILE = { tiles: [1292, 1294, 1293, 1295], cols: 2, clear: 3, palette: W1_PAL1 };
// Completed-level panels: M ($88-$8B) and L ($DC-$DF). Ground is color 0.
const PLAYER_PANELS = [
	{ tiles: [1416, 1418, 1417, 1419], cols: 2, palette: W1_PAL0 }, // 0x00
	{ tiles: [1500, 1502, 1501, 1503], cols: 2, palette: W1_PAL0 }, // 0x01
	{ tiles: [1416, 1418, 1417, 1419], cols: 2, palette: W1_PAL1 }, // 0x40
	{ tiles: [1500, 1502, 1501, 1503], cols: 2, palette: W1_PAL1 }, // 0x41
	{ tiles: [1416, 1418, 1417, 1419], cols: 2, palette: W1_PAL3 }, // 0xC0
	{ tiles: [1500, 1502, 1501, 1503], cols: 2, palette: W1_PAL3 }, // 0xC1
];
// World-map object sprites (MapObject_Pat1/Pat2 in PRG011; pages $20-$23) in
// the map's object palettes. The W7 plant is one half drawn mirrored.
const MAP_HAMMER_BRO = { tiles: [2244, 2246, 2245, 2247], cols: 2, palette: [0x0F, 0x17, 0x27, 0x0F] };
const MAP_PIRANHA = { tiles: [2272, 2272, 2273, 2273], cols: 2, palette: [0x0F, 0x17, 0x36, 0x0F], flipRight: true };
const MAP_AIRSHIP = { tiles: [2248, 2250, 2249, 2251], cols: 2, palette: [0x0F, 0x17, 0x36, 0x0F] };
// In-level sprite palettes, as the level's sprite set loads them (PalSet_* in
// PRG027, "SPR Pal 0"). An object's OA1_PAL picks one of the four; which set
// depends on the level type, so each enemy uses the set of where it lives.
const PLAINS_SPR1 = [0x0F, 0x0F, 0x30, 0x16];
const PLAINS_SPR2 = [0x0F, 0x0F, 0x30, 0x2A];
const PLAINS_SPR3 = [0x0F, 0x0F, 0x36, 0x27];
const FORT_SPR1 = [0x0F, 0x06, 0x30, 0x16];
const FORT_SPR2 = [0x0F, 0x0F, 0x30, 0x2C];
const WATER_SPR1 = [0x0F, 0x0F, 0x30, 0x16];
const WATER_SPR2 = [0x0F, 0x0F, 0x30, 0x2A];
const WATER_SPR3 = [0x0F, 0x0F, 0x30, 0x27];

// The enemy classes (src/randomize/enemies/tables.rs), one icon per distinct
// look. Tiles are each object's first frame from its ObjectGroupNN_PatternSets
// entry, on the page its PatTableSel loads. Patooie and the green cheep draw
// from slot +5 without setting it; the $4F there is the piranha page they share.
// Giant enemies draw through GiantEnemy_Draw and aren't included.
const SPIKE = { tiles: [640, 642, 641, 643], cols: 2, palette: PLAINS_SPR2 }; // $29
const PATOOIE = { tiles: [5092, { t: 5092, flip: true }, 5093, { t: 5093, flip: true }, 5088, { t: 5088, flip: true }, 5089, { t: 5089, flip: true }], cols: 2, palette: PLAINS_SPR2 }; // $2A
const NIPPER = { tiles: [672, 674, 673, 675], cols: 2, palette: PLAINS_SPR2 }; // $33
// Head (pal 3) over its cloud (pal 1), both mirrored: `ObjNorm_Lakitu` draws
// the cloud with GroundTroop_DrawMirrored, then sets $9D / attrs $03, $43 on top.
const LAKITU = { tiles: [732, { t: 732, flip: true }, 733, { t: 733, flip: true },
	{ t: 734, palette: PLAINS_SPR1 }, { t: 734, flip: true, palette: PLAINS_SPR1 },
	{ t: 735, palette: PLAINS_SPR1 }, { t: 735, flip: true, palette: PLAINS_SPR1 }], cols: 2, palette: PLAINS_SPR3 }; // $83
const BUSTER_BEETLE = { tiles: [688, 690, 689, 691], cols: 2, palette: PLAINS_SPR3 }; // $40
const CHAIN_CHOMP = { tiles: [656, 658, 657, 659], cols: 2, palette: PLAINS_SPR1 }; // $4F
const FIRE_CHOMP = { tiles: [920, 922, 921, 923], cols: 2, palette: PLAINS_SPR1 }; // $58
const FIRE_SNAKE = { tiles: [928, 930, 929, 931], cols: 2, palette: PLAINS_SPR1 }; // $59
const PILEDRIVER = { tiles: [308, { t: 308, flip: true }, 309, { t: 309, flip: true }], cols: 2, palette: PLAINS_SPR3 }; // $6B
const GOOMBA = { tiles: [5080, { t: 5080, flip: true }, 5081, { t: 5081, flip: true }], cols: 2, palette: PLAINS_SPR3 }; // $72
// Poison Mushroom (poison_mushroom.rs): the 1-Up's own sprite, $51 mirrored on
// page $04, in its palette 2, drawn upside down by SPR_VFLIP.
const POISON_MUSHROOM = { tiles: [272, { t: 272, flip: true }, 273, { t: 273, flip: true }], cols: 2, palette: PLAINS_SPR2, flipY: true };
// Troopas and Paragoombas are composites (Troopa_Draw / ParaGoomba_Draw in
// PRG004), not one pattern-set frame: head tip $C1 over the lower head $CB and
// shell $C5, feet $C7 $C9 below. Head and feet are always palette 3; the shell
// is the object's own. A paratroopa's wing $CD (palette 1) sits 8px above the
// shell row, in front of it. A Paragoomba's wings are $CD in palette 2, the
// left one mirrored, 10px above the body (the game also spreads them 2px out).
const troopa = (shell, winged) => {
	const skin = (t) => ({ t, palette: PLAINS_SPR3 });
	return {
		tiles: [skin(5056), null, skin(5057), null, skin(5066), 5060, skin(5067), 5061, skin(5062), skin(5064), skin(5063), skin(5065)],
		cols: 2,
		palette: shell,
		over: winged ? [{ t: 5068, x: 8, y: 8, palette: PLAINS_SPR1 }, { t: 5069, x: 8, y: 16, palette: PLAINS_SPR1 }] : [],
	};
};
const GREEN_TROOPA = troopa(PLAINS_SPR2, false); // $6C
const RED_TROOPA = troopa(PLAINS_SPR1, false); // $6D
const GREEN_PARATROOPA = troopa(PLAINS_SPR2, true); // $6E
const RED_PARATROOPA = troopa(PLAINS_SPR1, true); // $6F
const PARAGOOMBA = { // $73
	tiles: [null, null, null, null, 5080, { t: 5080, flip: true }, 5081, { t: 5081, flip: true }],
	cols: 2,
	palette: PLAINS_SPR1,
	over: [
		{ t: 5068, x: 0, y: 6, flip: true, palette: PLAINS_SPR2 }, { t: 5069, x: 0, y: 14, flip: true, palette: PLAINS_SPR2 },
		{ t: 5068, x: 8, y: 6, palette: PLAINS_SPR2 }, { t: 5069, x: 8, y: 14, palette: PLAINS_SPR2 },
	],
};
const GREEN_PIRANHA = { tiles: [5088, { t: 5088, flip: true }, 5089, { t: 5089, flip: true }, 5090, { t: 5090, flip: true }, 5091, { t: 5091, flip: true }], cols: 2, palette: PLAINS_SPR2 }; // $A0
const RED_PIRANHA = { tiles: [5088, { t: 5088, flip: true }, 5089, { t: 5089, flip: true }, 5090, { t: 5090, flip: true }, 5091, { t: 5091, flip: true }], cols: 2, palette: PLAINS_SPR1 }; // $A2
const GREEN_FIRE_PIRANHA = { tiles: [5104, 5106, 5105, 5107, 5090, { t: 5090, flip: true }, 5091, { t: 5091, flip: true }], cols: 2, palette: PLAINS_SPR2 }; // $A4
const VENUS_FIRE_TRAP = { tiles: [5104, 5106, 5105, 5107, 5090, { t: 5090, flip: true }, 5091, { t: 5091, flip: true }], cols: 2, palette: PLAINS_SPR1 }; // $A6
const BOO = { tiles: [1172, 1174, 1173, 1175], cols: 2, palette: FORT_SPR1 }; // $2F
const HOT_FOOT = { tiles: [1156, 1158, 1157, 1159], cols: 2, palette: FORT_SPR1 }; // $45
// 24x32: Thwomp_Draw adds the right column as the left one mirrored ($B1/$BB).
const THWOMP = { tiles: [1200, 1202, { t: 1200, flip: true }, 1201, 1203, { t: 1201, flip: true }, 1210, 1212, { t: 1210, flip: true }, 1211, 1213, { t: 1211, flip: true }], cols: 3, palette: FORT_SPR2 }; // $8A
const GREEN_CHEEP = { tiles: [5094, 5096, 5095, 5097], cols: 2, palette: WATER_SPR2 }; // $77
const RED_CHEEP = { tiles: [5094, 5096, 5095, 5097], cols: 2, palette: WATER_SPR1 }; // $76
const ORANGE_CHEEP = { tiles: [5094, 5096, 5095, 5097], cols: 2, palette: WATER_SPR3 }; // $88
const LAVA_LOTUS = { tiles: [1728, 1732, 1729, 1733, 1730, 1734, 1731, 1735], cols: 2, palette: WATER_SPR2 }; // $67
// The Bros' projectiles, all in level sprite palette 1 (every special object
// ORs in SPR_PAL1). Boomerang and hammer are Boomerang_Patterns and
// Hammer_Patterns in PRG007, on the Bros' page $4E; each shape is also shown
// mirrored, the way the game flips it for direction of travel. The fireball is
// one 8x16 sprite from page $04, the level's fixed slot +3.
// A 16x16 sprite from two 8x16 halves, and its mirror image.
const spr16 = (l, r) => [
	{ tiles: [l, r, l + 1, r + 1], cols: 2, palette: PLAINS_SPR1 },
	{ tiles: [{ t: r, flip: true }, { t: l, flip: true }, { t: r + 1, flip: true }, { t: l + 1, flip: true }], cols: 2, palette: PLAINS_SPR1 },
];
const BOOMERANGS = [...spr16(5000, 5002), ...spr16(5004, 5006)];
const HAMMERS = [...spr16(5024, 5026), ...spr16(5038, 5048)];
const FIREBALLS = [
	{ tiles: [292, 293], cols: 1, palette: PLAINS_SPR1 },
	{ tiles: [294, 295], cols: 1, palette: PLAINS_SPR1 },
];
const KOOPALING_RING = { tiles: [4762, 4762, 4763, 4763], cols: 2, palette: [0x0F, 0x1E, 0x20, 0x25], flipRight: true }; // $4A
const Q_ORB = { tiles: [4988, 4990, 4989, 4991], cols: 2, palette: [0x0F, 0x1D, 0x38, 0x20] }; // $4D, Boom-Boom's Q ball

// $3B. Bowser's own draw routine assembles him tile by tile, so no rectangle in
// CHR is "Bowser" — this is two picks joined. His top half is stored as a left
// half and mirrored; his bottom half is stored whole. That mix is why the tiles
// carry per-tile `flip` rather than the spec-wide `flipRight`.
const BOWSER = {
	tiles: [
		3780, 3782, { t: 3782, flip: true }, { t: 3780, flip: true },
		3781, 3783, { t: 3783, flip: true }, { t: 3781, flip: true },
		3802, 3804, 3806, 3808,
		3803, 3805, 3807, 3809,
	],
	cols: 4,
	palette: [0x0F, 0x1D, 0x28, 0x09],
};
const CANNON = { tiles: [6436, 6438, 6437, 6439], cols: 2, palette: [0x0F, 0x1D, 0x10, 0x20] }; // $64

// $4C. 32x32, and like Boss Bass its halves aren't adjacent in CHR, so they're
// picked separately and stacked into one grid.
const BIG_Q = {
	tiles: [
		4864, 4866, 4868, 4870,
		4865, 4867, 4869, 4871,
		4872, 4874, 4876, 4878,
		4873, 4875, 4877, 4879,
	],
	cols: 4,
	palette: [0x0F, 0x1D, 0x28, 0x20],
};
// The note block, level tile $2E: BG patterns $B8-$BB in the first frame of
// the animated bank ($60, like Q_BLOCK), Plains BG palette 0.
const NOTE_BLOCK = { tiles: [6200, 6202, 6201, 6203], cols: 2, palette: [0x0F, 0x0F, 0x30, 0x3C] };
const SPADE = { tiles: [1448, 1448, 1449, 1449], cols: 2, palette: [0x0F, 0x20, 0x20, 0x1D], flipRight: true }; // $16
const N_CARD = { tiles: [2064, 2064, 2065, 2065], cols: 2, palette: [0x0F, 0x20, 0x20, 0x1D], flipRight: true }; // $20

// The "WORLD n" digits 1-8 as the arrival banner draws them: map BG tiles
// $F1-$F8, CHR page $16 (1408 + $71..$78). Colour 3 is the card behind the
// digit, cleared so the numeral stands alone; colour 1 is its outline.
const WORLD_DIGITS = [1, 2, 3, 4, 5, 6, 7, 8].map((n) => ({
	tiles: [1520 + n], cols: 1, clear: 3, palette: [0x0F, 0x0F, 0x30, 0x0F],
}));

// Water enemies, page $1A. Boss Bass is 24x32 — his two halves aren't adjacent
// in CHR, so they're picked separately and stacked here into one grid.
const BLOOPER = { tiles: [1712, 1712, 1713, 1713], cols: 2, palette: [0x0F, 0x1E, 0x37, 0x03], flipRight: true };
const MINI_CHEEP = { tiles: [1682, 1684, 1683, 1685], cols: 2, palette: [0x0F, 0x1E, 0x37, 0x16] };
const BOSS_BASS = {
	tiles: [
		1664, 1666, 1668,
		1665, 1667, 1669,
		1670, 1672, 1674,
		1671, 1673, 1675,
	],
	cols: 3,
	palette: [0x0F, 0x1E, 0x37, 0x16],
};

// Random pick on each page load — flavor for "what will you get?". Still short
// the super leaf and the starman.
const POWERUPS = [MUSHROOM, FIRE_FLOWER, FROG_SUIT, TANOOKI_SUIT, HAMMER_SUIT, PWING];

// Schema. Field names match the Rust Options struct; the load-time parity
// check guarantees they stay aligned. inFlagKey decides whether applying a
// shared key or a preset writes this field, and is checked at load against the
// list of fields Rust actually encodes (`flag_key_fields_json`) — the Rust
// encoder remains the authority, this just can't drift from it unnoticed.
//
// Within each group, entries render in SCHEMA order, so keep each group's
// entries contiguous and ordered for display.
export const SCHEMA = [
	// --- ROM section (rendered into a separate host above the fieldsets) ---
	{ id: "skip_rom_validation", type: "bool", default: false,
		label: "Skip ROM validation (advanced)",
		tip: "Allow modded or translated ROMs by skipping integrity checks. Disables the seed verification icons on the title screen.",
		group: "rom-extras", host: "rom-extras", inFlagKey: false },

	// --- Map ---
	{ id: "generated_overworld", type: "bool", default: false,
		label: "Generated Overworld", flavor: "Shapes.",
		tip: "Draw every world's map from scratch: new paths, islands and scenery each seed, in each world's own style. Turns on Wandering Hammer Bros and Shuffle Spade Games, and turns off 8s are Wild and More Hammer Rocks. With Toad House shuffle off, each world keeps its own Toad Houses.",
		icon: WORLD_TILES,
		group: "map", subgroup: "layout", inFlagKey: true },
	{ id: "world_order", type: "bool", default: false,
		label: "World Order",
		tip: "Shuffle the order you progress through Worlds 1-8",
		icon: WORLD_TILES,
		group: "map", subgroup: "layout", inFlagKey: true,
		// The maze reads this table as its airship spine, so it cannot run
		// without it — see `pipeline::randomize_inner`.
		forcedInMaze: true },
	// Standard-only: the maze uses all eight worlds, so it pins this to 7 (see
	// `pipeline::stages::world_order_and_shuffles`) and the row greys out under the mode.
	{ id: "world_count", type: "tri", numeric: true,
		options: [0,1,2,3,4,5,6,7].map(n => ({ value: n, label: String(n) })),
		default: 7,
		label: "World Count",
		tip: "Number of worlds before Dark Land (fewer = shorter game). 0 starts you in Dark Land — it becomes the whole game, and there is no airship before Bowser's castle.",
		icon: WORLD_TILES,
		group: "map", subgroup: "layout", inFlagKey: true,
		mode: "standard",
		enabledWhen: { world_order: true } },
	{ id: "swap_start_airship", type: "bool", default: false,
		label: "Swap Start / Airship", flavor: "Beat the map backwards.",
		tip: "Each of Worlds 1-7 has a 50% chance to be played in reverse — Mario spawns where the airship usually lands. On a Generated Overworld, Mario may start by the airship's usual spot, and the castle goes wherever the new map puts it.",
		icon: START_TILE,
		group: "map", subgroup: "layout", inFlagKey: true },
	{ id: "eights_are_wild", type: "tri", options: ON_OFF_MAYBE, default: "off",
		label: "8s are Wild",
		tip: "Open up World 8 with a canoe and extra paths. Maybe: the seed secretly decides on or off, so you won't know until you play.",
		icon: W8_MILITARY,
		group: "map", subgroup: "layout", inFlagKey: true,
		// It edits W8's first screen, which a generated W8 draws afresh.
		forcedByGenerated: "off" },
	{ id: "more_hammer_rocks", type: "tri", options: ON_OFF_MAYBE, default: "off",
		label: "More Hammer Rocks",
		tip: "Add hammer-breakable rocks as shortcuts: one by the W1 toad house and one in W8. Maybe: the seed secretly decides on or off, so you won't know until you play.",
		icon: ROCK_TILE,
		group: "map", subgroup: "layout", inFlagKey: true,
		// Its rocks are cells of the vanilla W1 and W8 maps, which are not drawn.
		forcedByGenerated: "off" },
	{ id: "shuffle_hammer_bros", type: "bool", default: true,
		label: "Wandering Hammer Bros",
		tip: "Spread the wandering Hammer Bros across all worlds (random spots, 1-3 per world) instead of their fixed vanilla locations.",
		icon: MAP_HAMMER_BRO,
		group: "map", subgroup: "placement", inFlagKey: true,
		// A generated map has no bro spots of its own: the builder places them.
		forcedByGenerated: true },
	{ id: "piranha_shuffle", type: "tri", options: OFF_ON_WILD, default: "off",
		label: "Piranha Shuffle",
		tip: "Off: the two piranha plants stay in World 7, guarding their own levels. On: the plant levels join the level shuffle and their plants travel with them, guarding wherever they land. Wild: the plants scatter instead — one lands on a random level in each world, and stepping on a plant starts the level under it.",
		icon: MAP_PIRANHA,
		group: "map", subgroup: "placement", inFlagKey: true },
	{ id: "shuffle_spade_games", type: "bool", default: true,
		label: "Shuffle Spade Games",
		tip: "Move spade (card-matching) games to random spots on the map",
		icon: SPADE,
		group: "map", subgroup: "placement", inFlagKey: true,
		// A generated map deals the spades to random spots either way.
		forcedByGenerated: true },
	{ id: "shuffle_toad_houses", type: "bool", default: true,
		label: "Shuffle Toad Houses",
		tip: "Move Toad Houses to random spots across all worlds. Items inside are still randomized.",
		icon: TOAD_HOUSES,
		group: "map", subgroup: "placement", inFlagKey: true },
	{ id: "shuffle_airships", type: "bool", default: true,
		label: "Shuffle Airships",
		tip: "Shuffle airship levels across worlds 1-7",
		icon: MAP_AIRSHIP,
		group: "map", subgroup: "placement", inFlagKey: true },
	{ id: "troll_pipes", type: "tri", options: ON_OFF_MAYBE, default: "on",
		label: "Troll Pipes", flavor: "Looks like a pipe…",
		tip: "Disguise up to one level per world (W2-W8) as a pipe. You can walk past freely, but pressing A loads the hidden level. Maybe: the seed secretly decides on or off, so you won't know until you play.",
		icon: PIPE_TILE,
		group: "map", subgroup: "placement", inFlagKey: true },
	{ id: "hands_levels", type: "bool", default: true,
		label: "Hand-Trap Levels", flavor: "It's a trap!",
		tip: "Add visible hand-trap tiles. Walking onto one always grabs you and pulls you into a level.",
		icon: HAND_TRAP,
		group: "map", subgroup: "placement", inFlagKey: true },
	{ id: "include_beta_stages", type: "bool", default: false,
		label: "Include Beta Stages",
		tip: "Adds 9 stages previously not included in the vanilla game.",
		group: "map", subgroup: "levels", inFlagKey: true },
	{ id: "friendlier_levels", type: "bool", default: false,
		label: "Friendlier Levels",
		tip: "Keeps the roughest levels out of the shuffle — 2-3, 5-3, 6-6, 7-5, 7-8 and 8-1. Their slots go to beta stages if you have those on, otherwise to a second visit to a level already in the seed. Two fortresses go the same way, 7F2 and 8F1: they are not on the map at all, and their tiles go to a second visit to another fortress in the seed, which you may or may not have beaten yet.",
		group: "map", subgroup: "levels", inFlagKey: true },
	{ id: "deja_vu", type: "tri", options: OFF_DOUBLE_WILD, default: "off",
		label: "Deja Vu", flavor: "Haven't we been here?",
		tip: "Let the same level show up on more than one tile. Double: every level gets a second copy in the deck, so some show up twice and others sit the seed out. Wild: no limit — a level can turn up over and over, or never. Levels that hand you an item still appear exactly once.",
		icon: BOOMERANGS,
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		group: "map", subgroup: "levels", inFlagKey: true },
	{ id: "deja_vu_forts", type: "bool", default: false, pillOf: "deja_vu",
		label: "Forts",
		summaryLabel: "Deja Vu (forts)",
		tip: "Deja Vu counts fortresses too, in whichever mode you picked — a fortress can turn up on two tiles, or not at all. 1F always turns up exactly once: it is holding the warp whistle.",
		group: "map", subgroup: "levels", inFlagKey: true,
		enabledWhen: { deja_vu: ["double", "wild"] } },
	{ id: "antechamber_shuffle", type: "tri", options: ON_OFF_MAYBE, default: "off",
		label: "Lobby Shuffle", flavor: "Wrong door…",
		tip: "Ten levels start with a pipe that leads into the level itself. Shuffle which of those levels each entrance drops you into — you finish through whichever level you land in. Maybe: the seed secretly decides on or off, so you won't know until you play.",
		group: "map", subgroup: "levels", inFlagKey: true },
	{ id: "remove_n_cards", type: "bool", default: true,
		label: "Remove N-Cards",
		tip: "Remove the N-card (N-Spade) bonus games from the overworld map",
		icon: N_CARD,
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		group: "map", subgroup: "conveniences", inFlagKey: true },
	{ id: "infinite_mushroom_houses", type: "bool", default: false,
		label: "Infinite Mushroom Houses",
		tip: "Toad / Mushroom Houses don't disappear after entering — visit them any number of times.",
		icon: TOAD_HOUSES,
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		group: "map", subgroup: "conveniences", inFlagKey: true },
	{ id: "fast_mushroom_house", type: "bool", default: false,
		label: "Fast Mushroom House",
		tip: "Skip the entry animation and shorten the exit when using a Toad / Mushroom House.",
		icon: TOAD_HOUSES,
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		group: "map", subgroup: "conveniences", inFlagKey: true },
	{ id: "limit_bro_movement", type: "bool", default: false,
		label: "Limit Bro Movement",
		tip: "Gate Hammer Bro overworld Movements to increase race equality.",
		icon: MAP_HAMMER_BRO,
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		group: "map", subgroup: "conveniences", inFlagKey: true },

	// --- World Maze ---
	// The mode switch first; everything under it is inert without it, which is
	// what the group note says.
	{ id: "world_maze", type: "bool", default: false,
		label: "World Maze",
		tip: "The eight maps become one big maze. Warp pads link them, a fortress can open a lock in another world, and your progress in a world is still there when you come back. Turns World Order on, and uses all eight worlds.",
		icon: MAZE_TILES,
		group: "maze", inFlagKey: true },
	{ id: "maze_lite", type: "bool", default: false,
		label: "Maze Size", pills: ["Full", "Lite"],
		tip: "Full: warp pads and locks can join any two worlds. Lite: the worlds come in small groups, mostly pairs, and World 8 stands alone. Pads and locks stay inside a group, and a group's last airship is the only way on. A World 8 fortress or two may turn up early in another world.",
		icon: MAZE_TILES,
		group: "maze", inFlagKey: true,
		mode: "maze" },
	// 8 is Wandom (`MAZE_WANDS_WANDOM` in options.rs): the seed rolls 2-6 and
	// hides it. Its pill reads "?" because that is what the map shows.
	{ id: "maze_wands", type: "tri", numeric: true,
		options: [0,1,2,3,4,5,6,7].map(n => ({ value: n, label: String(n) }))
			.concat([{ value: 8, label: "?" }]),
		default: 3,
		label: "Wands To Enter", flavorWhen: { value: 8, text: "Wandom" },
		noteWhen: { option: "maze_lite", value: true, text: "Lite: 0-3 play the same" },
		tip: "Wands needed before Bowser's castle will open. Fewer is a shorter game; 0 lets you walk straight in if you find a way there. ? picks a secret number, from 2 to 6 unless you change it: with ? lit, click a number to set the lowest it can be, then another to set the highest. Picking the same number twice makes it a fixed count instead. Beat the obelisk level, somewhere early in the maze, to find out what it is.",
		icon: WANDS,
		group: "maze", inFlagKey: true,
		mode: "maze" },
	// Wandom's range. No row of their own: each is a hidden input on Wands To
	// Enter, which `wireRange` drives while its "?" (`activeWhen`) is lit, and
	// both are inert otherwise.
	{ id: "maze_wands_min", type: "range", rangeOf: "maze_wands", activeWhen: 8, default: 2,
		label: "Wandom Fewest Wands",
		group: "maze", inFlagKey: true,
		mode: "maze" },
	{ id: "maze_wands_max", type: "range", rangeOf: "maze_wands", activeWhen: 8, default: 6,
		label: "Wandom Most Wands",
		group: "maze", inFlagKey: true,
		mode: "maze" },
	{ id: "hints", type: "tri", options: HINT_LEVELS, default: "some",
		label: "Hints",
		tip: "What the map gives away about which fortress opens which lock. On Some the colour is the mark: tan means a fortress and its lock are together in one world, the odd colour on either one means the two are apart, and the beta fortress opens a lock or bridge in World 8. The odd-colour ones also wear a small round nub in the corner, so you don't need to tell the colours apart. Full uses the same colours and fortresses, and an away lock shows the number of the world its fortress is in where the nub would be. Most is Full except in World 8, where locks stay as on Some. On Off the designs are picked at random and say nothing. Hints never change the map, so the same seed has the same locks and fortresses whichever you pick.",
		icon: HINT_TILES,
		group: "maze", inFlagKey: true,
		mode: "maze" },
	{ id: "item_gates", type: "bool", default: false,
		label: "Anchor Gate",
		tip: "The water is locked until you find an Anchor, and a seed always puts one somewhere you can reach without a boat. Canoes sit one tile offshore, and the only way to call one over is to use an Anchor while standing on a dock. The Anchor is never used up, so one opens every boat in every world, and Toad Houses can hand you one. Off, a boat waits at its dock and any dock summons it for free.",
		group: "maze", inFlagKey: true,
		mode: "maze" },
	{ id: "powerup_gates", type: "bool", default: false,
		label: "Power-up Gates",
		tip: "Each power-up stays locked until you beat its key level, marked by a dancing flower. Until then its blocks give a coin or a 1-up instead. Toad Houses, chests and Hammer Bros still hand them out.",
		icon: DANCING_FLOWER,
		group: "maze", inFlagKey: true,
		mode: "maze" },
	{ id: "uncapped_pad_jumps", type: "bool", default: false,
		label: "Telepad Reach", pills: ["Standard", "Uncapped"],
		tip: "Standard telepads only warp you so far through the game. Uncapped telepads have no limit, which can make for shorter runs that skip more of the game.",
		icon: TELEPAD,
		group: "maze", inFlagKey: true,
		mode: "maze" },
	{ id: "hidden_worlds", type: "bool", default: false,
		label: "Hidden World Numbers",
		tip: "Every world number shows × instead, on the map, in levels, and on the card when you arrive, until you beat the obelisk level that reveals them.",
		icon: WORLD_DIGITS,
		group: "maze", inFlagKey: true,
		mode: "maze" },

	// --- Enemies ---
	{ id: "ground", type: "tri", options: TRI, default: "shuffle",
		label: "Ground",
		tip: "Ground-walking enemies (Goomba, Spiny, Spike, etc.)",
		icon: [GOOMBA, SPINY, BOB_OMB, KURIBO_SHOE, SPIKE, PATOOIE, NIPPER, BUSTER_BEETLE, CHAIN_CHOMP, FIRE_CHOMP, FIRE_SNAKE, PILEDRIVER],
		group: "enemies", inFlagKey: true },
	{ id: "shell", type: "tri", options: TRI, default: "shuffle",
		label: "Shell",
		tip: "Shelled enemies (Koopa, Buzzy Beetle, etc.)",
		icon: [GREEN_TROOPA, RED_TROOPA, BUZZY_BEETLE],
		group: "enemies", inFlagKey: true },
	{ id: "flying", type: "tri", options: TRI, default: "shuffle",
		label: "Flying",
		tip: "Flying/hopping enemies (Paratroopa, Paragoomba, etc.)",
		icon: [GREEN_PARATROOPA, RED_PARATROOPA, PARAGOOMBA],
		group: "enemies", inFlagKey: true },
	{ id: "piranhas", type: "tri", options: TRI, default: "shuffle",
		label: "Piranhas",
		tip: "Piranha plant variants. Wild also mixes in Rocky Wrench and fire jets. Kept out of the shared Wild pool, since a plant out in the open would pop up out of nowhere.",
		icon: [GREEN_PIRANHA, RED_PIRANHA, GREEN_FIRE_PIRANHA, VENUS_FIRE_TRAP],
		group: "enemies_protected", inFlagKey: true },
	{ id: "ghosts", type: "tri", options: TRI, default: "shuffle",
		label: "Ghosts",
		tip: "Ghost house enemies (Boo, Hot Foot)",
		icon: [DRY_BONES, BOO, HOT_FOOT],
		group: "enemies", inFlagKey: true },
	{ id: "thwomps", type: "tri", options: TRI, default: "off",
		label: "Thwomps",
		tip: "Thwomp movement variants (diagonal slides, sideways, up-down)",
		icon: THWOMP,
		group: "enemies", inFlagKey: true },
	{ id: "rotodiscs", type: "tri", options: TRI, default: "off",
		label: "Rotodiscs",
		tip: "Rotodisc rotation variants (single/dual, CW/CCW)",
		icon: ROTODISCS,
		group: "enemies", inFlagKey: true },
	{ id: "cannons", type: "tri", options: TRI, default: "off",
		label: "Cannons",
		tip: "Cannons, Bullet Bill launchers, goomba pipes, and bob-omb launchers. Shuffle keeps fire direction; Wild lets any cannon become any other. Kept out of the shared Wild pool, since their shots would come out of nowhere.",
		icon: CANNON,
		group: "enemies_protected", inFlagKey: true },
	{ id: "water", type: "tri", options: TRI, default: "shuffle",
		label: "Water",
		tip: "Water enemies (Blooper, Big Bertha, etc.)",
		icon: [BLOOPER, MINI_CHEEP, BOSS_BASS, GREEN_CHEEP, RED_CHEEP, ORANGE_CHEEP, LAVA_LOTUS],
		group: "enemies", inFlagKey: true },
	// The ROM side doesn't care about the water mode; the page only offers the
	// pill beside Wild, the one mode that puts swimmers on land.
	{ id: "water_stomp", type: "bool", default: false, pillOf: "water",
		label: "Stompable", flavorWhenOn: "Superior Competition Friendly Mode",
		summaryLabel: "Water (stompable)",
		tip: "Bloopers and Cheep Cheeps can be stomped when you're out of the water.",
		group: "enemies", inFlagKey: true,
		enabledWhen: { water: "wild" }, hideWhenDisabled: true },
	{ id: "bros", type: "tri", options: TRI, default: "shuffle",
		label: "Bros",
		tip: "Hammer / Boomerang / Fire Bros inside levels",
		icon: [...HAMMERS, ...BOOMERANGS, ...FIREBALLS],
		group: "enemies", inFlagKey: true },
	{ id: "hb_encounters", type: "tri", options: TRI, default: "off",
		label: "HB Encounters",
		tip: "Every enemy in the map's Hammer Bro battles. Most battle rooms keep you in until they're clear, so Wild only uses enemies you can always beat.",
		icon: MAP_HAMMER_BRO,
		group: "enemies_protected", inFlagKey: true },
	{ id: "limit_hazards", type: "tri", options: OFF_SOME_ALL, default: "off",
		label: "Limit Hazards",
		tip: "Stops swaps from dropping nippers, Ptooies, thwomps, Hot Foots or Bros into levels that weren't built for them. Some allows the occasional one, All allows none. Hazards that were always there stay put.",
		group: "enemies", inFlagKey: true },
	{ id: "tricky_spots", type: "bool", default: false,
		label: "Tricky Spots",
		tip: "Allows a few enemy placements the community has found possible, but tricky to pass without getting hit.",
		icon: [NIPPER, LAKITU],
		group: "enemies", inFlagKey: true },
	{ id: "wild_injections", type: "toggles", options: WILD_INJECTION_TOGGLES,
		default: [],
		label: "Wild Injections",
		tip: "Drop a chaser into some levels that never had one — an Angry Sun, a Lakitu, or a leaping Big Bertha. Pick any combination.",
		icon: BOSS_BASS,
		group: "enemies", inFlagKey: true },
	{ id: "lakitu_stays_down", type: "bool", default: false,
		label: "Lakitu Stays Down",
		tip: "Beat a Lakitu and it stays down, instead of drifting back in a few seconds later.",
		group: "enemies", inFlagKey: true },
	{ id: "early_sun", type: "bool", default: false,
		label: "Early Sun",
		tip: "Angry Sun starts attacking immediately on spawn.",
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		group: "enemies", inFlagKey: true },
	{ id: "bro_battle_timer", type: "bool", default: false,
		label: "Bro Battle Timer",
		tip: "Walk into a Hammer, Boomerang, Heavy or Fire Bro and the clock starts at 10. Clear the room fast or the fight clears you.",
		group: "enemies", inFlagKey: true },

	// --- Bosses ---
	{ id: "random_koopalings", type: "bool", default: false,
		label: "Random Koopalings",
		tip: "Shuffle which Koopaling appears in each world. Each keeps its own moves and abilities. Thanks to fcoughlin (Fred) for the patch.",
		icon: KOOPALING_RING,
		group: "bosses", inFlagKey: true },
	{ id: "koopaling_hits", type: "bool", default: true,
		label: "Random Koopaling Stomps",
		tip: "Each Koopaling takes a random number of stomps (1–5) instead of the usual 3",
		icon: KOOPALING_RING,
		group: "bosses", inFlagKey: true },
	{ id: "boomboom_hits", type: "bool", default: true,
		label: "Random Boom-Boom Stomps",
		tip: "Each fortress Boom-Boom takes a random number of stomps (1–5) instead of the usual 3",
		icon: Q_ORB,
		group: "bosses", inFlagKey: true },
	{ id: "boom_boom_room", type: "bool", default: false,
		label: "Boom-Boom Room",
		tip: "The floating blocks in fortress boss rooms move around, and a few rooms that had none get some",
		icon: Q_ORB,
		group: "bosses", inFlagKey: true },
	{ id: "hammer_vulnerable_koopalings", type: "bool", default: false,
		label: "Hammer Vulnerable Koopalings",
		tip: "Koopalings can be damaged by thrown hammers (normally hammers pass through them)",
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		icon: HAMMER_SUIT,
		group: "bosses", inFlagKey: true },
	{ id: "adjust_boss_hitboxes", type: "bool", default: true,
		label: "Adjust Boss Hitboxes",
		tip: "Adjust Bowser and Koopaling hitboxes so they're easier to hit",
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		icon: BOWSER,
		group: "bosses", inFlagKey: true },
	{ id: "skip_wand_cutscene", type: "bool", default: true,
		label: "Skip Wand Cutscene", flavor: "Jump Up, Super Star!",
		tip: "Skip the wand falling cutscene after defeating a Koopaling — jump to grab the wand instead",
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		icon: WANDS,
		group: "bosses", inFlagKey: true },

	// --- Items & Pickups ---
	// (sprite curation deferred — sprite CHR uses dynamic banking that requires
	//  per-object disassembly chasing. Map tiles below have known static banks.)
	{ id: "powerups", type: "bool", default: true,
		label: "Power-ups",
		tip: "Randomize ? block and brick block contents, keeping each roughly the same tier",
		icon: POWERUPS,
		group: "items", inFlagKey: true },
	{ id: "powerup_locations", type: "bool", default: false,
		label: "Random Power Up locations", flavor: "It's in here somewhere…",
		tip: "A power-up in a row of matching blocks can come out of any of them. It stays near where it was in the original game, not anywhere in the level.",
		icon: Q_BLOCK,
		group: "items", inFlagKey: true },
	{ id: "chest_items", type: "bool", default: true,
		label: "Chest Items",
		tip: "Randomize chest and Toad House reward items",
		icon: CHEST,
		group: "items", inFlagKey: true },
	{ id: "suit_blocks", type: "tri", options: OFF_ON_WILD, default: "off",
		label: "Suit Blocks",
		tip: "Blocks can give a mystery mushroom: you find out what it is when you grab it. On: it holds a star or a Tanooki, Frog or Hammer Suit, and shows up alongside flowers and leaves. Wild: every power-up block holds one (now and then a star instead), and it can be a Fire Flower, Super Leaf or any suit. Small Mario just gets a mushroom.",
		icon: [FROG_SUIT, TANOOKI_SUIT, HAMMER_SUIT],
		enabledWhen: { powerups: true },
		group: "items", inFlagKey: true },
	{ id: "special_suits", type: "tri", options: SPECIAL_SUITS, default: "off",
		label: "Special Suits",
		tip: "New suits from Wild Suit Blocks and Big ? Blocks. Shell: a green Hammer Suit that stomps like a Kuribo's Shoe and walks on munchers, but throws no hammers. In a Big ? Block it comes out upside-down.",
		icon: HAMMER_SUIT,
		noteWhen: { option: "powerup_gates", value: true, text: "Off with Power-up Gates" },
		enabledWhen: [{ suit_blocks: "wild" }, { big_q_blocks: true }], indent: true,
		group: "items", inFlagKey: true },
	{ id: "big_q_blocks", type: "bool", default: false,
		label: "Big ? Blocks",
		tip: "Randomize the contents of Big ? Blocks in bonus rooms",
		icon: BIG_Q,
		group: "items", inFlagKey: true },
	{ id: "shuffle_big_q_rooms", type: "bool", default: false,
		label: "Shuffle Big ? Rooms",
		tip: "Big ? pipes lead somewhere else — including eight bonus rooms that were left in the game and never used.",
		icon: BIG_Q,
		group: "items", inFlagKey: true },
	{ id: "remove_whistles", type: "bool", default: true,
		label: "Remove Warp Whistles",
		tip: "Remove warp whistles so all worlds must be played",
		icon: WHISTLE,
		group: "items", inFlagKey: true,
		// A vanilla whistle warps to a world number, which the maze has no use
		// for — it would be an item that takes a slot and does nothing. The
		// maze's own whistle is a different thing entirely, and it is not from
		// the item pool this removes from.
		forcedInMaze: true },
	{ id: "hammer_breaks_locks", type: "tri", options: ON_OFF_MAYBE, default: "off",
		label: "Hammer Breaks Locks",
		tip: "Hammer item also breaks fortress locks on the overworld map. Maybe: the seed secretly decides on or off, so you won't know until you play.",
		icon: HAMMER,
		group: "items", inFlagKey: true },
	{ id: "hammer_breaks_bridges", type: "tri", options: ON_OFF_MAYBE, default: "off",
		label: "Hammer Breaks Bridges",
		tip: "Hammer item builds bridges across water gaps on the overworld map. Maybe: the seed secretly decides on or off, so you won't know until you play.",
		icon: HAMMER,
		group: "items", inFlagKey: true },
	{ id: "anchor_visuals", type: "bool", default: false,
		label: "Oops all Anchors", flavor: "Anchors aweigh.",
		tip: "Every item in your inventory looks like an Anchor. It still works the same — a mushroom still grows you.",
		group: "items", inFlagKey: true },

	// --- Player ---
	{ id: "starting_lives", type: "tri", numeric: true,
		options: STARTING_LIVES_OPTIONS, default: 5,
		label: "Starting Lives",
		tip: "Number of lives you start with. The label is Mario's power-up state; the bracketed number is the actual count.",
		icon: PLAYER_PANELS,
		group: "player", inFlagKey: true },
	{ id: "damage", type: "tri", options: DAMAGE_SYSTEMS, default: "standard",
		label: "Damage System",
		tip: "What happens when you get hit. Standard: a suit drops you to Super Mario, Super Mario drops to Small. Japanese: any power-up drops you straight to Small Mario, as in the Famicom original. One-Hit KO: any hit kills you, whatever you're wearing — even Kuribo's Shoe.",
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		group: "player", inFlagKey: true },
	{ id: "faster_tail_speed", type: "bool", default: false,
		label: "Faster Tail Speed",
		tip: "Speeds up the Raccoon / Tanooki tail swipe so you barely slow down using it. Slightly tweaks raccoon flight to keep level design intact.",
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		group: "player", inFlagKey: true },
	{ id: "no_game_over_penalty", type: "bool", default: false,
		label: "No Game Over Penalty",
		tip: "Game Over no longer wipes your inventory, map progress, or cards — continue picks up where you left off.",
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		group: "player", inFlagKey: true,
		// Without it a Game Over wipes map completions, and in a mode built on
		// "a world you can come back to" that is the whole point undone.
		forcedInMaze: true },
	{ id: "mariomon", type: "bool", default: false,
		label: "Mariomon",
		tip: "Permadeath run. Nothing gives you a 1-Up, and Game Over ends it — the lives you start with are all you get.",
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		group: "player", inFlagKey: true },
	{ id: "faster_frog", type: "bool", default: false,
		label: "Faster Frog",
		tip: "Speeds up swimming and running while wearing the Frog Suit.",
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		icon: FROG_SUIT,
		group: "player", inFlagKey: true },
	{ id: "faster_arrow_lifts", type: "bool", default: true,
		label: "Faster Arrow Lifts",
		tip: "The arrow lifts in 7-6 move a little more than twice as fast. Off keeps their original speed.",
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		group: "player", inFlagKey: true },
	{ id: "modern_powerups", type: "bool", default: false,
		label: "Modern Power-Ups",
		tip: "Power-ups work like the newer Mario games — grab a Fire Flower or suit as Small Mario and get its power without turning Big first.",
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		group: "player", inFlagKey: true },
	{ id: "poison_mushrooms", type: "bool", default: false,
		label: "Poison Mushrooms",
		tip: "Some 1-Up blocks hand out an upside-down poison mushroom that hurts you instead of a 1-Up. You can't tell which until you hit the block.",
		icon: POISON_MUSHROOM,
		group: "player", inFlagKey: true },
	{ id: "starting_items", type: "items",
		items: ITEM_OPTIONS, slots: 3,
		default: [],
		label: "Starting Items",
		note: "Choose up to 3 items to start with in your inventory.",
		group: "player", inFlagKey: true },

	// --- Cosmetic (does not affect seed or flag key) ---
	{ id: "palettes", type: "bool", default: true,
		label: "Player colors",
		tip: "Give Mario and Luigi new outfit colors. Off keeps the classic red and green.",
		group: "cosmetic", inFlagKey: false },
	{ id: "player_color", type: "nescolor", default: null,
		label: "Color",
		tip: "Pick Mario's color — Luigi and the power-up suits get matching colors built from your pick. Random rolls a new color every time.",
		group: "cosmetic", inFlagKey: false,
		enabledWhen: { palettes: true }, indent: true },
	{ id: "palette_themed", type: "bool", default: false,
		label: "World colors",
		tip: "Recolor levels, enemies, and world maps. Each kind of level gets its own color theme.",
		group: "cosmetic", inFlagKey: false },
	{ id: "remove_flashing", type: "bool", default: true,
		label: "Remove flashing",
		tip: "Stop the full-screen flashing and fading effects. On by default so the game is safer for players sensitive to flashing lights.",
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		group: "cosmetic", inFlagKey: false },
	{ id: "fireball_hearts", type: "bool", default: false,
		label: "Fireball hearts",
		// Only beside a re-skin whose own fireballs these hearts replace.
		warnWhenOn: "Replaces Dr. Mario's fireballs",
		warnWithVisualPatch: ["dr_mario", "dr_mario_viruses"],
		tip: "Every fireball becomes a heart: yours, the enemies', and the Fire Chomp's tail. Picked with Dr. Mario, this replaces that patch's fireballs.",
		credit: { name: "MaCobra52", url: "https://github.com/macobra52" },
		group: "cosmetic", inFlagKey: false },
	{ id: "level_music", type: "bool", default: false,
		label: "Random level music",
		tip: "Each level gets its own mix of songs: overworld, underground, water, fortress, airship, athletic and sky music trade places. Boss, battle, Toad House and throne room music stay put.",
		icon: NOTE_BLOCK,
		group: "cosmetic", inFlagKey: false },
	{ id: "king_quotes", type: "bool", default: true,
		label: "King quotes",
		tip: "Give each rescued king a new thing to say. Turn this off and the kings say what they say in the original game.",
		group: "cosmetic", inFlagKey: false },
];

// Hardcoded fields sent to Rust that aren't user-facing.
const CONSTANT_FIELDS = {
	disable_autoscroll: true,
	card_speed_clear: true,
	generated_worlds: 0,
};

// --- Presets ---
//
// A preset is a curated recipe expressed as a *sparse* map of {field_id: value}
// listing only the gameplay fields that differ from the schema default.
// Applying one resets every flag-key field to its default, then overlays these
// overrides (cosmetic / ROM fields are left as the user set them — same fields
// applyOptions touches). Keyed by stable field ids rather than the bit-packed
// flag key, so a future flag-layout change can't silently corrupt a preset; an
// unknown id just no-ops (and assertPresetParity shouts about it on load).
//
// **`mode` puts each preset in a section**, the same "standard" / "maze" split
// the schema's own `mode` key uses for options. Both sections are always shown
// — see `PRESET_SECTIONS` in `app.js` for why hiding the maze four until the
// mode is already on would be backwards — so the heading is what tells two
// presets called "Recommended" apart.
//
// The maze four are their standard twins plus the mode and its two dials, and
// that is cheap rather than lazy: maze mode forces only `world_order`,
// `remove_whistles` and `no_game_over_penalty`, and makes only `world_count`
// inert, so a recipe's character survives the switch intact. The differences
// that are there are deliberate — full hints for Beginner, none for
// Challenging, and no wand gate on the two hardest.
//
// Each map was generated by decoding the flag key in its comment via
// `Options::from_flag_key` and diffing against `Options::default()`. **Those
// keys are stamped by flag-key version 29 and go stale the moment a field is
// added to the key** — they record where the map came from, they are not a
// second source of truth, and pasting an old one into a newer build will not
// reproduce the preset. To revise a preset, decode its new key and replace the
// overrides — `cargo run --example preset_decode -- <key>` prints the map and
// refuses a key that does not re-encode to itself.
export const PRESETS = [
	{ id: "recommended", label: "Recommended", mode: "standard",
		tip: "A balanced everyday ruleset: most enemies wild, beta stages, and the quality-of-life conveniences.",
		// decoded from SMB3R-3QMZZZVZ3SGT8AK9WBXQQKR
		overrides: {
			antechamber_shuffle: "on",
			big_q_blocks: true,
			cannons: "wild",
			early_sun: true,
			eights_are_wild: "on",
			fast_mushroom_house: true,
			faster_frog: true,
			faster_tail_speed: true,
			flying: "wild",
			ghosts: "wild",
			ground: "wild",
			hammer_breaks_locks: "on",
			hammer_vulnerable_koopalings: true,
			hb_encounters: "wild",
			include_beta_stages: true,
			limit_bro_movement: true,
			limit_hazards: "some",
			more_hammer_rocks: "maybe",
			no_game_over_penalty: true,
			piranha_shuffle: "wild",
			piranhas: "wild",
			random_koopalings: true,
			rotodiscs: "shuffle",
			shell: "wild",
			shuffle_big_q_rooms: true,
			starting_items: [15,15,15],
			swap_start_airship: true,
			troll_pipes: "off",
			water: "wild",
			wild_injections: ["sun","lakitu","bass"],
			world_order: true,
		} },
	{ id: "beginner", label: "Beginner Friendly", mode: "standard",
		tip: "Gentler ruleset: extra lives and items, the roughest levels sat out, no game-over penalty, and hazards kept in check.",
		// decoded from SMB3R-3PTZZS9ZAW8T05AG27Y120R3
		overrides: {
			big_q_blocks: true,
			fast_mushroom_house: true,
			faster_arrow_lifts: false,
			faster_tail_speed: true,
			friendlier_levels: true,
			ground: "wild",
			hammer_breaks_locks: "on",
			hammer_vulnerable_koopalings: true,
			hands_levels: false,
			hb_encounters: "shuffle",
			infinite_mushroom_houses: true,
			limit_bro_movement: true,
			limit_hazards: "all",
			modern_powerups: true,
			more_hammer_rocks: "on",
			no_game_over_penalty: true,
			piranha_shuffle: "on",
			random_koopalings: true,
			shell: "wild",
			starting_items: [7,2,3],
			starting_lives: 20,
			troll_pipes: "off",
			world_order: true,
		} },
	{ id: "vanilla", label: "Vanilla Randomizer", mode: "standard",
		tip: "Closer to a classic randomizer feel, with beta stages and wild ground and flying enemies.",
		// decoded from SMB3R-3QKQZVKZ3G0A05JH87XQP3R
		overrides: {
			big_q_blocks: true,
			early_sun: true,
			faster_frog: true,
			faster_tail_speed: true,
			flying: "wild",
			ground: "wild",
			hammer_vulnerable_koopalings: true,
			hb_encounters: "shuffle",
			include_beta_stages: true,
			limit_bro_movement: true,
			no_game_over_penalty: true,
			random_koopalings: true,
			rotodiscs: "shuffle",
			shell: "wild",
			shuffle_spade_games: false,
			shuffle_toad_houses: false,
			starting_items: [15,15,15],
			troll_pipes: "off",
			wild_injections: ["sun","bass"],
			world_order: true,
		} },
	{ id: "challenging", label: "Challenging", mode: "standard",
		tip: "Wild enemies, beta stages, and one hit back to Small Mario — no quality-of-life crutches.",
		// decoded from SMB3R-3QTZZZZF5J0ADANAW8XG0G04
		overrides: {
			antechamber_shuffle: "on",
			big_q_blocks: true,
			bro_battle_timer: true,
			bros: "wild",
			cannons: "wild",
			damage: "japanese",
			early_sun: true,
			eights_are_wild: "maybe",
			faster_frog: true,
			faster_tail_speed: true,
			flying: "wild",
			ghosts: "wild",
			ground: "wild",
			hb_encounters: "wild",
			include_beta_stages: true,
			limit_bro_movement: true,
			piranha_shuffle: "wild",
			piranhas: "wild",
			poison_mushrooms: true,
			random_koopalings: true,
			rotodiscs: "wild",
			shell: "wild",
			shuffle_big_q_rooms: true,
			swap_start_airship: true,
			thwomps: "wild",
			tricky_spots: true,
			troll_pipes: "maybe",
			water: "wild",
			wild_injections: ["sun","lakitu","bass"],
			world_order: true,
		} },
	{ id: "max_chaos", label: "Max Chaos", mode: "standard",
		tip: "Everything wild: every enemy class, all three chasers, suit blocks, beta stages, and every maybe.",
		// decoded from SMB3R-3PHZZQVZ5JNANANAXBXQPKSG
		overrides: {
			antechamber_shuffle: "maybe",
			big_q_blocks: true,
			bros: "wild",
			cannons: "wild",
			deja_vu: "wild",
			deja_vu_forts: true,
			early_sun: true,
			eights_are_wild: "maybe",
			faster_frog: true,
			faster_tail_speed: true,
			suit_blocks: "wild",
			flying: "wild",
			ghosts: "wild",
			ground: "wild",
			hammer_breaks_bridges: "maybe",
			hammer_breaks_locks: "maybe",
			hammer_vulnerable_koopalings: true,
			hb_encounters: "wild",
			include_beta_stages: true,
			more_hammer_rocks: "maybe",
			piranha_shuffle: "wild",
			piranhas: "wild",
			poison_mushrooms: true,
			random_koopalings: true,
			rotodiscs: "wild",
			shell: "wild",
			shuffle_big_q_rooms: true,
			starting_items: [15,15,15],
			swap_start_airship: true,
			thwomps: "wild",
			troll_pipes: "maybe",
			water: "wild",
			wild_injections: ["sun","lakitu","bass"],
			world_order: true,
		} },
	{ id: "w8_sprint", label: "W8 Sprint", mode: "standard",
		tip: "Straight into Dark Land: one world, wild enemies, a hammer to open the way, and the race conveniences.",
		// decoded from SMB3R-3MTFZVVZ3TGTAAK9WB1JNHG
		overrides: {
			antechamber_shuffle: "on",
			big_q_blocks: true,
			cannons: "wild",
			early_sun: true,
			eights_are_wild: "maybe",
			fast_mushroom_house: true,
			faster_frog: true,
			faster_tail_speed: true,
			flying: "wild",
			ghosts: "wild",
			ground: "wild",
			hammer_breaks_locks: "on",
			hammer_vulnerable_koopalings: true,
			hb_encounters: "wild",
			include_beta_stages: true,
			limit_bro_movement: true,
			limit_hazards: "some",
			more_hammer_rocks: "maybe",
			no_game_over_penalty: true,
			piranha_shuffle: "wild",
			piranhas: "wild",
			random_koopalings: true,
			rotodiscs: "shuffle",
			shell: "wild",
			shuffle_big_q_rooms: true,
			starting_items: [11,5,6],
			water: "wild",
			wild_injections: ["sun","lakitu","bass"],
			world_count: 0,
			world_order: true,
		} },
	{ id: "maze_recommended", label: "Recommended", mode: "maze",
		tip: "The everyday maze ruleset: freshly drawn maps, most enemies wild, beta stages, a secret wand count from 2 to 6, and full lock hints.",
		// decoded from SMB3R-3QYZZZVZ3R0T8AK9WBXQQKY0G010
		overrides: {
			antechamber_shuffle: "on",
			big_q_blocks: true,
			cannons: "wild",
			early_sun: true,
			eights_are_wild: "on",
			fast_mushroom_house: true,
			faster_frog: true,
			faster_tail_speed: true,
			flying: "wild",
			generated_overworld: true,
			ghosts: "wild",
			ground: "wild",
			hammer_breaks_locks: "on",
			hammer_vulnerable_koopalings: true,
			hb_encounters: "wild",
			hints: "full",
			include_beta_stages: true,
			limit_bro_movement: true,
			limit_hazards: "some",
			maze_wands: 8,
			more_hammer_rocks: "maybe",
			no_game_over_penalty: true,
			piranha_shuffle: "wild",
			piranhas: "wild",
			random_koopalings: true,
			rotodiscs: "shuffle",
			shell: "wild",
			shuffle_big_q_rooms: true,
			starting_items: [15,15,15],
			swap_start_airship: true,
			troll_pipes: "off",
			water: "wild",
			wild_injections: ["sun","lakitu","bass"],
			world_maze: true,
			world_order: true,
		} },
	{ id: "maze_beginner", label: "Beginner Friendly", mode: "maze",
		tip: "A gentler maze on freshly drawn maps: extra lives and items, hazards in check, and full hints so every lock names the world its key is in.",
		// decoded from SMB3R-3QKFZS9ZAW0T05AG27Y120Y3GR
		overrides: {
			big_q_blocks: true,
			fast_mushroom_house: true,
			faster_arrow_lifts: false,
			faster_tail_speed: true,
			friendlier_levels: true,
			generated_overworld: true,
			ground: "wild",
			hammer_breaks_locks: "on",
			hammer_vulnerable_koopalings: true,
			hands_levels: false,
			hb_encounters: "shuffle",
			hints: "full",
			infinite_mushroom_houses: true,
			limit_bro_movement: true,
			limit_hazards: "all",
			modern_powerups: true,
			more_hammer_rocks: "on",
			no_game_over_penalty: true,
			piranha_shuffle: "on",
			random_koopalings: true,
			shell: "wild",
			starting_items: [7,2,3],
			starting_lives: 20,
			troll_pipes: "off",
			world_maze: true,
			world_order: true,
		} },
	{ id: "maze_challenging", label: "Challenging", mode: "maze",
		tip: "A maze that gives little away: freshly drawn maps, wild enemies, no crutches, a secret wand count from 4 to 7, lock hints only outside World 8, and world numbers hidden until you find them.",
		// decoded from SMB3R-3Q5ZZZZF7G0ADANAW8XG0G64HM70
		overrides: {
			antechamber_shuffle: "on",
			big_q_blocks: true,
			bro_battle_timer: true,
			bros: "wild",
			cannons: "wild",
			damage: "japanese",
			early_sun: true,
			eights_are_wild: "maybe",
			faster_frog: true,
			faster_tail_speed: true,
			flying: "wild",
			generated_overworld: true,
			ghosts: "wild",
			ground: "wild",
			hb_encounters: "wild",
			hidden_worlds: true,
			hints: "most",
			include_beta_stages: true,
			limit_bro_movement: true,
			maze_wands: 8,
			maze_wands_max: 7,
			maze_wands_min: 4,
			no_game_over_penalty: true,
			piranha_shuffle: "wild",
			piranhas: "wild",
			poison_mushrooms: true,
			random_koopalings: true,
			rotodiscs: "wild",
			shell: "wild",
			shuffle_big_q_rooms: true,
			swap_start_airship: true,
			thwomps: "wild",
			tricky_spots: true,
			troll_pipes: "maybe",
			water: "wild",
			wild_injections: ["sun","lakitu","bass"],
			world_maze: true,
			world_order: true,
		} },
	{ id: "maze_max_chaos", label: "Max Chaos", mode: "maze",
		tip: "Everything wild, inside the maze: freshly drawn maps, every enemy class, every maybe, a secret wand count anywhere from 0 to 7, and world numbers hidden until you find them.",
		// decoded from SMB3R-3QKFZQVZ7G5ANANAXBXQPKVGGG70
		overrides: {
			antechamber_shuffle: "maybe",
			big_q_blocks: true,
			bros: "wild",
			cannons: "wild",
			deja_vu: "wild",
			deja_vu_forts: true,
			early_sun: true,
			eights_are_wild: "maybe",
			faster_frog: true,
			faster_tail_speed: true,
			suit_blocks: "wild",
			flying: "wild",
			generated_overworld: true,
			ghosts: "wild",
			ground: "wild",
			hammer_breaks_bridges: "maybe",
			hammer_breaks_locks: "maybe",
			hammer_vulnerable_koopalings: true,
			hb_encounters: "wild",
			hidden_worlds: true,
			include_beta_stages: true,
			maze_wands: 8,
			maze_wands_max: 7,
			maze_wands_min: 0,
			more_hammer_rocks: "maybe",
			no_game_over_penalty: true,
			piranha_shuffle: "wild",
			piranhas: "wild",
			poison_mushrooms: true,
			random_koopalings: true,
			rotodiscs: "wild",
			shell: "wild",
			shuffle_big_q_rooms: true,
			starting_items: [15,15,15],
			swap_start_airship: true,
			thwomps: "wild",
			troll_pipes: "maybe",
			water: "wild",
			wild_injections: ["sun","lakitu","bass"],
			world_maze: true,
			world_order: true,
		} },
];

// Apply a preset's overrides to the DOM. Resets every flag-key field to its
// schema default first, then writes the overrides on top, so the result is
// deterministic regardless of the user's prior toggles. Leaves cosmetic / ROM
// fields untouched (same fields applyOptions skips). Mirrors applyOptions so
// callers update the flag key + summary the same way afterward.
export function applyPreset(overrides) {
	clearForcedMemo();
	for (const entry of SCHEMA) {
		if (!entry.inFlagKey) continue;
		const v = overrides && entry.id in overrides ? overrides[entry.id] : entry.default;
		writeValue(entry, v);
	}
	applyEnabledWhen();
	applyRowStates();
	saveSettings();
}

// Load-time sanity check: warn if any preset references a field id that isn't a
// flag-key schema entry (typo or a renamed/removed option). Catches drift the
// same way assertSchemaParity does for the Rust defaults.
export function assertPresetParity() {
	const flagKeyIds = new Set(SCHEMA.filter(s => s.inFlagKey).map(s => s.id));
	const bad = [];
	for (const preset of PRESETS) {
		for (const id of Object.keys(preset.overrides)) {
			if (!flagKeyIds.has(id)) bad.push({ preset: preset.id, field: id });
		}
	}
	if (bad.length) console.error("Preset references unknown flag-key fields", bad);
}

// --- Modes ---
//
// One option is not a flag but a *mode switch*: World Maze does not add a
// feature the other options describe, it changes which of them describe
// anything at all. Three shapes fall out of that, and each is a schema key
// rather than a special case in the renderer:
//
//   mode: "maze" | "standard"  This option only means something in that mode.
//                              Outside it the row is greyed, badged, and — the
//                              part that matters — REPLACED BY ITS DEFAULT in
//                              `getOptions`, so it cannot reach the generator.
//   forcedInMaze: <value>      The maze decides this one. The row shows the
//                              value the ROM will use, greyed and badged, and
//                              the player's own setting comes back when they
//                              leave the mode.
//   forcedByGenerated: <value> The same, for Generated Overworld: one of the
//                              `FORCING_SWITCHES` below, which the maze is too.
//
// Every mode-specific option stays in the section it belongs to and keeps its
// own row. Hiding one, or swapping two onto a shared row, was tried and dropped:
// a control that vanishes teaches a player nothing about why, where a greyed row
// with "Maze only" on it says the rule out loud in the place they are looking.
//
// **Greying alone was never enough.** `readValue` ignores `disabled`, so a
// greyed control still fed `getOptions`, the flag key and the generator: that is
// how a maze seed could take its spine length from a World Count pill the page
// had greyed out. Anything inert here is neutralized in the value, and the
// greying is only how that is explained to the player.
//
// The Rust side neutralizes the same fields independently (`hints` outside the
// maze, `world_count` inside it, `maze_wands` in the key). That is deliberate
// duplication: the CLI and a pasted flag key never run this file.
const MODE_SWITCH = "world_maze";

function currentMode() {
	const entry = SCHEMA.find(s => s.id === MODE_SWITCH);
	return entry && readValue(entry) ? "maze" : "standard";
}

// True when the option describes nothing in the mode the form is currently in —
// or, for a range (Wandom's ends), while its host is not on the value that
// gives it meaning.
function isInert(entry, mode) {
	if (entry.mode && entry.mode !== mode) return true;
	if (entry.rangeOf) {
		const host = SCHEMA.find(s => s.id === entry.rangeOf);
		return !host || readValue(host) !== entry.activeWhen;
	}
	return false;
}

// Options that, while on, pin others to a value: each names the schema key an
// entry uses to say what it is pinned to. The first one on wins.
const FORCING_SWITCHES = [
	{ id: MODE_SWITCH, key: "forcedInMaze", label: "World Maze" },
	{ id: "generated_overworld", key: "forcedByGenerated", label: "Generated Overworld" },
];

// Whether any switch can pin this entry.
function isForceable(entry) {
	return FORCING_SWITCHES.some(sw => entry[sw.key] !== undefined);
}

// The switch pinning this entry right now, and the value: `null` if none is.
function activeForce(entry) {
	for (const sw of FORCING_SWITCHES) {
		if (entry[sw.key] === undefined) continue;
		const host = SCHEMA.find(s => s.id === sw.id);
		if (host && readValue(host)) return { value: entry[sw.key], label: sw.label };
	}
	return null;
}

function modeBadgeText(entry) {
	const force = activeForce(entry);
	if (force) {
		const v = force.value;
		const shown = v === true ? "on" : v === false ? "off" : String(v);
		return `Forced ${shown} by ${force.label}`;
	}
	return entry.mode === "maze" ? "Maze only" : "Standard only";
}

// What the player had before a switch pinned a forced option, so turning the
// switch off gives it back. Kept out of the settings blob: `saveSettings` stores
// what the inputs currently show, which while the maze is on is the forced
// value — restoring a page in maze mode would otherwise eat the memo.
const FORCED_MEMO_KEY = "smb3r-forced-memo";

function loadForcedMemo() {
	try {
		return JSON.parse(localStorage.getItem(FORCED_MEMO_KEY) ?? "{}");
	} catch (_) {
		return {};
	}
}

function saveForcedMemo(memo) {
	try {
		localStorage.setItem(FORCED_MEMO_KEY, JSON.stringify(memo));
	} catch (_) {}
}

// Forget the pre-maze values. Any wholesale rewrite of the form — a preset, a
// pasted flag key — states every flag-key field outright, so the memo describes
// a form that no longer exists: without this, leaving maze mode afterwards would
// restore settings from before the rewrite, silently overwriting three of the
// values it had just delivered.
function clearForcedMemo() {
	try {
		localStorage.removeItem(FORCED_MEMO_KEY);
	} catch (_) {}
}

// Values first, before anything reads them: the maze pins World Order on, and
// World Count's `enabledWhen` rides on that.
function applyForcedValues() {
	const memo = loadForcedMemo();
	let dirty = false;
	for (const entry of SCHEMA) {
		if (!isForceable(entry)) continue;
		const force = activeForce(entry);
		if (force) {
			if (!(entry.id in memo)) {
				memo[entry.id] = readValue(entry);
				dirty = true;
			}
			writeValue(entry, force.value);
		} else if (entry.id in memo) {
			writeValue(entry, memo[entry.id]);
			delete memo[entry.id];
			dirty = true;
		}
	}
	if (dirty) saveForcedMemo(memo);
}

function setBadge(entry, text) {
	const badge = document.getElementById(`badge-${entry.id}`);
	if (!badge) return;
	badge.textContent = text ?? "";
	badge.hidden = !text;
}

// Fold the current mode into the form: grey and badge what the mode makes
// inert, and show forced options at the value the ROM will actually use.
export function applyModeStates() {
	const mode = currentMode();
	for (const entry of SCHEMA) {
		if (isForceable(entry)) {
			const forced = activeForce(entry) !== null;
			applyEntryEnabled(entry, !forced);
			setBadge(entry, forced ? modeBadgeText(entry) : null);
			continue;
		}
		// A range has no row of its own: its host's mode greys the row it sits
		// in, and greying it here would grey that row whenever "?" is unlit.
		if (!entry.mode || entry.rangeOf) continue;
		const inert = isInert(entry, mode);
		// Inert always greys. Re-enabling belongs to `applyEnabledWhen` when the
		// entry has a host to answer to (World Count still rides on World Order),
		// and to us when it does not; without that second half an option greyed
		// in one mode would stay greyed after switching into the one it belongs
		// to.
		if (inert || !entry.enabledWhen) applyEntryEnabled(entry, !inert);
		setBadge(entry, inert ? modeBadgeText(entry) : null);
	}
}

// --- DOM helpers ---

const DOM_PREFIX = "opt-";
const domId = (id) => `${DOM_PREFIX}${id.replaceAll("_", "-")}`;
const radioName = (id) => `${DOM_PREFIX}${id.replaceAll("_", "-")}`;

function el(tag, attrs = {}, ...children) {
	const node = document.createElement(tag);
	for (const [k, v] of Object.entries(attrs)) {
		if (v === false || v == null) continue;
		if (k === "class") node.className = v;
		else if (k === "html") node.innerHTML = v;
		else if (k === "for") node.htmlFor = v;
		else if (k === "checked") node.checked = !!v;
		else if (k === "selected") node.selected = !!v;
		else if (k === "value") node.value = v;
		else if (k === "hidden" && v) node.hidden = true;
		else if (k.startsWith("on")) node.addEventListener(k.slice(2), v);
		else node.setAttribute(k, v);
	}
	for (const c of children) {
		if (c == null) continue;
		node.appendChild(typeof c === "string" ? document.createTextNode(c) : c);
	}
	return node;
}

// --- Tip helpers ---

function tipBtn(entry) {
	if (!entry.tip) return null;
	return el("button", {
		type: "button",
		class: "tip-btn",
		"aria-label": "Show description",
		"aria-expanded": "false",
		"aria-controls": `tip-${entry.id}`,
		onclick: (e) => {
			e.preventDefault();
			e.stopPropagation();
			const tip = document.getElementById(`tip-${entry.id}`);
			const target = e.currentTarget;
			const expanded = target.getAttribute("aria-expanded") === "true";
			target.setAttribute("aria-expanded", expanded ? "false" : "true");
			if (tip) tip.hidden = expanded;
		},
	}, "?");
}

function tipBlock(entry) {
	if (!entry.tip) return null;
	let creditLine = null;
	if (entry.credit) {
		const { name, url } = entry.credit;
		const who = url
			? el("a", { href: url, target: "_blank", rel: "noopener noreferrer" }, name)
			: name;
		creditLine = el("div", { class: "option-credit" }, "Credit: ", who);
	}
	return el(
		"div",
		{ id: `tip-${entry.id}`, class: "option-tip", hidden: true },
		entry.tip,
		creditLine,
	);
}

// Optional sprite icon next to an option. Returns a canvas at the icon's
// natural pixel size with a known DOM id; app.js decodes it from the player's
// own ROM. If entry.icon is unset, returns null and the caller skips the slot.
//
// To add an icon to an option:
//   1. Open web/chr-picker.html. It reads the ROM the randomizer page cached,
//      or you can load a .nes directly.
//   2. Find the sprite's CHR page. The enemy -> page table in
//      docs/smb3_rom_reference.md ("Enemy Sprite CHR Bank Switching") saves
//      hunting; map and inventory art is mostly on $05.
//   3. Drag a rectangle around it, tick "mirror" if only half of it exists in
//      CHR, then "Copy as JSON" and paste into the entry's `icon` field.
//   4. `icon` takes one spec or an array of them (random pick per page load,
//      for options covering several things — Power-ups, Ground, Water).
//
// Art the game assembles from scattered tiles (Bowser) needs two picks joined
// by hand; see BOWSER above for the shape that takes.
//
// Every icon sits in the same ICON_BOX square, so labels line up whatever the
// art's size. Icons are pixel art and may only be scaled by a whole number — at
// a fractional scale some source pixels land on two device pixels and others on
// one, and the sprite reads as squashed. So the renderer trims each sprite to
// its opaque pixels and scales it by the largest whole number that fits, capped
// at ICON_MAX_SCALE so a small sprite keeps the same pixel size as its
// neighbours; tall enemies stay 1x. See renderIconBox in chr.js.
export const ICON_BOX = 32;
export const ICON_MAX_SCALE = 2;

function iconCanvas(entry) {
	if (!entry.icon) return null;
	// Hidden until something is actually drawn into it. An undrawn canvas is
	// transparent but still occupies its box, which would indent icon'd options
	// past icon-less ones and read as a set of broken images.
	return el("canvas", {
		class: "opt-icon",
		id: `icon-${entry.id}`,
		"data-icon": entry.id,
		width: ICON_BOX,
		height: ICON_BOX,
		style: `width:${ICON_BOX}px;height:${ICON_BOX}px`,
		hidden: true,
	});
}

// --- Renderers per type ---

// Bool entries render as a two-state Off/On pill group (same shape as `renderTri`)
// so checkboxes and pills share the same visual rhythm. The underlying state is
// still a real bool — `readValue` collapses the radio "on"/"off" back to true/false.
// An entry may rename the two pills with `pills: [offLabel, onLabel]`; the values
// stay "off"/"on", so the flag key and saved settings do not change. Neither
// pill means "off" to the player, so they take the Shuffle / Wild colours
// (`pills-named`) rather than gray and green.
const BOOL_OPTIONS = [
	{ value: "off", label: "Off" },
	{ value: "on", label: "On" },
];

// A row's `noteWhen: { option, value, text }` badge: shown only while ANOTHER
// option holds `value` (see `applyPillFlavors`) — a fact about this row that
// only holds under that setting, like the wand count under Maze Lite. Same
// amber badge as `warnWhenOn`, which is keyed to the row's own value instead.
function noteBadge(entry) {
	if (!entry.noteWhen) return null;
	const host = SCHEMA.find(s => s.id === entry.noteWhen.option);
	return el("span", {
		class: "opt-badge", id: `${domId(entry.id)}-note`,
		hidden: !host || host.default !== entry.noteWhen.value,
	}, entry.noteWhen.text);
}

function renderBool(entry) {
	const wrap = el("label", { class: "select-label bool-row" + (entry.indent ? " sub-options" : "") });
	const icon = iconCanvas(entry);
	if (icon) wrap.appendChild(icon);
	wrap.appendChild(document.createTextNode(entry.label));
	if (entry.flavor) {
		wrap.appendChild(el("span", { class: "option-flavor" }, entry.flavor));
	}
	const btn = tipBtn(entry);
	if (btn) wrap.appendChild(btn);
	const note = noteBadge(entry);
	if (note) wrap.appendChild(note);
	if (entry.warnWhenOn) {
		// The maze's amber badge: a warning about the choice, not a joke.
		// Shown only while it applies (see `applyPillFlavors`).
		wrap.appendChild(el("span", {
			class: "opt-badge", id: `${domId(entry.id)}-warn`, hidden: true,
		}, entry.warnWhenOn));
	}
	const group = el("div", { class: "pill-group" + (entry.pills ? " pills-named" : "") });
	BOOL_OPTIONS.forEach((opt, i) => {
		const inputId = `${domId(entry.id)}-${opt.value}`;
		const isChecked = (opt.value === "on") === !!entry.default;
		group.appendChild(el("input", {
			type: "radio", name: radioName(entry.id), id: inputId,
			value: opt.value, checked: isChecked,
		}));
		group.appendChild(el("label", { for: inputId }, entry.pills?.[i] ?? opt.label));
	});
	wrap.appendChild(group);
	return wrap;
}

function renderTri(entry) {
	const wrap = el("label", { class: "select-label" });
	const icon = iconCanvas(entry);
	if (icon) wrap.appendChild(icon);
	wrap.appendChild(document.createTextNode(entry.label));
	// A row's own `flavorWhen: { value, text }` shows only while that value is
	// picked (see `applyPillFlavors`) — Wandom's "?" on the wand count.
	if (entry.flavorWhen) {
		wrap.appendChild(el("span", {
			class: "option-flavor", id: `${domId(entry.id)}-flavor`,
			hidden: entry.default !== entry.flavorWhen.value,
		}, entry.flavorWhen.text));
	}
	// A pill's flavor shows on its host's label, only while the pill is lit
	// (see `applyPillFlavors`).
	for (const flag of pillFlagsFor(entry)) {
		if (!flag.flavorWhenOn) continue;
		wrap.appendChild(el("span", {
			class: "option-flavor", id: `${domId(flag.id)}-flavor`, hidden: !flag.default,
		}, flag.flavorWhenOn));
	}
	const btn = tipBtn(entry);
	if (btn) wrap.appendChild(btn);
	const note = noteBadge(entry);
	if (note) wrap.appendChild(note);
	const group = el("div", { class: "pill-group" });
	for (const opt of entry.options) {
		const inputId = `${domId(entry.id)}-${opt.value}`;
		group.appendChild(el("input", {
			type: "radio", name: radioName(entry.id), id: inputId,
			value: opt.value, checked: opt.value === entry.default,
		}));
		group.appendChild(el("label", { for: inputId }, opt.label));
	}
	for (const flag of pillFlagsFor(entry)) {
		group.appendChild(pillFlagInput(flag));
		group.appendChild(
			el("label", { for: domId(flag.id), class: "pill-flag", title: flag.tip }, flag.label),
		);
	}
	const range = rangeEntriesFor(entry);
	if (range) {
		for (const r of range) {
			group.appendChild(el("input", { type: "hidden", id: domId(r.id), value: r.default }));
		}
		wireRange(entry, group, range);
	}
	wrap.appendChild(group);
	return wrap;
}

// An entry's `range` children (`rangeOf`), as [low end, high end], or null.
function rangeEntriesFor(entry) {
	const ends = SCHEMA.filter(e => e.rangeOf === entry.id);
	return ends.length === 2 ? ends : null;
}

// Wandom's range on Wands To Enter. While the host's `activeWhen` pill ("?") is
// lit, a number pill no longer picks a fixed count: clicks set the low end, then
// the high end, alternately, swapping if the second lands below the first.
// Equal ends mean one number, so that number becomes the fixed count and the
// range is reset; clicking the lit "?" again does the same with the host's
// default. Keyboard arrows still move the radio as usual.
function wireRange(entry, group, [low, high]) {
	let next = "low";
	const pick = (value) => {
		writeValue(low, low.default);
		writeValue(high, high.default);
		const radio = document.getElementById(`${domId(entry.id)}-${value}`);
		radio.checked = true;
		radio.dispatchEvent(new Event("change"));
	};
	group.addEventListener("click", (ev) => {
		const label = ev.target.closest("label");
		const input = label && document.getElementById(label.htmlFor);
		if (!input || input.name !== radioName(entry.id)) return;
		const value = Number(input.value);
		if (readValue(entry) !== low.activeWhen) {
			// Not in range mode: an ordinary pick, and lighting "?" starts the
			// alternation over at the low end.
			if (value === low.activeWhen) next = "low";
			return;
		}
		ev.preventDefault();
		if (value === low.activeWhen) {
			pick(entry.default);
			return;
		}
		let lo = readValue(low), hi = readValue(high);
		if (next === "low") lo = value; else hi = value;
		next = next === "low" ? "high" : "low";
		if (lo > hi) [lo, hi] = [hi, lo];
		if (lo === hi) {
			pick(lo);
			return;
		}
		writeValue(low, lo);
		writeValue(high, hi);
		document.getElementById(domId(low.id)).dispatchEvent(new Event("change"));
	});
}

// Paint the range onto its host's pills: both ends lit, the numbers between
// them a light wash, and nothing while the host is off its `activeWhen` value.
function applyRangeHighlight() {
	for (const entry of SCHEMA) {
		const range = rangeEntriesFor(entry);
		if (!range) continue;
		const [low, high] = range;
		const on = readValue(entry) === low.activeWhen;
		const lo = readValue(low), hi = readValue(high);
		for (const opt of entry.options) {
			const label = document.querySelector(`label[for="${domId(entry.id)}-${opt.value}"]`);
			if (!label) continue;
			const inRange = on && opt.value !== low.activeWhen;
			label.classList.toggle("range-end", inRange && (opt.value === lo || opt.value === hi));
			label.classList.toggle("range-mid", inRange && opt.value > lo && opt.value < hi);
		}
	}
}

// A `bool` entry with `pillOf: "<other id>"` is not a row of its own: its
// single pill rides along on that entry's group, lighting independently of
// the exclusive choice beside it. Everything else about it — flag-key bit,
// preset key, saved setting, changes summary — is an ordinary bool.
function pillFlagsFor(entry) {
	return SCHEMA.filter(e => e.pillOf === entry.id);
}

function pillFlagInput(flag) {
	return el("input", {
		type: "checkbox", name: radioName(flag.id), id: domId(flag.id),
		value: "on", checked: !!flag.default,
	});
}

// A pill group where the non-"off" pills toggle independently: check Sun,
// check Bass, check both. The value is the array of lit pill values, in
// schema order; empty means off, which is what the exclusive "Off" pill sets.
function togglePills(entry) {
	return entry.options.filter(o => o.value !== "off");
}

function toggleNode(entry, value) {
	return document.getElementById(`${domId(entry.id)}-${value}`);
}

// Keep the group coherent after any click: "off" is exclusive, and clearing
// the last lit pill falls back to "off" so the row is never blank.
function syncToggles(entry, clicked) {
	const off = toggleNode(entry, "off");
	const pills = togglePills(entry).map(o => toggleNode(entry, o.value)).filter(Boolean);
	if (clicked === "off") {
		for (const node of pills) node.checked = false;
		if (off) off.checked = true; // clicking "off" while off keeps it off
		return;
	}
	if (off) off.checked = !pills.some(node => node.checked);
}

function renderToggles(entry) {
	const wrap = el("label", { class: "select-label" });
	const icon = iconCanvas(entry);
	if (icon) wrap.appendChild(icon);
	wrap.appendChild(document.createTextNode(entry.label));
	const btn = tipBtn(entry);
	if (btn) wrap.appendChild(btn);
	const group = el("div", { class: "pill-group" });
	for (const opt of entry.options) {
		const inputId = `${domId(entry.id)}-${opt.value}`;
		const lit = opt.value === "off"
			? entry.default.length === 0
			: entry.default.includes(opt.value);
		const input = el("input", {
			type: "checkbox", name: radioName(entry.id), id: inputId,
			value: opt.value, checked: lit,
		});
		// Registered before wireListeners' listener on the same node, so the
		// group is already coherent by the time readValue runs.
		input.addEventListener("change", () => syncToggles(entry, opt.value));
		group.appendChild(input);
		group.appendChild(el("label", { for: inputId }, opt.label));
	}
	wrap.appendChild(group);
	return wrap;
}

function renderSelect(entry) {
	const wrap = el("label", {
		class: "select-label" + (entry.indent ? " sub-options" : ""),
		id: `${domId(entry.id)}-label`,
	});
	wrap.appendChild(document.createTextNode(entry.label));
	const btn = tipBtn(entry);
	if (btn) wrap.appendChild(btn);
	const select = el("select", { id: domId(entry.id) });
	for (const opt of entry.options) {
		select.appendChild(el("option", {
			value: opt.value,
			selected: opt.value === entry.default,
		}, opt.label));
	}
	wrap.appendChild(select);
	return wrap;
}

function renderRadio(entry) {
	const wrap = el("div", { class: "radio-group-vertical" + (entry.indent ? " sub-options" : "") });
	if (entry.label) {
		const header = el("div", { class: "option-header" }, entry.label);
		const btn = tipBtn(entry);
		if (btn) header.appendChild(btn);
		wrap.appendChild(header);
	}
	for (const opt of entry.options) {
		const inputId = `${domId(entry.id)}-${opt.value}`;
		const label = el("label", { class: "radio-label" });
		label.appendChild(el("input", {
			type: "radio", name: radioName(entry.id), id: inputId,
			value: opt.value, checked: opt.value === entry.default,
		}));
		label.appendChild(document.createTextNode(" " + opt.label));
		if (opt.desc) {
			label.appendChild(el("span", { class: "option-desc" }, opt.desc));
		}
		wrap.appendChild(label);
	}
	return wrap;
}

function renderItems(entry) {
	const frag = document.createDocumentFragment();
	if (entry.note) {
		frag.appendChild(el("p", { class: "note", style: "margin-bottom:0.5rem" }, entry.note));
	}
	for (let i = 0; i < entry.slots; i++) {
		const wrap = el("label", { class: "select-label" });
		wrap.appendChild(document.createTextNode(`Slot ${i + 1}`));
		const select = el("select", { id: `${domId(entry.id)}-${i}` });
		for (const opt of entry.items) {
			select.appendChild(el("option", { value: opt.value }, opt.label));
		}
		wrap.appendChild(select);
		frag.appendChild(wrap);
	}
	return frag;
}

const nesRgbCss = (byte) => {
	const [r, g, b] = NES_PALETTE[byte & 0x3F];
	return `rgb(${r},${g},${b})`;
};

// The pickable player colors: the 48 chromatic NES colors (luminance rows
// 0-3 x hue columns 1-C). Grays/blacks/whites are excluded — the palette
// scheme is derived by hue, so it needs a hue to anchor on.
function chromaticGridRows() {
	const rows = [];
	for (let row = 0; row < 4; row++) {
		const cols = [];
		for (let hue = 1; hue <= 0x0C; hue++) {
			cols.push((row << 4) | hue);
		}
		rows.push(cols);
	}
	return rows;
}

function renderNesColor(entry) {
	const wrap = el("div", { class: "nescolor-block" + (entry.indent ? " sub-options" : "") });
	const header = el("div", { class: "option-header" }, entry.label);
	const btn = tipBtn(entry);
	if (btn) header.appendChild(btn);
	wrap.appendChild(header);

	// "Random" tile first — the default.
	const randId = `${domId(entry.id)}-rand`;
	wrap.appendChild(el("input", {
		type: "radio", name: radioName(entry.id), id: randId,
		value: "rand", checked: entry.default == null, class: "nescolor-input",
	}));
	wrap.appendChild(el("label", { for: randId, class: "nescolor-random" }, "Random"));

	const grid = el("div", { class: "nescolor-grid" });
	for (const rowBytes of chromaticGridRows()) {
		for (const byte of rowBytes) {
			const hex = byte.toString(16).toUpperCase().padStart(2, "0");
			const inputId = `${domId(entry.id)}-${hex}`;
			grid.appendChild(el("input", {
				type: "radio", name: radioName(entry.id), id: inputId,
				value: String(byte), checked: entry.default === byte, class: "nescolor-input",
			}));
			grid.appendChild(el("label", {
				for: inputId, class: "nescolor-swatch",
				style: `background:${nesRgbCss(byte)}`,
				title: `$${hex}`,
			}));
		}
	}
	wrap.appendChild(grid);
	return wrap;
}

const RENDERERS = {
	bool: renderBool,
	tri: renderTri,
	toggles: renderToggles,
	select: renderSelect,
	radio: renderRadio,
	items: renderItems,
	nescolor: renderNesColor,
};

// A mode-specific option carries a badge in its own row — "Maze only",
// "Forced on by World Maze" — so the rule is legible where the control is,
// rather than only in a note at the top of a section. It renders empty and
// hidden; `applyModeStates` fills it in for whichever mode the form is in.
function modeBadge(entry) {
	if (!isForceable(entry) && !entry.mode) return null;
	return el("span", { class: "opt-badge", id: `badge-${entry.id}`, hidden: true });
}

function renderEntry(entry) {
	const r = RENDERERS[entry.type];
	if (!r) throw new Error(`Unknown schema type: ${entry.type}`);
	const node = r(entry);
	const badge = modeBadge(entry);
	if (badge) {
		// Before the pills, so it reads as part of the label rather than as
		// another choice on the right-hand side.
		const group = node.querySelector?.(".pill-group");
		if (group) node.insertBefore(badge, group);
		else node.appendChild?.(badge);
	}
	const block = tipBlock(entry);
	if (!block) return node;
	const frag = document.createDocumentFragment();
	frag.appendChild(node);
	frag.appendChild(block);
	return frag;
}

// --- Public API ---

export function renderOptions(rootEl, hosts = {}) {
	for (const group of GROUPS) {
		const fieldset = el("fieldset", { class: "section", id: `group-${group.id}` });
		fieldset.appendChild(el("legend", {}, group.label));
		if (group.note) {
			fieldset.appendChild(el("p", { class: "note group-note" }, group.note));
		}
		if (group.noteRows) {
			fieldset.appendChild(el("dl", { class: "note group-note note-rows" },
				...group.noteRows.flatMap(([term, text]) => [el("dt", {}, term), el("dd", {}, text)])));
		}
		if (group.link) {
			fieldset.appendChild(el("p", { class: "note group-note" },
				el("a", { href: group.link.href }, group.link.label)));
		}
		const entries = SCHEMA.filter(s => s.group === group.id && !s.host && !s.pillOf && !s.rangeOf);
		const runs = group.subgroups
			? group.subgroups.map(sub => [sub.label, entries.filter(e => e.subgroup === sub.id)])
			: [[null, entries]];
		for (const [label, run] of runs) {
			if (label) fieldset.appendChild(el("h3", { class: "subgroup-label" }, label));
			for (const entry of run) {
				fieldset.appendChild(renderEntry(entry));
			}
		}
		rootEl.appendChild(fieldset);
	}
	for (const entry of SCHEMA) {
		if (!entry.host) continue;
		const host = hosts[entry.host];
		if (!host) {
			console.warn(`Schema entry ${entry.id} expects host ${entry.host}, none provided`);
			continue;
		}
		host.appendChild(renderEntry(entry));
	}
}

export function readValue(entry) {
	switch (entry.type) {
		case "range": {
			const node = document.getElementById(domId(entry.id));
			return node ? Number(node.value) : entry.default;
		}
		case "bool": {
			if (entry.pillOf) {
				const node = document.getElementById(domId(entry.id));
				return node ? node.checked : entry.default;
			}
			const checked = document.querySelector(`input[name="${radioName(entry.id)}"]:checked`);
			return checked ? checked.value === "on" : entry.default;
		}
		case "tri":
		case "radio": {
			const checked = document.querySelector(`input[name="${radioName(entry.id)}"]:checked`);
			const v = checked?.value ?? entry.default;
			return entry.numeric ? Number(v) : v;
		}
		case "toggles": {
			const pills = togglePills(entry).map(o => toggleNode(entry, o.value));
			if (pills.every(node => !node)) return entry.default; // not rendered yet
			return togglePills(entry)
				.filter(o => toggleNode(entry, o.value)?.checked)
				.map(o => o.value);
		}
		case "select": {
			const v = document.getElementById(domId(entry.id))?.value ?? entry.default;
			return entry.numeric ? Number(v) : v;
		}
		case "items": {
			const out = [];
			for (let i = 0; i < entry.slots; i++) {
				const v = Number(document.getElementById(`${domId(entry.id)}-${i}`)?.value ?? 0);
				if (v > 0) out.push(v);
			}
			return out;
		}
		case "nescolor": {
			const checked = document.querySelector(`input[name="${radioName(entry.id)}"]:checked`);
			if (!checked || checked.value === "rand") return null;
			return Number(checked.value);
		}
	}
}

export function writeValue(entry, value) {
	if (value === undefined) return;
	switch (entry.type) {
		case "range": {
			const node = document.getElementById(domId(entry.id));
			if (node) node.value = String(value);
			break;
		}
		case "bool": {
			if (entry.pillOf) {
				const node = document.getElementById(domId(entry.id));
				if (node) node.checked = !!value;
				break;
			}
			const target = !!value ? "on" : "off";
			const e = document.querySelector(`input[name="${radioName(entry.id)}"][value="${target}"]`);
			if (e) e.checked = true;
			break;
		}
		case "tri":
		case "radio": {
			const e = document.querySelector(`input[name="${radioName(entry.id)}"][value="${value}"]`);
			if (e) e.checked = true;
			break;
		}
		case "toggles": {
			// Tolerates a bare string as well as a list so a hand-edited or
			// older payload ("sun") still applies.
			const want = Array.isArray(value) ? value : [value];
			for (const opt of entry.options) {
				const node = toggleNode(entry, opt.value);
				if (node) node.checked = opt.value === "off"
					? want.length === 0
					: want.includes(opt.value);
			}
			break;
		}
		case "select": {
			const e = document.getElementById(domId(entry.id));
			if (e) e.value = String(value);
			break;
		}
		case "items": {
			const arr = Array.isArray(value) ? value : [];
			for (let i = 0; i < entry.slots; i++) {
				const e = document.getElementById(`${domId(entry.id)}-${i}`);
				if (e) e.value = String(arr[i] ?? 0);
			}
			break;
		}
		case "nescolor": {
			const target = value == null ? "rand" : String(value);
			const e = document.querySelector(`input[name="${radioName(entry.id)}"][value="${target}"]`);
			if (e) e.checked = true;
			break;
		}
	}
}

export function getOptions() {
	const out = { ...CONSTANT_FIELDS };
	const mode = currentMode();
	for (const entry of SCHEMA) {
		// An option the current mode makes inert sends its default, not what its
		// greyed-out control still shows. This is the load-bearing half of
		// `mode`: disabling an input does not stop `readValue` reading it, so
		// without this a stale World Count would still set a maze's spine.
		out[entry.id] = isInert(entry, mode) ? entry.default : readValue(entry);
	}
	return out;
}

// Walk the schema, return the entries whose current value differs from
// the schema default. Used by the changes-summary UI in the control panel.
export function getChangedFields() {
	const changed = [];
	const mode = currentMode();
	for (const entry of SCHEMA) {
		// Inert in this mode: it changes nothing about the seed, so listing it
		// as a change would be a lie of the same kind the badges exist to stop.
		if (isInert(entry, mode)) continue;
		const current = readValue(entry);
		if (!valuesEqual(current, entry.default)) {
			changed.push({ entry, current });
		}
	}
	return changed;
}

function valuesEqual(a, b) {
	if (Array.isArray(a) && Array.isArray(b)) {
		return a.length === b.length && a.every((v, i) => v === b[i]);
	}
	return a === b;
}

// Human-readable rendering of a field value for the changes summary.
export function formatValue(entry, value) {
	switch (entry.type) {
		case "bool": return value ? "ON" : "OFF";
		case "tri":
		case "radio":
		case "select": {
			const opt = entry.options.find(o => o.value === value);
			return opt ? opt.label : String(value);
		}
		case "toggles": {
			if (!Array.isArray(value) || value.length === 0) return "OFF";
			return value
				.map(v => entry.options.find(o => o.value === v)?.label ?? v)
				.join(" + ");
		}
		case "items": {
			if (!Array.isArray(value) || value.length === 0) return "(none)";
			return value.map(v => {
				const opt = entry.items.find(o => o.value === v);
				return opt ? opt.label : String(v);
			}).join(", ");
		}
		case "nescolor": {
			if (value == null) return "Random";
			return "$" + value.toString(16).toUpperCase().padStart(2, "0");
		}
		default: return String(value);
	}
}

export function getOptionsJson() {
	return JSON.stringify(getOptions());
}

// Apply a decoded flag-key payload back to the DOM. Skips non-flag-key
// fields (palettes, palette_themed, remove_flashing, skip_rom_validation) so applying a
// shared key doesn't clobber the user's local cosmetic / ROM choices.
export function applyOptions(opts) {
	clearForcedMemo();
	for (const entry of SCHEMA) {
		if (!entry.inFlagKey) continue;
		writeValue(entry, opts[entry.id]);
	}
}

export function applyEnabledWhen() {
	applyForcedValues();
	for (const entry of SCHEMA) {
		if (!entry.enabledWhen) continue;
		// A list of conditions means "any of them" — Special Suits has two
		// hosts, Wild Suit Blocks and Big ? Blocks, and either one will do.
		const conditions = Array.isArray(entry.enabledWhen)
			? entry.enabledWhen : [entry.enabledWhen];
		const enabled = conditions.some(condition => Object.entries(condition).every(
			([id, want]) => {
				const e = SCHEMA.find(s => s.id === id);
				if (!e) return false;
				const v = readValue(e);
				// A list means "any of these" — deja_vu_forts rides on two of
				// its host's three states, not one.
				return Array.isArray(want) ? want.includes(v) : v === want;
			},
		));
		// A pill that cannot be lit is not lit: turning its host off clears it,
		// so the row never shows a flag that changes nothing.
		if (!enabled && entry.pillOf) writeValue(entry, false);
		applyEntryEnabled(entry, enabled);
	}
	// Last, so the mode wins: it forces values that `enabledWhen` reads (the
	// maze pins World Order on, which is what un-greys the row beside it), and
	// an option the mode has made inert must stay greyed whatever its host says.
	applyModeStates();
	applyPillFlavors();
}

// A pill's `flavorWhenOn` shows while the pill is lit, and a row's
// `flavorWhen` while its one value is picked. A row's `noteWhen` shows while
// the option it names holds its value. A row's `warnWhenOn`
// shows while the row is on and, with `warnWithVisualPatch`, only while one of
// those re-skins is picked. The visual-patch radio is app.js's, so app.js calls
// this when it changes.
export function applyPillFlavors() {
	applyRangeHighlight();
	const visualPatch = document.querySelector('input[name="visual-patch"]:checked')?.value ?? "";
	for (const entry of SCHEMA) {
		if (entry.flavorWhen) {
			const span = document.getElementById(`${domId(entry.id)}-flavor`);
			if (span) span.hidden = readValue(entry) !== entry.flavorWhen.value;
		}
		if (entry.flavorWhenOn) {
			const span = document.getElementById(`${domId(entry.id)}-flavor`);
			if (span) span.hidden = !readValue(entry);
		}
		if (entry.noteWhen) {
			const span = document.getElementById(`${domId(entry.id)}-note`);
			const host = SCHEMA.find(s => s.id === entry.noteWhen.option);
			// The value the generator will get: a maze-only host is its default
			// outside maze mode, whatever its switch shows.
			const value = host && (isInert(host, currentMode()) ? host.default : readValue(host));
			if (span) span.hidden = !host || value !== entry.noteWhen.value;
		}
		if (entry.warnWhenOn) {
			const span = document.getElementById(`${domId(entry.id)}-warn`);
			const patchOk = !entry.warnWithVisualPatch || entry.warnWithVisualPatch.includes(visualPatch);
			if (span) span.hidden = !(readValue(entry) && patchOk);
		}
	}
}

function applyEntryEnabled(entry, enabled) {
	const ids = entryDomIds(entry);
	for (const id of ids) {
		const elNode = document.getElementById(id);
		if (!elNode) continue;
		elNode.disabled = !enabled;
		if (entry.pillOf) {
			// Its wrapper is the host's pill group — greying that out would
			// grey out the choice it rides on. Only its own label dims.
			elNode.nextElementSibling?.classList.toggle("pill-disabled", !enabled);
			// Some pills only mean anything beside one host value, and are
			// shown only there rather than greyed everywhere else.
			if (entry.hideWhenDisabled) {
				elNode.hidden = !enabled;
				if (elNode.nextElementSibling) elNode.nextElementSibling.hidden = !enabled;
			}
			continue;
		}
		// Walk up to the row that wraps the whole option — its label, or the
		// vertical group for the types that have no single label.
		//
		// `.pill-group` used to be in this list, and since `closest` matches the
		// NEAREST ancestor rather than the first selector listed, a pill entry
		// always landed the class on the group div — which no rule styles. So
		// "greyed out" greyed nothing out for every pill option on the page; the
		// pills just quietly stopped responding. The class belongs on the row,
		// where `.select-label.disabled` dims it and the badge explains it.
		const wrap = elNode.closest("label, .radio-group-vertical");
		if (wrap) wrap.classList.toggle("disabled", !enabled);
	}
}

function entryDomIds(entry) {
	switch (entry.type) {
		case "range":
		case "select":
			return [domId(entry.id)];
		case "bool":
			if (entry.pillOf) return [domId(entry.id)];
			return BOOL_OPTIONS.map(o => `${domId(entry.id)}-${o.value}`);
		case "tri":
		case "radio":
		case "toggles":
			return entry.options.map(o => `${domId(entry.id)}-${o.value}`);
		case "items":
			return Array.from({ length: entry.slots }, (_, i) => `${domId(entry.id)}-${i}`);
		case "nescolor": {
			const ids = [`${domId(entry.id)}-rand`];
			for (let row = 0; row < 4; row++) {
				for (let hue = 1; hue <= 0x0C; hue++) {
					const hex = ((row << 4) | hue).toString(16).toUpperCase().padStart(2, "0");
					ids.push(`${domId(entry.id)}-${hex}`);
				}
			}
			return ids;
		}
		default:
			return [];
	}
}

// Tag each bool / tri row with an `opt-on` (warm) or `opt-maybe` (cool) class
// so CSS can give the row a tinted background. For tris, "off" is neutral and
// every other state is `opt-on` except for "maybe" which gets its own variant.
export function applyRowStates() {
	for (const entry of SCHEMA) {
		if (!["bool", "tri", "toggles"].includes(entry.type)) continue;
		if (entry.pillOf) continue; // no row of its own — its host tints for it
		const ids = entryDomIds(entry);
		const first = document.getElementById(ids[0]);
		if (!first) continue;
		const wrap = first.closest("label");
		if (!wrap) continue;
		const value = readValue(entry);
		let on = false, maybe = false;
		if (entry.type === "bool" && entry.pills) {
			// Named pills read as Shuffle / Wild, not off / on.
			on = value === false;
			maybe = value === true;
		} else if (entry.type === "bool") {
			on = value === true;
		} else if (entry.type === "toggles") {
			on = Array.isArray(value) && value.length > 0;
		} else if (value === "maybe" || value === "wild") {
			// "wild" and "maybe" share the cool violet — both mean "the seed picks
			// something spicier than the plain shuffle / on baseline".
			maybe = true;
		} else if (value !== "off") {
			on = true;
		}
		wrap.classList.toggle("opt-on", on);
		wrap.classList.toggle("opt-maybe", maybe);
	}
}

// Wire one universal change listener that fires on every schema-driven input.
export function wireListeners(onChange) {
	for (const entry of SCHEMA) {
		for (const id of entryDomIds(entry)) {
			const node = document.getElementById(id);
			if (!node) continue;
			node.addEventListener("change", () => {
				applyEnabledWhen();
				applyRowStates();
				onChange(entry);
			});
		}
	}
}

// --- Persistence (localStorage) ---
//
// Uses DOM ids as keys so existing user settings written by the pre-refactor
// version still restore. Only writes/reads schema-driven inputs; non-schema
// state (output format, ROM, visual patch) is handled by app.js.

const SETTINGS_KEY = "smb3r-settings";

export function saveSettings() {
	try {
		const settings = {};
		for (const entry of SCHEMA) {
			const v = readValue(entry);
			if (entry.type === "bool" && !entry.pillOf) {
				settings[`radio:${radioName(entry.id)}`] = v ? "on" : "off";
			} else if (entry.type === "toggles") {
				// Own key prefix: the value is a list, which no single input
				// carries. Stored as JSON so restore gets an array back.
				settings[`toggles:${radioName(entry.id)}`] = JSON.stringify(v);
			} else if (entry.type === "tri" || entry.type === "radio") {
				settings[`radio:${radioName(entry.id)}`] = v;
			} else if (entry.type === "nescolor") {
				settings[`radio:${radioName(entry.id)}`] = v == null ? "rand" : String(v);
			} else if (entry.type === "items") {
				for (let i = 0; i < entry.slots; i++) {
					const node = document.getElementById(`${domId(entry.id)}-${i}`);
					if (node) settings[node.id] = node.value;
				}
			} else {
				settings[domId(entry.id)] = String(v);
			}
		}
		// Static radios that live outside the schema (rendered/managed by app.js).
		for (const name of ["output-format", "visual-patch"]) {
			const el = document.querySelector(`input[name="${name}"]:checked`);
			if (el) settings[`radio:${name}`] = el.value;
		}
		localStorage.setItem(SETTINGS_KEY, JSON.stringify(settings));
	} catch (_) {}
}

export function restoreSettings() {
	try {
		const raw = localStorage.getItem(SETTINGS_KEY);
		if (!raw) return;
		const settings = JSON.parse(raw);
		for (const [key, val] of Object.entries(settings)) {
			if (key.startsWith("toggles:")) {
				const name = key.slice(8);
				const entry = SCHEMA.find(e => e.type === "toggles" && radioName(e.id) === name);
				if (!entry) continue;
				let parsed;
				try { parsed = JSON.parse(val); } catch (_) { parsed = val; }
				// Pre-Bass settings stored the combined value as "both".
				if (parsed === "both") parsed = ["sun", "lakitu"];
				writeValue(entry, parsed);
			} else if (key.startsWith("radio:")) {
				const name = key.slice(6);
				const elNode = document.querySelector(`input[name="${name}"][value="${val}"]`);
				if (elNode) elNode.checked = true;
				if (elNode) continue;
				// Legacy: a field that used to be a bool and is now a toggle
				// group (wild_injections). "on" meant the pool as it stood
				// then — sun and lakitu, before Boss Bass joined.
				const promoted = SCHEMA.find(e => e.type === "toggles" && radioName(e.id) === name);
				if (promoted) writeValue(promoted, val === "on" ? ["sun", "lakitu"] : []);
			} else {
				const elNode = document.getElementById(key);
				if (elNode) {
					if (elNode.type === "checkbox") elNode.checked = val === true || val === "true";
					else elNode.value = val;
					continue;
				}
				// Legacy: pre-pill bool settings stored under `domId(entry.id)` → true/false.
				// Route them through writeValue so the new radio UI picks them up.
				const legacy = SCHEMA.find(e => e.type === "bool" && domId(e.id) === key);
				if (legacy) writeValue(legacy, val === true || val === "true");
			}
		}
	} catch (_) {}
}

// --- Parity check ---
//
// At load time, compare schema field ids against the Rust source-of-truth
// (via wasm `default_options_json`). Any drift is shouted via console.error
// so the developer notices on the next refresh.

export function assertSchemaParity(wasmDefaultsJson, flagKeyFieldsJson) {
	let defaults;
	try {
		defaults = JSON.parse(wasmDefaultsJson);
	} catch (e) {
		console.error("Schema parity: could not parse wasm defaults", e);
		return;
	}
	const schemaIds = new Set(SCHEMA.map(s => s.id));
	const wasmIds = new Set(Object.keys(defaults));
	// Hardcoded fields are ours to set, not user-facing — exclude from the diff
	for (const c of Object.keys(CONSTANT_FIELDS)) wasmIds.delete(c);
	const missingInJs = [...wasmIds].filter(id => !schemaIds.has(id));
	const missingInRust = [...schemaIds].filter(id => !wasmIds.has(id));
	if (missingInJs.length || missingInRust.length) {
		console.error("Options schema drift detected", { missingInJs, missingInRust });
	}

	// `inFlagKey` used to be documentation — nothing checked it, so an option
	// marked shareable that Rust didn't actually encode would have been
	// invisible. It drives applyOptions and applyPreset, so a wrong marking
	// means a shared key silently doesn't apply that option. Rust reports what
	// it encodes; anything that disagrees is a bug on one side or the other.
	if (!flagKeyFieldsJson) return;
	let encoded;
	try {
		encoded = new Set(JSON.parse(flagKeyFieldsJson));
	} catch (e) {
		console.error("Schema parity: could not parse the flag-key field list", e);
		return;
	}
	// Truthiness, not `!== false`, because that's what applyOptions and
	// applyPreset test — an entry that just forgets the marking is skipped by
	// them, so it should be reported here too.
	const claimedButNotEncoded = SCHEMA
		.filter(e => e.inFlagKey && !encoded.has(e.id))
		.map(e => e.id);
	const encodedButNotClaimed = SCHEMA
		.filter(e => !e.inFlagKey && encoded.has(e.id))
		.map(e => e.id);
	if (claimedButNotEncoded.length || encodedButNotClaimed.length) {
		console.error("inFlagKey drift detected", { claimedButNotEncoded, encodedButNotClaimed });
	}
}

// --- Round-trip self-test ---
//
// Take the current options, encode to flag key via WASM, decode back, and
// diff. Catches "I added a JS schema entry but forgot the Rust flag-key
// bits" or vice versa, without anyone having to run cargo test.

export function selfTestRoundTrip(encode, decode) {
	try {
		const before = getOptions();
		const onlyFlagKey = Object.fromEntries(
			Object.entries(before).filter(([k]) => {
				const e = SCHEMA.find(s => s.id === k);
				return !e || e.inFlagKey !== false;
			}),
		);
		const key = encode(JSON.stringify(before));
		const decoded = JSON.parse(decode(key));
		const drift = [];
		for (const [k, v] of Object.entries(onlyFlagKey)) {
			if (k in decoded && JSON.stringify(decoded[k]) !== JSON.stringify(v)) {
				drift.push({ field: k, before: v, after: decoded[k] });
			}
		}
		if (drift.length) {
			console.error("Flag-key round-trip drift", drift);
		}
	} catch (e) {
		console.error("Self-test failed", e);
	}
}
