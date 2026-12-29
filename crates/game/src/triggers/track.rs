//! Race cars traverse the two lanes encoded in the Games Gallery tiles.
//! A track tile is a pair of possible exits. At joins we choose the exit
//! closest to the incoming heading, interpolating between lane centers.
use super::*;

const TRACK: u16 = 1 << 15;

pub struct RaceCar {
	pub forward: Vec2f,
	pub distance: f32,
	pub steering: f32,
	cell: Vec2f,
	heading: u8,
	progress: f32,
	from: Vec2f,
	to: Vec2f,
	passing: bool,
}

fn exits(piece: i16) -> [u8; 2] {
	match piece {
		0 | 32 => [2, 6],
		1 | 3 | 33 => [3, 6],
		2 => [2, 7],
		4 | 34 => [3, 7],
		5 | 35 => [4, 7],
		6..=10 | 36..=38 => [4, 0],
		11 | 39 => [5, 0],
		12 => [5, 1],
		13 | 40 => [6, 1],
		14..=18 | 41..=43 => [6, 2],
		19 | 44 => [7, 2],
		20 | 45 => [7, 3],
		21 | 46 => [0, 3],
		22..=26 | 47 => [0, 4],
		27 | 48 => [1, 4],
		28 | 49 | 50 => [1, 5],
		29 | 31 | 51 => [2, 5],
		30 => [1, 6],
		52 => [1, 3],
		53 => [5, 7],
		54 => [1, 7],
		_ => [7, 1],
	}
}

fn center(piece: i16) -> Vec2f {
	let (x, y) = match piece {
		0 | 1 | 14..=18 | 31..=33 | 41..=43 | 51 => (0.5, 0.8),
		2 | 30 => (0.5, 0.15),
		6..=10 | 36..=38 | 46..=48 | 52 => (0.92, 0.5),
		23..=25 | 53 => (0.08, 0.5),
		54 | 55 => (0.5, 0.03),
		_ => (0.5, 0.5),
	};
	Vec2f(x, y)
}

impl RaceCar {
	pub(super) fn new(item: MapObject, terrain: &Terrain) -> Self {
		let cell = Vec2f(item.pos.x.floor(), item.pos.y.floor());
		let forward = direction(exits(terrain.attr(cell).parm)[0]).norm();
		Self {
			cell,
			forward,
			heading: 8,
			progress: 1.,
			from: item.pos,
			to: item.pos,
			distance: 0.,
			steering: 0.,
			passing: false,
		}
	}

	pub(super) fn advance(&mut self, terrain: &Terrain, item: &mut MapObject) {
		let speed = match item.params[0] {
			0 => 12.,
			n => 2. * (n as f32 + 1.),
		};
		self.progress += speed * DT;
		if self.progress >= 1. {
			self.progress -= 1.;
			self.next_segment(terrain);
		}
		let next = self.from.lerp(self.to, self.progress);
		let (dir, length) = (next - item.pos).norm_len();
		self.distance += length;
		// Follow the lane's actual tangent, including the fractional offsets
		// through a bend. Smooth the steering without changing contact timing.
		let bend = self.forward.x * dir.y - self.forward.y * dir.x;
		self.steering += (bend.clamp(-0.45, 0.45) - self.steering) * (DT * 22.);
		self.forward = self.forward.lerp(dir, DT * 26.).norm();
		item.pos = next;
	}

	// The sound crests 0.2 s after it starts. Only play once per approach,
	// rearming outside earshot even when a turn brings the nose back around.
	fn pass_gain(&mut self, offset: Vec2f, velocity: Vec2f) -> f32 {
		if offset.len_sqr() > 5. * 5. {
			self.passing = false;
			return 0.;
		}
		let closing = offset.dot(velocity);
		if self.passing || closing <= 0. || closing > velocity.len_sqr() * 0.2 {
			return 0.;
		}
		let nearest = offset - velocity * (closing / velocity.len_sqr());
		let gain = (1. - nearest.len_sqr() / 9.).max(0.);
		if gain > 0. {
			self.passing = true;
		}
		gain
	}

	fn next_segment(&mut self, terrain: &Terrain) {
		let piece = terrain.attr(self.cell).parm;
		let [a, b] = exits(piece);
		let turn = |d: u8| {
			let n = d.abs_diff(self.heading);
			n.min(8 - n)
		};
		let heading = if self.heading == 8 || turn(a) <= turn(b) { a } else { b };
		let next = self.cell + direction(heading);
		let tile = terrain.attr(next);
		self.from = self.to;
		if tile.bits & TRACK == 0 {
			return;
		}
		self.to = next + center(tile.parm);
		self.cell = next;
		self.heading = heading;
	}
}

impl Triggers {
	pub fn race_cars(&self) -> impl Iterator<Item = (Vec2f, &RaceCar)> {
		self.items.iter().zip(&self.cars).map(|(item, car)| (item.pos, car))
	}

	pub(super) fn advance_cars(&mut self, terrain: &Terrain, player: Vec2f, cues: &mut Cues) -> bool {
		let mut hurt = false;
		for (car, item) in self.cars.iter_mut().zip(&mut self.items) {
			let old = item.pos;
			car.advance(terrain, item);
			let offset = player - item.pos;
			hurt |= offset.len_sqr() < (PLAYER_RADIUS + 0.25).powi(2);
			let gain = car.pass_gain(offset, (item.pos - old) / DT);
			cues.nearby(Cue::PassBy, gain);
		}
		hurt
	}
}

#[test]
fn cars_only_sound_on_near_approaches_and_rearm_out_of_range() {
	let mut game = test_game(4, 0);
	let car = &mut game.triggers.cars[0];
	let velocity = Vec2f::X * 12.;
	assert_eq!(car.pass_gain(Vec2f(-2., 0.), velocity), 0.);
	assert_eq!(car.pass_gain(Vec2f(2., 3.2), velocity), 0.);
	let side = car.pass_gain(Vec2f(2., 2.5), velocity);
	assert!((0.2..0.4).contains(&side));
	assert_eq!(car.pass_gain(Vec2f(1., 0.), velocity), 0.);
	assert_eq!(car.pass_gain(Vec2f(-6., 0.), velocity), 0.);
	assert_eq!(car.pass_gain(Vec2f(2., 0.), velocity), 1.);
}
