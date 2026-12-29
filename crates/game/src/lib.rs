//! One fixed simulation step per tick. Positions are in 32-pixel map tiles,
//! +X right, +Y down. Rendering and input device state stay outside this crate.
use cvmath::Vec2f;

mod billiards;
mod bonus;
mod books;
mod cannon;
mod circus;
mod combat;
mod contours;
mod enemies;
mod floor;
mod gallery;
mod jawbreaker;
mod level;
mod liquid;
mod quake;
mod sand;
mod speech;
mod stomp;
mod tent;
mod terrain;
mod tracks;
mod triggers;
mod weapons;

pub use billiards::PoolTable;
pub use bonus::Bonus;
pub use books::Book;
pub use cannon::Cannon;
pub use circus::PROJECTION as CIRCUS_PROJECTION;
pub use enemies::{BatteryImpact, Enemy, EnemyPose, HAT_RIM, Robot};
pub use floor::{Cover, Floor, Patch, STOREY};
pub use gallery::Arcade;
pub use jawbreaker::Jawbreaker;
pub use level::{IceFigure, Level, MapObject, Mesa, Prop, Scenery, Tunnel};
pub use liquid::{Bank, Liquid, SINK_TIME, SWIM_HURT_TIME, Splash, SplashKind};
pub use quake::Blast;
pub use sand::{Imprint, SandPrint};
pub use speech::{Speech, VOICE_START};
pub use stomp::{STOMP_CUE, Stomp};
pub use tent::Tent;
pub use terrain::{Terrain, TileAttr};
pub use tracks::Slosh;
pub use triggers::{DoorBomb, RaceCar, ShipDeparture, Triggers};
pub use weapons::{Arsenal, Shot, WaterImpact, WaterJet, Weapon};

pub const WORLD_COUNT: usize = 5;
pub const AREAS_PER_WORLD: usize = 3;
/// Four units per heart or point of enemy health keep both halvings exact.
pub const HP_UNIT: u16 = 4;
pub const POWER_DURATION: f32 = 15.0;
pub const SHIELD_DURATION: f32 = 10.0;
pub const FREEZE_DURATION: f32 = 7.0;
const TICKS_PER_SECOND: u16 = 120;
pub const DT: f32 = 1.0 / TICKS_PER_SECOND as f32;
const MAX_STEP: f32 = 0.85;
const WALK_SPEED: f32 = 7.5;
const PLAYER_RADIUS: f32 = 0.35;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
	Easy,
	#[default]
	Normal,
	Hard,
}

impl Difficulty {
	pub fn max_hp(self) -> u16 {
		match self {
			Self::Easy => 5 * HP_UNIT,
			Self::Normal | Self::Hard => 4 * HP_UNIT,
		}
	}

	pub fn world_count(self) -> usize {
		match self {
			Self::Easy => 3,
			Self::Normal | Self::Hard => WORLD_COUNT,
		}
	}
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Controls {
	pub movement: Vec2f,
	pub aim: Vec2f,
	pub fire: bool,
	/// One-tick weapon switch pulse.
	pub switch: i8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
	Playing,
	Liftoff(Liftoff),
	Tally,
	Won,
	Dying(Death),
	Dead,
}

impl Status {
	pub fn finished(self) -> bool {
		matches!(self, Self::Won | Self::Dead)
	}
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Death {
	ticks: u16,
}

impl Death {
	// The land clip steps every three 32 Hz frames, then holds for ten more.
	pub const FRAMES: usize = 22;
	const DURATION: u16 = ((Self::FRAMES as u16 * 3 + 10) * TICKS_PER_SECOND).div_ceil(32);

	pub fn frame(self) -> usize {
		(usize::from(self.ticks) * 32 / (3 * usize::from(TICKS_PER_SECOND))).min(Self::FRAMES - 1)
	}
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Liftoff {
	ticks: u16,
}

impl Liftoff {
	// The victory pose holds for 40 frames at 32 Hz. Three pixels
	// per frame carry the original sprite past 340 pixels in 114 frames.
	const IGNITION: u16 = 40 * TICKS_PER_SECOND / 32;
	const FLIGHT: u16 = (114 * TICKS_PER_SECOND).div_ceil(32);

	/// Fraction of the ascent and the 16 Hz exhaust frame after ignition.
	pub fn flight(self) -> Option<(f32, usize)> {
		let elapsed = self.ticks.checked_sub(Self::IGNITION)?;
		Some((elapsed as f32 / Self::FLIGHT as f32, usize::from(elapsed * 16 / TICKS_PER_SECOND)))
	}
}

#[derive(Default, Clone)]
pub struct Player {
	pub liquid: Option<Liquid>,
	pub water_hurt: f32,
	pub sinking: f32,
	stroke: f32,
	stride: tracks::Stride,
	pub underpass: bool,
	pub pos: Vec2f,
	pub aim: Vec2f,
	pub hp: u16,
	pub invulnerable: f32,
	pub power: f32,
	pub shield: f32,
	pub frog: f32,
	pub moving: bool,
	velocity: Vec2f,
	cooldown: f32,
	flash: f32,
	thrown: bool,
}

impl Player {
	pub fn velocity(&self) -> Vec2f {
		self.velocity
	}
	pub fn muzzle_flash(&self) -> f32 {
		self.flash
	}
	pub fn throwing(&self) -> bool {
		self.thrown && self.flash > 0.
	}
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PickupKind {
	Bunny,
	Food(u8),
	Heart,
	Jawbreaker(Jawbreaker),
	Weapon(Weapon),
	Misc(u8),
}

pub struct Pickup {
	pub pos: Vec2f,
	pub kind: PickupKind,
	// Fixed simulation ticks. Level pickups have no deadline.
	remaining: Option<u16>,
}

impl Pickup {
	pub fn placed(pos: Vec2f, kind: PickupKind) -> Self {
		Self { pos, kind, remaining: None }
	}

	fn bonus(pos: Vec2f, kind: PickupKind) -> Self {
		Self { pos, kind, remaining: Some(6 * TICKS_PER_SECOND) }
	}

	/// Blinking only affects drawing. A player can still grab the drop between flashes.
	pub fn visible(&self) -> bool {
		let Some(left) = self.remaining else { return true };
		let warning = match self.kind {
			PickupKind::Jawbreaker(_) => TICKS_PER_SECOND,
			_ => 2 * TICKS_PER_SECOND,
		};
		let half_period = TICKS_PER_SECOND / 10;
		left >= warning || (left / half_period) % 2 == 0
	}

	fn from_object(object: &MapObject) -> Option<Self> {
		let variant = object.params[0];
		let kind = match object.kind {
			3 => PickupKind::Bunny,
			15 => PickupKind::Food(variant),
			33 => PickupKind::Weapon(Weapon::from_id(variant)?),
			34 => PickupKind::Misc(variant),
			_ => return None,
		};
		Some(Self::placed(object.pos, kind))
	}
}

pub struct DustPuff {
	pub pos: Vec2f,
	pub underpass: bool,
	pub drift: Vec2f,
	pub progress: f32,
}

pub struct Particle {
	pub underpass: bool,
	pub pos: Vec2f,
	pub z: f32,
	pub color: u32,
	pub size: f32,
	velocity: Vec2f,
	rise: f32,
	life: f32,
}

pub const PASS_BY_CUE: usize = Cue::PassBy as usize;

/// Repeated cues between host frames coalesce, except for individual RC cars.
#[repr(u32)]
#[derive(Clone, Copy)]
enum Cue {
	Fire,
	RocketLaunch,
	/// The original BadHit effect is packed as hurt.wav on both hosts.
	ArmorBlock,
	Knockout,
	Rescue,
	Pickup,
	Win,
	Dead,
	Tracer,
	Automatic,
	Throw,
	Rifle,
	Rubber,
	Dust,
	Seek,
	Splat,
	Coin,
	Key,
	Arm,
	Nuke,
	Crumble,
	DoorBlast,
	Splash,
	Spring,
	Shriek,
	ClownDoor,
	TruckDoor,
	Heart,
	Stomp,
	ExitShip,
	PassBy,
}

#[derive(Default)]
struct Cues {
	mask: u64,
	// Stomps and RC cars occur in different worlds. Stomps use one
	// peak volume, but every passing car needs its own playback voice.
	gains: Vec<f32>,
}

impl Cues {
	fn emit(&mut self, cue: Cue) {
		self.mask |= 1 << (cue as u32);
	}

	fn nearby(&mut self, cue: Cue, gain: f32) {
		if gain <= 0. {
			return;
		}
		if self.mask & (1 << cue as u32) == 0 {
			self.gains.clear();
			self.emit(cue);
		} else if matches!(cue, Cue::Stomp) {
			self.gains[0] = self.gains[0].max(gain);
			return;
		}
		self.gains.push(gain);
	}
}

pub struct Game {
	difficulty: Difficulty,
	dialogue: speech::Dialogue,
	quakes: Vec<quake::Quake>,
	pub blasts: Vec<Blast>,
	cues: Cues,
	next_armor_sound: f32,
	pub level: Level,
	pub triggers: Triggers,
	pub player: Player,
	pub arsenal: Arsenal,
	pub enemies: Vec<Enemy>,
	pub shots: Vec<Shot>,
	pub pickups: Vec<Pickup>,
	pub splashes: Vec<Splash>,
	pub dust: Vec<DustPuff>,
	pub sloshes: Vec<Slosh>,
	pub sand_prints: Vec<SandPrint>,
	pub stomps: Vec<Stomp>,
	pub battery_impacts: Vec<BatteryImpact>,
	pub water_impacts: Vec<WaterImpact>,
	pub particles: Vec<Particle>,
	pub rescued: usize,
	pub total: usize,
	pub jawbreakers: u16,
	pub bonus: Bonus,
	pub extra_hearts: u16,
	pub status: Status,
	pub time: f32,
	pub score: u32,
	pub freeze: f32,
	pub extra_lives: u8,
	active: bool,
	random: urandom::Random<urandom::rng::Xoshiro256Rng>,
}

impl Game {
	pub fn player_height(&self) -> f32 {
		self.level.terrain.floor.height_on(self.player.pos, self.player.underpass)
	}

	pub fn new(maps: &[u8], world: usize, area: usize) -> Self {
		Self::with_difficulty(maps, world, area, Difficulty::default())
	}

	pub fn difficulty(&self) -> Difficulty {
		self.difficulty
	}

	pub fn max_hp(&self) -> u16 {
		self.difficulty.max_hp() + self.extra_hearts * HP_UNIT
	}

	pub fn final_area(&self) -> bool {
		self.level.world + 1 >= self.difficulty.world_count() && self.level.area + 1 == AREAS_PER_WORLD
	}

	pub fn with_difficulty(maps: &[u8], world: usize, area: usize, difficulty: Difficulty) -> Self {
		let mut level = Level::decode(maps, world, area).expect("Invalid Tiny Hero campaign data");
		if difficulty == Difficulty::Easy {
			// Filter before building triggers and meshes so the same passages
			// are open in the simulation, the scene and the area map.
			level.objects.retain(|o| !matches!(o.kind, 19 | 55) && o.door_center().is_none());
		}
		let triggers = Triggers::new(&level);
		let liquid = Liquid::from_bits(triggers.footing(&level, level.spawn, false));
		let pickups: Vec<_> = level.objects.iter().filter_map(Pickup::from_object).collect();
		let enemies = level.objects.iter().filter_map(|o| Enemy::from_map(o, &level.terrain)).collect();
		Self {
			difficulty,
			cues: Cues::default(),
			next_armor_sound: 0.,
			dialogue: speech::Dialogue::new(0xbabb1e + (world * AREAS_PER_WORLD + area) as u64),
			quakes: Vec::new(),
			blasts: Vec::new(),
			total: pickups.iter().filter(|p| p.kind == PickupKind::Bunny).count(),
			random: urandom::seeded(0xc0ffee + (world * AREAS_PER_WORLD + area) as u64),
			player: Player { pos: level.spawn, liquid, hp: difficulty.max_hp(), aim: Vec2f::Y, ..Player::default() },
			triggers,
			arsenal: Arsenal::with_difficulty(difficulty),
			level,
			enemies,
			pickups,
			shots: Vec::new(),
			splashes: Vec::new(),
			dust: Vec::new(),
			sloshes: Vec::new(),
			sand_prints: Vec::new(),
			stomps: Vec::new(),
			battery_impacts: Vec::new(),
			water_impacts: Vec::new(),
			particles: Vec::new(),
			rescued: 0,
			jawbreakers: 0,
			bonus: Bonus::default(),
			extra_hearts: 0,
			status: Status::Playing,
			time: 0.,
			score: 0,
			freeze: 0.,
			extra_lives: 0,
			active: false,
		}
	}

	/// Gains for the distance cue returned by take_cues, valid until the next tick.
	pub fn proximity_gains(&self) -> &[f32] {
		&self.cues.gains
	}

	pub fn take_cues(&mut self) -> u64 {
		std::mem::take(&mut self.cues.mask)
	}

	pub fn tick(&mut self, input: Controls) {
		if self.status == Status::Tally {
			self.count_bonus(false);
			return;
		}
		if self.status.finished() {
			return;
		}
		self.time += DT;
		self.sloshes.retain_mut(|s| {
			s.age += DT;
			s.age < Slosh::LIFETIME
		});
		self.sand_prints.retain_mut(|p| {
			p.age += DT;
			p.age < SandPrint::LIFETIME
		});
		self.dust.retain_mut(|puff| {
			puff.progress += DT / 0.25;
			puff.progress < 1.
		});
		self.stomps.retain_mut(|s| {
			s.age += DT;
			s.age < Stomp::DURATION
		});
		self.battery_impacts.retain_mut(|impact| {
			impact.age += DT;
			impact.age < BatteryImpact::DURATION
		});
		self.water_impacts.retain_mut(|water| {
			// Drain the final stretch into the splash until the next
			// packet arrives, including when a wall stops it early.
			water.jet.start = (water.jet.start + DT / WaterJet::LIFETIME).min(water.jet.end);
			water.age += DT;
			water.dry += DT;
			water.dry < WaterImpact::DURATION
		});
		self.splashes.retain_mut(|s| {
			s.age += DT;
			s.age < 0.85
		});
		if let Status::Dying(death) = &mut self.status {
			death.ticks += 1;
			if death.ticks >= Death::DURATION {
				self.status = Status::Dead;
			}
			self.update_particles();
			return;
		}
		if let Status::Liftoff(launch) = &mut self.status {
			launch.ticks += 1;
			if launch.ticks == Liftoff::IGNITION {
				self.cues.emit(Cue::RocketLaunch);
			}
			if launch.ticks == Liftoff::IGNITION + Liftoff::FLIGHT {
				self.status = Status::Tally;
			}
			self.update_particles();
			return;
		}
		if self.player.sinking > 0. {
			self.player.sinking = (self.player.sinking + DT).min(SINK_TIME);
			if self.player.sinking >= SINK_TIME {
				self.finish_death();
			}
			return;
		}
		self.active |= input.fire || input.movement.len_sqr() > 0.;
		let old_pos = self.player.pos;
		self.control(input);
		// The initial view stays safe while the player finds their controls.
		if !self.active {
			return;
		}
		self.update_pickups();
		self.update_speech();
		// Doors, platforms and teleports settle the pickup position before any hits.
		let hazard = self.update_triggers(old_pos);
		if self.player.hp > 0 {
			self.collect();
			if self.rescued == self.total {
				self.start_liftoff();
				return;
			}
		}
		match hazard {
			triggers::Hazard::None => {}
			triggers::Hazard::Hit => self.hurt(),
			triggers::Hazard::Fatal => self.player.hp = 0,
		}
		self.kick_up_dust(old_pos);
		self.player_tracks(old_pos);
		// Resolve platform rides and shoreline crossings before consuming ammo.
		if input.fire && self.player.hp > 0 && self.player.frog <= 0. && self.player.liquid.is_none() {
			self.shoot();
		}
		self.update_enemies();
		self.update_shots();
		self.update_quakes();
		self.update_particles();
		if self.player.hp == 0 {
			self.dialogue.clear();
			self.quakes.clear();
			self.blasts.clear();
			self.cues.emit(Cue::Dead);
			if self.player.liquid.is_some() {
				self.player.sinking = DT;
			} else if self.extra_lives == 0 {
				self.shots.clear();
				self.triggers.ship = 0.;
				self.triggers.departure = None;
				self.status = Status::Dying(Death { ticks: 0 });
			} else {
				self.finish_death();
			}
		}
	}

	fn start_liftoff(&mut self) {
		self.cues.emit(Cue::Win);
		self.dialogue.clear();
		self.shots.clear();
		self.quakes.clear();
		self.blasts.clear();
		self.triggers.ship = 0.;
		self.triggers.departure = None;
		self.player = Player {
			pos: self.player.pos,
			underpass: self.player.underpass,
			hp: self.player.hp,
			aim: self.player.aim,
			..Player::default()
		};
		self.status = Status::Liftoff(Liftoff { ticks: 0 });
	}

	fn update_pickups(&mut self) {
		self.pickups.retain_mut(|item| {
			if let Some(left) = &mut item.remaining {
				*left -= 1;
				if *left == 0 {
					return false;
				}
			}
			if let PickupKind::Jawbreaker(candy) = &mut item.kind {
				candy.advance(&mut item.pos, &self.level, &self.triggers);
			}
			true
		});
	}

	fn finish_death(&mut self) {
		if self.extra_lives > 0 {
			self.extra_lives -= 1;
			self.player =
				Player { pos: self.level.spawn, hp: self.max_hp(), invulnerable: 2., aim: Vec2f::Y, ..Player::default() };
		} else {
			self.status = Status::Dead;
		}
	}
}

#[cfg(test)]
fn test_game(world: usize, area: usize) -> Game {
	Game::new(include_bytes!("../../../assets/mike/maps.bin"), world, area)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod routes;
