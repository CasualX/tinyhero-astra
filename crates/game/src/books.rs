//! Upright books in Fairy Tale Trail. The drawings extend far behind the
//! actual covers. Replace those tiles before connecting the walkable floor.
use crate::Scenery;
use cvmath::Vec2f;
use std::f32::consts::FRAC_PI_2;

pub struct Book {
	pub center: Vec2f,
	pub width: f32,
	pub rotation: f32,
}

impl Book {
	/// Position of the paper relative to the cover tips.
	pub fn fore_edge(&self, y: f32) -> Vec2f {
		Vec2f(-self.width * 0.5 + 0.27 - 0.24 * y * y, y)
	}

	/// Outer edge of the binding, shared by the mesh and collision.
	/// The local spine faces east and runs from back cover to front.
	pub fn spine(&self) -> [Vec2f; 17] {
		std::array::from_fn(|i| {
			let (sin, cos) = ((i as f32 / 8. - 1.) * FRAC_PI_2).sin_cos();
			Vec2f(self.width * 0.5 - 0.66 * (1. - cos), sin)
		})
	}

	fn outline(&self) -> Vec<Vec2f> {
		let left = -self.width * 0.5;
		let (s, c) = self.rotation.sin_cos();
		let x = Vec2f(c, s);
		let y = Vec2f(-s, c);
		let pages = (-4..=4).rev().map(|i| self.fore_edge(i as f32 * 0.2));
		[Vec2f(left, 1.), Vec2f(left, 0.8)]
			.into_iter()
			.chain(pages)
			.chain([Vec2f(left, -0.8), Vec2f(left, -1.)])
			.chain(self.spine())
			.map(|p| self.center + x * p.x + y * p.y)
			.collect()
	}
}

impl Scenery {
	pub(super) fn fairy_books(tiles: &mut [u16], width: usize) -> Self {
		let mut scenery = Self::default();
		for (i, &raw) in tiles.iter().enumerate() {
			let x = (i % width) as f32;
			let y = (i / width) as f32;
			let book = match raw & 2047 {
				// The last rounded corner survives even where the rest of
				// the cover has no solid tiles (notably in area three).
				963 => Book { center: Vec2f(x - 2.5, y), width: 7., rotation: 0. },
				// South-facing spines have different lengths. Count only
				// the base, stopping before projected pages or a gallery.
				1004 => {
					let rows = (1..=i / width).take_while(|&dy| matches!(tiles[i - dy * width] & 2047, 964 | 984)).count();
					let length = (rows + 1) as f32;
					Book { center: Vec2f(x + 1., y + 1. - length * 0.5), width: length, rotation: FRAC_PI_2 }
				}
				_ => continue,
			};
			scenery.contours.add(&book.outline());
			scenery.books.push(book);
		}
		for tile in tiles {
			if matches!(*tile & 2047, 901..=905 | 921..=925 | 941..=945 | 961..=965 | 981..=982 | 984..=985 | 1001..=1002 | 1004..=1005)
			{
				*tile = 61; // grass beneath and behind the book
			}
		}
		scenery
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::{Level, PLAYER_RADIUS};
	const MAPS: &[u8] = include_bytes!("../../../assets/mike/maps.bin");

	#[test]
	fn books_block_the_floor_across_both_covers() {
		for (area, count) in [9, 4, 1].into_iter().enumerate() {
			let level = Level::decode(MAPS, 2, area).unwrap();
			let t = &level.terrain;
			assert_eq!(t.scenery.books.len(), count);
			for book in &t.scenery.books {
				assert!(matches!(book.width as usize, 6 | 7 | 9));
				let (s, c) = book.rotation.sin_cos();
				for i in 0..book.width as usize {
					for side in [-0.5, 0.5] {
						let p = book.center + Vec2f(c, s) * (i as f32 + 0.5 - book.width * 0.5) + Vec2f(-s, c) * side;
						assert!(!t.floor.at(p).walkable && t.bits(p) & 15 == 15, "area {area}, {p:?}");
					}
				}
			}
		}
	}

	#[test]
	fn garden_uses_the_binding_outline_and_leaves_ground_behind_it_open() {
		let level = Level::decode(MAPS, 2, 0).unwrap();
		let behind = Vec2f(122., 200.5);
		assert_eq!(level.slide(behind, Vec2f::X * 9., PLAYER_RADIUS), behind + Vec2f::X * 9.);
		let stop = level.slide(Vec2f(126., 199.), Vec2f::Y * 6., PLAYER_RADIUS);
		assert!((stop.y - (201. - PLAYER_RADIUS)).abs() < 0.001);
		assert_eq!(level.terrain.bits(Vec2f(129.96, 201.04)) & 15, 0);
		assert_eq!(level.terrain.bits(Vec2f(129.94, 202.)) & 15, 15);
		let stop = level.slide(Vec2f(138., 201.), -Vec2f::Y * 6., PLAYER_RADIUS);
		assert!((stop.y - (199. + PLAYER_RADIUS)).abs() < 0.001);
	}
}
