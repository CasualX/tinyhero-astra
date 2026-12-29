//! Distance-based footsteps in soft terrain.
use super::*;

pub struct Slosh {
	pub pos: Vec2f,
	pub forward: Vec2f,
	pub age: f32,
}

impl Slosh {
	pub const LIFETIME: f32 = 0.56;
}

// Carry the unused part of each stride across ticks. Use displacement after
// collision so pushing against a wall doesn't pile up footprints.
#[derive(Clone, Default)]
pub(super) struct Stride {
	remaining: f32,
	left: bool,
}

impl Stride {
	pub(super) fn step(&mut self, shape: Imprint, pos: Vec2f, delta: Vec2f) -> Option<SandPrint> {
		let (spacing, width) = match shape {
			Imprint::Boot => (0.53, 0.135),
			Imprint::Robot => (Robot::STEP, Robot::STANCE),
			Imprint::Paw => (0.36, 0.11),
			Imprint::Point => (0.15, 0.),
			Imprint::Roller => (0.21, 0.),
			Imprint::Coil => unreachable!("each coil lands at the midpoint of its stride"),
		};
		let (pos, forward) = self.advance(pos, delta, spacing, width)?;
		Some(SandPrint { pos, forward, shape, age: 0. })
	}

	pub(super) fn wade(&mut self, terrain: &Terrain, pos: Vec2f, delta: Vec2f, sloshes: &mut Vec<Slosh>) {
		if terrain.bits(pos) & TileAttr::FRICTION == 0 {
			self.remaining = 0.;
		} else if let Some((pos, forward)) = self.advance(pos, delta, 0.52, 0.08) {
			sloshes.push(Slosh { pos, forward, age: 0. });
		}
	}

	fn advance(&mut self, pos: Vec2f, delta: Vec2f, spacing: f32, width: f32) -> Option<(Vec2f, Vec2f)> {
		let (forward, distance) = delta.norm_len();
		if distance == 0. {
			return None;
		}
		self.remaining -= distance;
		if self.remaining > 0. {
			return None;
		}
		let side = if self.left { -width } else { width };
		let pos = pos + forward * self.remaining + Vec2f(-forward.y, forward.x) * side;
		self.remaining += spacing;
		self.left = !self.left;
		Some((pos, forward))
	}
}

impl Game {
	pub(super) fn player_tracks(&mut self, from: Vec2f) {
		let p = &mut self.player;
		if self.triggers.ship > 0. || self.triggers.teleported || !p.moving {
			return;
		}
		if self.level.world == 1 && p.liquid.is_none() && !self.triggers.riding(p.pos) {
			p.stride.wade(&self.level.terrain, p.pos, p.pos - from, &mut self.sloshes);
		} else if self.level.world == 4
			&& let Some(print) = p.stride.step(Imprint::Boot, p.pos, p.pos - from)
		{
			print.press(&self.level.terrain, &mut self.sand_prints);
		}
	}
}

#[test]
fn wading_follows_travel_and_settles_when_still() {
	let mut g = test_game(1, 2);
	g.enemies.clear();
	g.pickups.clear();
	g.player.pos = Vec2f(134.5, 68.5);
	let walk = Controls { movement: Vec2f::X, ..Controls::default() };
	for _ in 0..50 {
		g.tick(walk);
	}
	assert!(g.sloshes.len() >= 2);
	for s in &g.sloshes {
		assert_eq!(s.forward, Vec2f::X);
		assert!(s.pos.x <= g.player.pos.x);
		assert_ne!(g.level.terrain.bits(s.pos) & TileAttr::FRICTION, 0);
	}
	assert!(g.player.liquid.is_none());
	assert!(g.sand_prints.is_empty());
	for _ in 0..2 * TICKS_PER_SECOND {
		g.tick(Controls::default());
	}
	assert!(g.sloshes.is_empty());
	let mut stride = Stride::default();
	stride.wade(&g.level.terrain, g.player.pos, Vec2f::ZERO, &mut g.sloshes);
	assert!(g.sloshes.is_empty());
}
