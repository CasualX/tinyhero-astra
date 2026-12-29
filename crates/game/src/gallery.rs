//! Diagonal bumper runs in Games Gallery. Each clipped cell has a checker
//! floor and a triangular wall shared by the collision contours and renderer.
use super::{Scenery, Vec2f};

#[derive(Clone, Copy)]
pub struct Arcade {
	pub center: Vec2f,
}

impl Arcade {
	// Clockwise around the joystick cabinet, in local tile units.
	pub const BASE: [Vec2f; 8] = [
		Vec2f(-2., -4.5),
		Vec2f(2., -4.5),
		Vec2f(5., -1.5),
		Vec2f(5., 1.5),
		Vec2f(2., 4.5),
		Vec2f(-2., 4.5),
		Vec2f(-5., 1.5),
		Vec2f(-5., -1.5),
	];
}

impl Scenery {
	/// The open corner of a half tile, clockwise from northwest.
	pub fn rail_cut(&self, index: usize) -> Option<usize> {
		self.rail_cuts.get(index).copied().flatten().map(usize::from)
	}

	pub(crate) fn gallery_walls(&mut self, tiles: &mut [u16], width: usize, area: usize) {
		const NW: u8 = 0;
		const NE: u8 = 1;
		const SE: u8 = 2;
		const SW: u8 = 3;
		// Westernmost cell, length and open corner. Keep single square posts
		// beside toy blocks, table edges and doors out of these runs.
		#[rustfmt::skip]
		let runs: &[(usize, usize, usize, u8)] = match area {
			0 => &[
				(60, 84, 3, SE), (67, 82, 3, SW), (60, 90, 3, NE), (67, 92, 3, NW),
				(73, 71, 1, NW), (105, 55, 1, NW),
			],
			1 => &[
				(7, 71, 12, SE), (19, 17, 10, SE), (30, 24, 7, NW), (74, 18, 3, NE),
				(30, 57, 4, SW), (7, 93, 7, NE), (16, 99, 7, NW),
				(41, 29, 1, SE), (83, 30, 1, SE),
				// Both faces of the narrow connector beside the sand pit.
				(124, 60, 3, SE), (124, 59, 2, NW),
			],
			2 => &[
				(4, 5, 1, SE), (53, 5, 1, SW), (4, 47, 1, SE),
				(63, 40, 11, SE), (88, 30, 5, SW), (93, 47, 8, SW),
				(63, 95, 1, NE), (64, 118, 4, NE), (97, 121, 4, NW),
			],
			_ => return,
		};
		let height = tiles.len() / width;
		let checker = |x: usize, y: usize| if (x + y + usize::from(area == 2)).is_multiple_of(2) { 320 } else { 319 };
		if area == 1 && width > 31 && height > 73 && tiles[68 * width + 21] & 2047 == 101 {
			// Clear the old solid island and the painted strip inside it.
			for y in 64..73 {
				for x in 21..31 {
					tiles[y * width + x] = checker(x, y);
				}
			}
			let arcade = Arcade { center: Vec2f(26., 68.5) };
			self.contours.add(&Arcade::BASE.map(|p| arcade.center + p));
			self.arcade = Some(arcade);
		}
		// Fill the painted notches where two beveled ends meet letter blocks.
		for (map, x, y, id) in [(1, 83, 29, 142), (2, 63, 96, 63)] {
			if area == map && x < width && y < height && tiles[y * width + x] & 2047 == id {
				tiles[y * width + x] = 83;
			}
		}
		self.rail_cuts.resize(tiles.len(), None);
		let mut backing = Vec::new();
		for &(x, y, len, cut) in runs {
			let north = matches!(cut, NW | SE);
			if x + len > width || y >= height || (north && len > y + 1) || (!north && y + len > height) {
				continue;
			}
			for k in 0..len {
				let (x, y) = (x + k, if north { y - k } else { y + k });
				if k > 0 {
					let inner = match cut {
						NW => (x, y + 1),
						NE | SE => (x - 1, y),
						SW => (x, y - 1),
						_ => unreachable!(),
					};
					backing.push(inner);
				}
				let i = y * width + x;
				let p = Vec2f(x as f32, y as f32);
				let corners = [p, p + Vec2f::X, p + Vec2f::dup(1.), p + Vec2f::Y];
				self.contours.add(&[1, 2, 3].map(|j| corners[(usize::from(cut) + j) % 4]));
				self.rail_cuts[i] = Some(cut);
				tiles[i] = checker(x, y);
			}
		}
		// A square grid sweep can still catch the tile behind a diagonal
		// joint. Let the same disc solver handle those backing cells too.
		// Tile 62 is the enclosed pink filler underneath the crown.
		for (x, y) in backing {
			let i = y * width + x;
			if self.rail_cut(i).is_some() {
				continue;
			}
			let p = Vec2f(x as f32, y as f32);
			self.contours.add(&[p, p + Vec2f::X, p + Vec2f::dup(1.), p + Vec2f::Y]);
			tiles[i] = 62;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::{Level, PLAYER_RADIUS};

	const MAPS: &[u8] = include_bytes!("../../../assets/mike/maps.bin");

	#[test]
	fn diagonals_share_solid_and_open_halves_with_projectiles_and_actors() {
		for area in 0..3 {
			let level = Level::decode(MAPS, 4, area).unwrap();
			let map = &level.terrain;
			let mut cells = 0;
			for i in 0..map.tiles.len() {
				let Some(cut) = map.scenery.rail_cut(i) else { continue };
				cells += 1;
				let center = Vec2f((i % map.width) as f32 + 0.5, (i / map.width) as f32 + 0.5);
				let out = [Vec2f(-1., -1.), Vec2f(1., -1.), Vec2f(1., 1.), Vec2f(-1., 1.)][cut].norm();
				assert_eq!(map.bits(center - out * 0.2) & 15, 15, "{area} {center:?}");
				assert_eq!(map.bits(center + out * 0.2) & 15, 0, "{area} {center:?}");
				let contact = center + out * PLAYER_RADIUS;
				let stopped = level.slide(center + out * 0.61, -out * 0.5, PLAYER_RADIUS);
				assert!(stopped.distance(contact) < 0.001, "{area} {center:?} {stopped:?}");
				let tangent = out.ccw() * 0.22;
				let slide = level.slide(stopped, tangent - out * 0.05, PLAYER_RADIUS);
				assert!(slide.distance(contact + tangent) < 0.001, "{area} {center:?} {slide:?}");
				// Walk across each internal seam in both directions.
				for sign in [-1., 1.] {
					let dir = out.ccw() * sign;
					let next = center + dir * std::f32::consts::SQRT_2;
					if map.scenery.rail_cut(next.y as usize * map.width + next.x as usize) != Some(cut) {
						continue;
					}
					let mut p = contact;
					for _ in 0..28 {
						p = level.slide(p, dir * 0.05 - out * 0.015, PLAYER_RADIUS);
					}
					assert!(p.distance(contact + dir * 1.4) < 0.01, "{area} {center:?} {dir:?} {p:?}");
				}
			}
			assert_eq!(cells, [14, 57, 36][area]);
		}
	}

	#[test]
	fn arcade_replaces_the_island_and_keeps_its_aisles_free() {
		let level = Level::decode(MAPS, 4, 1).unwrap();
		let center = level.terrain.scenery.arcade.unwrap().center;
		for i in 0..8 {
			let mid = (Arcade::BASE[i] + Arcade::BASE[(i + 1) % 8]) * 0.5;
			let p = center + mid;
			let delta = mid.norm() * 0.1;
			assert_eq!(level.terrain.bits(p - delta) & 15, 15);
			assert_eq!(level.terrain.bits(p + delta) & 15, 0);
		}
	}
}
