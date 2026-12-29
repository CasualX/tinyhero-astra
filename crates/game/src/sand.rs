//! Loose sand on the Games Gallery checkerboard. Corner order is NW, NE,
//! SE, SW. Both colors of the original edge art have the same silhouette.
use super::*;

#[rustfmt::skip]
fn corners(id: u16) -> u8 {
	match id {
		1082 | 1087 => 4,
		1083 | 1088 | 1092 => 12,
		1084 | 1089 => 8,
		1102 | 1107 => 14,
		1104 | 1109 => 13,
		1121 | 1126 | 1131 | 1151 => 6,
		1125 | 1130 | 1132 | 1152 => 9,
		1142 | 1147 => 7,
		1144 | 1149 => 11,
		1162 | 1167 => 2,
		1163 | 1168 => 3,
		1164 | 1169 => 1,
		// Sand, including the old crab, beach toys and their painted shadows.
		901..=904 | 922..=924 | 930..=931 | 941..=951 | 961..=971 | 977..=978 | 981..=991 | 996
		| 1002..=1011 | 1022..=1031 | 1042..=1051 | 1062..=1071 => 15,
		_ => 0,
	}
}

impl Scenery {
	pub(super) fn sand_pits(&mut self, tiles: &[u16], width: usize) {
		// Include checks under rail shadows, blocks and the table. Share each vertex
		// across all four incident tiles so those corners still meet.
		let stride = width + 1;
		let mut grid = vec![false; stride * (tiles.len() / width + 1)];
		let indices = |i: usize| {
			let p = i + i / width;
			[p, p + 1, p + stride + 1, p + stride]
		};
		for (i, &tile) in tiles.iter().enumerate() {
			let mask = corners(tile & 0x7ff);
			for (bit, j) in indices(i).into_iter().enumerate() {
				grid[j] |= mask & (1 << bit) != 0;
			}
		}
		self.sand = tiles
			.iter()
			.enumerate()
			.map(|(i, &tile)| {
				let id = tile & 0x7ff;
				if corners(id) == 0 && !matches!(id, 42 | 105 | 282..=289 | 301..=314 | 319 | 320) {
					return 0;
				}
				let [a, b, c, d] = indices(i).map(|j| grid[j] as u8);
				a | b << 1 | c << 2 | d << 3
			})
			.collect();
	}
}

impl Terrain {
	pub fn sand_mask(&self, x: usize, y: usize) -> u8 {
		self.scenery.sand.get(y * self.width + x).copied().unwrap_or(0)
	}

	pub fn sand_depth(&self, p: Vec2f) -> f32 {
		if !(0. ..self.width as f32).contains(&p.x) || !(0. ..self.height as f32).contains(&p.y) {
			return 0.;
		}
		let mask = self.sand_mask(p.x as usize, p.y as usize);
		let [a, b, c, d] = [1, 2, 4, 8].map(|bit| (mask & bit != 0) as u8 as f32);
		let (x, y) = (p.x.fract(), p.y.fract());
		(a + (b - a) * x) * (1. - y) + (d + (c - d) * x) * y
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Imprint {
	Boot,
	Robot,
	Paw,
	Coil,
	Point,
	Roller,
}

pub struct SandPrint {
	pub pos: Vec2f,
	pub forward: Vec2f,
	pub shape: Imprint,
	pub age: f32,
}

impl SandPrint {
	pub const LIFETIME: f32 = 3.8;

	pub(super) fn press(self, terrain: &Terrain, prints: &mut Vec<Self>) {
		if terrain.sand_depth(self.pos) > 0.4 {
			prints.push(self);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn sand_reaches_across_edge_tiles_and_rail_shadows() {
		let g = test_game(4, 2);
		let t = &g.level.terrain;
		assert_eq!(t.sand_depth(Vec2f(15.5, 73.5)), 0.);
		assert_eq!(t.sand_depth(Vec2f(18.5, 75.5)), 1.);
		assert_eq!(t.sand_depth(Vec2f(22.5, 94.5)), 0.5);
		// The missing inside corner at (33, 73) joins two edge tiles.
		assert_eq!(t.sand_mask(33, 73), 8);
		for pos in [Vec2f(33., 73.75), Vec2f(33.25, 74.), Vec2f(22., 94.)] {
			let a = t.sand_depth(pos - Vec2f::dup(0.001));
			let b = t.sand_depth(pos + Vec2f::dup(0.001));
			assert!((a - b).abs() < 0.01);
		}
	}

	#[test]
	fn boots_alternate_with_travel_and_fade_after_stopping() {
		let mut g = test_game(4, 2);
		g.enemies.clear();
		g.pickups.clear();
		g.player.pos = Vec2f(85., 101.);
		let walk = Controls { movement: -Vec2f::X, aim: Vec2f::Y, ..Controls::default() };
		for _ in 0..52 {
			g.tick(walk);
		}
		assert!(g.sand_prints.len() >= 5);
		for pair in g.sand_prints.windows(2) {
			let [a, b] = [&pair[0], &pair[1]];
			assert_eq!(a.shape, Imprint::Boot);
			assert_eq!(a.forward, -Vec2f::X);
			assert!((a.pos.x - b.pos.x - 0.53).abs() < 0.001);
			assert!((a.pos.y - 101.) * (b.pos.y - 101.) < 0.);
		}
		for _ in 0..5 * TICKS_PER_SECOND {
			g.tick(Controls::default());
		}
		assert!(g.sand_prints.is_empty());
		g.triggers.ship = 1.;
		for _ in 0..20 {
			g.tick(walk);
		}
		assert!(g.sand_prints.is_empty());
	}
}
