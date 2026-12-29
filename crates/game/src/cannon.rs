//! Castle artillery. The painted hammer, wheels and cork tether used to
//! block entire squares of parquet beyond the edges of the carriage.
use crate::Scenery;
use cvmath::Vec2f;

pub struct Cannon {
	pub center: Vec2f,
	pub facing: f32,
	pub cork: bool,
}

impl Cannon {
	fn outline(&self) -> [Vec2f; 11] {
		// Local +X follows the barrel. The axle sits 0.27 south of the
		// anchor, with the two wheel rims 0.64 to either side.
		let muzzle = if self.cork { 1.50 } else { 1.14 };
		[
			(-1.02, -0.32),
			(-0.54, -0.49),
			(0.54, -0.49),
			(0.54, -0.20),
			(muzzle, -0.20),
			(muzzle, 0.64),
			if self.cork { (1.03, 1.04) } else { (0.54, 0.64) },
			(0.54, 1.04),
			(-0.54, 1.04),
			(-0.54, 0.54),
			(-1.02, 0.36),
		]
		.map(|(x, y)| self.center + Vec2f(x * self.facing, y))
	}
}

impl Scenery {
	pub(super) fn fairy_cannons(&mut self, tiles: &mut [u16], width: usize) {
		for (y, row) in tiles.chunks_exact_mut(width).enumerate() {
			for (x, triplet) in row.windows(3).enumerate() {
				let (facing, tip) = match triplet[1] & 2047 {
					1162 => (-1., triplet[0]),
					1165 => (1., triplet[2]),
					_ => continue,
				};
				let gun =
					Cannon { center: Vec2f(x as f32 + 1.5, y as f32 + 0.5), facing, cork: matches!(tip & 2047, 1107 | 1108) };
				self.contours.add(&gun.outline());
				self.cannons.push(gun);
			}
			for tile in row {
				if matches!(*tile & 2047, 1107 | 1108 | 1127 | 1128 | 1161..=1167 | 1182 | 1185) {
					*tile = 663; // parquet
				}
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::{Level, PLAYER_RADIUS};
	const MAPS: &[u8] = include_bytes!("../../../assets/mike/maps.bin");

	#[test]
	fn room_below_the_northwest_stairs_has_a_clear_loop_around_the_cannon() {
		let level = Level::decode(MAPS, 2, 0).unwrap();
		// Pass the muzzle, round the wheel and hammer, and return
		// between the cannon and the CAPS packet.
		let nw = Vec2f(78.94, 82.60);
		let se = Vec2f(81.94, 84.95);
		let mut p = nw;
		for q in [Vec2f(nw.x, se.y), se, Vec2f(se.x, nw.y), nw] {
			assert_eq!(level.slide(p, q - p, PLAYER_RADIUS), q);
			p = q;
		}
	}

	#[test]
	fn parquet_is_clear_up_to_the_carriage() {
		for (area, count) in [19, 15, 26].into_iter().enumerate() {
			let level = Level::decode(MAPS, 2, area).unwrap();
			let guns = &level.terrain.scenery.cannons;
			assert_eq!(guns.len(), count);
			for gun in guns {
				let p = gun.center;
				let forward = Vec2f::X * gun.facing;
				// Approach the tail from the hall, then the wheel from below.
				for (dir, edge) in [(-forward, 1.02), (Vec2f::Y, 1.04)] {
					let stop = level.slide(p + dir * 2., -dir * 2., PLAYER_RADIUS);
					assert!(stop.distance(p + dir * (edge + PLAYER_RADIUS)) < 0.001, "area {area}, {p:?}, {stop:?}");
					assert_eq!(level.height(stop), level.height(p));
					assert_eq!(level.terrain.bits(stop) & 15, 0);
				}
				assert_eq!(level.terrain.bits(p) & 15, 15);
				assert_eq!(level.terrain.bits(p + Vec2f::Y) & 15, 15);
				let rope = p + forward + Vec2f::Y;
				assert_eq!(level.terrain.bits(rope) & 15 != 0, gun.cork);
			}
		}
	}
}
