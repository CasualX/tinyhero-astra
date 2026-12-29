use super::*;
use crate::tour::{Intro, Prompt, Scene, Shot};

fn traveler(ui: &mut Ui, shot: &Shot, intro: Intro, world: usize) {
	let size = ui.size;
	let project = |t| shot.project(size, shot.path(t));
	let stride = if shot.dest.is_multiple_of(thcore::AREAS_PER_WORLD) { 18 } else { 6 };
	let t = shot.travel;
	if shot.dest > 0 {
		for i in 1..stride {
			let f = i as f32 / stride as f32;
			if f < (shot.focus - 0.2) * 1.3 || f >= t {
				continue;
			}
			let p = project(f);
			let (x, y) = (p.x.round() as i32, p.y.round() as i32);
			bevel(ui, x - 2, y - 2, 5, 5, INK);
			ui.rect(x - 1, y - 1, 3, 3, GOLD);
			ui.rect(x, y - 1, 1, 1, CREAM);
		}
	}
	let pos = project(t);
	let walking = shot.dest > 0 && t > 0. && t < 1.;
	let dir = if !walking {
		2
	} else if project(0.).x > project(1.).x {
		4
	} else {
		0
	};
	let frame = if walking { 1 + (intro.time * 9.) as usize % 4 } else { 0 };
	let rect = Sprite::Hero.rect(world, dir, frame, false);
	let height = shot.hero_height(size);
	let foot = pos - Vec2f::Y * (0.6 + 1.4 * (intro.time * 4.).sin().abs());
	// A warm sticker edge keeps the traveler legible over busy displays.
	let center = foot - Vec2f::Y * height * 0.49;
	let scale = height / rect[3] as f32;
	for delta in [Vec2f::X, -Vec2f::X, Vec2f::Y, -Vec2f::Y] {
		ui.scaled_sprite(center + delta * 1.14, rect, scale, Some(0xffed91));
	}
	ui.scaled_sprite(center, rect, scale, None);
	let x = pos.x.round() as i32;
	let y = (foot.y - height).round() as i32;
	for i in 0..4 {
		ui.rect(x - 4 + i, y - 5 + i, 9 - 2 * i, 1, INK);
		ui.rect(x - 3 + i, y - 6 + i, 7 - 2 * i, 1, GOLD);
	}
}

pub(crate) fn draw(ui: &mut Ui, game: &Game, intro: Intro, shot: &Shot, paused: bool) {
	let world = game.level.world;
	let cx = ui.size.x / 2;
	if intro.scene == Scene::Map {
		traveler(ui, shot, intro, world);
		let name = crate::themes::THEMES[world].name;
		let width = 12 * name.len() as i32;
		let y = ui.size.y / 30;
		label(ui, cx, y + 2, name, 2, INK);
		label(ui, cx, y, name, 2, CREAM);
		for side in [-1, 1] {
			icon(ui, cx + side * (width / 2 + 13) - 4, y + 2, STAR, false);
		}
		let area = format!("AREA {}-{}", world + 1, game.level.area + 1);
		let text = if intro.prompt == Prompt::None {
			format!("{area}   {} BUNNIES", game.total)
		} else {
			format!("CONTINUING {area}   {:?}", game.difficulty()).to_ascii_uppercase()
		};
		label(ui, cx, y + 21, &text, 1, INK);
		label(ui, cx, y + 20, &text, 1, GOLD);
	}
	if paused {
		ui.rect(0, 0, ui.size.x + 1, ui.size.y + 1, 0x990c0619);
		label(ui, cx, ui.size.y - 36, "PAUSED", 2, CREAM);
		if intro.prompt == Prompt::Continue {
			label(ui, cx, ui.size.y - 14, "FIRE TO RESUME     R TO START OVER", 1, GOLD);
		}
	} else if intro.prompt == Prompt::Erase {
		let y = ui.size.y / 2;
		bevel(ui, cx - 117, y - 24, 234, 48, INK);
		label(ui, cx, y - 14, "ERASE SAVE AND START OVER", 1, PINK);
		label(ui, cx, y + 6, "ESC TO CANCEL     R TO ERASE", 1, CREAM);
	} else {
		let y = ui.size.y - 23;
		let prompt = if intro.prompt == Prompt::Continue { "FIRE TO SKIP     R TO START OVER" } else { "FIRE TO SKIP" };
		let width = prompt.len() as i32 * 6 + 18;
		bevel(ui, cx - width / 2, y, width, 15, 0xcf170f2b);
		label(ui, cx, y + 4, prompt, 1, CREAM);
		let alpha = (shot.fade * 255.).round() as u32;
		if alpha > 0 {
			ui.rect(0, 0, ui.size.x + 1, ui.size.y + 1, (alpha << 24) | 0x09041a);
		}
	}
}
