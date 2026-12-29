//! Weapon IDs match the map's weapon pickup parameter. At 32 pixels per tile
//! and 32 original frames per second, pixels/frame convert 1:1 to tiles/sec.
use super::*;
use enemies::Damage;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Weapon {
	SuctionCup,
	Cake,
	Oozie,
	RubberBand,
	Toothpaste,
	Tracer,
	PixieDust,
	Rock,
	HeatSeeker,
	ElephantGun,
	Pie,
	DoubleShot,
	TripleShot,
	Flamethrower,
	RocketGun,
}

struct Spec {
	name: &'static str,
	rounds: Option<u16>,
	first_world: usize,
	damage: u8,
	speed: f32,
	lifetime: f32,
	interval: f32,
}

impl Weapon {
	pub const ALL: [Weapon; 15] = {
		use Weapon::*;
		[
			SuctionCup,
			Cake,
			Oozie,
			RubberBand,
			Toothpaste,
			Tracer,
			PixieDust,
			Rock,
			HeatSeeker,
			ElephantGun,
			Pie,
			DoubleShot,
			TripleShot,
			Flamethrower,
			RocketGun,
		]
	};

	pub fn from_id(id: u8) -> Option<Self> {
		Self::ALL.get(id as usize).copied()
	}

	pub fn id(self) -> u8 {
		self as u8
	}

	pub fn name(self) -> &'static str {
		self.spec().name
	}

	/// Home world and first eligibility for random drops. Authored pickups may appear earlier.
	pub fn first_world(self) -> usize {
		self.spec().first_world
	}

	pub(super) fn drop_pool(world: usize) -> impl Iterator<Item = Self> {
		Self::ALL.into_iter().filter(move |w| {
			let spec = w.spec();
			spec.rounds.is_some() && spec.first_world <= world
		})
	}

	fn damage(self, world: usize) -> Damage {
		let spec = self.spec();
		if self == Weapon::SuctionCup || spec.first_world == world {
			Damage::Full(spec.damage)
		} else {
			Damage::Half(spec.damage)
		}
	}

	// Held input repeats even for the original tap-to-fire weapons so that
	// a continuous aim gesture on touch or a stick works for every weapon.
	#[rustfmt::skip]
	fn spec(self) -> Spec {
		use Weapon::*;
		let (name, rounds, first_world, damage, speed, lifetime, interval) = match self {
			SuctionCup   => ("SUCTION CUP",       None, 0,  1, 18., 0.25, 0.17),
			Cake         => ("CAKE",          Some(20), 1,  4, 13., 0.32, 0.42),
			Oozie        => ("OOZIE",        Some(100), 4,  1, 20., 0.31, 2./32.),
			RubberBand   => ("RUBBER BAND",   Some(50), 3,  3, 20., 2.00, 0.21),
			Toothpaste   => ("TOOTHPASTE",   Some(100), 1,  2, 18., 0.25, 1./32.),
			Tracer       => ("TRACER",        Some(50), 4,  4, 21., 1.00, 4./32.),
			PixieDust    => ("PIXIE DUST",    Some(40), 2,  7, 13., 2.00, 0.50),
			Rock         => ("ROCK",          Some(20), 0,  2, 13., 0.32, 0.30),
			HeatSeeker   => ("HEAT SEEKER",   Some(40), 2,  3, 17., 6.00, 0.30),
			ElephantGun  => ("ELEPHANT GUN",  Some(10), 0, 30, 18., 0.50, 0.36),
			Pie          => ("PIE",           Some(20), 3,  4, 15., 1.00, 0.27),
			DoubleShot   => ("DOUBLE SHOT",   Some(60), 0,  3, 18., 1.00, 0.19),
			TripleShot   => ("TRIPLE SHOT",   Some(60), 2,  4, 19., 1.00, 4./32.),
			Flamethrower => ("FLAMETHROWER", Some(100), 0,  3, 17., 0.25, 1./32.),
			RocketGun    => ("ROCKET GUN",    Some(20), 3,  7, 16., 3.00, 0.50),
		};
		Spec {name, rounds, first_world, damage, speed, lifetime, interval}
	}
}

/// Cycles in acquisition order. Slot zero is always the suction cup.
#[derive(Clone)]
pub struct Arsenal {
	slots: Vec<(Weapon, Option<u16>)>,
	selected: usize,
	/// Capacity in full pickups of each weapon's own ammo.
	pickup_limit: u16,
}

impl Default for Arsenal {
	fn default() -> Self {
		Self::with_difficulty(Difficulty::default())
	}
}

impl Arsenal {
	pub(super) fn with_difficulty(difficulty: Difficulty) -> Self {
		let pickup_limit = match difficulty {
			Difficulty::Easy => 5,
			Difficulty::Normal => 3,
			Difficulty::Hard => 2,
		};
		Self { slots: vec![(Weapon::SuctionCup, None)], selected: 0, pickup_limit }
	}

	pub fn current(&self) -> Weapon {
		self.slots[self.selected].0
	}

	/// None means this weapon has unlimited ammunition.
	pub fn ammo(&self) -> Option<u16> {
		self.slots[self.selected].1
	}

	/// Limited weapons in cycle order. The permanent suction cup is implicit.
	pub fn inventory(&self) -> impl Iterator<Item = (u8, u16)> + '_ {
		self.slots.iter().filter_map(|(weapon, ammo)| ammo.map(|amount| (weapon.id(), amount)))
	}

	pub fn from_inventory(difficulty: Difficulty, weapons: &[(u8, u16)], equipped: u8) -> Option<Self> {
		let mut arsenal = Self::with_difficulty(difficulty);
		for &(id, ammo) in weapons {
			let weapon = Weapon::from_id(id)?;
			let capacity = weapon.spec().rounds? * arsenal.pickup_limit;
			if !(1..=capacity).contains(&ammo) || arsenal.slots.iter().any(|slot| slot.0 == weapon) {
				return None;
			}
			arsenal.slots.push((weapon, Some(ammo)));
		}
		arsenal.selected = arsenal.slots.iter().position(|slot| slot.0.id() == equipped)?;
		Some(arsenal)
	}

	fn slot(&self, step: i8) -> usize {
		(self.selected as isize + step as isize).rem_euclid(self.slots.len() as isize) as usize
	}

	/// Weapon and ammunition that cycling by this many steps would select.
	pub fn preview(&self, step: i8) -> (Weapon, Option<u16>) {
		self.slots[self.slot(step)]
	}

	pub fn cycle(&mut self, step: i8) {
		self.selected = self.slot(step);
	}

	pub fn give(&mut self, weapon: Weapon) {
		let Some(amount) = weapon.spec().rounds else { return };
		if let Some((_, Some(ammo))) = self.slots.iter_mut().find(|(w, _)| *w == weapon) {
			*ammo = (*ammo + amount).min(amount * self.pickup_limit);
		} else {
			self.selected = self.slots.len();
			self.slots.push((weapon, Some(amount)));
		}
	}

	fn spend(&mut self) {
		let Some(rounds) = &mut self.slots[self.selected].1 else { return };
		if *rounds > 1 {
			*rounds -= 1;
		} else {
			self.slots.remove(self.selected);
			self.selected = 0;
		}
	}
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Flight {
	Straight,
	Ricochet,
	Homing,
	Lob,
	Spray,
	Ring,
}

/// A short section of the stream, bounded by two consecutive emissions.
/// Start and end are fractions of the unimpeded flight.
pub struct WaterJet {
	pub origin: Vec2f,
	pub travel: Vec2f,
	pub start: f32,
	pub end: f32,
}

impl WaterJet {
	pub(crate) const PERIOD: f32 = 1. / 16.;
	pub const LIFETIME: f32 = 0.75;
	// Enemy cooldowns round up to whole simulation ticks.
	pub const SPACING: f32 = (Self::PERIOD / DT).ceil() * DT;

	pub fn height(t: f32) -> f32 {
		(1. - t) * (1.13 + 3.46 * t)
	}
}

/// Successive hits feed one splash. Age drives its growth, dry measures
/// the time since the last drop. A stopped stream leaves no active hazard.
pub struct WaterImpact {
	pub pos: Vec2f,
	pub jet: WaterJet,
	pub age: f32,
	pub dry: f32,
}

impl WaterImpact {
	pub const DURATION: f32 = 0.9;
}

#[derive(Clone, Copy)]
pub struct Shot {
	pub pos: Vec2f,
	pub velocity: Vec2f,
	/// Height above the projectile's current floor.
	pub z: f32,
	pub underpass: bool,
	pub hostile: bool,
	/// Enemy sprite ID for hostile shots, or 60 for the caveman's stone wheel.
	pub source: u8,
	pub weapon: Option<Weapon>,
	gun_offset: Vec2f,
	flight: Flight,
	piercing: bool,
	age: f32,
	lifetime: f32,
}

impl Shot {
	pub fn enemy(source: u8, pos: Vec2f, velocity: Vec2f, life: f32) -> Self {
		Self {
			pos,
			velocity,
			z: 0.78,
			underpass: false,
			hostile: true,
			source,
			weapon: None,
			gun_offset: Vec2f::ZERO,
			flight: Flight::Straight,
			piercing: false,
			age: 0.,
			lifetime: life,
		}
	}

	fn is_water(&self) -> bool {
		self.hostile && self.source == enemies::HYDRANT
	}

	pub fn water_jet(&self) -> Option<WaterJet> {
		if !self.is_water() {
			return None;
		}

		Some(WaterJet {
			origin: self.pos - self.velocity * self.age,
			travel: self.velocity * self.lifetime,
			start: ((self.age - WaterJet::SPACING) / self.lifetime).max(0.),
			end: (self.age / self.lifetime).min(1.),
		})
	}

	pub fn homing(mut self) -> Self {
		self.flight = Flight::Homing;
		self
	}

	pub fn piercing(mut self) -> Self {
		self.piercing = true;
		self
	}

	pub fn arc(mut self) -> Self {
		self.flight = Flight::Lob;
		self
	}

	fn player(player: &Player, aim: Vec2f, weapon: Weapon) -> Self {
		use Weapon::*;
		let spec = weapon.spec();
		let flight = match weapon {
			Rock | Cake => Flight::Lob,
			Tracer | RubberBand => Flight::Ricochet,
			HeatSeeker => Flight::Homing,
			Toothpaste | Flamethrower => Flight::Spray,
			_ => Flight::Straight,
		};
		Self {
			pos: player.pos,
			velocity: aim * spec.speed,
			z: if weapon == Pie { 1.18 } else { 0.78 },
			underpass: player.underpass,
			hostile: false,
			source: 0,
			weapon: Some(weapon),
			gun_offset: Vec2f::ZERO,
			flight,
			piercing: matches!(weapon, RocketGun | Flamethrower),
			age: 0.,
			lifetime: spec.lifetime,
		}
	}

	/// Initial displacement from the shooter's feet and elapsed flight time.
	/// Keep the launch direction even if the projectile turns or bounces.
	pub fn gun_launch(&self) -> Option<(Vec2f, f32)> {
		(self.gun_offset != Vec2f::ZERO).then_some((self.gun_offset, self.age))
	}

	fn floor_height(&self, terrain: &Terrain) -> f32 {
		terrain.floor.height_on(self.pos, self.underpass)
	}

	// Double and triple shot use wider, stronger hits and multi-bullet art.
	fn radius(&self) -> f32 {
		use Weapon::*;
		if self.flight == Flight::Ring {
			return 0.31;
		}
		match self.weapon {
			Some(Cake | Rock) => 60. / 32.,
			Some(TripleShot) => 17. / 32.,
			Some(Pie) => 15. / 32.,
			Some(DoubleShot) => 10. / 32.,
			Some(Flamethrower | Toothpaste | Tracer) => 9. / 32.,
			Some(PixieDust | SuctionCup) => 0.25,
			_ => 0.16,
		}
	}

	fn steer(&mut self, target: Vec2f) {
		let delta = target - self.pos;
		if delta.len_sqr() < 0.0001 {
			return;
		}
		let angle = self.velocity.cross(delta).atan2(self.velocity.dot(delta));
		// Tighten turns on final approach so a nearby target cannot sit
		// inside a seeker's turning circle indefinitely.
		let turn = if self.hostile { 2.4 } else { (1.5 * self.velocity.len() / delta.len()).max(6.5) } * DT;
		let (sin, cos) = angle.clamp(-turn, turn).sin_cos();
		let v = self.velocity;
		self.velocity = v * cos + Vec2f(-v.y, v.x) * sin;
	}

	fn bounce(&mut self, block_x: bool, block_y: bool) {
		// If only the diagonal probe hit, reflect both components at the corner.
		if block_x || !block_y {
			self.velocity.x = -self.velocity.x;
		}
		if block_y || !block_x {
			self.velocity.y = -self.velocity.y;
		}
	}
}

impl Game {
	pub(super) fn shoot(&mut self) {
		if self.player.cooldown > 0. || self.triggers.ship > 0. {
			return;
		}
		let weapon = self.arsenal.current();
		let mut dir = self.player.aim;
		if matches!(weapon, Weapon::Toothpaste | Weapon::Flamethrower) {
			let spread = self.random.uniform(-0.063..0.063);
			dir = (dir + Vec2f(-dir.y, dir.x) * spread).norm();
		}
		let mut shot = Shot::player(&self.player, dir, weapon);
		let offset = dir * 0.32;
		let thrown = matches!(weapon, Weapon::Cake | Weapon::Rock | Weapon::Pie);
		if !thrown {
			shot.gun_offset = offset;
		}
		let origin = self.player.pos + offset;
		if !self.move_shot(&mut shot, origin) {
			return;
		}
		self.shots.push(shot);
		// Spending the last round can switch weapons before the first rendered frame.
		self.player.thrown = thrown;
		self.arsenal.spend();
		self.player.cooldown = weapon.spec().interval;
		self.player.flash = 1.;
		self.cues.emit(match weapon {
			Weapon::SuctionCup => Cue::Fire,
			Weapon::Cake | Weapon::Rock | Weapon::ElephantGun | Weapon::Pie => Cue::Throw,
			Weapon::DoubleShot => Cue::Rifle,
			Weapon::Oozie | Weapon::TripleShot => Cue::Automatic,
			Weapon::RubberBand => Cue::Rubber,
			Weapon::Tracer => Cue::Tracer,
			Weapon::HeatSeeker => Cue::Seek,
			Weapon::PixieDust => Cue::Dust,
			Weapon::RocketGun => Cue::RocketLaunch,
			Weapon::Flamethrower | Weapon::Toothpaste => return,
		});
	}

	pub(super) fn fire_ring(&mut self) {
		for i in 0..16 {
			let (s, c) = (std::f32::consts::TAU * i as f32 / 16.).sin_cos();
			let mut shot = Shot::player(&self.player, Vec2f(s, -c), Weapon::Flamethrower);
			shot.flight = Flight::Ring;
			shot.velocity = Vec2f(s, -c) * 6.;
			shot.lifetime = 2.;
			self.shots.push(shot);
		}
		self.cues.emit(Cue::Tracer);
	}

	/// Destination layer, or None for a blocked path. The fire ring can
	/// cross walls, but cannot jump between a bridge and the path below.
	fn shot_path(&self, shot: &Shot, to: Vec2f) -> Option<bool> {
		const BULLET_THROUGH: u16 = 1 << 9;
		let terrain = &self.level.terrain;
		let underpass = terrain.floor.enters_underpass(shot.pos, to, shot.underpass);
		let height = terrain.floor.height_on(to, underpass);
		if (height - shot.floor_height(terrain)).abs() > MAX_STEP {
			return None;
		}
		if shot.flight != Flight::Ring {
			let bits = terrain.bits_on(to, underpass);
			if (bits & 15 != 0 && bits & BULLET_THROUGH == 0) || (!underpass && self.triggers.blocked(to, 0.06)) {
				return None;
			}
		}
		Some(underpass)
	}

	fn move_shot(&self, shot: &mut Shot, to: Vec2f) -> bool {
		let Some(underpass) = self.shot_path(shot, to) else {
			return false;
		};
		shot.pos = to;
		shot.underpass = underpass;
		true
	}

	fn seek_target(&self, shot: &Shot) -> Option<Vec2f> {
		let height = shot.floor_height(&self.level.terrain);
		if shot.hostile {
			return ((height - self.player_height()).abs() <= MAX_STEP).then_some(self.player.pos);
		}
		let dist = |enemy: &Enemy| enemy.pos.distance_sqr(shot.pos);
		self.enemies
			.iter()
			.filter(|e| e.targetable() && dist(e) < 144. && (self.level.height(e.pos) - height).abs() <= MAX_STEP)
			.min_by(|a, b| dist(a).total_cmp(&dist(b)))
			.map(|e| e.pos)
	}

	pub(super) fn update_shots(&mut self) {
		// Defenders can spawn new shots on impact. Leave them until the next tick.
		for index in (0..self.shots.len()).rev() {
			let mut shot = self.shots[index];
			if self.step_shot(&mut shot) {
				self.shots[index] = shot;
			} else {
				self.shots.swap_remove(index);
			}
		}
	}

	fn water_hit(&mut self, jet: WaterJet) {
		let pos = jet.origin + jet.travel * jet.end;
		if let Some(hit) =
			self.water_impacts.iter_mut().find(|h| h.jet.travel == jet.travel && h.pos.distance_sqr(pos) < 0.25 * 0.25)
		{
			hit.dry = 0.;
			hit.pos = pos;
			hit.jet = jet;
		} else {
			self.water_impacts.push(WaterImpact { pos, jet, age: 0., dry: 0. });
		}
	}

	/// Returns whether the projectile remains in play.
	fn step_shot(&mut self, shot: &mut Shot) -> bool {
		shot.age += DT;
		let t = (shot.age / shot.lifetime).min(1.);
		match shot.flight {
			Flight::Homing => {
				if let Some(target) = self.seek_target(shot) {
					shot.steer(target);
				}
			}
			Flight::Lob if shot.is_water() => shot.z = WaterJet::height(t),
			Flight::Lob => shot.z = (1. - t) * (0.94 + 3.46 * t),
			Flight::Spray => shot.z = 0.93 - 0.23 * t * t,
			_ => {}
		}
		let next = shot.pos + shot.velocity * DT;
		let blocked = !self.move_shot(shot, next);

		if shot.flight == Flight::Lob && !shot.hostile {
			if blocked || t >= 1. {
				let color = if shot.weapon == Some(Weapon::Cake) { 0xff94d8 } else { 0xe4c297 };
				self.burst_on(shot.pos, color, 22, shot.underpass);
				self.hit_enemies(shot);
				return false;
			}
			return true;
		}
		if t >= 1. || blocked {
			if let Some(mut jet) = shot.water_jet() {
				if blocked {
					// move_shot kept the preceding position at the wall.
					jet.origin += shot.velocity * DT;
					jet.end = (shot.age - DT) / shot.lifetime;
				}
				self.water_hit(jet);
				return false;
			}
			if blocked && t < 1. && shot.flight == Flight::Ricochet {
				let bx = self.shot_path(shot, Vec2f(next.x, shot.pos.y)).is_none();
				let by = self.shot_path(shot, Vec2f(shot.pos.x, next.y)).is_none();
				shot.bounce(bx, by);
				self.burst_on(shot.pos, 0xffdb43, 3, shot.underpass);
				return true;
			}
			match shot.weapon {
				Some(Weapon::Toothpaste) => self.burst_on(shot.pos, 0xbbfcff, 6, shot.underpass),
				Some(Weapon::Pie) => {
					self.cues.emit(Cue::Splat);
					self.burst_on(shot.pos, 0xffefb4, 12, shot.underpass);
				}
				_ if blocked => self.burst_on(shot.pos, 0xffb873, 4, shot.underpass),
				_ => {}
			}
			return false;
		}
		if shot.hostile {
			if shot.pos.distance_sqr(self.player.pos) < (PLAYER_RADIUS + shot.radius()).powi(2)
				&& (shot.floor_height(&self.level.terrain) - self.player_height()).abs() <= MAX_STEP
			{
				if let Some(jet) = shot.water_jet() {
					self.water_hit(jet);
				}
				self.hurt();
				return shot.piercing;
			}
			return true;
		}

		if matches!(shot.weapon, Some(Weapon::RocketGun | Weapon::PixieDust)) && self.random.chance(16. * DT as f64) {
			let color = if shot.weapon == Some(Weapon::RocketGun) { 0x968c99 } else { 0xffe6ff };
			self.particles.push(Particle {
				pos: shot.pos,
				z: shot.z,
				underpass: shot.underpass,
				size: 0.17,
				color,
				velocity: Vec2f::ZERO,
				rise: 0.9,
				life: 0.18,
			});
		}
		self.hit_enemies(shot)
	}

	/// A lob damages everyone in the landing area. Piercing attacks keep
	/// moving through a group but skip a defender still flashing from a hit.
	fn hit_enemies(&mut self, shot: &Shot) -> bool {
		let weapon = shot.weapon.expect("friendly projectile");
		let damage = if shot.flight == Flight::Ring { Damage::Full(10) } else { weapon.damage(self.level.world) };
		let height = shot.floor_height(&self.level.terrain);
		for i in (0..self.enemies.len()).rev() {
			let enemy = &self.enemies[i];
			if !enemy.targetable() || shot.pos.distance_sqr(enemy.pos) > (shot.radius() + enemy.radius).powi(2) {
				continue;
			}
			if (shot.piercing && enemy.flash > 0.) || (height - self.level.height(enemy.pos)).abs() > MAX_STEP {
				continue;
			}
			self.damage_enemy(i, damage);
			if !shot.piercing && shot.flight != Flight::Lob {
				if weapon == Weapon::Pie {
					self.cues.emit(Cue::Splat);
					self.burst_on(shot.pos, 0xffefb4, 12, shot.underpass);
				}
				return false;
			}
		}
		true
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use Weapon::*;

	fn range(weapon: Weapon) -> Game {
		let mut game = test_game(weapon.first_world(), 0);
		game.enemies.clear();
		game.triggers.items.clear();
		game.level.terrain.tiles.fill(0);
		game.level.terrain.attributes[0].bits = 0;
		game.player.pos = Vec2f(10.5, 10.5);
		game.player.aim = Vec2f::X;
		game.arsenal.give(weapon);
		game
	}

	fn target(pos: Vec2f) -> Enemy {
		let mut enemy = Enemy::from_object(&MapObject { pos, kind: 0, params: [0; 4] }).unwrap();
		enemy.hp = 50 * HP_UNIT;
		enemy
	}

	#[test]
	fn weapon_damage_stacks_difficulty_and_home_world_in_quarter_points() {
		let mut game = range(SuctionCup);
		for (difficulty, native, away) in [(Difficulty::Easy, 8, 4), (Difficulty::Normal, 4, 2), (Difficulty::Hard, 2, 1)] {
			game.difficulty = difficulty;
			for world in 0..WORLD_COUNT {
				game.level.world = world;
				for weapon in Weapon::ALL {
					let mut enemy = target(game.player.pos);
					enemy.hp = 300;
					game.enemies = vec![enemy];
					game.hit_enemies(&Shot::player(&game.player, Vec2f::X, weapon));
					let units = if weapon == SuctionCup || weapon.first_world() == world { native } else { away };
					let loss = units * u16::from(weapon.spec().damage);
					assert_eq!(game.enemies[0].hp, 300 - loss, "{difficulty:?} {weapon:?} in world {world}");
				}
			}
		}
	}

	#[test]
	fn hard_mode_checks_armor_before_both_halvings_and_easy_bypasses_it() {
		let mut game = range(Rock);
		let pos = game.player.pos;
		game.enemies = vec![Enemy::from_object(&MapObject { pos, kind: 5, params: [0; 4] }).unwrap()];
		game.difficulty = Difficulty::Hard;
		game.hit_enemies(&Shot::player(&game.player, Vec2f::X, Flamethrower));
		assert_eq!(game.enemies[0].hp, 160);
		game.hit_enemies(&Shot::player(&game.player, Vec2f::X, RocketGun));
		assert_eq!(game.enemies[0].hp, 153);
		game.enemies[0].flash = 0.;
		game.difficulty = Difficulty::Easy;
		game.hit_enemies(&Shot::player(&game.player, Vec2f::X, SuctionCup));
		assert_eq!(game.enemies[0].hp, 145);
	}

	#[test]
	fn fractional_hits_stay_with_each_target_across_weapon_switches() {
		let mut game = range(Rock);
		let pos = game.player.pos;
		let other = pos + Vec2f::X * 4.;
		game.enemies = vec![target(pos), target(other)];
		let mut shot = Shot::player(&game.player, Vec2f::X, Oozie);
		game.hit_enemies(&shot);
		shot.pos = other;
		game.hit_enemies(&shot);
		assert!(game.enemies.iter().all(|e| e.hp == 50 * HP_UNIT - HP_UNIT / 2 && e.flash > 0.));
		game.hit_enemies(&Shot::player(&game.player, Vec2f::X, SuctionCup));
		game.hit_enemies(&Shot::player(&game.player, Vec2f::X, HeatSeeker));
		assert_eq!(game.enemies[0].hp, 47 * HP_UNIT);
		assert_eq!(game.enemies[1].hp, 50 * HP_UNIT - HP_UNIT / 2);
	}

	#[test]
	fn ring_power_and_armor_penetration_survive_the_world_penalty() {
		let mut game = range(Cake);
		let pos = game.player.pos;
		// The turtle requires seven power. An away rocket still pierces it.
		game.enemies = vec![Enemy::from_object(&MapObject { pos, kind: 5, params: [0; 4] }).unwrap()];
		game.hit_enemies(&Shot::player(&game.player, Vec2f::X, RocketGun));
		assert_eq!(game.enemies[0].hp, 40 * HP_UNIT - 7 * HP_UNIT / 2);
		game.enemies[0].flash = 0.;
		game.fire_ring();
		game.update_shots();
		assert_eq!(game.enemies[0].hp, 30 * HP_UNIT - 7 * HP_UNIT / 2);
	}

	#[test]
	fn only_unlocked_finite_weapons_can_drop() {
		for world in 0..WORLD_COUNT {
			let pool: Vec<_> = Weapon::drop_pool(world).collect();
			assert!(!pool.is_empty());
			for weapon in Weapon::ALL {
				assert_eq!(pool.contains(&weapon), weapon != SuctionCup && weapon.first_world() <= world);
			}
		}
	}

	#[test]
	fn ammo_capacity_scales_with_pickup_size_and_difficulty() {
		for (mode, limit) in [(Difficulty::Easy, 5), (Difficulty::Normal, 3), (Difficulty::Hard, 2)] {
			let mut arsenal = Arsenal::with_difficulty(mode);
			assert_eq!(arsenal.ammo(), None);
			for weapon in Weapon::ALL {
				let Some(rounds) = weapon.spec().rounds else { continue };
				for n in 1..=limit {
					arsenal.give(weapon);
					assert_eq!(arsenal.ammo(), Some(rounds * n));
				}
				arsenal.give(weapon);
				assert_eq!(arsenal.ammo(), Some(rounds * limit));
				arsenal.spend();
				assert_eq!(arsenal.ammo(), Some(rounds * limit - 1));
				arsenal.give(weapon);
				assert_eq!(arsenal.ammo(), Some(rounds * limit));
			}
		}
	}

	#[test]
	fn stack_cycle_and_return_to_starter_when_empty() {
		let mut arsenal = Arsenal::default();
		assert_eq!(arsenal.preview(1), (SuctionCup, None));
		arsenal.give(Pie);
		arsenal.give(Oozie);
		for _ in 0..6 {
			arsenal.give(Oozie);
		}
		assert_eq!(arsenal.ammo(), Some(300));
		assert_eq!(arsenal.preview(1), (SuctionCup, None));
		assert_eq!(arsenal.preview(-1), (Pie, Some(20)));
		arsenal.cycle(-1);
		assert_eq!(arsenal.current(), Pie);
		for _ in 0..20 {
			arsenal.spend();
		}
		assert_eq!(arsenal.current(), SuctionCup);
		assert_eq!(arsenal.preview(1), (Oozie, Some(300)));
		assert_eq!(arsenal.preview(-1), (Oozie, Some(300)));
		for _ in 0..1000 {
			arsenal.spend();
		}
		assert_eq!(arsenal.ammo(), None);
		arsenal.cycle(-1);
		assert_eq!(arsenal.current(), Oozie);
	}

	#[test]
	fn all_pickup_ids_fire_once_per_cooldown() {
		for weapon in Weapon::ALL {
			assert_eq!(Weapon::from_id(weapon.id()), Some(weapon));
			let mut game = range(weapon);
			let rounds = game.arsenal.ammo();
			game.triggers.ship = 1.;
			game.shoot();
			assert!(game.shots.is_empty());
			game.triggers.ship = 0.;
			game.shoot();
			game.shoot();
			assert_eq!(game.shots.len(), 1);
			assert_eq!(game.shots[0].weapon, Some(weapon));
			assert_eq!(game.shots[0].gun_launch().is_none(), game.player.throwing());
			assert_eq!(game.arsenal.ammo(), rounds.map(|n| n - 1));
		}
		assert_eq!(Weapon::from_id(15), None);
	}

	#[test]
	fn only_ricochets_reflect_off_solid_terrain() {
		for weapon in [SuctionCup, RubberBand, Tracer] {
			let mut game = range(weapon);
			let terrain = &mut game.level.terrain;
			terrain.tiles[terrain.width * 10 + 11] = 1;
			terrain.attributes[1].bits = 15;
			game.shoot();
			for _ in 0..4 {
				game.update_shots();
			}
			if weapon == SuctionCup {
				assert!(game.shots.is_empty());
			} else {
				assert!(game.shots[0].velocity.x < 0.);
			}
			game.level.terrain.attributes[1].bits |= 1 << 9;
			let shot = Shot::player(&game.player, Vec2f::X, weapon);
			assert_eq!(game.shot_path(&shot, Vec2f(11.5, 10.5)), Some(false));
		}
	}

	#[test]
	fn lobs_clear_near_targets_then_splash() {
		for (weapon, damage) in [(Cake, 4), (Rock, 2)] {
			let mut game = range(weapon);
			game.enemies = vec![target(Vec2f(11.5, 10.5)), target(Vec2f(15., 11.)), target(Vec2f(15., 10.))];
			game.shoot();
			for _ in 0..40 {
				game.update_shots();
			}
			assert!(game.shots.is_empty());
			assert_eq!(game.enemies[0].hp, 50 * HP_UNIT);
			assert_eq!(game.enemies[1].hp, (50 - damage) * HP_UNIT);
			assert_eq!(game.enemies[2].hp, (50 - damage) * HP_UNIT);
		}
	}

	#[test]
	fn piercers_cross_groups() {
		for (weapon, damage) in [(Flamethrower, 3), (RocketGun, 7)] {
			let mut game = range(weapon);
			game.enemies = vec![target(Vec2f(12., 10.5)), target(Vec2f(14., 10.5))];
			game.shoot();
			for _ in 0..28 {
				game.update_shots();
			}
			assert!(game.enemies.iter().all(|e| e.hp == (50 - damage) * HP_UNIT));
		}
	}

	#[test]
	fn piercing_hits_recover_and_kill_during_freeze() {
		for weapon in [Flamethrower, RocketGun] {
			let mut game = range(weapon);
			game.freeze = 7.;
			let pos = game.player.pos + Vec2f::X * 2.;
			let mut enemy = target(pos);
			let damage = u16::from(weapon.spec().damage) * HP_UNIT;
			enemy.hp = damage * 2;
			game.enemies.push(enemy);
			let fire = Controls { fire: true, ..Controls::default() };

			game.tick(fire);
			for _ in 0..10 {
				game.tick(Controls::default());
			}
			assert_eq!(game.enemies[0].hp, damage);
			assert!(game.enemies[0].flash > 0.);
			for _ in 0..60 {
				game.tick(Controls::default());
			}
			assert_eq!(game.enemies[0].pos, pos);
			assert_eq!(game.enemies[0].flash, 0.);

			game.tick(fire);
			for _ in 0..10 {
				game.tick(Controls::default());
			}
			assert!(game.enemies.is_empty());
			assert!(game.freeze > 0.);
		}
	}

	#[test]
	fn heat_seeker_turns_towards_a_close_target() {
		let mut game = range(HeatSeeker);
		game.enemies.push(target(Vec2f(10.5, 13.)));
		game.shoot();
		game.update_shots();
		let velocity = game.shots[0].velocity;
		assert!(velocity.y > 0.);
		assert!((velocity.len() - 17.).abs() < 0.001);
		for _ in 0..60 {
			game.update_shots();
		}
		assert_eq!(game.enemies[0].hp, 47 * HP_UNIT);
	}

	#[test]
	fn ring_crosses_walls_without_spending_ammo() {
		let mut game = range(Pie);
		game.level.terrain.attributes[0].bits = 15;
		game.fire_ring();
		game.update_shots();
		assert_eq!(game.shots.len(), 16);
		assert_eq!(game.arsenal.ammo(), Some(20));
		for shot in game.shots {
			assert!(shot.piercing && shot.pos != game.player.pos);
		}
	}

	#[test]
	fn retaliation_waits_until_the_next_tick() {
		let mut game = range(SuctionCup);
		let pos = game.player.pos + Vec2f::X;
		game.enemies.push(Enemy::from_object(&MapObject { pos, kind: 36, params: [0; 4] }).unwrap());
		game.shoot();
		game.update_shots();
		assert_eq!(game.shots.len(), 8);
		assert!(game.shots.iter().all(|s| s.hostile && s.pos == pos));
		for _ in 0..15 {
			game.update_shots();
		}
		assert_eq!(game.player.hp, game.difficulty.max_hp() - HP_UNIT);
	}

	#[test]
	fn shot_crosses_beneath_the_candy_bridge_and_emerges_on_the_far_side() {
		let mut game = test_game(1, 1);
		game.player.pos = Vec2f(94.85, 30.5);
		game.player.aim = Vec2f::X;
		game.enemies = vec![target(Vec2f(98.5, 30.5)), target(Vec2f(103.5, 30.5))];
		game.arsenal.give(DoubleShot);
		game.shoot();
		// The muzzle has already entered the underpass.
		assert!(game.shots[0].underpass);
		for _ in 0..47 {
			game.update_shots();
		}
		assert!(!game.shots[0].underpass);
		for _ in 0..10 {
			game.update_shots();
		}
		assert_eq!(game.enemies[0].hp, 50 * HP_UNIT);
		// Double Shot is away from its home world here.
		assert_eq!(game.enemies[1].hp, 50 * HP_UNIT - 3 * HP_UNIT / 2);
	}

	#[test]
	fn bridge_separates_hostile_shots_and_splash_damage() {
		let mut game = test_game(1, 1);
		game.player.pos = Vec2f(98.5, 30.5);
		game.player.underpass = true;
		game.enemies = vec![target(game.player.pos)];
		game.player.aim = -Vec2f::Y;
		game.arsenal.give(Cake);
		game.shoot();
		game.shots.push(Shot::enemy(0, Vec2f(98.5, 29.5), Vec2f::Y * 6., 1.));
		for _ in 0..30 {
			game.update_shots();
		}
		// The cake strikes the wall below the bridge. The enemy's shot
		// passes directly above the player.
		assert_eq!(game.player.hp, game.difficulty.max_hp());
		assert_eq!(game.enemies[0].hp, 50 * HP_UNIT);
		assert_eq!(game.shots.len(), 1);
		assert!(!game.particles.is_empty());
		assert!(game.particles.iter().all(|p| p.underpass));
	}

	#[test]
	fn heat_seeker_ignores_enemies_overhead() {
		let mut game = test_game(1, 1);
		game.player.pos = Vec2f(98.5, 30.5);
		game.player.underpass = true;
		let far_side = Vec2f(103.5, 30.5);
		game.enemies = vec![target(game.player.pos), target(far_side)];
		let shot = Shot::player(&game.player, Vec2f::X, HeatSeeker);
		assert_eq!(game.seek_target(&shot), Some(far_side));
		game.shots.push(Shot::enemy(0, far_side, -Vec2f::X * 6., 1.));
		for _ in 0..100 {
			game.update_shots();
		}
		assert_eq!(game.player.hp, game.difficulty.max_hp() - HP_UNIT);
	}
}
