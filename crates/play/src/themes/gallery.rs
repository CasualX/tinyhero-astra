//! Games Gallery. The checker pattern continues under the 3D toys, replacing
//! the original baked silhouettes and dithered shadows around each footprint.
use super::*;
use cvmath::Vec2f;

mod throttle;

const X: Vec3f = Vec3f::X;
const Y: Vec3f = Vec3f::Y;
const Z: Vec3f = Vec3f::Z;
const GOLD: u32 = 0xffb337;
const BLUE: u32 = 0x28439f;
const INK: u32 = 0x101539;
const TEAL: u32 = 0x73ffe6;
const SCARLET: u32 = 0xdf253c;
pub(crate) const RAIL_HEIGHT: f32 = 1.72;

// The ring spans two by two slippery tiles. Its painted shadow takes
// another column and row of water, sometimes crossing a chunk boundary.
pub(crate) fn buoys(level: &Level) -> Vec<Vec2f> {
	let map = &level.terrain;
	map.tiles
		.iter()
		.enumerate()
		.filter(|&(_, tile)| tile & 0x7ff == 478)
		.map(|(i, _)| Vec2f((i % map.width + 1) as f32, (i / map.width + 1) as f32))
		.collect()
}

pub(crate) fn checker(t: Tile<'_>) -> u16 {
	let phase = usize::from(t.level.area == 2);
	if (t.x + t.y + phase).is_multiple_of(2) { 320 } else { 319 }
}

// Both versions of the top row (with and without a painted deck shadow)
// belong to the same 4 x 3 print. Keep its coordinates across chunk seams.
pub(crate) fn seven_cell(id: u16) -> Option<u16> {
	match id {
		112..=115 => Some(id - 112),
		132..=135 => Some(id - 132),
		152..=155 => Some(id - 152 + 4),
		172..=175 => Some(id - 172 + 8),
		_ => None,
	}
}

pub(crate) fn is_letter(id: u16) -> bool {
	matches!(id, 250..=257 | 262..=270 | 272..=277 | 282..=290 | 292..=297)
}

#[rustfmt::skip]
pub(super) fn build(t: Tile<'_>) -> Style {
	let mut s = t.base();
	let map = &t.level.terrain;
	if map.scenery.rail_cut(t.y * map.width + t.x).is_some() {
		// The checker occupies the open half. The rail owns the other triangle.
		s.side = 145;
		return s;
	}
	match t.id {
		// Keep the dry footing in the simulation. Draw one continuous
		// pool under the separate floating model, including its hole.
		478..=480 | 498..=500 | 518..=520 => {
			s = Tile { id: 47, bits: t.level.terrain.attributes[47].bits, ..t }.base();
		}
		// Tiles 45 and 66 are also the pool rim, which sits flush with the floor.
		45 => {}
		66 if t.neighbor(-1, 0).is_some_and(|n| n.bits & 0x80 != 0) => {}
		// Molded magenta rails. Open rows were painted above the actual wall.
		21..=26 | 41..=46 | 61..=70 | 81..=90 | 101..=110 | 122..=130 | 142..=150
		| 162 | 168..=170 | 181 | 450 | 916 | 918 | 936 | 938 | 954..=956 | 958 => {
			if t.solid() {
				s.height = RAIL_HEIGHT;
				s.top = 82;
				s.side = 145;
				s.bevel = 0.;
			} else {
				s.top = checker(t);
			}
		}
		// The upright decks include two or three rows of artwork and a
		// row of paper edges. Only the bottom row occupies floor space.
		12..=19 | 32..=39 | 52..=55 | 57 | 58 | 72..=79 | 92..=99 | 117 | 118 | 136..=139
		| 156..=159 | 195..=197 | 215..=217 | 235..=237 => {
			s.top = checker(t);
			s.height = 0.;
		}
		id if seven_cell(id).is_some() => s.top = checker(t),
		163..=165 | 183..=185 | 192 | 193 | 212 | 213 | 226 | 228..=230 | 232 | 233 | 242..=249 | 532..=535 => {
			s.top = checker(t);
		}
		// Whole alphabet blocks are built across tile boundaries. Continue
		// the checker floor through the narrow joints under their rims.
		id if is_letter(id) => {
			s.height = 0.;
			s.top = checker(t);
		}
		// A freestanding cube, a hydrant, and a pyramid of stacking rings.
		203..=205 | 223..=225 | 526..=529 | 537..=600 => {
			s.height = 0.;
			s.top = checker(t);
		}
		// The perimeter and bed are assembled as one table in landscape::billiards.
		301..=314 | 521 => s.top = checker(t),
		// Solid blue joiners where other props meet the back of a table.
		1017 | 1018 => {
			s.top = 489;
			s.side = 509;
			s.height = 1.03;
			s.bevel = 0.1;
		}
		// The switch grip is modeled separately and its cord rests across the tiles.
		694..=696 | 714..=716 | 756..=758 | 774..=779 | 794..=798 | 814..=816 | 834..=836 => {
			s.height = 0.;
			s.top = checker(t);
		}
		// The slot-car circuit is just high enough to stand proud of the tiles.
		603..=851 if t.bits & 0x8000 != 0 => {
			s.height = 0.052;
			s.bevel = 0.018;
			s.side = 320;
		}
		// The checker continues underneath the loose sand.
		_ if t.level.terrain.sand_mask(t.x, t.y) != 0 => {
			s.top = checker(t);
			s.height = 0.;
		}
		_ => {}
	}
	s
}

pub(super) fn decorate(t: Tile<'_>, _: Style, m: &mut models::Mesh) {
	match t.id {
		id if models::gallery::crab::is_crab(id) => models::gallery::crab::build(t, m),
		947 => models::gallery::beach_ball(m),
		987 => models::gallery::pail(m),
		204 => cube(m),
		547 => hydrant(m),
		578 => rings(m),
		695 => throttle::terminals(m),
		774 | 794 => throttle::lead(m, t.id == 794),
		776 => throttle::controller(m),
		721 | 724 | 787 | 847 => {
			let vertical = t.id < 740;
			let dir = if vertical { X } else { Y };
			let side = if matches!(t.id, 721 | 787) { -1. } else { 1. };
			let rail = dir * (side * 0.40) + Z * 0.067;
			m.block(rail, Vec3f(1., 1., 0.079) - dir * 0.94, 0x69728d);
		}
		_ => {}
	}
}

fn cube(m: &mut models::Mesh) {
	let p = Vec3f(0., 0.5, 1.04);
	m.block(p, Vec3f(2.15, 2.1, 2.15), 0xf3daa7);
	for (normal, u, v, c) in [(Z, X, Y, 0x269255), (Y, X, -Z, BLUE), (X, Y, -Z, SCARLET), (-X, -Y, -Z, SCARLET)] {
		let center = p + normal * 1.092;
		let stroke = |a: f32, b: f32| center + u * a + v * b;
		for axis in [u, v] {
			for sign in [-1., 1.] {
				let q = center + axis * sign;
				let r = normal.cross(axis) * 1.045;
				let d = axis * 0.069;
				m.quad([q - r - d, q + r - d, q + r + d, q - r + d], c);
			}
		}
		let lines = if normal == Z {
			[(-0.57, 0.65, 0., -0.65), (0., -0.65, 0.57, 0.65), (-0.35, 0.17, 0.35, 0.17)]
		} else {
			[(0.44, -0.61, -0.5, -0.61), (-0.5, -0.61, -0.5, 0.61), (-0.5, 0.61, 0.44, 0.61)]
		};
		for (a, b, x, y) in lines {
			m.rod(stroke(a, b), stroke(x, y), 0.125, c, 5);
		}
		if normal == Y {
			m.rod(stroke(0.44, 0.61), stroke(0.44, -0.61), 0.125, c, 5);
			m.rod(stroke(-0.5, 0.), stroke(0.44, 0.), 0.125, c, 5);
		}
	}
}

fn hydrant(m: &mut models::Mesh) {
	let p = Vec3f(0.5, 0.5, 0.);
	m.lathe(
		p,
		12,
		&[
			(-0.12, 0.80, 0x951c33),
			(0.21, 0.80, SCARLET),
			(0.32, 0.54, SCARLET),
			(1.72, 0.54, 0x99142a),
			(1.75, 0.67, SCARLET),
			(1.92, 0.67, GOLD),
			(2.18, 0.44, 0xffdb62),
			(2.25, 0., 0),
		],
	);
	for axis in [X, -X, Y] {
		let center = p + Z * 1.13;
		m.rod(center, center + axis * 0.93, 0.23, SCARLET, 8);
		m.rod(center + axis * 0.86, center + axis * 1.01, 0.31, 0xf1414f, 8);
		m.rod(center + axis * 1.01, center + axis * 1.05, 0.21, INK, 8);
		m.light(0.65, |m| m.rod(center + axis * 1.05, center + axis * 1.08, 0.12, TEAL, 8));
	}
	m.rod(p + Z * 2.15, p + Z * 2.35, 0.19, GOLD, 6);
}

fn rings(m: &mut models::Mesh) {
	m.block(Z * 0.08, Vec3f(2.2, 1.43, 0.23), 0xeae3d3);
	for (i, c) in [0x8233e5, 0xff3d9a, 0x2d65ff, 0x23ce88, 0xffcf21, 0xff6913].into_iter().enumerate() {
		let z = 0.38 + i as f32 * 0.325;
		let r = 1.01 - i as f32 * 0.115;
		m.lathe(Z * z, 12, &[(-0.19, r - 0.13, c), (-0.065, r, c), (0.065, r, c), (0.17, r - 0.12, c), (0.17, 0.15, 0)]);
	}
	m.rod(Z * 0.15, Z * 2.25, 0.16, 0xfff1d8, 10);
}
