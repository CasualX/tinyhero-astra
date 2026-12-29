//! Rolling enemy balls keep their arcade speed, including after a glancing hit.
use super::*;
use cvmath::{Angle, Quatf, Vec3f};

impl EnemyPose {
	pub(super) fn ball(p: Vec2f) -> Self {
		// Different initial print angles without advancing the simulation RNG.
		let tilt = Quatf::from_axis_angle(Vec3f::X, Angle::new(-0.45 + 0.52 * (p.x * 4.3).sin()));
		let yaw = Quatf::from_axis_angle(Vec3f::Y, Angle::new(0.82 * (p.y * 7.9).cos()));
		EnemyPose::EightBall { rotation: yaw * tilt, rebound: 0. }
	}
}

impl Enemy {
	fn bounce(&mut self, normal: Vec2f) {
		let approach = self.velocity.dot(normal);
		if approach >= 0. {
			return;
		}
		self.velocity -= normal * (2. * approach);
		if let EnemyPose::EightBall { rebound, .. } = &mut self.pose {
			*rebound = 1.;
		}
	}

	pub(super) fn billiards(&mut self, level: &Level, triggers: &Triggers, player: Vec2f) {
		if self.velocity == Vec2f::ZERO {
			let d = player - self.pos;
			self.velocity = Vec2f(d.x.signum(), d.y.signum()) * 3.;
		}
		if let EnemyPose::EightBall { rebound, .. } = &mut self.pose {
			*rebound = (*rebound - DT / 0.125).max(0.);
			self.z = 0.045 * 4. * *rebound * (1. - *rebound);
		}
		self.roll(level, triggers, self.velocity * DT);
	}

	fn roll(&mut self, level: &Level, triggers: &Triggers, step: Vec2f) {
		let goal = self.pos + step;
		let mut next = self.travel(level, triggers, step);
		let table = level.terrain.scenery.tables.iter().find(|table| table.clearance(self.pos) >= 0.);
		// The player can enter the mouths. The ball stays on the cloth.
		if let Some(table) = table {
			let r = Vec2f::dup(self.radius);
			next = next.max(table.lo + r).min(table.hi - r);
		}
		if next.x != goal.x {
			self.bounce(Vec2f::X * (next.x - goal.x).signum());
		}
		if next.y != goal.y {
			self.bounce(Vec2f::Y * (next.y - goal.y).signum());
		}
		if let Some(table) = table {
			// Cross-section of the sphere at the low leather rim.
			let h = PoolTable::LIP_HEIGHT;
			let reach = PoolTable::LIP_RADIUS + (h * (2. * self.radius - h)).sqrt();
			if table.clearance(next) < reach {
				for pocket in table.pockets() {
					let d = next - pocket;
					if d.len_sqr() < reach * reach {
						let n = d.norm();
						next = pocket + n * reach;
						self.bounce(n);
					}
				}
			}
		}

		// Accumulate the actual travel around the horizontal axle. A change
		// of heading never resets the printing or rotates the highlights.
		let delta = next - self.pos;
		if let EnemyPose::EightBall { rotation, .. } = &mut self.pose
			&& delta != Vec2f::ZERO
		{
			let axis = Vec3f(-delta.y, delta.x, 0.).norm();
			let turn = Quatf::from_axis_angle(axis, Angle::new(delta.len() / self.radius));
			*rotation = (turn * *rotation).norm();
		}
		self.pos = next;
	}
}

impl Game {
	// Resolve each pair once, including resting balls beyond the active
	// enemy limit. Use the same cushion checks when separating a pair.
	pub(super) fn separate_balls(&mut self) {
		for i in 1..self.enemies.len() {
			let (before, tail) = self.enemies.split_at_mut(i);
			let a = &mut tail[0];
			if a.kind != EIGHT_BALL {
				continue;
			}
			for b in before.iter_mut().filter(|b| b.kind == EIGHT_BALL) {
				let delta = a.pos - b.pos;
				let diameter = a.radius + b.radius;
				if delta.len_sqr() >= diameter * diameter {
					continue;
				}
				let normal = delta.norm();
				let separation = diameter - delta.len();
				let start = a.pos;
				a.roll(&self.level, &self.triggers, normal * (separation * 0.5));
				let remaining = separation - (a.pos - start).dot(normal);
				b.roll(&self.level, &self.triggers, -normal * remaining);
				a.bounce(normal);
				b.bounce(-normal);
			}
		}
	}
}

#[test]
fn balls_stay_on_the_cloth_and_out_of_pockets() {
	let mut count = 0;
	for area in 0..AREAS_PER_WORLD {
		let mut g = test_game(4, area);
		g.enemies.retain(|e| e.kind == EIGHT_BALL);
		count += g.enemies.len();
		// Stress the full layout, including the normally inactive bank in 5-2.
		for tick in 0..1800 {
			for e in &mut g.enemies {
				let bed = g.level.terrain.scenery.tables.iter().find(|t| t.clearance(e.pos) >= 0.).unwrap();
				e.billiards(&g.level, &g.triggers, (bed.lo + bed.hi) * 0.5);
			}
			g.separate_balls();
			for (i, e) in g.enemies.iter().enumerate() {
				let bed = g.level.terrain.scenery.tables.iter().find(|t| t.clearance(e.pos) >= 0.).unwrap();
				assert!(bed.clearance(e.pos) > e.radius - 0.001, "area {area}, {:?}", e.pos);
				assert!(bed.pockets().iter().all(|p| e.pos.distance(*p) >= 1.26));
				assert!((e.velocity.len_sqr() - 18.).abs() < 0.01);
				for b in &g.enemies[..i] {
					assert!(e.pos.distance(b.pos) > 0.88, "area {area}, tick {tick}, {:?} {:?}", e.pos, b.pos);
				}
			}
		}
	}
	assert_eq!(count, 52);
}

#[test]
fn straight_bank_rolls_back_without_resetting_the_number() {
	let mut g = test_game(4, 0);
	let t = g.level.terrain.scenery.tables[0];
	g.enemies.truncate(1);
	let e = &mut g.enemies[0];
	*e = Enemy::from_object(&MapObject { kind: EIGHT_BALL, pos: t.lo + Vec2f(2., 5.), params: [0; 4] }).unwrap();
	e.velocity = -Vec2f::X * 3.;
	let start = e.pos;
	let EnemyPose::EightBall { rotation: initial, .. } = e.pose else { unreachable!() };
	for _ in 0..61 {
		e.billiards(&g.level, &g.triggers, start);
	}
	assert!((t.clearance(e.pos) - e.radius).abs() < 0.0001);
	assert!(e.velocity.x > 0.);
	let EnemyPose::EightBall { rotation: bank, .. } = e.pose else { unreachable!() };
	assert!((bank * Vec3f::Z).distance(initial * Vec3f::Z) > 1.);
	for _ in 0..61 {
		e.billiards(&g.level, &g.triggers, start);
	}
	let EnemyPose::EightBall { rotation, .. } = e.pose else { unreachable!() };
	assert!((rotation * Vec3f::Z).distance(initial * Vec3f::Z) < 0.02);
	g.active = true;
	g.freeze = 0.25;
	let state = (e.pos, e.pose);
	g.tick(Controls::default());
	assert_eq!((g.enemies[0].pos, g.enemies[0].pose), state);
}
