//! Count the area rewards after liftoff. Only the difference between
//! successive counts is credited, including when the player skips ahead.
use super::*;

#[derive(Default)]
pub struct Bonus {
	pub bunnies: u16,
	pub jawbreakers: u16,
	pub heart: bool,
	ticks: u16,
}

impl Bonus {
	pub const BUNNY_POINTS: u32 = 600;
	pub const CANDY_POINTS: u32 = 25;
	pub const MAX_CANDY: u16 = 300;
	// The original checks index 200 after drawing that candy.
	pub const HEART_AT: u16 = 201;
	pub const MAX_HEARTS: u16 = 8;

	pub fn bunny_points(&self) -> u32 {
		u32::from(self.bunnies) * Self::BUNNY_POINTS
	}

	pub fn candy_points(&self) -> u32 {
		u32::from(self.jawbreakers) * Self::CANDY_POINTS
	}

	fn points(&self) -> u32 {
		self.bunny_points() + self.candy_points()
	}
}

impl Game {
	pub fn finish_bonus(&mut self) {
		if self.status == Status::Tally {
			self.count_bonus(true);
		}
	}

	pub(super) fn count_bonus(&mut self, skip: bool) {
		const BUNNY_STEP: u16 = TICKS_PER_SECOND / 5;
		let bunnies = self.rescued as u16;
		let candy = self.jawbreakers + self.bonus.jawbreakers;
		let can_grow = self.max_hp() < Bonus::MAX_HEARTS * HP_UNIT;
		let b = &mut self.bonus;
		let before = b.points();
		b.ticks += 1;
		if skip {
			b.bunnies = bunnies;
			b.jawbreakers = candy;
		} else if b.bunnies < bunnies {
			if b.ticks.is_multiple_of(BUNNY_STEP) {
				b.bunnies += 1;
				self.cues.emit(Cue::Win);
			}
		} else {
			// Give each bunny a beat, then run even a full bag in 2.5 seconds.
			let elapsed = b.ticks.saturating_sub((bunnies + 1) * BUNNY_STEP);
			let duration = (candy * 8).clamp(1, 5 * TICKS_PER_SECOND / 2);
			b.jawbreakers = (u32::from(elapsed) * u32::from(candy) / u32::from(duration)) as u16;
			// Space chimes evenly, ending on the last candy regardless of bag size.
			if b.jawbreakers > 0 && (duration - elapsed).is_multiple_of(TICKS_PER_SECOND / 10) {
				self.cues.emit(Cue::Coin);
			}
		}
		self.jawbreakers = candy - b.jawbreakers;
		self.score = self.score.saturating_add(b.points() - before);
		if b.jawbreakers >= Bonus::HEART_AT && !b.heart && can_grow {
			self.extra_hearts += 1;
			b.heart = true;
			self.cues.emit(Cue::Heart);
		}
		if b.bunnies == bunnies && b.jawbreakers == candy {
			self.status = Status::Won;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn tally_counts_at_most_300_and_gives_one_heart_on_the_201st() {
		let mut g = test_game(0, 0);
		g.drop_jawbreakers(g.player.pos, 200);
		g.drop_jawbreakers(g.player.pos, 120);
		g.collect();
		assert_eq!((g.jawbreakers, g.score), (300, 0));
		g.status = Status::Tally;
		g.rescued = g.total;
		g.score = 100;
		let mut chimes = 0;
		for _ in 0..5 * TICKS_PER_SECOND {
			g.tick(Controls::default());
			let b = &g.bonus;
			assert_eq!(g.jawbreakers + b.jawbreakers, 300);
			assert_eq!(g.score, 100 + 600 * u32::from(b.bunnies) + 25 * u32::from(b.jawbreakers));
			assert_eq!(g.extra_hearts, u16::from(b.jawbreakers >= 201));
			if g.take_cues() & (1 << Cue::Heart as u32) != 0 {
				chimes += 1;
			}
		}
		assert_eq!(chimes, 1);
		assert_eq!(g.status, Status::Won);
		assert_eq!((g.jawbreakers, g.score), (0, 10600));
		assert_eq!(g.player.hp, 4 * HP_UNIT);
		g.pickups = vec![Pickup::placed(g.player.pos, PickupKind::Food(0))];
		g.collect();
		assert_eq!(g.player.hp, 5 * HP_UNIT);
		g.extra_lives = 1;
		g.player.hp = 0;
		g.finish_death();
		assert_eq!(g.player.hp, 5 * HP_UNIT);
	}

	#[test]
	fn skipping_mid_count_respects_both_heart_limits_and_keeps_the_same_score() {
		for (candy, extra, earned) in [(200, 0, false), (201, 3, true), (300, 4, false)] {
			let mut g = test_game(0, 0);
			g.status = Status::Tally;
			g.rescued = g.total;
			g.extra_hearts = extra;
			g.jawbreakers = candy;
			for _ in 0..2 * TICKS_PER_SECOND {
				g.tick(Controls::default());
			}
			assert!(g.jawbreakers > 0 && g.jawbreakers < candy);
			g.finish_bonus();
			g.finish_bonus();
			assert_eq!(g.status, Status::Won);
			assert_eq!(g.bonus.heart, earned);
			assert_eq!(g.extra_hearts, extra + u16::from(earned));
			assert_eq!(g.jawbreakers, 0);
			assert_eq!(g.score, 3000 + 25 * u32::from(candy));
		}
	}
}
