//! Regions in the Mike atlas. Sprite origin is the bottom center of
//! the cell, so changing frames preserves the artist's offsets around the feet.

mod layout;
// Key hues from the main sprite sheet, in pickup parameter order.
pub(crate) const KEY_COLORS: [u32; 6] = [0x9900ff, 0x0099ff, 0x33ff00, 0xffff00, 0xff9900, 0xff0000];

pub use layout::ATLAS_SIZE;
pub const BLAST_BELOW_FEET: f32 = BLAST_OFFSET / 32.;
use layout::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sprite {
	Hero,
	Death,
	Liftoff,
	Exhaust,
	Swim,
	WaterHurt,
	WaterDeath,
	Splash,
	Smoke,
	Blast,
	Speech,
	Throw,
	Frog,
	Ship,
	Shield,
	Enemy(u8),
	PoisonSkull,
	FrightenedMuffet,
	Weapon(u8),
	Projectile(u8),
	Hostile(u8),
	Key(u8),
	KeyColor(u8),
	Health(u8),
	Gate,
	Power(u8),
	Bunny,
	Heart,
	Star,
	Coin,
}

/// A row of equal-sized sprite cells. Cycles are stacked horizontally
/// starting with the east-facing animation and turning clockwise.
#[derive(Clone, Copy)]
struct Strip {
	x: u32,
	y: u32,
	width: u32,
	height: u32,
	frames: usize,
	cycles: usize,
}

impl Strip {
	const fn new(x: u32, y: u32, width: u32, height: u32, frames: usize, cycles: usize) -> Self {
		Self { x, y, width, height, frames, cycles }
	}

	fn cell(self, index: usize) -> [u32; 4] {
		let column = index % (self.frames * self.cycles);
		[self.x + self.width * column as u32, self.y, self.width, self.height]
	}

	fn pose(self, direction: usize, frame: usize) -> [u32; 4] {
		let dir = direction % 8;
		let facing = match self.cycles {
			2 => usize::from(matches!(dir, 3..=5)),
			4 => [0, 0, 1, 2, 2, 2, 3, 0][dir],
			8 => dir,
			_ => 0,
		};
		self.cell(facing * self.frames + frame % self.frames)
	}
}

// Source map object numbers, plus the four runtime child types.
fn enemy(id: u8) -> Strip {
	match id {
		0 => CAVEMAN,
		4 => TRICERATOPS,
		5 => TURTLE,
		6 => PLANT,
		7 => EGG,
		8 => BABY_DINO,
		9 => REX,
		11 => CAR,
		12 => JACK,
		13 => CLOWN,
		14 => HAT,
		16 => FLOWER,
		18 => RACE_CAR,
		21 => PLATFORM,
		23 => STAR,
		24 => CHOCOLATE,
		25 => GINGERBREAD,
		26 => MINT,
		28 => GUMMY,
		32 => CARAMEL,
		35 => GUMBALL,
		36 => LEMON,
		37 => GIANT,
		38 => DRAGON,
		39 => WITCH,
		40 => WOLF,
		41 => SOLDIER,
		42 => MUFFET,
		43 => SPIDER,
		45 => BATTERY,
		46 => APPLE,
		47 => SLINKY,
		48 => EIGHT_BALL,
		50 => ROBOT,
		51 => DOG,
		53 => TOP,
		54 => HYDRANT,
		56 => HATCHLING,
		57 => HAT_BUNNY,
		58 => TINY_GUMMY,
		59 => MINI_CLOWN,
		_ => unreachable!("unknown enemy id {id}"),
	}
}

const PROJECTILES: [Strip; 15] =
	[DART, CAKE, OOZIE, BAND, PASTE, TRACER, DUST, ROCK, SEEKER, ELEPHANT, PIE, DOUBLE, TRIPLE, FLAME, ROCKET];

const HERO_SCALE: f32 = 1.86 / WALK.height as f32;
pub const AIM_HEIGHT: f32 = AIM.height as f32;

/// Barrel tip in AIM cell pixels, relative to the bottom center, Y up.
/// Facing south the barrel swings sideways and sits higher in the idle pose.
pub fn muzzle(facing: usize, pose: usize) -> (f32, f32) {
	let sway = [0., -1., 0., 1., 0.][pose];
	let (x, y) = match facing {
		0 => (26., 43.),
		1 => (16., 27.),
		2 => return (-11. + sway, if pose == 4 { 36. } else { 34. }),
		3 => (-15., 27.),
		4 => (-25., 43.),
		5 => (-23., 54.),
		6 => (8., 50.), // Behind the right shoulder.
		7 => (24., 54.),
		_ => unreachable!(),
	};
	(x, y - sway)
}

impl Sprite {
	fn strip(self, world: usize, shooting: bool) -> Strip {
		match self {
			Self::Hero if shooting => AIM,
			Self::Hero => WALK,
			Self::Death => DEATH,
			Self::Liftoff => LIFTOFF,
			Self::Exhaust => EXHAUST,
			Self::Swim => SWIM,
			Self::WaterHurt => WATER_HURT,
			Self::WaterDeath => WATER_DEATH,
			Self::Splash => SPLASH,
			Self::Smoke => SMOKE,
			Self::Blast => BLAST,
			Self::Speech => SPEECH,
			Self::Throw => THROW,
			Self::Frog => FROG,
			Self::Ship if shooting => SHIP,
			Self::Ship => SHIP_POWER,
			Self::Shield => SHIELD,
			Self::Enemy(id) => enemy(id),
			Self::PoisonSkull => APPLE,
			Self::FrightenedMuffet => MUFFET_SCARE,
			Self::Weapon(_) => WEAPONS,
			Self::Projectile(id) => PROJECTILES[id as usize],
			Self::Hostile(source) => match source {
				0 => BONE,
				6 => POD,
				13 => CLOWN_PIE,
				16 => SQUIRT,
				25 => BUTTON,
				32 => CARAMEL_DROP,
				36 => LEMON_DROP,
				37 => SMOKE,
				54 => WATER_JET,
				60 => WHEEL,
				_ => unreachable!("unknown hostile shot source {source}"),
			},
			Self::Key(_) => [JURASSIC_KEY, CANDY_KEY, FAIRY_KEY, CLOWN_KEY, BARGAIN_KEY][world],
			Self::KeyColor(_) => KEY_MARK,
			Self::Health(_) => [JURASSIC_FOOD, CANDY_FOOD, FAIRY_FOOD, CLOWN_FOOD, BARGAIN_FOOD][world],
			Self::Gate => [JURASSIC_GATE, CANDY_GATE, FAIRY_GATE, CLOWN_GATE, BARGAIN_GATE][world],
			Self::Power(_) => POWERS,
			Self::Bunny => BUNNY,
			Self::Heart => HEART,
			Self::Star => STAR,
			Self::Coin => COIN,
		}
	}

	/// Keep terrain-aligned art at native scale (32 pixels per tile), with
	/// smaller actors to give the camera and adjacent passages some clearance.
	pub fn height(self, world: usize) -> f32 {
		let pixels = self.strip(world, false).height as f32;
		match self {
			Self::Blast | Self::Gate | Self::KeyColor(_) => pixels / 32.,
			Self::Key(_) | Self::Power(_) | Self::Weapon(_) => (pixels / 32.).max(0.61),
			Self::Projectile(_) => (pixels / 32.).max(0.19),
			Self::Hostile(_) => (pixels / 32.).clamp(0.28, 0.88),
			Self::Health(_) => 1.05,
			Self::Hero | Self::Throw => 1.86,
			Self::Death | Self::Liftoff | Self::Exhaust | Self::Swim | Self::WaterHurt | Self::WaterDeath | Self::Splash => {
				pixels * HERO_SCALE
			}
			Self::Frog => 1.55,
			Self::Ship => 1.7,
			Self::Shield => 2.4,
			Self::Enemy(5 | 8 | 24 | 37) => 2.4,
			Self::Enemy(11 | 32) => 1.18,
			Self::Enemy(46) => 1.2,
			Self::PoisonSkull => 0.78,
			_ => pixels * 0.025,
		}
	}

	/// Projected distance from the actor's pivot to the bottom of the card.
	pub fn pivot_offset(self) -> f32 {
		let pixels = match self {
			Self::Death => DEATH_OFFSET,
			Self::Swim => SWIM_OFFSET,
			Self::WaterHurt => WATER_HURT_OFFSET,
			Self::WaterDeath => WATER_DEATH_OFFSET,
			Self::Splash => SPLASH_OFFSET,
			_ => 0.,
		};
		pixels * HERO_SCALE
	}

	/// Pixel bounds [x, y, width, height], measured from the atlas's top left.
	/// Facing starts at east and increases clockwise. Frame 4 selects a hero idle pose.
	pub fn rect(self, world: usize, direction: usize, frame: usize, shooting: bool) -> [u32; 4] {
		let strip = self.strip(world, shooting);
		match self {
			Self::Key(id) | Self::KeyColor(id) | Self::Health(id) | Self::Power(id) | Self::Weapon(id) => {
				strip.cell(id as usize)
			}
			Self::Frog if frame == 4 => strip.pose(direction, 2),
			Self::Enemy(57) if matches!(direction % 8, 3..=5) => HAT_BUNNY_LEFT.cell(frame),
			// The last frame of the apple strip floats above the fruit.
			Self::Enemy(46) => strip.cell(frame % (strip.frames - 1)),
			Self::PoisonSkull => strip.cell(strip.frames - 1),
			Self::Throw if frame == 4 => THROW_STILL.pose(direction, usize::from(shooting)),
			Self::Gate | Self::Splash | Self::Blast | Self::Speech => strip.cell(frame.min(strip.frames - 1)),
			// These shot graphics are symmetric about the origin. Their
			// four frames cover axes, including diagonals, not four facings.
			Self::Projectile(4 | 11 | 12) => strip.cell(direction % 4),
			_ => strip.pose(direction, frame),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn muzzle_tracks_the_red_barrel_or_stays_behind_the_shoulder() {
		let atlas =
			shade::image::DecodedImage::load_memory_png(include_bytes!("../../../assets/mike/atlas.png")).unwrap().to_rgba();
		for facing in 0..8 {
			for pose in 0..5 {
				let [left, top, w, h] = AIM.pose(facing, pose);
				let (x, y) = muzzle(facing, pose);
				let cx = w as i32 / 2 + x as i32;
				let cy = h as i32 - y as i32;
				let mut barrel = false;
				for row in cy - 4..cy + 4 {
					for col in (cx - 4).max(0)..(cx + 4).min(w as i32) {
						let i = (top as i32 + row) * atlas.width + left as i32 + col;
						let [r, g, b, a] = atlas.data[i as usize];
						if facing == 6 {
							assert_eq!(a, 255, "exposed north flash in pose {pose}");
						}
						barrel |= r > 150 && g == 0 && b == 0;
					}
				}
				assert!(facing == 6 || barrel, "missed barrel in facing {facing}, pose {pose}");
			}
		}
	}

	#[test]
	fn poison_skull_never_replaces_the_fruit() {
		let skull = Sprite::PoisonSkull.rect(2, 0, 0, false);
		assert_eq!(skull, APPLE.cell(3));
		for frame in 0..APPLE.frames * 2 {
			assert_ne!(Sprite::Enemy(46).rect(2, 0, frame, false), skull);
		}
	}

	#[test]
	fn hat_and_both_rabbit_facings_have_independent_cycles() {
		assert_eq!(HAT.frames, 8);
		assert_eq!(HAT_BUNNY.frames, 14);
		assert_eq!(HAT_BUNNY_LEFT.frames, HAT_BUNNY.frames);
		let bunny = Sprite::Enemy(57);
		for frame in 0..14 {
			let [x, y, w, h] = bunny.rect(3, 0, frame, false);
			let [lx, ly, lw, lh] = bunny.rect(3, 4, frame, false);
			assert_eq!((w, h), (lw, lh));
			assert_ne!((x, y), (lx, ly));
		}
	}

	#[test]
	fn water_poses_keep_the_source_waterline() {
		use Sprite::*;
		for (sprite, w, h, offset) in
			[(Swim, 55, 40, 9), (WaterHurt, 55, 54, 13), (WaterDeath, 81, 91, 54), (Splash, 97, 86, 49)]
		{
			let [_, _, width, height] = sprite.rect(0, 0, 0, false);
			assert_eq!((width, height), (w, h));
			assert_eq!(sprite.pivot_offset(), offset as f32 * HERO_SCALE);
			assert_eq!(sprite.height(0), h as f32 * HERO_SCALE);
		}
		assert_eq!(Swim.rect(0, 0, 0, false), Swim.rect(0, 1, 1, true));
		assert_ne!(Swim.rect(0, 0, 0, false), Swim.rect(0, 2, 0, false));
		assert_eq!(WaterHurt.rect(0, 0, 0, false), WaterHurt.rect(0, 2, 4, false));
		assert_eq!(Splash.rect(0, 0, 4, false), Splash.rect(0, 0, 5, false));
	}

	#[test]
	fn atlas_bounds() {
		use Sprite::*;
		assert_eq!(DEATH.frames, thcore::Death::FRAMES);
		let mut sprites = vec![Hero, Death, Liftoff, Exhaust, Throw, Frog, Ship, Shield, Gate, Bunny, Heart, Star, Coin];
		sprites.extend([Swim, WaterHurt, WaterDeath, Splash, Smoke, Blast, Speech, PoisonSkull, FrightenedMuffet]);
		for id in [
			0, 4, 5, 6, 7, 8, 9, 11, 12, 13, 14, 16, 18, 21, 23, 24, 25, 26, 28, 32, 35, 36, 37, 38, 39, 40, 41, 42, 43, 45,
			46, 47, 48, 50, 51, 53, 54, 56, 57, 58, 59,
		] {
			sprites.push(Enemy(id));
		}
		for id in 0..15 {
			sprites.extend([Weapon(id), Projectile(id)]);
		}
		for id in [0, 6, 13, 16, 25, 32, 36, 37, 54, 60] {
			sprites.push(Hostile(id));
		}
		for id in 0..6 {
			sprites.extend([Key(id), KeyColor(id), Power(id)]);
		}
		sprites.extend([Health(0), Health(1)]);
		let mut cells = std::collections::BTreeSet::new();
		for sprite in sprites {
			for world in 0..thcore::WORLD_COUNT {
				assert!(sprite.height(world) > 0.);
				for dir in 0..8 {
					for frame in 0..sprite.strip(world, false).frames.max(12) {
						for shooting in [false, true] {
							let [x, y, w, h] = sprite.rect(world, dir, frame, shooting);
							assert!(w > 0 && h > 0 && x + w <= ATLAS_SIZE as u32 && y + h <= ATLAS_SIZE as u32);
							cells.insert((x, y));
						}
					}
				}
			}
		}
		assert_eq!(cells.len(), CELL_COUNT);
	}
}
