//! Blue candy dropped by defeated enemies. Its floor position controls
//! collection and collisions independently of the visible bounce.
use super::*;

const RADIUS: f32 = 8. / 32.;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Jawbreaker {
	velocity: Vec2f,
	rise: f32,
	pub height: f32,
	pub age: f32,
}

impl Jawbreaker {
	pub(super) fn advance(&mut self, pos: &mut Vec2f, level: &Level, triggers: &Triggers) {
		self.age += DT;

		// At 32 pixels per tile and 32 Hz, the original gravity of
		// 1.125 pixels per tick squared is 36 tiles per second squared.
		self.rise -= 36. * DT;
		self.height += self.rise * DT;
		if self.height <= 0. {
			self.height = 0.;
			self.rise = -self.rise;
		}

		let step = self.velocity * DT;
		let next = level.slide(*pos, step, RADIUS);
		if triggers.blocked(next, RADIUS) || level.terrain.bits(next) & (liquid::WATER | liquid::DEATH) != 0 {
			self.velocity = -self.velocity;
		} else {
			// The component removed by slide is normal to the wall,
			// including on the Plaza's diagonal rock faces.
			let blocked = *pos + step - next;
			if blocked.len_sqr() > 1e-9 {
				self.velocity = -self.velocity.reflect(blocked);
			}
			*pos = next;
		}
	}
}

impl Game {
	pub(super) fn drop_jawbreakers(&mut self, pos: Vec2f, count: u8) {
		let rng = &mut self.random;
		for _ in 0..count {
			let candy = Jawbreaker {
				velocity: Vec2f(rng.uniform(-1.0..1.), rng.uniform(-1.0..1.)),
				rise: rng.uniform(6.0..10.),
				height: 15. / 32.,
				age: 0.,
			};
			// Four seconds plus a jitter of 0..31 original 32 Hz frames.
			let frames = 4 * 32 + u16::from(rng.uniform(0u8..32));
			let ticks = (frames * TICKS_PER_SECOND).div_ceil(32);
			self.pickups.push(Pickup { pos, kind: PickupKind::Jawbreaker(candy), remaining: Some(ticks) });
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn drops_scatter_rebound_and_expire_without_removing_map_pickups() {
		let mut g = test_game(0, 0);
		let start = g.player.pos;
		let permanent = g.pickups.len();
		g.drop_jawbreakers(start, 6);
		let mut rebounded = false;
		let mut blinked = false;
		for tick in 1..=600 {
			g.update_pickups();
			for drop in &g.pickups[permanent..] {
				if !drop.visible() {
					assert!(drop.remaining.unwrap() < TICKS_PER_SECOND);
					blinked = true;
				}
			}
			if tick == 30 {
				assert_ne!(g.pickups[permanent].pos, g.pickups[permanent + 1].pos);
			}
			if tick < 480 {
				assert_eq!(g.pickups.len(), permanent + 6);
				let PickupKind::Jawbreaker(candy) = g.pickups[permanent].kind else { panic!() };
				assert!(candy.height >= 0.);
				rebounded |= candy.height == 0. && candy.rise > 0.;
			}
		}
		assert!(rebounded);
		assert!(blinked);
		assert_eq!(g.pickups.len(), permanent);
	}

	#[test]
	fn wall_reflects_the_normal_velocity_and_collection_uses_the_shadow() {
		let mut g = test_game(0, 0);
		let mut pos = Vec2f(84.75, 25.5);
		let map = &mut g.level.terrain;
		map.tiles[25 * map.width + 85] = 943; // hedge
		let mut candy = Jawbreaker { velocity: Vec2f(1., 0.5), height: 1.5, rise: 1., age: 0. };
		candy.advance(&mut pos, &g.level, &g.triggers);
		assert_eq!(pos.x, 84.75);
		assert!(pos.y > 25.5);
		assert!(candy.velocity.distance(Vec2f(-1., 0.5)) < 0.001);

		g.pickups = vec![Pickup::placed(pos, PickupKind::Jawbreaker(candy))];
		g.player.pos = pos;
		g.collect();
		assert!(g.pickups.is_empty());
		assert_eq!(g.jawbreakers, 1);
		assert_eq!(g.score, 0);
		assert_eq!(g.take_cues(), 1 << Cue::Coin as usize);
	}
}
