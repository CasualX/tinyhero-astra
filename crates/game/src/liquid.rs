//! The wet edge of each riverbank is shared by the mesh and the simulation.
//! Positions on the sloping bank are safe, including the corners of tar pits.
use super::*;

pub(super) const WATER: u16 = 1 << 7;
pub(super) const DEATH: u16 = 1 << 4;
// Durations from the supplied 32 Hz water animation sequences.
pub const SINK_TIME: f32 = 31. / 32.;
pub const SWIM_HURT_TIME: f32 = 3. * 4. * 3. / 32.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Liquid {
	Water,
	Tar,
}

impl Liquid {
	pub(super) fn from_bits(bits: u16) -> Option<Self> {
		if bits & WATER == 0 {
			None
		} else if bits & DEATH != 0 {
			Some(Self::Tar)
		} else {
			Some(Self::Water)
		}
	}
}

#[derive(Clone, Copy)]
pub struct Bank {
	pub wet: Vec2f,
	pub dry: Vec2f,
}

impl Level {
	/// Stepping stones and licorice bridges have continuous water underneath,
	/// but retain their own dry footing.
	pub fn pool(&self, x: i32, y: i32) -> bool {
		let t = &self.terrain;
		if x as usize >= t.width || y as usize >= t.height {
			return false;
		}
		let id = t.tiles[y as usize * t.width + x as usize] & 2047;
		t.attributes[id as usize].bits & WATER != 0
			|| matches!((self.world, id), (0, 748 | 749 | 768 | 769) | (1, 13..=16 | 33..=36 | 53..=56))
	}

	/// Relax the turns towards the single isolated quadrant. Both sides
	/// of a chunk seam must derive exactly the same pair of endpoints.
	pub fn bank(&self, p: Vec2f) -> Option<Bank> {
		let mut inward = Vec2f::ZERO;
		let mut count = 0;
		for (dx, dy) in [(-1, -1), (0, -1), (0, 0), (-1, 0)] {
			if self.pool(p.x as i32 + dx, p.y as i32 + dy) {
				inward += Vec2f(dx as f32 + 0.5, dy as f32 + 0.5);
				count += 1;
			}
		}
		if count == 0 || count == 4 {
			return None;
		}
		let jitter = (p.x * 2.71 + p.y * 1.53).sin() * 0.047 + (p.x * 0.91 - p.y * 0.64).sin() * 0.05;
		let (bend, width) = match (self.world, count) {
			// Keep opposite turns on a diagonal convex, including the
			// wet quadrilateral used by the point-in-polygon test.
			(1, 1) => (0.55, 0.48),
			(1, 2) => (0., 0.34),
			(1, _) => (-0.38, 0.29),
			(_, 1) => (0.50, 0.43),
			(_, 2) => (0., 0.25),
			_ => (-0.38, 0.32),
		};
		let jitter = if self.world == 1 && count != 2 { jitter * 0.25 } else { jitter };
		let wet = p + inward * (bend + jitter);
		Some(Bank { wet, dry: wet - inward * width })
	}

	pub(super) fn footing(&self, p: Vec2f, lower: bool) -> u16 {
		if lower || self.world > 1 {
			return self.terrain.bits_on(p, lower);
		}
		self.shore_attr(p).bits
	}

	// Sample the same wet polygon for swimming, damage and the current.
	pub(super) fn shore_attr(&self, p: Vec2f) -> TileAttr {
		let tile = self.terrain.attr(p);
		if self.world > 1 {
			return tile;
		}
		// The nearest grid vertex bounds all four possible water tiles.
		let q = Vec2f(p.x.round(), p.y.round());
		if self.bank(q).is_none() {
			return tile;
		}
		// Crossing the grid into a rounded dry corner must not pull the
		// player into the river or apply its damage.
		let dry = if tile.bits & WATER != 0 { TileAttr::default() } else { tile };
		for (dx, dy) in [(-1, -1), (0, -1), (0, 0), (-1, 0)] {
			let a = q + Vec2f(dx as f32, dy as f32);
			let attr = self.terrain.attr(a + Vec2f::dup(0.5));
			if attr.bits & WATER == 0 {
				continue;
			}
			let corners = [a, a + Vec2f::X, a + Vec2f::dup(1.), a + Vec2f::Y].map(|v| self.bank(v).map_or(v, |b| b.wet));
			if (0..4).all(|i| (corners[(i + 1) % 4] - corners[i]).cross(p - corners[i]) >= 0.) {
				return attr;
			}
		}
		dry
	}
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SplashKind {
	Enter,
	Exit,
	Wake,
}

pub struct Splash {
	pub pos: Vec2f,
	pub liquid: Liquid,
	pub kind: SplashKind,
	pub age: f32,
}

impl Game {
	pub(super) fn contact(&mut self, bits: u16, from: Vec2f) {
		let p = &mut self.player;
		let liquid = Liquid::from_bits(bits);
		if liquid.is_some() {
			p.flash = 0.;
			if p.velocity.len_sqr() > 3.75 * 3.75 {
				p.velocity = p.velocity.norm() * 3.75;
			}
		}
		if p.liquid != liquid {
			let (mut pos, medium, kind) = match (p.liquid, liquid) {
				(_, Some(w)) => (p.pos, w, SplashKind::Enter),
				(Some(w), None) => (from, w, SplashKind::Exit),
				_ => unreachable!(),
			};
			// Center the spray on the wet side, even when leaving the river.
			let travel = (p.pos - from).norm();
			let inside = pos + travel * if liquid.is_some() { 0.37 } else { -0.37 };
			if Liquid::from_bits(self.level.footing(inside, p.underpass)) == Some(medium) {
				pos = inside;
			}
			if medium == Liquid::Water {
				self.cues.emit(Cue::Splash);
			}
			self.splashes.push(Splash { pos, liquid: medium, kind, age: 0. });
			p.liquid = liquid;
			p.stroke = 0.;
			p.water_hurt = 0.;
		} else if let Some(liquid) = liquid {
			p.stroke += from.distance(p.pos);
			if p.stroke > 0.56 {
				self.splashes.push(Splash { pos: from, liquid, kind: SplashKind::Wake, age: 0. });
				p.stroke = 0.;
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn chocolate_follows_the_bank_while_caramel_and_bridges_are_dry() {
		let lane = test_game(1, 1);
		let puddle = lane.level.footing(Vec2f(55.5, 33.5), false);
		assert_eq!(puddle & (WATER | TileAttr::FRICTION), TileAttr::FRICTION);

		let rapids = test_game(1, 2);
		let bridge = Vec2f(78.5, 122.5);
		assert!(rapids.level.pool(78, 122));
		assert_eq!(rapids.level.footing(bridge, false) & (WATER | TileAttr::HURT), 0);

		// In the source grid the whole cell is wet. The rounded
		// northwest corner is on the safe side of the modeled lip.
		for (level, corner) in [(&lane.level, Vec2f(9., 78.)), (&rapids.level, Vec2f(87., 34.))] {
			let edge = level.bank(corner).unwrap().wet;
			let outside = edge - Vec2f::dup(0.03);
			assert_ne!(level.terrain.bits(outside) & WATER, 0);
			let dry = level.shore_attr(outside);
			assert_eq!(dry.bits & (WATER | TileAttr::HURT), 0);
			assert_eq!(dry.wind(), Vec2f::ZERO);
			let wet = level.shore_attr(edge + Vec2f::dup(0.03));
			assert_ne!(wet.bits & WATER, 0);
			assert_eq!(wet.wind(), level.terrain.attr(corner + Vec2f::dup(0.5)).wind());
			assert_eq!(wet.bits & TileAttr::HURT != 0, level.area == 2);
		}
	}

	#[test]
	fn diagonal_chocolate_banks_keep_their_winding() {
		for area in [1, 2] {
			let level = test_game(1, area).level;
			let map = &level.terrain;
			for i in 0..map.tiles.len() {
				let (x, y) = (i % map.width, i / map.width);
				let wet = level.pool(x as i32, y as i32);
				let p = Vec2f(x as f32, y as f32);
				let corners = [p, p + Vec2f::X, p + Vec2f::dup(1.), p + Vec2f::Y]
					.map(|v| level.bank(v).map_or(v, |b| if wet { b.wet } else { b.dry }));
				for j in 0..4 {
					let to_next = corners[(j + 1) % 4] - corners[j];
					let to_prev = corners[(j + 3) % 4] - corners[j];
					assert!(to_next.cross(to_prev) > 0., "folded bank in area {area} at {x},{y}");
				}
			}
		}
	}

	#[test]
	fn crossing_splashes_once_per_bank_and_holds_fire_until_dry() {
		let mut game = test_game(0, 1);
		game.enemies.clear();
		game.player.pos = Vec2f(38.2, 101.4);
		game.arsenal.give(Weapon::Oozie);
		let ammo = game.arsenal.ammo();
		let mut splashes = 0;
		let mut wake = false;
		for _ in 0..200 {
			game.tick(Controls { movement: Vec2f::X, aim: Vec2f::Y, fire: splashes > 0, ..Controls::default() });
			if game.take_cues() & (1 << Cue::Splash as u32) != 0 {
				splashes += 1;
			}
			if game.player.liquid == Some(Liquid::Water) {
				assert_eq!(game.player.aim, Vec2f::Y);
				assert!(game.player.velocity.len() <= 3.751);
				assert_eq!(game.arsenal.ammo(), ammo);
				assert!(game.shots.is_empty());
				assert_eq!(game.player.muzzle_flash(), 0.);
				wake |= game.splashes.iter().any(|s| s.kind == SplashKind::Wake);
			} else if splashes == 2 {
				assert_eq!(game.arsenal.ammo(), Some(ammo.unwrap() - 1));
				break;
			}
		}
		assert!(wake);
		assert_eq!(splashes, 2);
		assert!(game.player.pos.x > 42.8 && game.player.liquid.is_none());
	}

	#[test]
	fn stones_and_riding_platforms_keep_feet_dry() {
		for (world, area) in [(0, 1), (1, 2)] {
			let mut game = test_game(world, area);
			game.enemies.clear();
			game.player.pos =
				if world == 0 { Vec2f(39.5, 80.5) } else { game.triggers.items.iter().find(|o| o.kind == 21).unwrap().pos };
			game.arsenal.give(Weapon::Oozie);
			let ammo = game.arsenal.ammo();
			game.tick(Controls { fire: true, ..Controls::default() });
			assert_eq!(game.player.liquid, None);
			assert_eq!(game.arsenal.ammo(), Some(ammo.unwrap() - 1));
			assert!(game.splashes.is_empty());
		}
	}

	#[test]
	fn tar_kills_at_the_mesh_edge_then_finishes_sinking_before_respawn() {
		for lives in [0, 1] {
			let mut g = test_game(0, 0);
			g.extra_lives = lives;
			g.enemies.clear();
			// This original tar cell has a rounded, dry northwest corner.
			let corner = Vec2f(40., 121.);
			g.player.pos = corner + Vec2f::dup(0.04);
			assert_ne!(g.level.terrain.bits(g.player.pos) & DEATH, 0);
			g.active = true;
			g.tick(Controls::default());
			assert_eq!(g.player.hp, g.difficulty.max_hp());
			g.player.pos = corner + Vec2f::dup(0.5);
			let input = Controls { fire: true, ..Controls::default() };
			g.tick(input);
			assert_eq!(g.player.liquid, Some(Liquid::Tar));
			assert_eq!(g.player.hp, 0);
			assert!(g.shots.is_empty());
			assert_eq!(g.take_cues(), 1 << Cue::Dead as u32);
			for _ in 0..60 {
				g.tick(input);
			}
			assert_eq!(g.status, Status::Playing);
			assert!(g.player.sinking > 0.4);
			for _ in 0..60 {
				g.tick(Controls::default());
			}
			if lives == 1 {
				assert_eq!(g.player.pos, g.level.spawn);
				assert_eq!(g.player.liquid, None);
				assert_eq!(g.extra_lives, 0);
			} else {
				assert_eq!(g.status, Status::Dead);
			}
		}
	}
}
