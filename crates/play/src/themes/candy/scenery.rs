//! Hand-placed sights and counters for the three sections of Candy Cane Lane.
use super::*;

// Large displays sit inside closed lawns, close to the paths that look
// into them. The small stands replace individual sweets along the route.
pub(super) fn display(t: Tile<'_>) -> Option<(displays::Display, f32)> {
	use displays::Display::*;
	let site = (t.x, t.y);
	Some(match t.level.area {
		0 => match site {
			// Cookie court, bakery windows and the east bedrooms.
			(40, 9) | (58, 48) | (158, 45) => (Cake, 1.),
			(24, 19) | (47, 29) => (Cake, 0.83),
			(41, 13) | (21, 20) | (56, 45) | (48, 32) | (155, 46) | (57, 12) => (Macarons, 1.58),
			(41, 21) | (58, 16) => (Sundae, 1.37),
			// Citrus grove and lollipop garden.
			(30, 17)
			| (41, 35)
			| (24, 58)
			| (38, 63)
			| (13, 74)
			| (30, 80)
			| (72, 80)
			| (84, 114)
			| (99, 128)
			| (117, 137)
			| (39, 151)
			| (72, 151)
			| (153, 151) => (Macarons, 0.9),
			(16, 60) | (41, 69) | (66, 135) | (20, 152) | (135, 150) => (Sundae, 0.92),
			_ => return None,
		},
		1 => match site {
			// Ice cream counters at the rink corners.
			(3, 26)
			| (47, 26)
			| (14, 41)
			| (26, 41)
			| (90, 9)
			| (115, 13)
			| (130, 13)
			| (144, 9)
			| (90, 46)
			| (147, 46)
			| (115, 73)
			| (152, 73)
			| (130, 103)
			| (154, 103) => (Sundae, 1.),
			(42, 68) | (5, 56) | (30, 54) | (94, 96) | (109, 117) | (94, 147) => (Sundae, 0.89),
			(37, 70)
			| (46, 66)
			| (15, 69)
			| (18, 61)
			| (34, 81)
			| (67, 108)
			| (59, 132)
			| (16, 144)
			| (53, 144)
			| (81, 152)
			| (117, 160) => (Macarons, 0.91),
			_ => return None,
		},
		2 => match site {
			// The long island between the gumdrop lanes and the chocolate river.
			(62, 78) | (85, 76) | (107, 89) => (Fountain, 1.07),
			(72, 89) | (108, 77) => (Machine, 1.38),
			(65, 76) | (82, 77) | (104, 90) | (69, 90) | (109, 80) => (Macarons, 1.54),
			// Use different silhouettes at turns in the otherwise uniform maze.
			(119, 54)
			| (150, 38)
			| (116, 89)
			| (48, 57)
			| (13, 55)
			| (45, 80)
			| (20, 97)
			| (35, 109)
			| (14, 126)
			| (39, 140)
			| (120, 150)
			| (19, 161)
			| (46, 178) => (Machine, 0.98),
			(112, 66) | (30, 90) | (44, 114) | (21, 135) | (30, 152) | (33, 169) => (Macarons, 0.93),
			_ => return None,
		},
		_ => return None,
	})
}

pub(super) fn shop(t: Tile<'_>) -> bool {
	match t.level.area {
		0 => matches!(
			(t.x, t.y),
			(28, 4)
				| (74, 4)
				| (142, 4)
				| (173, 15)
				| (13, 42)
				| (101, 43)
				| (40, 52)
				| (143, 60)
				| (185, 77)
				| (17, 101)
				| (108, 111)
				| (144, 147)
		),
		1 => matches!((t.x, t.y), (91, 61) | (104, 22) | (134, 61) | (60, 66) | (118, 130)),
		2 => (t.x, t.y) == (154, 138),
		_ => false,
	}
}

#[test]
fn displays_leave_the_playable_floor_clear() {
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(include_bytes!("../../../../../assets/mike/maps.bin"), 1, area).unwrap();
		let map = &level.terrain;
		// Treat every room with an object as playable, even behind doors
		// or reached by a teleporter. Only empty, sealed lawns can host
		// a display without an existing solid base.
		let mut open = vec![false; map.tiles.len()];
		let mut stack: Vec<_> = level.objects.iter().map(|o| (o.pos.x as usize, o.pos.y as usize)).collect();
		while let Some((x, y)) = stack.pop() {
			let i = y * map.width + x;
			if open[i] || !map.floor.patch(x, y).walkable {
				continue;
			}
			open[i] = true;
			let t = Tile::new(&level, x, y);
			for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
				if let Some(n) = t.neighbor(dx, dy) {
					stack.push((n.x, n.y));
				}
			}
		}

		let mut mesh = Mesh::default();
		let mut stands = 0;
		let mut shops = 0;
		for i in 0..map.tiles.len() {
			let t = Tile::new(&level, i % map.width, i / map.width);
			if shop(t) {
				for dx in -1..=1 {
					let n = t.neighbor(dx, 0).unwrap();
					assert!(n.solid() && n.style().height == WALL_HEIGHT && n.style().detail.is_none());
				}
				shops += 1;
			}
			if display(t).is_none() {
				continue;
			}
			stands += 1;
			mesh.clear();
			t.decorate(t.style(), &mut mesh);
			let site = (area + 1, t.x, t.y);
			assert!(!open[i] && !mesh.triangles.is_empty(), "{site:?}");
			if t.solid() {
				assert!(matches!(t.id, 10..=12 | 30..=32 | 50..=51 | 922 | 924 | 962 | 964 | 982 | 984), "{site:?}");
			} else {
				assert_eq!(t.id, GRASS, "{site:?}");
			}
			for tri in &mesh.triangles {
				let [a, b, c] = tri.map(|v| v.pos);
				assert!((b - a).cross(c - a).len_sqr() > 0., "{site:?}");
				for p in [a, b, c] {
					if p.z > 0.3 {
						continue;
					}
					let x = (t.x as f32 + 0.5 + p.x) as usize;
					let y = (t.y as f32 + 0.5 + p.y) as usize;
					assert!(!open[y * map.width + x], "{site:?} intrudes at {x},{y}");
				}
			}
		}
		assert_eq!((stands, shops), [(31, 12), (31, 5), (29, 1)][area]);
	}
}
