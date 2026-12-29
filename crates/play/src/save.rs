//! Only the state carried between areas belongs in a save. Always rebuild
//! the map and its inhabitants from the campaign data, just like a retry.
use super::*;
use thcore::{Bonus, HP_UNIT};

pub enum SaveChange {
	Write(String),
	Clear,
}

pub struct Checkpoint {
	pub(super) world: usize,
	pub(super) area: usize,
	pub(super) difficulty: Difficulty,
	score: u32,
	arsenal: Arsenal,
	lives: u8,
	hp: u16,
	extra_hearts: u16,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Record {
	version: u8,
	world: usize,
	area: usize,
	difficulty: Difficulty,
	score: u32,
	weapons: Vec<(u8, u16)>,
	equipped: u8,
	lives: u8,
	hp: u16,
	extra_hearts: u16,
}

impl Checkpoint {
	pub(super) fn next(game: &Game, world: usize, area: usize) -> Self {
		Self {
			world,
			area,
			difficulty: game.difficulty(),
			score: game.score,
			arsenal: game.arsenal.clone(),
			lives: game.extra_lives,
			hp: game.player.hp,
			extra_hearts: game.extra_hearts,
		}
	}

	pub(super) fn restore(&self, game: &mut Game) {
		game.score = self.score;
		game.arsenal = self.arsenal.clone();
		game.extra_lives = self.lives;
		game.extra_hearts = self.extra_hearts;
		game.player.hp = self.hp;
	}

	pub(super) fn encode(&self) -> String {
		serde_json::to_string(&Record {
			version: 1,
			world: self.world,
			area: self.area,
			difficulty: self.difficulty,
			score: self.score,
			weapons: self.arsenal.inventory().collect(),
			equipped: self.arsenal.current().id(),
			lives: self.lives,
			hp: self.hp,
			extra_hearts: self.extra_hearts,
		})
		.expect("checkpoint contains only numbers and difficulty")
	}

	pub fn decode(bytes: &[u8]) -> Option<Self> {
		let r: Record = serde_json::from_slice(bytes).ok()?;
		let base = r.difficulty.max_hp();
		if r.version != 1
			|| r.world >= r.difficulty.world_count()
			|| r.area >= AREAS_PER_WORLD
			|| r.extra_hearts > Bonus::MAX_HEARTS - base / HP_UNIT
			|| !(1..=base + r.extra_hearts * HP_UNIT).contains(&r.hp)
		{
			return None;
		}
		Some(Self {
			world: r.world,
			area: r.area,
			difficulty: r.difficulty,
			score: r.score,
			arsenal: Arsenal::from_inventory(r.difficulty, &r.weapons, r.equipped)?,
			lives: r.lives,
			hp: r.hp,
			extra_hearts: r.extra_hearts,
		})
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use thcore::Weapon;

	const MAPS: &[u8] = include_bytes!("../../../assets/mike/maps.bin");
	const SIZE: Vec2i = Vec2i(1280, 720);

	#[test]
	fn resume_and_retry_restore_the_post_bonus_checkpoint() {
		let mut session = Session::new(MAPS, 0, 2, Difficulty::Hard);
		assert!(session.take_save_change().is_none());
		session.intro = None;
		let game = &mut session.game;
		game.arsenal.give(Weapon::Rock);
		game.arsenal.give(Weapon::Cake);
		game.arsenal.cycle(-1);
		game.tick(Controls { fire: true, ..Default::default() });
		assert_eq!(game.arsenal.ammo(), Some(19));
		game.player.hp = 8;
		game.extra_lives = 2;
		game.score = 100;
		game.jawbreakers = 201;
		game.rescued = 6;
		game.status = Status::Tally;
		let fire = Input { fire: true, ..Default::default() };
		session.advance(DT, SIZE, fire);
		assert!(session.take_save_change().is_none());
		session.advance(DT, SIZE, Input::default());
		session.advance(DT, SIZE, fire);
		let Some(SaveChange::Write(data)) = session.take_save_change() else { panic!("no autosave") };
		assert!(session.take_save_change().is_none());

		let mut resumed = Session::resume(MAPS, Checkpoint::decode(data.as_bytes()).unwrap());
		assert_eq!(resumed.intro.unwrap().scene, Scene::Map);
		for _ in 0..2 {
			let game = &mut resumed.game;
			assert_eq!((game.level.world, game.level.area), (1, 0));
			assert_eq!(game.difficulty(), Difficulty::Hard);
			assert_eq!(game.score, 8725);
			assert_eq!((game.player.hp, game.extra_hearts, game.extra_lives), (8, 1, 2));
			assert_eq!((game.rescued, game.jawbreakers), (0, 0));
			assert_eq!(game.arsenal.preview(-1), (Weapon::SuctionCup, None));
			assert_eq!(game.arsenal.preview(0), (Weapon::Rock, Some(19)));
			assert_eq!(game.arsenal.preview(1), (Weapon::Cake, Some(20)));
			game.arsenal.give(Weapon::Rock);
			game.arsenal.give(Weapon::Rock);
			assert_eq!(game.arsenal.ammo(), Some(40));
			game.score = 0;
			game.player.hp = 0;
			resumed.reload(false);
			assert!(resumed.take_save_change().is_none());
		}
	}

	#[test]
	fn invalid_saves_are_rejected_before_starting_a_game() {
		let game = Game::with_difficulty(MAPS, 0, 0, Difficulty::Easy);
		let data = Checkpoint::next(&game, 0, 1).encode();
		assert!(Checkpoint::decode(b"{").is_none());
		assert!(Checkpoint::decode(data.as_bytes()).is_some());
		for (field, invalid) in [
			("version", "2"),
			("world", "3"),
			("area", "3"),
			("difficulty", "null"),
			("hp", "0"),
			("hp", "21"),
			("extra_hearts", "65535"),
			("equipped", "1"),
			("weapons", "[[0,1]]"),
			("weapons", "[[99,1]]"),
			("weapons", "[[7,0]]"),
			("weapons", "[[7,101]]"),
			("weapons", "[[7,1],[7,2]]"),
		] {
			let mut value: serde_json::Value = serde_json::from_str(&data).unwrap();
			value[field] = serde_json::from_str(invalid).unwrap();
			assert!(Checkpoint::decode(value.to_string().as_bytes()).is_none(), "{field} = {invalid}");
		}
	}

	#[test]
	fn erase_needs_a_second_press_and_can_be_cancelled() {
		let mut game = Game::new(MAPS, 0, 0);
		game.score = 5000;
		let mut session = Session::resume(MAPS, Checkpoint::next(&game, 0, 1));
		session.intro.as_mut().unwrap().prompt = Prompt::Continue;
		let idle = Input::default();
		let restart = Input { restart: true, ..idle };
		session.advance(DT, SIZE, restart);
		session.advance(DT, SIZE, restart);
		session.advance(DT, SIZE, Input { pause: true, ..idle });
		assert_eq!(session.game.score, 5000);
		assert!(session.take_save_change().is_none());
		session.advance(DT, SIZE, restart);
		session.advance(DT, SIZE, idle);
		session.advance(DT, SIZE, restart);
		assert_eq!((session.game.level.world, session.game.level.area), (0, 0));
		assert_eq!(session.game.score, 0);
		assert!(matches!(session.take_save_change(), Some(SaveChange::Clear)));
		assert!(session.take_save_change().is_none());
	}
}
