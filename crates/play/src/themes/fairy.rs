//! Fairy Tale Trail. The source draws trees and ramparts several rows
//! north of their roots. Rebuild them at their collision footprints.
use super::*;
use models::{
	Mesh,
	fairy::{cannon, castle, terrace},
};
mod gallery;
mod moat;
mod terraces;

const X: Vec3f = Vec3f::X;
const Y: Vec3f = Vec3f::Y;
const Z: Vec3f = Vec3f::Z;
pub(super) const GRASS: u16 = 61;
pub(super) const PATH: u16 = 67;
const BLUE: u32 = 0x3165b4;
const GOLD: u32 = 0xffb957;
// One continuous coping plane above all three tiers of the castle.
pub(crate) const RAMPART: f32 = 3.86;
const TREAD: u32 = 0xbab0ce;

fn has_deck(t: Tile<'_>) -> bool {
	moat::garden(t) || gallery::deck(t).is_some()
}

fn fence(t: Tile<'_>) -> bool {
	// These two wall caps also mark the ends of north-south fences.
	// Elsewhere they are just part of the castle silhouette.
	if matches!(t.id, 358 | 378) {
		return t.neighbor(0, -1).is_some_and(|n| matches!(n.id, 356 | 359 | 379));
	}
	matches!(t.id, 315 | 320 | 335..=340 | 356 | 359 | 376..=377 | 379 | 391..=393 | 396 | 399 | 415..=421 | 431..=432 | 437..=438 | 457..=460 | 473..=476)
}

// Paired masonry pieces bordering the stair runs.
fn newel(id: u16) -> bool {
	matches!(id, 759 | 760 | 777..=780 | 797..=800 | 817..=820 | 839 | 840)
}

fn adjacent_stair(t: Tile<'_>) -> Tile<'_> {
	let dx = if t.id % 2 == 1 { 1 } else { -1 };
	t.neighbor(dx, 0).unwrap_or(t)
}

fn wall(t: Tile<'_>) -> bool {
	// In the cannon strip only the outermost tiles contain masonry.
	let masonry = matches!(t.id, 600..=899 | 915..=917 | 935..=937 | 946..=951 | 955..=957 | 1021..=1065
		| 1081..=1085 | 1101..=1105 | 1121..=1125 | 1066 | 1069 | 1086 | 1089 | 1106 | 1109 | 1126 | 1129);
	masonry && t.solid() && !newel(t.id) && gallery::deck(t).is_none()
}

pub(super) fn build(t: Tile<'_>) -> Style {
	let mut s = t.base();
	match t.id {
		_ if moat::channel(t) => {
			s.top = 447;
			// Blocked cells inherit the nearest landing, even at the
			// foot of the castle. Keep the whole moat on one plane.
			s.height = moat::WATERLINE - t.level.terrain.floor.patch(t.x, t.y).center();
			s.bevel = 0.;
		}
		id if moat::border(id) => {
			s.top = GRASS;
			s.height = 0.;
		}
		// The worn path continues under the hedge and its shadow.
		27..=36 | 47..=48 | 51 | 53 | 64..=69 | 83..=84 | 86..=87 | 103..=107 | 123..=127 | 144..=146 => {
			s.top = PATH;
			s.height = 0.;
		}
		333 | 334 => {
			s.top = GRASS;
			s.height = 0.;
			if t.id == 333 {
				s.detail = Some((Tree, 1.08));
			}
		}
		// Strip the painted posts, foliage and shadows. The moat then
		// lays its coping on this ground before any props are placed.
		5 | 14..=15 | 23..=25 | 43..=44 | 50 | 52 | 62 | 81..=82 | 301..=440 | 453..=460 | 473..=476 => {
			s.top = GRASS;
			s.side = GRASS;
			s.height = 0.;
			s.bevel = 0.;
			if matches!(t.id, 338 | 418) && (t.x + t.y) % 6 < 2 {
				s.detail = Some((Lamp, 1.18));
			}
		}
		_ if has_deck(t) => {
			s.top = GRASS;
			s.side = GRASS;
			s.height = -t.level.terrain.floor.patch(t.x, t.y).center();
			s.bevel = 0.;
		}
		512 => s.top = GRASS,
		// In the orchard pond two pairs of paving tiles overlap the bank.
		552 | 572 if t.neighbor(2, 0).is_some_and(moat::channel) => s.top = GRASS,
		555 | 575 if t.neighbor(-2, 0).is_some_and(moat::channel) => s.top = GRASS,
		// Lower the support plane just below the modeled treads.
		836..=838 => {
			s.height = -0.105;
			s.top = 832;
			s.side = 750;
		}
		id if newel(id) => {
			let floor = &t.level.terrain.floor;
			let p = adjacent_stair(t);
			let stair = floor.patch(p.x, p.y);
			let base = floor.patch(t.x, t.y);
			s.height = 0.56 + stair.center() - base.center();
			s.side = 750;
			s.top = 832;
			s.bevel = 0.06;
			if [-1, 1].iter().any(|&dy| !t.neighbor(0, dy).is_some_and(|p| newel(p.id))) {
				s.detail = Some((Lamp, 0.77));
			}
		}
		_ if wall(t) => {
			s.top = 750;
			s.side = 750;
			s.height = RAMPART - t.level.terrain.floor.patch(t.x, t.y).center();
			s.bevel = 0.075;
		}
		// Once the masonry and bridges have been identified, strip out
		// the painted shadows, landings, knights and cannon parts. Each
		// of the three flat halls has a distinct floor at its elevation.
		600..=899 | 906..=917 | 926..=937 | 946..=957 | 966..=976 | 989..=993 | 1021..=1193 => {
			s.height = 0.;
			s.bevel = 0.;
			let z = t.level.terrain.floor.patch(t.x, t.y).center();
			s.top = if z >= thcore::STOREY {
				670
			} else if z > 0. {
				663
			} else {
				GRASS
			};
			s.side = 750;
		}
		_ => {}
	}
	s
}

// The vertical bars are independent of the two rails. Connect through
// corners and junctions so that only end posts protrude.
fn railings(t: Tile<'_>, s: Style, footing: f32, m: &mut Mesh) {
	let rails = [(1, 0, X), (0, 1, Y)]
		.map(|(x, y, axis)| (t.neighbor(-x, -y).is_some_and(fence), t.neighbor(x, y).is_some_and(fence), axis));
	let mut post = false;
	for (a, b, axis) in rails {
		if !a && !b {
			continue;
		}
		post |= a != b;
		for (z, w, paint) in [(0.51, 0.14, 0x243b80), (1.04, 0.2, BLUE)] {
			let span = (u8::from(a) + u8::from(b)) as f32 * 0.5;
			let shift = (i32::from(b) - i32::from(a)) as f32 * 0.25;
			let cross = Vec3f::dup(w) - axis * w;
			m.block(axis * shift + Z * z, axis * (span + 0.008) + cross, paint);
		}
	}
	if post || !matches!(t.id, 338 | 356 | 359 | 418) {
		m.lathe(
			Vec3f::ZERO,
			7,
			&[
				(footing - 0.06, 0.29, 0x39263c),
				(footing + 0.12, 0.29, 0xb26637),
				(footing + 0.20, 0.25, GOLD),
				(footing + 0.26, 0.24, 0x984528),
				(1.12, 0.21, 0x53304a),
				(1.18, 0.26, GOLD),
				(1.25, 0.26, 0x884331),
				(1.31, 0.29, 0xe99349),
				(1.45, 0.14, GOLD),
				(1.48, 0., 0),
			],
		);
		if post {
			m.bead(Z * 1.52, 0.121, 0.15, GOLD, 6);
		}
	} else if s.detail.is_none() {
		m.block(Z * 0.52, Vec3f(0.135, 0.135, 1.06), 0x433988);
		m.light(0.4, |m| m.bead(Z * 1.23, 0.12, 0.16, GOLD, 4));
	}
}

fn orchard(m: &mut Mesh, seed: u32) {
	m.lathe(
		Vec3f::ZERO,
		9,
		&[(-0.08, 1.08, 0x542840), (0.35, 0.71, 0x803c31), (1.46, 0.48, 0xb26437), (2.3, 0.83, 0x803c31), (2.52, 0., 0)],
	);
	for i in 0..6 {
		let (sn, cs) = (i as f32 * std::f32::consts::FRAC_PI_3).sin_cos();
		let axis = X * cs + Y * sn;
		let canopy = axis * 1.07 + Z * (2.45 + sn * 0.13);
		m.rod(Z * 1.01, canopy, 0.19, 0xad6f37, 4);
		m.bead(canopy, 0.94, 0.78, [0x238069, 0x289355, 0x449340][i % 3], 7);
		if (seed >> i) & 1 != 0 {
			m.light(0.48, |m| m.bead(canopy + axis * 0.73 - Z * 0.58, 0.13, 0.16, 0xfa5467, 5));
		}
	}
	m.bead(Z * 3.1, 1.29, 0.98, 0x79b744, 9);
	// The startled wooden face facing out onto the path.
	for side in [-1., 1.] {
		let p = Z * 1.26 + Y * 0.49 + X * (0.23 * side);
		m.bead(p, 0.153, 0.187, 0x452236, 6);
		m.light(0.57, |m| m.bead(p + Y * 0.067, 0.1, 0.13, 0xffd258, 5));
	}
	m.bead(Y * 0.62 + Z * 0.67, 0.18, 0.27, 0x402030, 7);
}

fn flowers(m: &mut Mesh, t: Tile<'_>) {
	let colors = if t.id == 306 { [0xf666ae, 0xffb5c5, 0xf0b0ff] } else { [0xde4788, 0xff7487, 0xf763c1] };
	for (i, c) in colors.into_iter().enumerate() {
		let angle = i as f32 * 2.094 + (t.seed() % 37) as f32;
		let p = Vec3f(angle.cos(), angle.sin(), 0.) * 0.31;
		let tip = p + Z * (0.36 + 0.11 * angle.cos());
		m.rod(p - Z * 0.07, tip, 0.032, 0x69c245, 3);
		for n in 0..5 {
			let (a, b) = (angle + n as f32 * 1.257).sin_cos();
			let d = X * a + Y * b;
			let edge = d * 0.15 + Z * 0.066;
			let w = d.cross(Z) * 0.111;
			m.triangle([p - Z * 0.025, p + w, p + d * 0.35 + Z * 0.27], 0x87ce53);
			m.light(0.24, |m| m.quad([tip, tip + edge - w, tip + d * 0.24 + Z * 0.09, tip + edge + w], c));
		}
		m.light(0.65, |m| m.bead(tip + Z * 0.055, 0.083, 0.079, 0xffd457, 4));
	}
}

// Each walkable tile has two separately raised stone treads. Align
// their centers to the continuous physical slope to keep the feet
// within half a riser of the visible surface.
fn stairs(t: Tile<'_>, m: &mut Mesh) {
	let ramp = t.level.terrain.floor.patch(t.x, t.y);
	let slope = ramp.south - ramp.north;
	let left = t.neighbor(-1, 0).is_some_and(|p| newel(p.id));
	let right = t.neighbor(1, 0).is_some_and(|p| newel(p.id));
	for y in [-0.25, 0.25] {
		let p = Y * y + Z * (y * slope);
		m.block(p - Z * 0.138, Vec3f(1., 0.5, 0.18), 0x6a6381);
		m.block(p - Z * 0.024, Vec3f(1., 0.5, 0.048), TREAD);
		// A blue runner with a thin gold woven border.
		let start = if left { -0.20 } else { -0.50 };
		let end = if right { 0.20 } else { 0.50 };
		let runner = p + X * ((start + end) * 0.5);
		m.block(runner, Vec3f(end - start, 0.5, 0.016), BLUE);
		m.block(runner + Y * 0.249 - Z * 0.091, Vec3f(end - start, 0.01, 0.18), 0x2d3f82);
		for (edge, x) in [(left, -0.16), (right, 0.16)] {
			if edge {
				m.block(p + X * x + Z * 0.01, Vec3f(0.041, 0.5, 0.009), GOLD);
			}
		}
	}
}

fn handrail(t: Tile<'_>, s: Style, m: &mut Mesh) {
	let q = adjacent_stair(t);
	let ramp = t.level.terrain.floor.patch(q.x, q.y);
	let x = if q.x > t.x { 0.33 } else { -0.33 };
	let post = X * x + Z * s.height;
	m.lathe(
		post,
		8,
		&[
			(-0.02, 0.145, 0x484063),
			(0.094, 0.141, GOLD),
			(0.146, 0.095, BLUE),
			(0.32, 0.066, GOLD),
			(0.382, 0.093, BLUE),
			(0.515, 0.082, 0),
		],
	);
	let mid = post + Z * 0.46;
	let along = Y + Z * (ramp.south - ramp.north);
	m.rod(mid - along * 0.5, mid + along * 0.5, 0.073, GOLD, 8);
	m.bead(mid + Z * 0.045, 0.099, 0.112, 0xb4ddfa, 7);
}

fn faces() -> [(i32, i32, Vec3f); 4] {
	[(0, 1, Y), (1, 0, X), (-1, 0, -X), (0, -1, -Y)]
}

fn exposed(t: Tile<'_>) -> impl Iterator<Item = (i32, i32, Vec3f)> {
	faces().into_iter().filter(move |&(x, y, _)| {
		!t.neighbor(x, y).is_some_and(|n| wall(n) || n.level.terrain.floor.patch(n.x, n.y).cover == thcore::Cover::Tunnel)
	})
}

fn corner(t: Tile<'_>) -> bool {
	wall(t)
		&& !matches!(t.id, 895 | 1121 | 1125)
		&& exposed(t).fold(Vec3f::ZERO, |p, (_, _, d)| p + d).len_sqr() > 1.
		&& !faces().iter().any(|&(dx, dy, _)| t.neighbor(dx, dy).is_some_and(|n| newel(n.id)))
}

// A two-tile wall end has two outward corners. Build one centered
// drum, owned by the first of the pair even across a chunk boundary.
fn turret_offset(t: Tile<'_>) -> Option<Vec3f> {
	for (x, y, dir) in faces() {
		if t.neighbor(x, y).is_some_and(corner) {
			return (x + y > 0).then_some(dir * 0.5);
		}
	}
	// At a diagonal junction keep the northern roof.
	(![-1, 1].iter().any(|&dx| t.neighbor(dx, -1).is_some_and(corner))).then_some(Vec3f::ZERO)
}

fn ramparts(t: Tile<'_>, s: Style, m: &mut Mesh) {
	let cap = Z * s.height;
	terraces::furnish(t, cap, m);
	let tower = corner(t);
	if tower && let Some(offset) = turret_offset(t) {
		castle::turret(m, cap + offset);
	}
	if t.id == 895 {
		castle::pennant(m, cap, 1.88);
	}
	for (x, y, d) in exposed(t) {
		let jamb = matches!(t.id, 1121 | 1125);
		castle::parapet(m, cap, d, !tower && !jamb && (t.x + t.y) % 2 == 0);
		if x != 0 && !tower && t.y % 6 == 2 && t.neighbor(x, 0).is_some_and(|n| matches!(n.id, 61 | 81 | 82)) {
			castle::buttress(m, cap, d);
		}
		if y != 1 || tower || jamb || matches!(t.id, 946..=951) {
			continue;
		}
		// In the flat painting the tops of the windows were several
		// cells above the foot of the wall. Project them onto its face.
		let window = |dx| (1..=5).find_map(|dy| t.neighbor(dx, -dy).filter(|n| matches!(n.id, 868 | 869)));
		let glass = window(x);
		let gap = t.x % 5 == 0 && window(-1).is_none() && window(1).is_none();
		let floor = &t.level.terrain.floor;
		let drop = RAMPART - t.neighbor(0, 1).map_or(0., |n| floor.patch(n.x, n.y).center());
		if drop > 1.75 && (glass.is_some() || gap) {
			castle::window(m, cap + Y * 0.503 - Z * (0.55 + drop * 0.28), glass.is_none_or(|n| n.id == 868));
		} else if drop > 3.
			&& t.x % 5 == 2
			&& t.neighbor(0, 1).is_some_and(|n| n.id == 81)
			&& window(-1).is_none()
			&& window(1).is_none()
		{
			terrace::ivy(m, cap, t.seed());
		} else if t.x % 5 == 2 && drop >= 1.4 && t.neighbor(0, 1).is_some_and(|n| matches!(n.style().top, 663 | 670)) {
			terrace::banner(m, cap, drop, [0xcd2550, 0x227e9c, 0x713ac4][t.level.area]);
		}
	}
}

// A low relief paver on each of the four quadrants of a cobbled tile.
fn cobbles(m: &mut Mesh, seed: u32) {
	for i in 0..4 {
		let shade = ((seed >> (i * 3)) & 3) as usize;
		let color = [0xbba47a, 0xdac597, 0xd0b27b, 0xbfa268][shade];
		let p = Vec3f((i % 2) as f32 * 0.5 - 0.25, (i / 2) as f32 * 0.5 - 0.25, 0.);
		let p = p + X * (0.014 * shade as f32 - 0.02) + Y * (((seed >> (i * 4)) & 3) as f32 * 0.02 - 0.03);
		let height = 0.052 + 0.009 * shade as f32;
		m.lathe(p, 6 + shade % 2, &[(-0.05, 0.285, 0x80584f), (height, 0.229, color), (height + 0.015, 0., 0)]);
	}
}

pub(super) fn decorate(t: Tile<'_>, s: Style, m: &mut Mesh) {
	let footing = moat::bank(t, s, m);
	if let Some(r) = terraces::inlay(t) {
		terrace::compass(m, Vec3f::ZERO, r);
	}
	match t.id {
		306 | 367 => flowers(m, t),
		347 | 351 | 383 => orchard(m, t.seed()),
		_ if fence(t) => railings(t, s, footing, m),
		28..=36 | 47 | 51 | 53 => {
			m.bead(Z * 0.48, 0.75, 0.72, 0x338350, 7);
			m.bead(Z * 0.94, 0.61, 0.42, 0x64ab3e, 6);
		}
		512 | 553..=554 | 573..=574 => cobbles(m, t.seed()),
		_ if let Some(axis) = gallery::deck(t) => gallery::span(t, axis, m),
		836..=838 => stairs(t, m),
		id if newel(id) => handrail(t, s, m),
		_ if wall(t) => ramparts(t, s, m),
		1123 => {
			castle::gatehouse(m, Z * RAMPART);
			terrace::gate_lamps(m, Z * RAMPART);
		}
		897 => castle::pennant(m, Z * RAMPART, 2.44),
		967 | 970 => castle::sentinel(m, -X * 0.5 + Y * 0.21),
		972 | 975 => castle::sentinel(m, X * 0.5 + Y * 0.16),
		1169 => cannon::packet(m),
		1172 => cannon::roll(m),
		_ => {}
	}
}

#[test]
fn castle_coping_is_level_and_turret_roofs_do_not_intersect() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 2, area).unwrap();
		let map = &level.terrain;
		let mut towers = Vec::new();
		for i in 0..map.tiles.len() {
			let t = Tile::new(&level, i % map.width, i / map.width);
			let z = map.floor.patch(t.x, t.y).center();
			if wall(t) {
				assert!((t.style().height + z - RAMPART).abs() < 0.001);
			}
			let p = Vec3f(t.x as f32, t.y as f32, 0.);
			if corner(t)
				&& let Some(offset) = turret_offset(t)
			{
				towers.push(p + offset);
			}
			if t.id == 1123 {
				for offset in castle::gate_towers() {
					towers.push(p + offset);
				}
			}
		}
		assert!(!towers.is_empty());
		for (i, &p) in towers.iter().enumerate() {
			for &q in &towers[..i] {
				assert!((q - p).xy().len() >= 1.84, "area {area}, overlapping towers at {p:?}, {q:?}");
			}
		}
	}
}

#[test]
fn treads_follow_the_walkable_slope() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	let mut cells = 0;
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 2, area).unwrap();
		let terrain = &level.terrain;
		for (i, &id) in terrain.tiles.iter().enumerate() {
			if !matches!(id & 0x7ff, 836..=838) {
				continue;
			}
			let tile = Tile::new(&level, i % terrain.width, i / terrain.width);
			let patch = terrain.floor.patch(tile.x, tile.y);
			assert!(patch.is_ramp() && patch.north > patch.south);
			cells += 1;
			let mut mesh = Mesh::default();
			stairs(tile, &mut mesh);
			// Compare both ends of each horizontal tread with the physical slope.
			let mut tops = 0;
			for face in &mesh.triangles {
				let [a, b, c] = face.map(|v| v.pos);
				if face[0].color != TREAD || (b - a).cross(c - a).z <= 0. {
					continue;
				}
				tops += 1;
				for p in [a, b, c] {
					assert!((p.z - p.y * (patch.south - patch.north)).abs() < 0.12);
				}
			}
			assert_eq!(tops, 4);
		}
	}
	assert_eq!(cells, 247);
}
