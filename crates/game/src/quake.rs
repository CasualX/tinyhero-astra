//! Four seconds of independent explosions anchored at the pickup site.
use super::*;

const DURATION: u16 = 4 * TICKS_PER_SECOND;
const REACH: f32 = 300. / 32.;
const RADIUS: f32 = 25. / 32.;

pub(super) struct Quake {
	origin: Vec2f,
	ticks: u16,
}

pub struct Blast {
	pub pos: Vec2f,
	ticks: u16,
	spent: bool,
}

impl Blast {
	/// Six frames held for two original 32 Hz ticks each.
	pub fn frame(&self) -> usize {
		usize::from(self.ticks * 16 / TICKS_PER_SECOND)
	}
}

impl Game {
	pub fn quake_remaining(&self) -> f32 {
		self.quakes.last().map_or(0., |q| f32::from(DURATION - q.ticks) * DT)
	}

	pub(super) fn start_quake(&mut self) {
		self.quakes.push(Quake { origin: self.player.pos, ticks: 0 });
		self.say(Speech::FireInTheHole);
	}

	pub(super) fn update_quakes(&mut self) {
		self.blasts.retain_mut(|blast| {
			blast.ticks += 1;
			blast.frame() < 6
		});
		for quake in &mut self.quakes {
			// Schedule exactly 32 blasts per second on the 120 Hz clock.
			let before = quake.ticks * 32 / TICKS_PER_SECOND;
			quake.ticks += 1;
			if quake.ticks * 32 / TICKS_PER_SECOND == before {
				continue;
			}
			if before % 4 == 0 {
				self.cues.emit(Cue::Nuke);
			}
			let pos = quake.origin + Vec2f(self.random.uniform(-REACH..REACH), self.random.uniform(-REACH..REACH));
			self.blasts.push(Blast { pos, ticks: 0, spent: false });
		}
		self.quakes.retain(|q| q.ticks < DURATION);

		// A moving enemy can enter the blast while it animates. Each
		// explosion spends its hit once, even against an armored target.
		for i in 0..self.blasts.len() {
			let blast = &mut self.blasts[i];
			if blast.spent {
				continue;
			}
			if let Some(index) = self.enemies.iter().position(|e| {
				e.targetable()
					&& e.pos.distance_sqr(blast.pos) <= (RADIUS + e.radius).powi(2)
					&& (self.level.height(e.pos) - self.level.height(blast.pos)).abs() <= MAX_STEP
			}) {
				blast.spent = true;
				self.damage_enemy(index, enemies::Damage::Full(10));
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn pickup_starts_a_four_second_barrage_without_clearing_the_screen() {
		let mut g = test_game(0, 0);
		let origin = g.player.pos;
		g.pickups = vec![Pickup::placed(origin, PickupKind::Misc(0))];
		g.enemies = vec![Enemy::from_object(&MapObject { pos: origin + Vec2f::X, kind: 0, params: [0; 4] }).unwrap()];
		g.shots.push(Shot::enemy(0, origin, Vec2f::X, 1.));
		g.collect();
		assert_eq!(g.speech(), Some(Speech::FireInTheHole));
		assert_eq!(g.quake_remaining(), 4.);
		assert!(g.blasts.is_empty());
		assert_eq!(g.enemies.len(), 1);
		assert_eq!(g.shots.len(), 1);
		assert_eq!(g.take_cues(), 1 << (VOICE_START + Speech::FireInTheHole as usize));

		g.player.pos += Vec2f::X * 20.;
		let mut blasts = 0;
		let mut sounds = 0;
		for tick in 1..=480 {
			g.update_quakes();
			if let Some(b) = g.blasts.last().filter(|b| b.ticks == 0) {
				let delta = b.pos - origin;
				assert!(delta.x.abs() <= REACH && delta.y.abs() <= REACH);
				blasts += 1;
			}
			sounds += (g.take_cues() >> Cue::Nuke as usize) & 1;
			assert_eq!(blasts, tick * 32 / 120);
		}
		assert_eq!((blasts, sounds), (128, 32));
		assert_eq!(g.quake_remaining(), 0.);
		for _ in 0..45 {
			g.update_quakes();
		}
		assert!(g.blasts.is_empty());
	}

	#[test]
	fn a_live_blast_only_hits_locally_and_spends_its_damage_once() {
		let mut g = test_game(0, 0);
		let pos = g.player.pos;
		let enemy = |kind, pos| Enemy::from_object(&MapObject { kind, pos, params: [0; 4] }).unwrap();
		g.enemies = vec![enemy(0, pos + Vec2f::X * 2.), enemy(0, pos)];
		g.blasts.push(Blast { pos, ticks: 0, spent: false });
		g.update_quakes();
		assert_eq!(g.enemies.len(), 1);
		assert_eq!(g.enemies[0].pos, pos + Vec2f::X * 2.);
		assert_eq!(g.score, 100);

		g.enemies[0] = enemy(5, pos);
		g.update_quakes();
		assert_eq!(g.enemies[0].hp, 40 * HP_UNIT);
		g.blasts.push(Blast { pos, ticks: 0, spent: false });
		for _ in 0..45 {
			g.update_quakes();
		}
		assert_eq!(g.enemies[0].hp, 30 * HP_UNIT);
	}
}
