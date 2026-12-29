//! Wooden spans come in two widths. The castle galleries have a blocked
//! row of posts on each side. The narrow moat crossings have no guard tile.
use super::*;
use models::fairy::bridge;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Axis {
	East,
	South,
}

pub(super) fn deck(t: Tile<'_>) -> Option<Axis> {
	match t.id {
		615..=620 | 635..=640 | 655..=660 | 677..=678 | 700 | 720 | 796 | 835 | 874 | 893..=894 => Some(Axis::East),
		695..=696 | 715..=716 | 719 | 735..=738 | 755..=756 | 773..=776 if !moat::garden(t) => Some(Axis::South),
		_ => None,
	}
}

// Look across the boards to find the channel underneath, stopping
// at abutments. At most five tiles span the width of a gallery.
pub(super) fn over_water(t: Tile<'_>) -> bool {
	let Some(axis) = deck(t) else { return false };
	let (dx, dy) = if axis == Axis::East { (0, 1) } else { (1, 0) };
	[-1, 1].into_iter().any(|sign| {
		(1..=5)
			.filter_map(|i| t.neighbor(i * dx * sign, i * dy * sign))
			.find(|&n| deck(n) != Some(axis))
			.is_some_and(|n| moat::water(n.id))
	})
}

fn rail(t: Tile<'_>, axis: Axis, dx: i32, dy: i32) -> bool {
	let Some(n) = t.neighbor(dx, dy) else { return false };
	if deck(n) == Some(axis) {
		return false;
	}
	t.solid() || moat::water(n.id)
}

pub(super) fn span(t: Tile<'_>, axis: Axis, m: &mut Mesh) {
	let (along, out, length, row) = match axis {
		Axis::East => (X, Y, t.x, t.y),
		Axis::South => (Y, X, t.y, t.x),
	};
	let height = t.level.terrain.floor.patch(t.x, t.y).center();
	if !t.solid() {
		bridge::boards(m, along, out, length, row);
	}
	for side in [-1, 1] {
		let dx = out.x as i32 * side;
		let dy = out.y as i32 * side;
		if !rail(t, axis, dx, dy) {
			continue;
		}
		let ends = [-1, 1].map(|s| {
			!t.neighbor(along.x as i32 * s, along.y as i32 * s).is_some_and(|n| deck(n) == Some(axis) && rail(n, axis, dx, dy))
		});
		let foot = if over_water(t) { moat::WATERLINE } else { 0. } - height;
		// The entire guard tile is blocked. Its inner edge faces the
		// walkway, while the bank below meets its outer edge.
		let normal = out * side as f32;
		let offset = if t.solid() {
			bridge::gallery_beam(m, along, normal, length, foot);
			-0.32
		} else {
			0.47
		};
		bridge::railing(m, along, normal * offset, length, foot, ends);
	}
}

#[test]
fn galleries_keep_the_deck_at_the_walkable_height() {
	let maps = include_bytes!("../../../../../assets/mike/maps.bin");
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 2, area).unwrap();
		let map = &level.terrain;
		let mut mesh = Mesh::default();
		let mut wet = false;
		for i in 0..map.tiles.len() {
			let t = Tile::new(&level, i % map.width, i / map.width);
			let Some(axis) = deck(t) else { continue };
			let patch = map.floor.patch(t.x, t.y);
			let style = t.style();
			assert!(!patch.is_ramp());
			let ground = patch.center() + style.height;
			if over_water(t) {
				assert!((ground - moat::WATERLINE).abs() < 0.001 && style.top == 447);
				wet = true;
			} else {
				assert!(ground.abs() < 0.001 && style.top == GRASS);
			}
			mesh.clear();
			span(t, axis, &mut mesh);
			if t.solid() {
				// The railing must follow the walkable side of the guard,
				// and the lower beam must close the grass side.
				let out = if axis == Axis::East { Y } else { X };
				let inward = if t.neighbor(out.x as i32, out.y as i32).and_then(deck) == Some(axis) { out } else { -out };
				let vertices = mesh.triangles.iter().flatten().map(|v| v.pos);
				assert!(vertices.clone().any(|p| p.dot(inward) > 0.39 && p.z > 0.7), "rail at {},{}", t.x, t.y);
				assert!(vertices.clone().any(|p| p.dot(inward) < -0.39 && p.z < -1.5), "beam at {},{}", t.x, t.y);
				continue;
			}
			// Each board top sits within a couple of pixels of the floor.
			let tops = mesh
				.triangles
				.iter()
				.filter(|face| face.iter().all(|v| v.finish == models::Finish::Timber && (0.03..0.06).contains(&v.pos.z)));
			assert_eq!(tops.count(), 6);
		}
		assert!(wet);
	}
}
