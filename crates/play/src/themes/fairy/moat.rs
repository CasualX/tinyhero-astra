//! The painted front course occupies the first blocked row. In perspective
//! the stones belong on the vertical cut, with water below that row instead.
use super::*;
use models::fairy::stone;

pub(super) const WATERLINE: f32 = -1.75;

pub(super) fn water(id: u16) -> bool {
	matches!(id, 447 | 467 | 469 | 470 | 487 | 561..=566 | 581 | 587)
}

// The garden crossing in 3-1 has a six-tile deck, with two tiles
// resting on each bank. Continue the moat beneath the central span.
const BRIDGE: (usize, usize) = (118, 179);
const WIDTH: usize = 6;
const SPAN: usize = 4;

pub(super) fn garden(t: Tile<'_>) -> bool {
	let (x, y) = BRIDGE;
	t.level.area == 0 && (x - WIDTH / 2..x + WIDTH / 2).contains(&t.x) && (y - SPAN / 2 - 2..y + SPAN / 2 + 2).contains(&t.y)
}

pub(super) fn channel(t: Tile<'_>) -> bool {
	water(t.id) || garden(t) && (BRIDGE.1 - SPAN / 2..BRIDGE.1 + SPAN / 2).contains(&t.y) || gallery::over_water(t)
}

pub(super) fn border(id: u16) -> bool {
	matches!(id, 441..=446 | 449..=450 | 461..=466 | 481..=486 | 488..=491 | 493..=496 | 501..=511 | 521..=531 | 541..=551 | 568..=571 | 588..=591)
}

fn masonry(m: &mut Mesh, t: Tile<'_>, dx: i32, dy: i32, out: Vec3f) {
	let floor = &t.level.terrain.floor;
	let height = floor.patch(t.x, t.y).center();
	let base = if has_deck(t) { 0. } else { height };
	let bottom = WATERLINE - base;
	let seed = t.seed();
	// Stagger alternate courses by half a stone, including at chunk seams.
	let continues = |sign| {
		t.neighbor(-dy * sign, dx * sign)
			.is_some_and(|a| !channel(a) && floor.patch(a.x, a.y).center() == base && a.neighbor(dx, dy).is_some_and(channel))
	};
	let along = Z.cross(out);
	let edge = out * 0.505 + Z * (base - height);
	let r = along * 0.5;
	m.quad([edge - r + Z * bottom, edge + r + Z * bottom, edge + r, edge - r], 0x463040);
	let courses = (-bottom / 0.57).round() as usize;
	let h = -bottom / courses as f32;
	for row in 0..courses {
		let k = seed.rotate_left(7 * row as u32);
		let center = edge - Z * (h * (row as f32 + 0.5));
		let colors = if row + 1 == courses {
			[0x675252, 0x716056, 0x79614b, 0x72594c]
		} else {
			[0xce8741, 0xe69d49, 0xc07d3b, 0xf3b160]
		};
		let color = colors[k as usize % 4];
		let depth = 0.081 + (k >> 4 & 7) as f32 * 0.009;
		let up = Z * (h * 0.49);
		if row % 2 == 0 {
			stone(m, center, r * 0.99, up, depth, color, k);
		} else {
			if !continues(-1) {
				stone(m, center - r * 0.5, r * 0.49, up, depth, color, k.rotate_left(12));
			}
			let span = if continues(1) { 1. } else { 0.5 };
			stone(m, center + r * span, r * (0.99 * span), up, depth, color, k);
		}
	}
}

/// Return the height of the coping for props rooted on the bank.
pub(super) fn bank(t: Tile<'_>, style: Style, m: &mut Mesh) -> f32 {
	if t.level.area == 0 && (t.x, t.y) == BRIDGE {
		// The center is a grid intersection. Decoration origins are tile centers.
		models::fairy::bridge(m, -(X + Y) * 0.5, WIDTH, SPAN as f32, WATERLINE);
	}
	if channel(t) {
		return 0.;
	}
	let mut edges = 0;
	let mut out = Y;
	for (dx, dy, axis) in [(0, -1, -Y), (1, 0, X), (0, 1, Y), (-1, 0, -X)] {
		if !t.neighbor(dx, dy).is_some_and(channel) {
			continue;
		}
		masonry(m, t, dx, dy, axis);
		edges += 1;
		out = axis;
	}
	// Decks still need the vertical bank above, but the planks replace
	// the coping and loose stones on both approaches.
	if style.top != GRASS || style.height != 0. || has_deck(t) {
		return 0.;
	}
	// Inside corners only meet the water diagonally.
	let diagonals = [(-1, -1), (-1, 1), (1, -1), (1, 1)];
	if edges == 0 && (!border(t.id) || !diagonals.iter().any(|&(x, y)| t.neighbor(x, y).is_some_and(channel))) {
		return 0.;
	}
	let seed = t.seed();
	let along = out.cross(Z);
	let colors = [0xffc46e, 0xefbd78, 0xffdd94, 0xeaa555, 0xffce73];
	let color = colors[seed as usize % colors.len()];
	let rise = 0.12 + (seed >> 5 & 7) as f32 * 0.009;
	let width = if edges != 1 { 0.51 } else { 0.425 + (seed & 7) as f32 * 0.021 };
	let p = if edges == 1 { out * (0.55 - width) } else { Vec3f::ZERO };
	let p = p + Z * 0.008;
	// A strip of mortar covers the grass in the joints above the drop.
	let bed = p + out * 0.08 - Z * 0.004;
	let a = along * 0.5;
	let b = out * (width - 0.10);
	m.quad([bed - a - b, bed + a - b, bed + a + b, bed - a + b], 0x684934);
	stone(m, p, along * 0.5, out * width, rise, color, seed);
	if edges != 1 {
		return p.z + rise;
	}

	// Scattered infill on the turf side of the cap.
	let mut rng = urandom::seeded(seed as u64);
	let back = p - out * width;
	for sign in [-1., 1.] {
		if rng.chance(0.42) {
			let q = back + along * (sign * rng.uniform(0.15..0.28));
			let (s, c) = rng.uniform(-0.4f32..0.4).sin_cos();
			let u = along * c + out * s;
			let v = out * c - along * s;
			let size = rng.uniform(0.10..0.23);
			stone(m, q - out * (size * 0.92), u * (1.18 * size), v * size, size * 0.46, 0xe5ac61, seed.rotate_left(9));
		}
	}
	p.z + rise
}

#[test]
fn moat_is_blocked_and_level_below_every_bank() {
	let maps = include_bytes!("../../../../../assets/mike/maps.bin");
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 2, area).unwrap();
		let terrain = &level.terrain;
		let mut banks = 0;
		let mut mesh = Mesh::default();
		for (i, &id) in terrain.tiles.iter().enumerate() {
			if !water(id & 0x7ff) {
				continue;
			}
			let tile = Tile::new(&level, i % terrain.width, i / terrain.width);
			let patch = terrain.floor.patch(tile.x, tile.y);
			let style = tile.style();
			assert!(!patch.walkable && style.top == 447);
			assert!(patch.corners().iter().all(|z| (z + style.height - WATERLINE).abs() < 0.001));
			for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
				let Some(land) = tile.neighbor(dx, dy).filter(|n| !channel(*n)) else { continue };
				let base = terrain.floor.patch(land.x, land.y).center();
				mesh.clear();
				bank(land, land.style(), &mut mesh);
				let foot = mesh.triangles.iter().flatten().map(|v| v.pos.z).fold(f32::INFINITY, f32::min);
				assert!((base + foot - WATERLINE).abs() < 0.001);
				banks += 1;
			}
		}
		assert!(banks > 0);
	}
}

#[test]
fn bridge_landings_keep_the_bank_below_the_planks() {
	let maps = include_bytes!("../../../../../assets/mike/maps.bin");
	let mut mesh = Mesh::default();
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 2, area).unwrap();
		let map = &level.terrain;
		for i in 0..map.tiles.len() {
			let t = Tile::new(&level, i % map.width, i / map.width);
			if !has_deck(t) || channel(t) {
				continue;
			}
			mesh.clear();
			bank(t, t.style(), &mut mesh);
			let height = map.floor.patch(t.x, t.y).center();
			let vertices = mesh.triangles.iter().flatten();
			assert!(vertices.clone().all(|v| v.pos.z + height <= 0.001), "stone on deck in 3-{} at {},{}", area + 1, t.x, t.y);
			if [(0, -1), (1, 0), (0, 1), (-1, 0)].iter().any(|&(x, y)| t.neighbor(x, y).is_some_and(channel)) {
				assert!(vertices.clone().any(|v| (v.pos.z + height - WATERLINE).abs() < 0.001));
			}
		}
	}
}

#[test]
fn fence_ends_keep_the_stone_course_under_the_post_and_its_shadow() {
	let maps = include_bytes!("../../../../../assets/mike/maps.bin");
	for (area, x, y) in [(0, 62, 171), (0, 165, 90), (0, 163, 172), (1, 88, 97)] {
		let level = Level::decode(maps, 2, area).unwrap();
		for row in y - 1..=y + 1 {
			let t = Tile::new(&level, x, row);
			assert_eq!(fence(t), row == y);
			let mut mesh = Mesh::default();
			let top = bank(t, t.style(), &mut mesh);
			assert!(top > 0.1);
			assert!(mesh.triangles.iter().any(|face| face.iter().all(|v| v.pos.z == top)));
		}
	}
}

#[test]
fn castle_caps_only_terminate_existing_fences() {
	let maps = include_bytes!("../../../../../assets/mike/maps.bin");
	let level = Level::decode(maps, 2, 1).unwrap();
	assert!(fence(Tile::new(&level, 157, 132)));
	assert!(!fence(Tile::new(&level, 159, 79)));
	assert!(!fence(Tile::new(&level, 87, 69)));
}

#[test]
fn garden_bridge_carries_the_full_path_over_the_moat() {
	use cvmath::Vec2f;
	let maps = include_bytes!("../../../../../assets/mike/maps.bin");
	let level = Level::decode(maps, 2, 0).unwrap();
	for x in 115..121 {
		let from = Vec2f(x as f32 + 0.5, 183.5);
		let to = from - Vec2f::Y * 9.;
		assert_eq!(level.slide(from, to - from, 0.4), to);
		for y in 175..183 {
			let t = Tile::new(&level, x, y);
			assert!(matches!(t.id, 737 | 738 | 773 | 774));
			assert_eq!(channel(t), (177..181).contains(&y));
			if channel(t) {
				assert_eq!(t.style().height, WATERLINE);
				assert!(level.terrain.floor.patch(x, y).walkable);
			}
		}
	}
	for x in [114, 121] {
		for y in 177..181 {
			assert!(!level.terrain.floor.patch(x, y).walkable);
		}
	}
}
