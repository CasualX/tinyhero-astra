//! Freestanding circus tents. The original drawing blocks only its bottom
//! row. The 3D canvas and the movement contour share the same hem instead.
use crate::Scenery;
use cvmath::Vec2f;
use std::f32::consts::TAU;

pub struct Tent {
	pub center: Vec2f,
}

impl Tent {
	pub const SCALE: f32 = 1.10;
	pub const PANELS: usize = 16;

	/// Local model coordinates, before placement and uniform scaling.
	pub fn hem() -> [Vec2f; Self::PANELS] {
		std::array::from_fn(|i| {
			let (s, c) = (TAU * i as f32 / Self::PANELS as f32).sin_cos();
			Vec2f(c, s) * 1.28
		})
	}
}

impl Scenery {
	pub(super) fn circus_tents(tiles: &mut [u16], width: usize) -> Self {
		let mut scenery = Self::default();
		for (i, tile) in tiles.iter_mut().enumerate() {
			let id = *tile & 2047;
			if id == 558 {
				let center = Vec2f((i % width) as f32 + 0.5, (i / width) as f32 + 0.5);
				scenery.contours.add(&Tent::hem().map(|p| center + p * Tent::SCALE));
				scenery.tents.push(Tent { center });
			}
			if matches!(id, 498..=499 | 517..=519 | 537..=539 | 557..=560 | 577..=580) {
				*tile = 1; // carpet beneath the canvas, flag and shadow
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
	fn canvas_stops_approaches_from_every_side() {
		for (area, count) in [1, 2, 3].into_iter().enumerate() {
			let level = Level::decode(MAPS, 3, area).unwrap();
			let map = &level.terrain;
			assert_eq!(map.scenery.tents.len(), count);
			for tent in &map.scenery.tents {
				let p = tent.center;
				for d in [Vec2f::X, -Vec2f::X, Vec2f::Y, -Vec2f::Y] {
					assert!(!map.floor.at(p + d).walkable);
					assert_eq!(map.bits(p + d * 1.35) & 15, 15);
					assert_eq!(map.bits(p + d * 1.45) & 15, 0);
					let stop = level.slide(p + d * 2., -d * 2., PLAYER_RADIUS);
					assert!(stop.distance(p + d * (1.408 + PLAYER_RADIUS)) < 0.001, "{area} {p:?} {stop:?}");
				}
				// The squared-off ends of the old solid row are now clear.
				for x in [-1.46, 1.46] {
					assert_eq!(map.bits(p + Vec2f(x, 0.4)) & 15, 0);
				}
			}
		}
	}

	#[test]
	fn player_can_round_the_tent_in_the_narrow_corridor() {
		let level = Level::decode(MAPS, 3, 2).unwrap();
		// 4-3, between the eastern side of the tent and the wall at x = 61.
		let mut p = Vec2f(60.4, 193.5);
		for target in [Vec2f(60.4, 189.5), Vec2f(56.5, 189.5), Vec2f(56.5, 193.5), p] {
			let next = level.slide(p, target - p, PLAYER_RADIUS);
			assert!(next.distance(target) < 0.001, "{next:?} {target:?}");
			p = next;
		}
	}
}
