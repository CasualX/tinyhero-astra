use super::*;

pub const STOMP_CUE: usize = Cue::Stomp as usize;

pub struct Stomp {
	pub pos: Vec2f,
	pub age: f32,
	strength: f32,
}

impl Stomp {
	pub const DURATION: f32 = 0.38;
}

impl Game {
	pub(super) fn land_stomp(&mut self, pos: Vec2f) {
		// Sample distance at contact so running away doesn't change a playing sound.
		let t = (1. - pos.distance(self.player.pos) / 10.).max(0.);
		let strength = t * t * (3. - 2. * t);
		self.stomps.push(Stomp { pos, age: 0., strength });
		self.cues.nearby(Cue::Stomp, strength);
	}

	pub fn stomp_kick(&self) -> f32 {
		// Keep the strongest impulse, even when a whole group lands together.
		self.stomps
			.iter()
			.map(|s| {
				let fade = (1. - s.age / 0.22).max(0.);
				0.056 * s.strength * fade * fade * (s.age * 74.).cos()
			})
			.max_by(|a, b| a.abs().total_cmp(&b.abs()))
			.unwrap_or(0.)
	}
}
