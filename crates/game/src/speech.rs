//! One balloon and one voice at a time. The order matches the supplied
//! message frames and the last nine slots of both sound banks.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Speech {
	SaveYou,
	Rodent,
	TakeThat,
	EatDust,
	Food,
	FreeDude,
	Ouch,
	NiceGuy,
	FireInTheHole,
}

pub const VOICE_START: usize = PASS_BY_CUE + 1;

pub(super) struct Dialogue {
	line: Option<Speech>,
	ticks: u16,
	bunny: Speech,
	phase: u16,
	// Chatter must not change enemy decisions or loot rolls.
	random: urandom::Random<urandom::rng::Xoshiro256Rng>,
}

impl Dialogue {
	pub(super) fn clear(&mut self) {
		self.line = None;
		self.ticks = 0;
	}

	pub(super) fn new(seed: u64) -> Self {
		Self { line: None, ticks: 0, bunny: Speech::SaveYou, phase: 0, random: urandom::seeded(seed) }
	}
}

impl Game {
	pub fn speech(&self) -> Option<Speech> {
		self.dialogue.line
	}

	pub(super) fn say(&mut self, line: Speech) {
		use Speech::*;
		let d = &mut self.dialogue;
		// Pickup callouts can interrupt incidental chatter. Give the
		// earthquake warning priority over kills, even on the same tick.
		if let Some(current) = d.line
			&& (current == FireInTheHole || !matches!(line, FireInTheHole | Food | FreeDude))
		{
			return;
		}
		d.line = Some(line);
		d.ticks = match line {
			Food => TICKS_PER_SECOND,
			Ouch => 4 * TICKS_PER_SECOND / 3,
			_ => 2 * TICKS_PER_SECOND,
		};
		self.cues.mask &= (1 << VOICE_START) - 1;
		self.cues.mask |= 1 << (VOICE_START + line as usize);
	}

	pub(super) fn weapon_line(&mut self) {
		if self.dialogue.random.chance(1. / 8.) {
			self.say(Speech::NiceGuy);
		}
	}

	pub(super) fn knockout_line(&mut self) {
		if self.speech().is_none() && self.dialogue.random.chance(0.25) {
			let line = if self.dialogue.random.chance(0.5) { Speech::TakeThat } else { Speech::EatDust };
			self.say(line);
		}
	}

	pub(super) fn update_speech(&mut self) {
		let d = &mut self.dialogue;
		d.ticks = d.ticks.saturating_sub(1);
		if d.ticks == 0 {
			d.line = None;
		}
		// Check each nearby bunny once per original 32 Hz frame.
		d.phase += 32;
		if d.phase < TICKS_PER_SECOND {
			return;
		}
		d.phase -= TICKS_PER_SECOND;
		if d.line.is_some() {
			return;
		}
		for pickup in &self.pickups {
			if pickup.kind != PickupKind::Bunny {
				continue;
			}
			let delta = pickup.pos - self.player.pos;
			if delta.x.abs() < 300. / 32. && delta.y.abs() < 250. / 32. && d.random.chance(1. / 128.) {
				let line = d.bunny;
				d.bunny = if line == Speech::SaveYou { Speech::Rodent } else { Speech::SaveYou };
				self.say(line);
				break;
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn food_requires_healing_and_supersedes_a_hurt_line() {
		let mut g = test_game(0, 0);
		g.pickups = vec![Pickup::placed(g.player.pos, PickupKind::Food(0))];
		g.collect();
		assert_eq!(g.speech(), None);
		g.hurt();
		assert_eq!(g.speech(), Some(Speech::Ouch));
		assert_eq!(g.cues.mask & (1 << Cue::ArmorBlock as usize), 0);
		g.collect();
		assert_eq!(g.player.hp, g.difficulty.max_hp());
		assert_eq!(g.speech(), Some(Speech::Food));
		assert_eq!(g.take_cues() >> VOICE_START, 1 << Speech::Food as usize);
		for _ in 0..119 {
			g.update_speech();
		}
		assert_eq!(g.speech(), Some(Speech::Food));
		g.update_speech();
		assert_eq!(g.speech(), None);
	}

	#[test]
	fn bunny_calls_alternate_and_never_talk_over_the_warning() {
		let mut g = test_game(0, 0);
		g.pickups = vec![Pickup::placed(g.player.pos + Vec2f::X * 3., PickupKind::Bunny)];
		g.start_quake();
		g.say(Speech::TakeThat);
		for _ in 0..239 {
			g.update_speech();
			assert_eq!(g.speech(), Some(Speech::FireInTheHole));
		}
		g.update_speech();
		for line in [Speech::SaveYou, Speech::Rodent] {
			for _ in 0..6000 {
				if g.speech() == Some(line) {
					break;
				}
				g.update_speech();
			}
			assert_eq!(g.speech(), Some(line));
		}
	}
}
