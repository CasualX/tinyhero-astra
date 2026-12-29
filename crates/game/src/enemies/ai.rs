use super::*;

type Rng = urandom::Random<urandom::rng::Xoshiro256Rng>;

impl Enemy {
	pub(super) fn step(
		&mut self,
		level: &Level,
		triggers: &Triggers,
		player: Vec2f,
		shots: &mut Vec<Shot>,
		rng: &mut Rng,
	) -> Event {
		let d = player - self.pos;
		let range = d.x.abs().max(d.y.abs());
		let ended = self.action > 0. && self.action <= DT;
		self.action = (self.action - DT).max(0.);
		self.cooldown = (self.cooldown - DT).max(0.);
		self.windup = 0.;

		match self.kind {
			APPEAR | HAT | MUFFET | EGG | JACK | PLANT | APPLE | HYDRANT => {
				return self.trap(level.world, d, range, shots, rng);
			}
			TRICERATOPS => {
				if ended {
					return Event::Despawn;
				}
				if self.action == 0. {
					let ahead = d.x * self.facing.x;
					if !(0. ..9.375).contains(&ahead) || d.y.abs() > 2.8125 {
						return Event::None;
					}
					self.action = f32::from(self.params[1].max(1)) / 7.;
				}
				self.pos += self.facing * (7. * DT);
				return Event::None;
			}
			TURTLE | GUMBALL | CLOWN_CAR => return self.patrol(&level.terrain, range),
			BABY_DINO | CHOCOLATE | GIANT => {
				self.jump(d, ended, shots, rng);
				if let EnemyPose::Dino { recovery } = &mut self.pose {
					if ended {
						*recovery = 0.24;
						return Event::Stomp;
					}
					*recovery = (*recovery - DT).max(0.);
				}
			}
			EIGHT_BALL => {
				self.billiards(level, triggers, player);
				return Event::None;
			}
			MINT | LEMON | HATCHLING => {
				if self.velocity == Vec2f::ZERO {
					let speed = match self.kind {
						MINT => 2.625,
						_ => 2.,
					};
					self.velocity = Vec2f(d.x.signum(), d.y.signum()) * speed;
				}
				if self.kind == HATCHLING {
					self.z = arc(self.action, 0.6);
				}
			}
			BATTERY => {
				if self.velocity == Vec2f::ZERO {
					self.velocity = if self.params[0] < 8 { battery_direction(self.params[0]) * 3. } else { d.norm() * 3. };
				}
			}
			SLINKY => {
				// Don't take an extra step for the rounding residue of the timer.
				if self.action < DT * 0.5 {
					self.pose = EnemyPose::Slinky { progress: 0. };
					self.slinky(d, level, triggers);
				}
			}
			ROBOT | SOLDIER | SPIDER => {
				let (speed, tolerance) = match self.kind {
					ROBOT => (3., 0.47),
					SOLDIER => (2., 0.16),
					_ => (3., 0.31),
				};
				let target = if self.kind == SPIDER { self.scatter_target(d, rng) } else { d };
				let along_y = target.y.abs() > tolerance;
				let dir = if along_y { Vec2f::Y * target.y.signum() } else { Vec2f::X * target.x.signum() };
				self.velocity = dir * speed;
				if self.travel(level, triggers, dir * 0.1) == self.pos {
					self.velocity =
						if along_y { Vec2f::X * target.x.signum() * speed } else { Vec2f::Y * target.y.signum() * speed };
				}
			}
			CARAMEL => {
				if self.hidden {
					if range > 4.68 {
						return Event::None;
					}
					self.hidden = false;
					self.cooldown = 0.35;
				}
				if self.params[0] == 0 {
					if self.ready(0.65, 0.17) {
						self.velocity = d.norm() * 9.;
					} else {
						self.steer(Vec2f::ZERO, 32.);
					}
				} else if self.ready(1.7, 0.3) {
					self.lob(d, shots);
				}
			}
			CAVEMAN if self.params[0] == 2 => {
				if self.ready(2., 0.33) {
					let mut wheel = Shot::enemy(STONE_WHEEL, self.pos, self.facing * 6.5, 2.4).piercing();
					wheel.z = 0.25;
					shots.push(wheel);
				}
			}
			DOG => {
				if self.cooldown <= 0. {
					// Alternate between stopping to wag and doing a backflip.
					self.action = if rng.chance(0.5) { 0.72 } else { rng.uniform(2.0..4.0) };
					self.cooldown = self.action + rng.uniform(2.0..5.0);
					self.velocity = Vec2f::ZERO;
					self.z = if self.action < 1. { 0.001 } else { 0. };
				} else if self.action <= 0. {
					self.z = 0.;
					self.steer(d.norm() * 2., 16.);
				} else if self.z > 0. {
					self.z = 1.5 * arc(self.action, 0.72);
				}
			}
			_ => self.pursue(d, range, shots, rng),
		}

		if self.velocity != Vec2f::ZERO {
			self.facing = self.velocity.norm();
			let step = self.velocity * DT;
			let next = self.travel(level, triggers, step);
			let blocked_x = next.x == self.pos.x && step.x != 0.;
			let blocked_y = next.y == self.pos.y && step.y != 0.;
			if self.kind == BATTERY && (blocked_x || blocked_y) {
				return Event::Despawn;
			}
			if matches!(self.kind, MINT | HATCHLING | LEMON) {
				if blocked_x {
					self.velocity.x = -self.velocity.x;
				}
				if blocked_y {
					self.velocity.y = -self.velocity.y;
				}
			}
			match &mut self.pose {
				EnemyPose::Battery { distance } | EnemyPose::HatBunny { distance, .. } => *distance += next.distance(self.pos),
				EnemyPose::Slinky { progress } => *progress = (*progress + next.distance(self.pos)).min(1.),
				_ => {}
			}
			self.pos = next;
		}
		Event::None
	}

	pub(super) fn travel(&self, level: &Level, triggers: &Triggers, step: Vec2f) -> Vec2f {
		let radius = if self.kind == EIGHT_BALL { self.radius } else { self.radius.min(0.4) };
		let to = level.slide(self.pos, step, radius);
		let water_or_pit = level.terrain.bits(to) & 0x90 != 0;
		if triggers.blocked(to, radius) || (water_or_pit && self.kind != WITCH) {
			return self.pos;
		}
		to
	}

	fn trap(&mut self, world: usize, d: Vec2f, range: f32, shots: &mut Vec<Shot>, rng: &mut Rng) -> Event {
		let kind = self.kind;
		match kind {
			APPEAR if self.ready(1., 0.) => {
				return Event::Spawn(
					match world {
						1 => MINT,
						3 => FLOWER_CLOWN,
						_ => CAVEMAN,
					},
					1,
				);
			}
			HAT => {
				if self.cooldown == 0. {
					self.pose = EnemyPose::Hat { charge: 0. };
					self.cooldown = 4.;
					return Event::Spawn(HAT_BUNNY, 1);
				}
				let charge = (1. - self.cooldown / HAT_WINDUP).max(0.);
				self.pose = EnemyPose::Hat { charge };
			}
			MUFFET => {
				if let EnemyPose::Frightened { elapsed } = &mut self.pose {
					*elapsed += DT;
				}
				if range < 8. && self.ready(4., 0.35) {
					return Event::Spawn(SPIDER, 3);
				}
			}
			EGG => {
				if self.cooldown == 0. && range < 3.125 {
					self.cooldown = 0.48;
				}
				self.windup = self.cooldown;
				if self.cooldown > 0. && self.cooldown <= DT {
					return Event::Hatch;
				}
			}
			JACK => {
				if let EnemyPose::Jack(jack) = &mut self.pose {
					if !jack.advance() {
						self.retract_jack(rng);
					}
				} else if self.cooldown == 0. {
					self.pose = EnemyPose::Jack(Jack { ticks: 0 });
					self.hidden = false;
					return Event::Spring;
				}
			}
			PLANT => {
				const WINDUP: f32 = 0.32;
				const ATTACK: f32 = 0.64;
				if self.ready(2.1, WINDUP) {
					self.action = ATTACK;
					self.lob(d, shots);
				}
				self.pose = EnemyPose::Plant { charge: (1. - self.cooldown / WINDUP).max(0.), attack: self.action / ATTACK };
			}
			HYDRANT => {
				if self.ready(WaterJet::PERIOD, 0.) {
					let origin = self.pos + Vec2f::Y * 1.18;
					shots.push(Shot::enemy(HYDRANT, origin, self.facing * 9., WaterJet::LIFETIME).arc());
				}
			}
			_ => {}
		}
		Event::None
	}

	pub(super) fn retract_jack(&mut self, rng: &mut Rng) {
		self.pose = EnemyPose::Sprite;
		self.hidden = true;
		// Start the existing randomized downtime only after the spring is down.
		self.cooldown = rng.uniform(1.0..2.8);
	}

	fn patrol(&mut self, terrain: &Terrain, range: f32) -> Event {
		let speed = match self.kind {
			TURTLE => 2.5,
			GUMBALL => 5.,
			_ => 4.5,
		};
		let car = self.kind == CLOWN_CAR;
		let stopping = car && range < 2.8125;
		// A car coasts for more than a tile while braking. Keep reading
		// turns during the skid and reach the center before changing lanes.
		if let Some(dir) = terrain.track_direction(self.pos) {
			let center = self.pos.floor() + Vec2f::dup(0.5);
			if !car || (self.pos - center).dot(self.facing) >= 0. {
				self.facing = dir;
			}
		} else if self.kind == GUMBALL && self.velocity == Vec2f::ZERO {
			// Two gumballs have no path directions at their start tile.
			return Event::None;
		}
		if stopping {
			self.velocity = self.facing * self.velocity.len();
			self.steer(Vec2f::ZERO, 6.);
			if self.ready(1.2, 0.2) {
				if let EnemyPose::ClownCar { door, .. } = &mut self.pose {
					*door = 1.;
				}
				return Event::Spawn(CAR_CLOWN, 1);
			}
		} else {
			self.velocity = self.facing * speed;
		}
		if let EnemyPose::ClownCar { brake, door, .. } = &mut self.pose {
			// Ease the nose down on braking, then let the springs recover.
			let load = if stopping { self.velocity.len() / speed } else { 0. };
			*brake += (load - *brake) * (18. * DT);
			// Open on the warning beat and swing shut after release.
			let opening = if self.windup > 0. { 1. - self.windup / 0.2 } else { 0. };
			*door = (*door - 2.8 * DT).max(opening);
		}
		let step = self.velocity * DT;
		let next = if car { terrain.slide(self.pos, step, self.radius) } else { self.pos + step };
		// Follow the turn without rounding off the actual collision path.
		if let EnemyPose::Turtle { distance, heading } | EnemyPose::ClownCar { distance, heading, .. } = &mut self.pose {
			*heading = heading.lerp(self.facing, 14. * DT).norm();
			*distance += self.pos.distance(next);
		}
		self.pos = next;
		Event::None
	}

	fn jump(&mut self, d: Vec2f, landed: bool, shots: &mut Vec<Shot>, rng: &mut Rng) {
		let duration = if self.kind == CHOCOLATE { 0.84 } else { 1.25 };
		if landed {
			self.velocity = Vec2f::ZERO;
			self.cooldown = match self.kind {
				CHOCOLATE => rng.uniform(0.625..1.6),
				GIANT => {
					for i in 0..16 {
						let mut ring = Shot::enemy(GIANT, self.pos, radial(i, 16) * 8., 1.4).piercing();
						ring.z = 0.12;
						shots.push(ring);
					}
					1.
				}
				_ => 2.,
			};
		} else if self.action == 0. && self.ready(duration, 0.24) {
			self.action = duration;
			if self.kind != GIANT {
				self.velocity = d * 0.75;
			}
		}
		self.z = arc(self.action, duration) * if self.kind == CHOCOLATE { 1.6 } else { 2.4 };
	}

	fn slinky(&mut self, d: Vec2f, level: &Level, triggers: &Triggers) {
		let mut dir = if d.x.abs() > d.y.abs() { Vec2f::X * d.x.signum() } else { Vec2f::Y * d.y.signum() };
		for _ in 0..4 {
			let next = self.travel(level, triggers, dir);
			if next.distance_sqr(self.pos) > 0.99 {
				self.velocity = dir * 2.;
				self.action = 0.5;
				return;
			}
			dir = Vec2f(-dir.y, dir.x);
		}
		self.velocity = Vec2f::ZERO;
	}

	fn pursue(&mut self, d: Vec2f, range: f32, shots: &mut Vec<Shot>, rng: &mut Rng) {
		let (speed, acceleration) = match self.kind {
			CAVEMAN => (2., 4.),
			CLOWN | FLOWER_CLOWN => (2.06, 4.),
			REX => (4.5, 6.),
			CAR_CLOWN => (2., 6.),
			HAT_BUNNY => (3., 6.),
			GINGERBREAD => (3.3, 8.),
			GUMMY | SMALL_GUMMY => (2.625, 6.),
			DRAGON => (5., 6.),
			WITCH => (7., 6.),
			WOLF => (4., 10.),
			TOP => (5., 4.),
			_ => unreachable!("missing enemy movement"),
		};
		let shooter = match self.kind {
			CAVEMAN => self.params[0] == 1 && d.x.abs().min(d.y.abs()) > 1.875,
			CLOWN => self.params[0] == 1,
			FLOWER_CLOWN | GINGERBREAD => true,
			_ => false,
		};
		if shooter && range < 7.8 {
			let delay = if self.kind == GINGERBREAD { 1. } else { 4. };
			if self.ready(delay, 0.28) {
				let speed = if self.kind == CAVEMAN { 7. } else { 8. };
				// These are left/right throws with a vertical correction.
				let velocity = Vec2f(speed * d.x.signum(), d.y * 1.46);
				shots.push(Shot::enemy(self.kind, self.pos, velocity, 1.55));
			}
			if self.windup > 0. {
				self.facing = d.norm();
				self.velocity = Vec2f::ZERO;
				return;
			}
		}

		if self.kind == WITCH {
			self.z = 0.625;
		}
		if let EnemyPose::HatBunny { emerging, .. } = &mut self.pose {
			// Keep the original airtime but lower the apex for the perspective
			// camera. Once on the ground the walk drawings supply the hops.
			*emerging = ((HAT_FLIGHT - self.action) / 0.20).min(1.);
			self.z = HAT_RIM * self.action / HAT_FLIGHT + 2.4 * arc(self.action, HAT_FLIGHT);
		}
		let target = match self.kind {
			REX | WOLF | TOP => d,
			_ => self.scatter_target(d, rng),
		};
		self.steer(target.norm() * speed, acceleration);
	}

	fn scatter_target(&mut self, d: Vec2f, rng: &mut Rng) -> Vec2f {
		self.retarget -= DT;
		if self.retarget <= 0. {
			self.scatter = Vec2f(rng.uniform(-2.0..2.0), rng.uniform(-2.0..2.0));
			self.retarget = 4.;
		}
		// Converge on the actual player at close range.
		d + self.scatter * (d.len_sqr() / 16.).min(1.)
	}

	fn steer(&mut self, desired: Vec2f, acceleration: f32) {
		let (dir, delta) = (desired - self.velocity).norm_len();
		self.velocity += dir * delta.min(acceleration * DT);
	}

	fn ready(&mut self, period: f32, warning: f32) -> bool {
		if self.cooldown <= 0. {
			self.cooldown = period;
			true
		} else {
			if self.cooldown < warning {
				self.windup = self.cooldown;
			}
			false
		}
	}

	fn lob(&mut self, d: Vec2f, shots: &mut Vec<Shot>) {
		let time = (d.len() / 5.).clamp(0.5, 1.65);
		shots.push(Shot::enemy(self.kind, self.pos, d / time, time).arc());
	}
}

fn arc(remaining: f32, duration: f32) -> f32 {
	let t = remaining / duration;
	4. * t * (1. - t)
}
