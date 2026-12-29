//! Area rewards over the frozen playfield.
use super::*;
use thcore::Bonus;

const BLUE: u32 = 0x62ccff;
const WIDTH: i32 = 280;
const HEIGHT: i32 = 186;

pub(super) fn draw(ui: &mut Ui, game: &Game) {
	let bonus = &game.bonus;
	let counting = game.status == Status::Tally;
	let cx = ui.size.x / 2;
	let x = cx - WIDTH / 2;
	let y = (ui.size.y - HEIGHT) / 2;
	ui.rect(0, 0, ui.size.x + 1, ui.size.y + 1, 0x88100928);
	plaque(ui, x, y, WIDTH, HEIGHT);
	bevel(ui, x + 5, y + 5, WIDTH - 10, HEIGHT - 10, 0x463065);
	bevel(ui, x + 6, y + 6, WIDTH - 12, HEIGHT - 12, 0x231837);

	let world = game.level.world;
	let heading = format!("{}-{}  {}", world + 1, game.level.area + 1, crate::themes::THEMES[world].name);
	label(ui, cx, y + 12, &heading, 1, LILAC);
	let title = if game.final_area() { "YOU WIN!" } else { "BONUS" };
	label(ui, cx, y + 28, title, 3, 0x9d393c);
	label(ui, cx, y + 25, title, 3, GOLD);
	for side in [-1, 1] {
		let distance = title.len() as i32 * 9 + 12;
		icon(ui, cx + side * distance - 4, y + 31, STAR, false);
		let frame = if counting { bonus.bunnies as usize % 4 } else { 3 };
		ui.sprite(cx + side * 107, y + 30, Sprite::Bunny.rect(world, 0, frame, false));
	}

	bevel(ui, x + 11, y + 55, WIDTH - 22, 47, PLUM);
	ui.rect(x + 18, y + 78, WIDTH - 36, 1, 0x53416a);
	icon(ui, x + 20, y + 60, BUNNY, false);
	ui.sprite(x + 26, y + 90, Sprite::Coin.rect(world, 0, bonus.jawbreakers as usize, false));
	for (row, name, count, value, points, color) in [
		(63, "BUNNIES", bonus.bunnies, Bonus::BUNNY_POINTS, bonus.bunny_points(), MINT),
		(87, "JAWBREAKERS", bonus.jawbreakers, Bonus::CANDY_POINTS, bonus.candy_points(), BLUE),
	] {
		label(ui, x + 40 + name.len() as i32 * 3, y + row, name, 1, CREAM);
		label(ui, x + 146, y + row, &format!("{count:>3} X {value:<3}"), 1, LILAC);
		label(ui, x + 225, y + row - 4, &format!("+{points:04}"), 2, color);
	}

	let hearts = game.max_hp() / HP_UNIT;
	for i in 0..hearts {
		icon(ui, x + 19 + 13 * i as i32, y + 111, HEART, i * HP_UNIT >= game.player.hp);
	}
	if bonus.heart {
		label(ui, x + 197, y + 112, "+1 MAX HEART!", 1, PINK);
	} else if hearts == Bonus::MAX_HEARTS {
		label(ui, x + 197, y + 112, "MAX HEARTS", 1, PINK);
	} else {
		let goal = format!("{} / {} FOR +1 HEART", bonus.jawbreakers, Bonus::HEART_AT);
		label(ui, x + 197, y + 108, &goal, 1, CREAM);
		bevel(ui, x + 134, y + 118, 126, 6, INK);
		let fill = 124 * i32::from(bonus.jawbreakers) / i32::from(Bonus::HEART_AT);
		ui.rect(x + 135, y + 119, fill, 4, 0x3181e3);
		ui.rect(x + 135, y + 119, fill, 2, BLUE);
	}

	ui.rect(x + 18, y + 130, WIDTH - 36, 1, 0x53416a);
	label(ui, x + 85, y + 141, "SCORE", 2, CREAM);
	label(ui, x + 182, y + 139, &format!("{:06}", game.score), 3, GOLD);
	let prompt_text = if counting {
		"FIRE TO SKIP"
	} else if game.final_area() {
		"FIRE TO PLAY AGAIN"
	} else {
		"FIRE TO ADVANCE"
	};
	prompt(ui, cx, y + 164, prompt_text, if counting { LILAC } else { MINT });
}
