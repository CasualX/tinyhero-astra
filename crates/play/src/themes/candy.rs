//! Candy Cane Lane. Original walls used up to three rows of artwork to
//! illustrate height. Most walls block movement at the bottom row, but
//! some have passages hidden behind uninterrupted icing.
use super::*;
use cvmath::Vec2f;
use models::{
	Mesh,
	candy::{canes, displays, furniture, gumdrop_glaze, pastry, polish},
};
use std::f32::consts::{PI, TAU};

mod scenery;

pub(super) const GRASS: u16 = 52;
pub(super) const CARAMEL: u16 = 139;
const SYRUP: u16 = 114;
pub(super) const MINT: u16 = 706;
pub(super) const BERRY: u16 = 820;
const SPONGE: u16 = 798;
pub(super) const ICE: u16 = 963;
const WALL_HEIGHT: f32 = 1.88;
const CREAM: u32 = 0xffedc1;
const COCOA: u32 = 0x61243b;
const RED: u32 = 0xef2757;
const PINK: u32 = 0xff8bcc;
const BLUE: u32 = 0x63e5ef;
const SPRINKLES: [u32; 6] = [RED, 0xffac20, 0xffefd6, 0x793dd5, 0x11a3be, 0x73ea64];
const X: Vec3f = Vec3f::X;
const Y: Vec3f = Vec3f::Y;
const Z: Vec3f = Vec3f::Z;

/// Visual depth above the walking surface. Share each corner with all
/// four touching tiles so the raised mesh tapers into the painted shore.
pub(crate) struct Caramel([f32; 4]);

impl Caramel {
	pub const DEPTH: f32 = 0.18;

	pub fn new(tile: Tile<'_>) -> Self {
		let wet = |x, y| {
			[(0, 0, 1), (-1, 0, 2), (-1, -1, 4), (0, -1, 8)].into_iter().all(|(dx, dy, bit)| {
				tile.neighbor(x + dx, y + dy)
					.is_some_and(|n| n.bits & thcore::TileAttr::FRICTION != 0 && n.grass_corners() & bit == 0)
			}) as u8 as f32
		};
		Self([wet(0, 0), wet(1, 0), wet(1, 1), wet(0, 1)])
	}

	pub fn tapered(&self) -> bool {
		self.0.iter().any(|&v| v != self.0[0])
	}

	pub fn depth(&self, uv: Vec2f) -> f32 {
		let [a, b, c, d] = self.0;
		let wet = (a + (b - a) * uv.x) * (1. - uv.y) + (d + (c - d) * uv.x) * uv.y;
		let t = ((wet - 0.34) / 0.42).clamp(0., 1.);
		Self::DEPTH * t * t * (3. - 2. * t)
	}

	pub fn contains(level: &Level, p: Vec2f) -> bool {
		level.world == 1 && level.terrain.bits(p) & thcore::TileAttr::FRICTION != 0
	}

	pub fn at(level: &Level, p: Vec2f) -> f32 {
		if !Self::contains(level, p) {
			return 0.;
		}
		Self::new(Tile::new(level, p.x as usize, p.y as usize)).depth(Vec2f(p.x.fract(), p.y.fract()))
	}
}

// These passable tiles also occur as the painted tops of ordinary walls.
// Only continue a wall through a run of matching icing or where an upright
// meets the painted rows of a cross wall. The floor keeps its original links.
pub(super) fn false_wall(t: Tile<'_>) -> Option<u16> {
	let row = |dy| t.neighbor(0, dy).map(|n| n.id);
	match t.id {
		686 | 690 | 796 if row(-1) == Some(t.id) || row(1) == Some(t.id) => Some(if t.id == 796 { BERRY } else { MINT }),
		668 | 687 | 688 => {
			let cap = if t.id == 668 { 0 } else { -1 };
			match (row(cap - 1), row(cap), row(cap + 1), row(cap + 2)) {
				(Some(706 | 783 | 820), Some(668), Some(687 | 688), Some(707 | 708)) => Some(MINT),
				_ => None,
			}
		}
		798 if row(-1) == Some(753) && row(1) == Some(818) => Some(BERRY),
		_ => None,
	}
}

pub(super) fn build(t: Tile<'_>) -> Style {
	let base = t.base();
	let floor = t.level.terrain.floor.patch(t.x, t.y);
	let lawn = Style { top: GRASS, height: 0., bevel: 0., detail: None, ..base };
	let ice = Style { top: ICE, side: SPONGE, ..lawn };
	match t.id {
		// All sticky pieces, including the painted rims, carry friction.
		_ if t.bits & thcore::TileAttr::FRICTION != 0 => Style { top: CARAMEL, ..lawn },
		// The licorice deck crosses a continuous river. Its end caps
		// sit on the same grass as the old painted shoreline tiles.
		13..=16 | 33..=36 | 53..=56 => Style { top: SYRUP, height: CHOCOLATE_WATERLINE, ..lawn },
		90..=95 | 110 | 112..=113 | 115 | 130..=135 => lawn,
		107 => Style { detail: Some((Tree, 1.35)), ..lawn },
		0..=51 | 53..=68 | 81..=83 | 86..=88 | 101..=103 | 106 | 108 => lawn,
		121..=129 | 141..=149 | 161..=167 | 185..=187 | 215 | 234 | 236 | 255 => lawn,
		250..=252 | 270..=272 | 290..=292 => lawn,
		// The multi-tile ice creams and bonbons have solid bases only.
		310..=311 | 329..=332 | 349..=352 | 369..=372 | 389..=392 | 433..=435 | 453..=455 => ice,
		// The back row of each dresser replaces the artwork for the wall behind it.
		566 | 567 => {
			let top = if t.neighbor(0, -2).is_some_and(|n| n.id == 668) { MINT } else { BERRY };
			Style { height: WALL_HEIGHT, side: SPONGE, top, bevel: 0.19, detail: None }
		}
		// Furniture spans several tiles. Only the anchor emits a model.
		302..=472 | 489..=492 | 500..=600 => lawn,
		// One arched hearth replaces the entire six-cell fireplace.
		677..=679 | 697..=699 => lawn,
		// The waist-high sides of a flight stand on its stepped foundations.
		708 | 709 | 788 | 789 | 808 if floor.center() > 0. => {
			Style { height: 0.72, side: SPONGE, top: MINT, bevel: 0.09, detail: None }
		}
		601..=899 => {
			let top = if !t.solid() {
				let Some(icing) = false_wall(t) else { return lawn };
				icing
			} else if matches!(t.id, 733 | 737 | 740 | 753 | 757 | 760 | 808 | 813 | 816..=820 | 833 | 836 | 853 | 856 | 860 | 863 | 868..=880 | 893..=899)
			{
				BERRY
			} else {
				MINT
			};
			let has_lamp = if matches!(t.id, 818 | 788) { t.x % 13 == 6 } else { t.seed() % 41 == 1 };
			let detail = has_lamp.then_some((Lamp, 0.84));
			Style { height: WALL_HEIGHT, side: SPONGE, top, bevel: 0.19, detail }
		}
		// North-facing overhangs were drawn on the grass and a few
		// stray step tiles were used to fill the corners of the rink.
		ICE | 1034 if floor.center() == 0. => lawn,
		917..=920 | 937..=940 | 958 | 959 | ICE | 978 | 997..=999 | 1017..=1019 => ice,
		922 | 924 | 962 | 964 | 982 | 984 => ice,
		901..=905 | 921 | 925 | 968 | 1082 | 1085 | 1102 | 1105 | 1112..=1116 => lawn,
		1032..=1034 | 1052..=1054 | 1072..=1074 | 1092..=1094 => Style { top: MINT, side: SPONGE, ..lawn },
		928 | 961 | 965 | 981 | 985 | 1001..=1005 | 1031 | 1035 | 1042..=1045 | 1083..=1084 | 1088 | 1090 | 1103..=1104 => {
			Style { height: 0.22, side: SPONGE, top: MINT, bevel: 0.08, detail: None }
		}
		_ => base,
	}
}

pub(super) fn decorate(t: Tile<'_>, style: Style, m: &mut Mesh) {
	let seed = t.seed();
	if let Some((display, scale)) = scenery::display(t) {
		display.draw(m, seed, scale);
		return;
	}
	if matches!(style.top, MINT | BERRY) && style.height > 0. {
		polish(m, |m| sprinkles(m, seed, style.height));
		if scenery::shop(t) {
			displays::counter(m, seed);
		}
		if style.height == WALL_HEIGHT && style.detail.is_none() && (t.x + t.y * 3) % 13 == 3 {
			displays::rosette(m, Z * style.height);
		}
	}
	match t.id {
		13..=16 | 18..=19 | 33..=36 | 38..=39 | 53..=56 | 58..=59 => polish(m, |m| {
			licorice(m, t.id);
			// Mark the first solid post beside each end cap. The double
			// span at the start of 2-3 shares its middle seam.
			if matches!(t.id, 14 | 15 | 54 | 55) {
				let end = if t.id % 20 == 14 { -1 } else { 1 };
				let outside = if t.id < 53 { -1 } else { 1 };
				if t.neighbor(end, 0).is_some_and(|a| matches!(a.id, 18 | 19 | 58 | 59))
					&& !t.neighbor(0, outside).is_some_and(|a| matches!(a.id, 14 | 15 | 54 | 55))
				{
					displays::peppermint_post(m);
				}
			}
		}),
		10 | 922 => gumdrop(m, 0xffc928),
		11 => gumdrop(m, 0x22e7dc),
		12 | 924 => gumdrop(m, 0x485cf6),
		30 | 962 => gumdrop(m, 0x9744ed),
		31 | 964 => gumdrop(m, 0x63e521),
		32 | 984 => gumdrop(m, 0xf92953),
		50 | 982 => gumdrop(m, 0xff7725),
		51 => gumdrop(m, 0xff44b9),
		215 | 234 | 236 | 255 => gumdrop(m, SPRINKLES[(seed % 6) as usize]),
		142 | 145 | 148 => citrus(
			m,
			match t.id {
				142 => 0xff8224,
				145 => 0xffcc18,
				_ => 0xa2df14,
			},
		),
		166 => pastry::cookie(m, seed),
		270 => polish(m, |m| pastry::caramel(m, seed)),
		373 | 375 | 377 | 413 | 415 | 417 => polish(m, |m| pastry::bonbon(m, t.id)),
		430 => sandwich(m, (X + Y) * 0.5),
		442 | 453 => ice_cream(
			m,
			if t.id == 453 {
				0xb272ff
			} else if t.neighbor(0, -2).is_some_and(|a| a.id == 406) {
				BLUE
			} else {
				PINK
			},
		),
		490 | 550 => furniture::bench(m),
		510 => {
			let p = X * 0.5 + Y * 0.435;
			furniture::pedestal(m, p);
			sandwich(m, p + Z * 0.68);
		}
		554 => furniture::bed(m),
		520 => furniture::bedside_drop(m, 0x7ce51e),
		539 | 560 => furniture::bedside_drop(m, 0xff2444),
		600 => furniture::bedside_drop(m, 0xa43dff),
		586 => furniture::dresser(m),
		82 | 998 => polish(m, canes::pair),
		678 => furniture::fireplace(m),
		1031 => gumdrop(m, PINK),
		1035 => gumdrop(m, 0xff8625),
		1033 | 1053 | 1073 | 1093 => {
			let patch = t.level.terrain.floor.patch(t.x, t.y);
			stairs(m, patch.north - patch.south);
		}
		_ => {}
	}
}

fn sprinkles(m: &mut Mesh, seed: u32, h: f32) {
	// A contrasting scatter of candy sprinkles on top of each cake.
	for i in 0..2 {
		let k = seed.rotate_left(15 * i);
		let angle = TAU * (k % 37) as f32 / 37.;
		let dir = X * angle.cos() + Y * angle.sin();
		let p = Vec3f(i as f32 * 0.34 - 0.22 + ((k >> 15) % 11) as f32 * 0.01, ((k / 37) % 45) as f32 * 0.01 - 0.22, h + 0.008);
		let (along, across) = (dir * (0.074 + ((k >> 22) % 8) as f32 * 0.004), dir.cross(Z) * 0.036);
		let ridge = p + Z * 0.038;
		let color = SPRINKLES[(k % 6) as usize];
		for edge in [p + across, p - across] {
			m.quad([edge - along, edge + along, ridge + along, ridge - along], color);
		}
		for tip in [along, -along] {
			m.triangle([p + tip - across, p + tip + across, ridge + tip], color);
		}
	}
}

// A three-tile-wide flight rises 0.6 units per tile. The smooth walking
// plane runs just underneath the treads, even at their rounded noses.
fn stairs(m: &mut Mesh, rise: f32) {
	let edge = X * 1.5;
	for step in 0..4 {
		let y = step as f32 * 0.25 - 0.5;
		let back = Y * y - Z * (rise * y);
		let lip = back + Y * 0.22 - Z * 0.025;
		let nose = back + Y * 0.25 - Z * 0.055;
		let base = back + Y * 0.25 - Z * (rise * 0.25);
		let seam = nose - Z * 0.038;
		for (a, b, color) in [(back, lip, 0x85faff), (lip, nose, 0xd9ffff), (nose, seam, BLUE), (seam, base, COCOA)] {
			m.quad([a - edge, a + edge, b + edge, b - edge], color);
		}
		for side in [edge, -edge] {
			m.quad([back + side, lip + side, nose + side, base + side], BLUE);
		}
	}
}

fn gumdrop(m: &mut Mesh, color: u32) {
	// Thousands of these make up the maze in area three.
	let first = m.triangles.len();
	m.lathe(Vec3f::ZERO, 7, &[(-0.07, 0.45, color), (0.54, 0.38, color), (0.77, 0.23, color), (0.81, 0., 0)]);
	gumdrop_glaze(m, first, Vec3f::ZERO, 0.45, 0.81);
}

fn citrus(m: &mut Mesh, color: u32) {
	// Upright citrus slices, alternating colored segments and pale pith.
	let point = |i: f32| {
		let a = i * PI / 12.;
		X * a.cos() + Z * a.sin()
	};
	for i in 0..12 {
		let a = point(i as f32);
		let b = point(i as f32 + 1.);
		let front = Y * 0.36;
		m.quad([a * 1.39 - front, b * 1.39 - front, b * 1.39 + front, a * 1.39 + front], color);
		m.quad([a * 1.39 + front, b * 1.39 + front, b * 1.22 + front, a * 1.22 + front], CREAM);
		m.triangle([front, a * 1.22 + front, b * 1.22 + front], color);
		if i % 2 == 0 {
			m.triangle(
				[front + Y * 0.01, (front + Y * 0.01) + a * 1.22, (front + Y * 0.01) + point(i as f32 + 0.16) * 1.22],
				CREAM,
			);
		}
	}
}

fn sandwich(m: &mut Mesh, p: Vec3f) {
	m.lathe(
		p,
		16,
		&[
			(-0.12, 0.91, COCOA),
			(0.22, 0.93, CREAM),
			(0.44, 0.91, COCOA),
			(0.66, 0.91, 0x391933),
			(0.7, 0.82, 0x391933),
			(0.7, 0., 0),
		],
	);
	// Waffle imprint on each chocolate disc.
	for axis in [(X + Y).norm(), (X - Y).norm()] {
		let across = axis.cross(Z);
		for n in -3..=3 {
			let d = n as f32 * 0.24;
			let center = p + Z * 0.712 + across * d;
			let line = axis * (0.62 - d * d).sqrt();
			let r = across * 0.021;
			m.quad([center - line - r, center + line - r, center + line + r, center - line + r], COCOA);
		}
	}
}

fn ice_cream(m: &mut Mesh, color: u32) {
	let p = X * 0.5;
	m.lathe(p, 11, &[(-0.16, 0.62, 0xbb592b), (1.54, 1., 0xffca79), (1.68, 1.13, 0xcd7141), (1.8, 1., 0)]);
	for i in 0..3 {
		m.bead(p + Z * (2.08 + i as f32 * 0.58), 1.31 - i as f32 * 0.25, 0.69, color, 11);
	}
	for i in 0..16 {
		let a = i as f32 * 2.39;
		let scoop = (i % 3) as f32;
		let candy = p + Z * (2.37 + scoop * 0.58) + (X * a.cos() + Y * a.sin()) * (1.28 - scoop * 0.25);
		m.bead(candy, 0.093, 0.12, SPRINKLES[i % 6], 4);
	}
	m.bead(p + Z * 3.93, 0.26, 0.26, RED, 8);
}

// Long ropes of licorice bordering the syrup. The painted end caps are
// modeled separately from the low sections that can be crossed on foot.
fn licorice(m: &mut Mesh, id: u16) {
	let blocked = matches!(id, 13..=16 | 53..=56);
	let (h, r) = if blocked { (0.16, 0.32) } else { (-0.2, 0.32) };
	let colors = match id % 20 {
		13 | 18 => [RED, 0x6ad438],
		14 => [0x6ad438, 0xff790e],
		15 => [0xb142ea, 0xffc42c],
		_ => [0xffc42c, 0xfe3289],
	};
	for (col, x) in colors.into_iter().zip([-0.25, 0.25]) {
		let end = Z * h + X * x;
		m.rod(end - Y * 0.5, end + Y * 0.5, r, col, 8);
		if blocked && id >= 53 {
			m.rod(end + Y * 0.5, end + Y * 0.51, 0.17, COCOA, 8);
		}
	}
}

#[test]
fn hidden_passages_use_the_same_cake_as_solid_walls_and_allow_crossing() {
	use cvmath::Vec2f;
	// Area, column, first row, length, icing. The rest of the painted
	// overhangs must leave the open ground behind the walls visible.
	let passages = [
		(0, 79, 121, 3, BERRY),
		(0, 89, 51, 2, MINT),
		(0, 98, 80, 2, MINT),
		(0, 121, 56, 2, MINT),
		(0, 169, 136, 1, BERRY),
		(1, 114, 123, 3, MINT),
		(1, 145, 52, 2, MINT),
	];
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(include_bytes!("../../../../assets/mike/maps.bin"), 1, area).unwrap();
		let map = &level.terrain;
		let mut count = 0;
		for &(a, x, y, rows, icing) in &passages {
			if a != area {
				continue;
			}
			for y in y..y + rows {
				let t = Tile::new(&level, x, y);
				assert!(t.is_false_wall() && !t.solid() && map.floor.patch(x, y).walkable);
				let wall = Tile { id: icing, bits: map.attributes[icing as usize].bits, ..t };
				let (actual, solid) = (t.style(), wall.style());
				assert_eq!(
					(actual.top, actual.side, actual.height, actual.bevel),
					(solid.top, solid.side, solid.height, solid.bevel)
				);
				assert!(actual.detail == solid.detail);
				let center = Vec2f(x as f32 + 0.5, y as f32 + 0.5);
				for dir in [Vec2f::X, -Vec2f::X] {
					assert_eq!(level.slide(center - dir, dir * 2., 0.35), center + dir);
				}
				count += 1;
			}
		}
		let detected = (0..map.tiles.len()).filter(|i| Tile::new(&level, i % map.width, i / map.width).is_false_wall());
		assert_eq!(detected.count(), count);
	}
}

#[test]
fn rink_stairs_and_projected_ice() {
	let level = Level::decode(include_bytes!("../../../../assets/mike/maps.bin"), 1, 1).unwrap();
	let terrain = &level.terrain;
	let (mut rows, mut overhangs) = (0, 0);
	for (i, &id) in terrain.tiles.iter().enumerate() {
		let tile = Tile::new(&level, i % terrain.width, i / terrain.width);
		let patch = terrain.floor.patch(tile.x, tile.y);
		match id & 0x7ff {
			ICE | 1034 if patch.center() == 0. => {
				assert_eq!(tile.style().top, GRASS);
				overhangs += 1;
			}
			1033 | 1053 | 1073 | 1093 => {
				let mut mesh = Mesh::default();
				tile.decorate(tile.style(), &mut mesh);
				assert!(patch.is_ramp() && !mesh.triangles.is_empty());
				for v in mesh.triangles.iter().flatten() {
					assert!((v.pos.z - v.pos.y * (patch.south - patch.north)).abs() < 0.12);
				}
				rows += 1;
			}
			_ => {}
		}
	}
	assert_eq!((rows, overhangs), (8 * 4, 18 + 6));
}

#[test]
fn paired_canes_share_one_solid_root_on_ice_and_grass() {
	let level = Level::decode(include_bytes!("../../../../assets/mike/maps.bin"), 1, 1).unwrap();
	for (x, y, ground) in [(140, 81, ICE), (111, 68, GRASS)] {
		let root = Tile::new(&level, x, y);
		assert!(root.solid());
		assert_eq!(root.style().top, ground);
		let mut mesh = Mesh::default();
		root.decorate(root.style(), &mut mesh);
		for side in [-1, 1] {
			let neighbor = root.neighbor(side, 0).unwrap();
			assert!(!neighbor.solid());
			assert_eq!(neighbor.style().top, ground);
			// A hook overhead and a low leaf on either side of the root.
			let mut overhang = mesh.triangles.iter().flatten().filter(|v| v.pos.x * side as f32 > 0.9);
			assert!(overhang.clone().any(|v| v.pos.z > 3.));
			assert!(overhang.any(|v| v.pos.z < 0.5));
		}
	}
}

#[test]
fn candy_furniture_matches_the_solid_footprints_and_shot_clearance() {
	const BULLET_THROUGH: u16 = 1 << 9;
	let (mut beds, mut drops, mut dressers) = (0, 0, 0);
	let mut mesh = Mesh::default();
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(include_bytes!("../../../../assets/mike/maps.bin"), 1, area).unwrap();
		let map = &level.terrain;
		for i in 0..map.tiles.len() {
			let t = Tile::new(&level, i % map.width, i / map.width);
			if !matches!(t.id, 489..=492 | 500..=600) {
				continue;
			}
			let style = t.style();
			if matches!(t.id, 566 | 567) {
				assert!(t.solid() && t.bits & BULLET_THROUGH == 0);
				assert_eq!(style.height, WALL_HEIGHT);
				let direction = if t.id == 566 { -1 } else { 1 };
				assert_eq!(style.top, t.neighbor(direction, 0).unwrap().style().top);
				continue;
			}
			assert_eq!((style.height, style.top), (0., GRASS));
			mesh.clear();
			t.decorate(style, &mut mesh);
			let height = mesh.triangles.iter().flatten().map(|v| v.pos.z).fold(0., f32::max);
			match t.id {
				554 => {
					for dy in 0..2 {
						for dx in 0..3 {
							let part = t.neighbor(dx, dy).unwrap();
							assert!(part.solid() && part.bits & BULLET_THROUGH != 0);
						}
					}
					assert!((0.6..0.95).contains(&height));
					beds += 1;
				}
				520 | 539 | 560 | 600 => {
					assert!(t.solid() && t.bits & BULLET_THROUGH != 0 && (0.5..0.85).contains(&height));
					drops += 1;
				}
				586 => {
					assert!(t.solid() && t.bits & BULLET_THROUGH == 0);
					assert!((height - WALL_HEIGHT).abs() < 0.1);
					dressers += 1;
				}
				490 | 510 | 550 => assert!((1.0..1.5).contains(&height)),
				_ => assert!(mesh.triangles.is_empty()),
			}
		}
	}
	assert_eq!((beds, drops, dressers), (35, 23, 5));
}

#[test]
fn caramel_rises_from_grass_without_raising_the_floor_or_swimming_pools() {
	let level = Level::decode(include_bytes!("../../../../assets/mike/maps.bin"), 1, 1).unwrap();
	let depth = |x| Caramel::at(&level, Vec2f(x, 33.5));
	assert_eq!(depth(53.5), 0.);
	assert_eq!(depth(54.), 0.);
	assert!(depth(54.5) > 0. && depth(54.5) < Caramel::DEPTH);
	assert_eq!(depth(55.5), Caramel::DEPTH);
	assert_eq!(level.height(Vec2f(55.5, 33.5)), level.height(Vec2f(53.5, 33.5)));
	assert!(level.pool(9, 78));
	assert_eq!(Caramel::at(&level, Vec2f(9.5, 78.5)), 0.);
}
