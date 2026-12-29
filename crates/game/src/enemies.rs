//! Actors share their numeric IDs with the map and sprite packs. Helpers
//! produced during play occupy the first four IDs above the map vocabulary.
use super::*;

mod ai;
mod billiards;

const CAVEMAN: u8 = 0;
const APPEAR: u8 = 1;
const TRICERATOPS: u8 = 4;
const TURTLE: u8 = 5;
const PLANT: u8 = 6;
const EGG: u8 = 7;
const BABY_DINO: u8 = 8;
const REX: u8 = 9;
pub(super) const CLOWN_CAR: u8 = 11;
const JACK: u8 = 12;
const CLOWN: u8 = 13;
const HAT: u8 = 14;
const FLOWER_CLOWN: u8 = 16;
const CHOCOLATE: u8 = 24;
const GINGERBREAD: u8 = 25;
const MINT: u8 = 26;
const GUMMY: u8 = 28;
const CARAMEL: u8 = 32;
const GUMBALL: u8 = 35;
const LEMON: u8 = 36;
const GIANT: u8 = 37;
const DRAGON: u8 = 38;
const WITCH: u8 = 39;
const WOLF: u8 = 40;
const SOLDIER: u8 = 41;
const MUFFET: u8 = 42;
const SPIDER: u8 = 43;
const BATTERY: u8 = 45;
const APPLE: u8 = 46;
const SLINKY: u8 = 47;
const EIGHT_BALL: u8 = 48;
const ROBOT: u8 = 50;
const DOG: u8 = 51;
const TOP: u8 = 53;
pub(super) const HYDRANT: u8 = 54;
const HATCHLING: u8 = 56;
const HAT_BUNNY: u8 = 57;
// Seven drawings held for two original ticks each precede the release.
const HAT_WINDUP: f32 = 14. / 32.;
const HAT_FLIGHT: f32 = 36. / 32.;
pub const HAT_RIM: f32 = 40. / 32.;
const SMALL_GUMMY: u8 = 58;
const CAR_CLOWN: u8 = 59;
// The roller and bone thrower share a map ID but use different projectiles.
const STONE_WHEEL: u8 = 60;
const MAX_ACTIVE: usize = 6;
const WAKE_RANGE_SQ: f32 = 12. * 12.;

#[derive(Clone, Copy)]
pub(super) enum Damage {
	Full(u8),
	Half(u8),
}

/// The jack-in-the-box plays one non-looping clip per activation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jack {
	ticks: u16,
}

impl Jack {
	// In the supplied clip the rise takes six 32 Hz ticks. Each bounce
	// and retraction frame then lasts three ticks, including the last one.
	const BOUNCE: [u8; 33] =
		[6, 5, 4, 5, 6, 5, 4, 5, 6, 5, 4, 5, 6, 5, 4, 6, 5, 4, 5, 6, 5, 4, 6, 5, 4, 5, 6, 5, 4, 3, 2, 1, 0];

	const END: usize = 6 + 3 * Self::BOUNCE.len();

	fn tick(self) -> usize {
		usize::from(self.ticks * 32 / TICKS_PER_SECOND)
	}

	fn key(t: usize) -> usize {
		if t < 6 { t } else { usize::from(Self::BOUNCE[(t - 6) / 3]) }
	}

	pub fn frame(self) -> usize {
		Self::key(self.tick())
	}

	/// Interpolate the original seven poses. Keep the timing of the
	/// short bounces and hold the last pose until the trap goes dormant.
	pub fn extension(self) -> f32 {
		let t = self.tick();
		let duration = if t < 6 { 1 } else { 3 };
		let period = duration * usize::from(TICKS_PER_SECOND);
		let f = (usize::from(self.ticks) * 32 % period) as f32 / period as f32;
		let a = self.frame();
		let b = Self::key((t + duration).min(Self::END - 1));
		// Ease the reversals at full stretch and compression.
		let f = match (a, b) {
			(4 | 6, 5) if t >= 6 => f * f,
			(5, 4 | 6) => f * (2. - f),
			(4, 6) => f * f * (3. - 2. * f),
			_ => f,
		};
		(a as f32 + (b as f32 - a as f32) * f) / 6.
	}

	pub fn elapsed(self) -> f32 {
		f32::from(self.ticks) / f32::from(TICKS_PER_SECOND)
	}

	fn advance(&mut self) -> bool {
		self.ticks += 1;
		self.tick() < Self::END
	}
}

/// The cell has already left play. Only the fragments remain.
pub struct BatteryImpact {
	pub pos: Vec2f,
	pub heading: Vec2f,
	pub distance: f32,
	pub age: f32,
}

impl BatteryImpact {
	pub const DURATION: f32 = 0.48;
}

/// The toy turns on its own axle while the chase still follows the grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Robot {
	pub heading: Vec2f,
	/// One cycle spans two footsteps. Zero is mid-stance on the +Y foot.
	pub stride: f32,
	pub march: f32,
}

impl Robot {
	pub const STEP: f32 = 0.51;
	pub const STANCE: f32 = 0.16;

	fn advance(&mut self, step: Vec2f) {
		let distance = step.len();
		if distance == 0. {
			// Set both boots down when blocked or outside the active group.
			self.march = (self.march - 8. * DT).max(0.);
			return;
		}
		self.march = (self.march + 12. * DT).min(1.);
		self.stride = (self.stride + distance / (2. * Self::STEP)).fract();
		// Limit yaw rather than blending directions. A direct reversal
		// must still turn through a semicircle.
		let yaw = self.heading.cross(step).atan2(self.heading.dot(step));
		let (s, c) = yaw.clamp(-13. * DT, 13. * DT).sin_cos();
		let h = self.heading;
		self.heading = (h * c + Vec2f(-h.y, h.x) * s).norm();
	}
}

/// Motion driven by the enemy's own simulation step, including pauses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EnemyPose {
	Sprite,
	Dino {
		recovery: f32,
	},
	Jack(Jack),
	/// Continuous progress through the windup. Returns to zero on release.
	Hat {
		charge: f32,
	},
	HatBunny {
		distance: f32,
		emerging: f32,
	},
	/// Little Miss Muffet stays frightened until she leaves the active area.
	Frightened {
		elapsed: f32,
	},
	Robot(Robot),
	EightBall {
		rotation: cvmath::Quatf,
		rebound: f32,
	},
	SpinningTop {
		phase: f32,
		lean: Vec2f,
	},
	Battery {
		distance: f32,
	},
	/// Tiles travelled since the rear end of the spring was planted.
	Slinky {
		progress: f32,
	},
	/// Distance walked in tiles and the body's orientation through a turn.
	Turtle {
		distance: f32,
		heading: Vec2f,
	},
	/// Wheel travel, chassis direction, braking and door opening.
	ClownCar {
		distance: f32,
		heading: Vec2f,
		brake: f32,
		door: f32,
	},
	/// Charge rises to one at launch, then the active attack counts down.
	Plant {
		charge: f32,
		attack: f32,
	},
}

pub struct Enemy {
	pub kind: u8,
	pub pose: EnemyPose,
	pub pos: Vec2f,
	pub facing: Vec2f,
	pub z: f32,
	pub hp: u16,
	pub radius: f32,
	pub flash: f32,
	pub windup: f32,
	// Whole points at spawn, before scaling current health into quarter points.
	base_hp: u16,
	armor: u8,
	stride: tracks::Stride,
	coins: u8,
	params: [u8; 4],
	velocity: Vec2f,
	scatter: Vec2f,
	retarget: f32,
	cooldown: f32,
	// Seconds remaining in a special move (jump, charge, etc.).
	action: f32,
	hidden: bool,
	summoned: bool,
}

impl Enemy {
	pub(super) fn from_map(o: &MapObject, terrain: &Terrain) -> Option<Self> {
		let mut enemy = Self::from_object(o)?;
		if let EnemyPose::Turtle { heading, .. } | EnemyPose::ClownCar { heading, .. } = &mut enemy.pose {
			enemy.facing = terrain.track_direction(o.pos).unwrap_or(enemy.facing);
			*heading = enemy.facing;
		}
		Some(enemy)
	}

	pub fn from_object(o: &MapObject) -> Option<Self> {
		// Health, minimum weapon power, coin value, contact radius.
		// Zero health is reserved for permanent traps and generators.
		let (hp, armor, coins, radius) = match o.kind {
			CAVEMAN => (2, 1, 1, 0.44),
			TRICERATOPS => (7, 3, 6, 0.9),
			TURTLE => (40, 7, 10, 1.15),
			BABY_DINO => (6, 3, 4, 0.56),
			REX => (7, 3, 2, 0.66),
			CLOWN_CAR => (40, 4, 5, 0.96),
			CLOWN => (1, 1, 2, 0.42),
			FLOWER_CLOWN => (2, 2, 1, 0.48),
			CHOCOLATE => (10, 3, 2, 0.58),
			GINGERBREAD => (7, 1, 2, 0.44),
			MINT | HATCHLING | SMALL_GUMMY | CAR_CLOWN => (1, 1, 1, 0.32),
			GUMMY | CARAMEL | SPIDER | DOG => (2, 1, 1, 0.42),
			LEMON => (7, 1, 3, 0.44),
			GIANT => (6, 3, 4, 0.85),
			DRAGON => (6, 3, 2, 0.56),
			WITCH => (2, 1, 3, 0.48),
			WOLF | SOLDIER => (3, 1, 1, 0.46),
			BATTERY => (7, 3, 10, 0.48),
			SLINKY => (2, 1, 2, 0.42),
			EIGHT_BALL => (2, 2, 1, 0.48),
			ROBOT => (9, 3, 3, 0.54),
			TOP => (16, 4, 5, 0.58),
			HAT_BUNNY => (4, 3, 5, 0.42),
			APPEAR | PLANT | EGG | JACK | HAT | GUMBALL | MUFFET | APPLE | HYDRANT => (0, 0, 0, 0.5),
			_ => return None,
		};
		let facing = match o.kind {
			BATTERY if o.params[0] < 8 => battery_direction(o.params[0]).norm(),
			TRICERATOPS if o.params[0] != 0 => -Vec2f::X,
			CAVEMAN if o.params[0] == 2 && o.params[1] != 0 => -Vec2f::X,
			HYDRANT if o.params[0] == 0 => -Vec2f::X,
			_ => Vec2f::X,
		};
		// Stagger nearby attacks without consuming the gameplay RNG on load.
		let cooldown = match o.kind {
			BABY_DINO => 2.,
			GIANT => 1.,
			SLINKY | CARAMEL | EGG | TRICERATOPS => 0.,
			_ => 0.6 + (o.pos.x * 0.37 + o.pos.y * 0.83).fract(),
		};
		Some(Self {
			kind: o.kind,
			pose: match o.kind {
				BABY_DINO => EnemyPose::Dino { recovery: 0. },
				HAT => EnemyPose::Hat { charge: 0. },
				HAT_BUNNY => EnemyPose::HatBunny { distance: 0., emerging: 0. },
				TURTLE => EnemyPose::Turtle { distance: 0., heading: facing },
				EIGHT_BALL => EnemyPose::ball(o.pos),
				ROBOT => EnemyPose::Robot(Robot { heading: Vec2f::Y, stride: 0., march: 0. }),
				TOP => EnemyPose::SpinningTop {
					phase: (o.pos.x * 2.7 + o.pos.y * 1.3).rem_euclid(std::f32::consts::TAU),
					lean: Vec2f::ZERO,
				},
				BATTERY => EnemyPose::Battery { distance: 0. },
				SLINKY => EnemyPose::Slinky { progress: 0. },
				CLOWN_CAR => EnemyPose::ClownCar { distance: 0., heading: facing, brake: 0., door: 0. },
				PLANT => EnemyPose::Plant { charge: 0., attack: 0. },
				_ => EnemyPose::Sprite,
			},
			pos: o.pos,
			params: o.params,
			hp: hp * HP_UNIT,
			base_hp: hp,
			armor,
			stride: tracks::Stride::default(),
			coins,
			radius,
			facing,
			velocity: Vec2f::ZERO,
			z: 0.,
			flash: 0.,
			windup: 0.,
			scatter: Vec2f::ZERO,
			retarget: 0.,
			cooldown,
			action: 0.,
			hidden: matches!(o.kind, APPEAR | HYDRANT | CARAMEL | JACK),
			summoned: false,
		})
	}

	// Follow actual travel after wall sliding. A stationary top still spins,
	// but eases back to vertical even when another enemy takes its active slot.
	fn animate_motion(&mut self, step: Vec2f) {
		if let EnemyPose::Robot(robot) = &mut self.pose {
			robot.advance(step);
		} else if let EnemyPose::SpinningTop { phase, lean } = &mut self.pose {
			*lean = lean.lerp(step / DT, DT * 13.);
			*phase = (*phase + DT * (7.5 + 0.88 * lean.len())) % (3. * std::f32::consts::TAU);
		}
	}

	fn sand_print(&mut self, delta: Vec2f) -> Option<SandPrint> {
		if self.z > 0. || !self.visible() || delta == Vec2f::ZERO {
			return None;
		}
		let shape = match self.kind {
			ROBOT => Imprint::Robot,
			DOG => Imprint::Paw,
			TOP => Imprint::Point,
			BATTERY | EIGHT_BALL => Imprint::Roller,
			SLINKY => {
				// The leading coil touches down half a stride ahead of the center.
				let EnemyPose::Slinky { progress } = self.pose else { return None };
				return (progress >= 0.5 && progress - delta.len() < 0.5).then_some(SandPrint {
					pos: self.pos + self.facing * (1. - progress),
					forward: self.facing,
					shape: Imprint::Coil,
					age: 0.,
				});
			}
			_ => return None,
		};
		self.stride.step(shape, self.pos, delta)
	}

	pub fn visible(&self) -> bool {
		!self.hidden
	}

	pub fn targetable(&self) -> bool {
		self.hp > 0 && self.visible() && self.z < 1.25
	}

	/// Weapon and powerup chances, in percent of all kills in this group.
	fn drop_percentages(&self) -> (u8, u8) {
		if self.summoned {
			return (10, 5);
		}
		match self.base_hp {
			0..=2 => (15, 10),
			3..=7 => (20, 15),
			_ => (25, 20),
		}
	}

	fn regular(&self) -> bool {
		self.hp > 0
			&& !self.summoned
			&& !matches!(self.kind, TRICERATOPS | TURTLE)
			&& !(self.kind == CAVEMAN && self.params[0] == 2)
	}

	fn touches(&self, player: Vec2f) -> bool {
		let d = player - self.pos;
		match self.kind {
			PLANT => self.action > 0. && d.x.abs() < 1.875 && d.y.abs() < 1.25,
			APPEAR | EGG | MUFFET | HAT | HYDRANT => false,
			HAT_BUNNY if self.z > 0. => false,
			_ => self.visible() && self.z < 1. && d.len_sqr() < (PLAYER_RADIUS + self.radius).powi(2),
		}
	}
}

enum Event {
	None,
	Spring,
	Stomp,
	Spawn(u8, u8),
	Hatch,
	Despawn,
}

impl Game {
	pub(super) fn update_enemies(&mut self) {
		// Piercing shots and the ship can still hit frozen enemies.
		for enemy in &mut self.enemies {
			enemy.flash = (enemy.flash - DT).max(0.);
		}
		if self.freeze > 0. {
			self.freeze = (self.freeze - DT).max(0.);
			if self.triggers.ship > 0. {
				for i in (0..self.enemies.len()).rev() {
					self.enemy_contact(i);
				}
			}
		} else {
			self.move_enemies();
		}
	}

	fn move_enemies(&mut self) {
		let player = self.player.pos;
		// Only the area around the player is active. Generators do not leave
		// behind an ever-growing population when revisiting a room.
		// In dense rooms keep the six nearest regular opponents moving.
		// Leave the others at their authored positions and available to hit.
		let mut nearest = [WAKE_RANGE_SQ; MAX_ACTIVE];
		let mut nearby = 0;
		for e in &self.enemies {
			let distance = e.pos.distance_sqr(player);
			if distance > WAKE_RANGE_SQ || e.hp == 0 {
				continue;
			}
			nearby += 1;
			if e.regular() && distance < nearest[MAX_ACTIVE - 1] {
				nearest[MAX_ACTIVE - 1] = distance;
				nearest.sort_unstable_by(f32::total_cmp);
			}
		}
		// Close encounters and jumps already in progress always play out.
		let range_sq = nearest[MAX_ACTIVE - 1].max(3. * 3.);
		for i in (0..self.enemies.len()).rev() {
			let e = &mut self.enemies[i];
			let distance = e.pos.distance_sqr(player);
			if distance > WAKE_RANGE_SQ {
				e.animate_motion(Vec2f::ZERO);
				if matches!(e.pose, EnemyPose::Jack(_)) {
					e.retract_jack(&mut self.random);
				} else if e.kind == HAT {
					e.pose = EnemyPose::Hat { charge: 0. };
					e.cooldown = e.cooldown.max(HAT_WINDUP);
				} else if e.kind == MUFFET {
					e.pose = EnemyPose::Sprite;
				}
				if e.summoned || (e.kind == TRICERATOPS && e.action > 0.) {
					self.enemies.swap_remove(i);
				}
				continue;
			}
			if e.regular() && distance > range_sq && e.action <= 0. && e.windup <= 0. {
				e.animate_motion(Vec2f::ZERO);
				continue;
			}
			// A full room should not play an empty launch.
			if e.kind == HAT && nearby >= MAX_ACTIVE {
				e.cooldown = e.cooldown.max(HAT_WINDUP + DT);
			}
			let start = e.pos;
			let event = e.step(&self.level, &self.triggers, player, &mut self.shots, &mut self.random);
			e.animate_motion(e.pos - start);
			if self.level.world == 1 && e.visible() && e.z <= 0. && !self.triggers.riding(e.pos) {
				e.stride.wade(&self.level.terrain, e.pos, e.pos - start, &mut self.sloshes);
			} else if self.level.world == 4
				&& let Some(print) = e.sand_print(e.pos - start)
			{
				print.press(&self.level.terrain, &mut self.sand_prints);
			}
			let pos = e.pos;
			match event {
				Event::Spring => self.cues.emit(Cue::Spring),
				Event::Stomp => self.land_stomp(pos),
				Event::Despawn => {
					let dead = self.enemies.swap_remove(i);
					if let EnemyPose::Battery { distance } = dead.pose {
						self.battery_impacts.push(BatteryImpact { pos, heading: dead.facing, distance, age: 0. });
					}
					continue;
				}
				Event::Hatch => {
					self.enemies.swap_remove(i);
					self.burst(pos, 0xffe7a4, 14);
					self.summon(pos, HATCHLING, 6);
					nearby += 6;
					continue;
				}
				Event::Spawn(kind, n) => {
					let limit = match kind {
						CAR_CLOWN => MAX_ACTIVE + 3,
						SPIDER => MAX_ACTIVE * 2,
						_ => MAX_ACTIVE,
					};
					if nearby < limit {
						let count = usize::from(n).min(limit - nearby);
						// Only the transition into the frightened loop makes a sound.
						if kind == SPIDER && e.pose == EnemyPose::Sprite {
							e.pose = EnemyPose::Frightened { elapsed: 0. };
							self.cues.emit(Cue::Shriek);
						}
						// Step out on the player's side. Sweep the passenger's
						// footprint so a nearby wall still stops the exit.
						let car = e.pose;
						self.summon(pos, kind, count as u8);
						if let EnemyPose::ClownCar { heading, .. } = car {
							let passenger = self.enemies.last_mut().unwrap();
							let side = Vec2f(-heading.y, heading.x);
							let exit = if side.dot(player - pos) < 0. { -side } else { side };
							passenger.pos = passenger.travel(&self.level, &self.triggers, exit * 0.75);
							passenger.velocity = exit * 2.;
							passenger.facing = exit;
						}
						nearby += count;
					}
				}
				Event::None => {}
			}
			self.enemy_contact(i);
		}
		if !self.level.terrain.scenery.tables.is_empty() {
			self.separate_balls();
		}
	}

	fn enemy_contact(&mut self, i: usize) {
		let pos = self.enemies[i].pos;
		if !self.enemies[i].touches(self.player.pos) || (self.level.height(pos) - self.player_height()).abs() > MAX_STEP {
			return;
		}
		if self.triggers.ship > 0. {
			if self.enemies[i].flash <= 0. {
				self.damage_enemy(i, Damage::Full(10));
			}
		} else if self.enemies[i].kind == TURTLE {
			// Turtles are solid moving obstacles, harmless on contact.
			let d = self.player.pos - pos;
			let push = d.norm() * (PLAYER_RADIUS + self.enemies[i].radius - d.len());
			self.player.travel(&self.level.terrain, push);
		} else if !self.player.protected() {
			match self.enemies[i].kind {
				WITCH if self.player.frog <= 0. => {
					self.player.frog = 7.;
					self.player.invulnerable = 1.35;
					self.burst(self.player.pos, 0x92db41, 20);
				}
				APPLE => {
					self.enemies.swap_remove(i);
					self.hurt();
				}
				_ => self.hurt(),
			}
		}
	}

	fn summon(&mut self, pos: Vec2f, kind: u8, count: u8) {
		for i in 0..count {
			let dir = radial(i, count);
			let mut e = Enemy::from_object(&MapObject { kind, pos, params: [0; 4] }).unwrap();
			e.summoned = true;
			e.velocity = dir * 2.;
			e.facing = dir;
			if kind == HAT_BUNNY {
				e.facing = if pos.x > self.player.pos.x { -Vec2f::X } else { Vec2f::X };
				e.z = HAT_RIM;
				e.action = HAT_FLIGHT;
				e.velocity = Vec2f::ZERO;
			} else if kind == HATCHLING {
				e.action = 0.6;
			}
			self.enemies.push(e);
		}
	}

	/// Returns true only when the target has been removed. The caller must
	/// then discard its index, since a different actor may occupy the slot.
	pub(super) fn damage_enemy(&mut self, idx: usize, damage: Damage) -> bool {
		let e = &mut self.enemies[idx];
		if !e.targetable() {
			return false;
		}
		let pos = e.pos;
		// Armor and base power use the original whole points. Apply
		// both modifiers only to the loss, in quarter-point units.
		let power = match damage {
			Damage::Full(n) | Damage::Half(n) => n,
		};
		if self.difficulty != Difficulty::Easy && power < e.armor {
			// A piercing spray can overlap armor on every simulation tick.
			// Leave room for each distinct suction cup impact.
			if self.time >= self.next_armor_sound {
				self.cues.emit(Cue::ArmorBlock);
				self.next_armor_sound = self.time + 0.125;
			}
			self.burst(pos, 0xa9d0ff, 3);
			return false;
		}
		let base = u16::from(power) * HP_UNIT;
		let loss = match self.difficulty {
			Difficulty::Easy => base * 2,
			Difficulty::Normal => base,
			Difficulty::Hard => base / 2,
		};
		let loss = if matches!(damage, Damage::Half(_)) { loss / 2 } else { loss };
		e.hp = e.hp.saturating_sub(loss);
		if e.hp > 0 {
			e.flash = 0.1;
			if e.kind == LEMON {
				for i in 0..8 {
					self.shots.push(Shot::enemy(LEMON, pos, radial(i, 8) * 5., 1.5));
				}
			}
			return false;
		}

		let dead = self.enemies.swap_remove(idx);
		if dead.kind == GUMMY {
			self.summon(pos, SMALL_GUMMY, 3);
		}
		self.cues.emit(Cue::Knockout);
		self.knockout_line();
		self.score = self.score.saturating_add(100);
		self.burst(pos, 0xffb03f, 18);
		self.drop_jawbreakers(pos, dead.coins);
		// One roll gives each bonus its own range and allows at most one per kill.
		let (weapon_percent, powerup_percent) = dead.drop_percentages();
		let bonus = match self.random.uniform(0u8..100) {
			roll if roll < powerup_percent => PickupKind::Misc(self.random.uniform(0u8..=4)),
			roll if roll < powerup_percent + weapon_percent => {
				let Some(weapon) = self.random.choose_iter(Weapon::drop_pool(self.level.world)) else {
					return true;
				};
				PickupKind::Weapon(weapon)
			}
			_ => return true,
		};
		self.pickups.push(Pickup::bonus(pos, bonus));
		true
	}
}

// North first, clockwise. Diagonals move at full speed on both axes.
fn battery_direction(index: u8) -> Vec2f {
	let dir = radial((index + 6) % 8, 8);
	Vec2f(dir.x.round(), dir.y.round())
}

fn radial(index: u8, count: u8) -> Vec2f {
	let (y, x) = (std::f32::consts::TAU * f32::from(index) / f32::from(count)).sin_cos();
	Vec2f(x, y)
}

#[cfg(test)]
mod tests;
