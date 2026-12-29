//! Pixel UI. Layout, icons and type share the same integer grid.
use crate::{
	View,
	camera::{Camera, UP},
	sprites::{KEY_COLORS, Sprite},
	ui::Ui,
};
use cvmath::Vec2f;
use thcore::{FREEZE_DURATION, Game, HP_UNIT, POWER_DURATION, SHIELD_DURATION, Status, Triggers, Weapon};
mod bonus;
mod tour;
mod wheel;
pub(super) use tour::draw as tour;
pub(crate) use wheel::WeaponWheel;

const INK: u32 = 0x170f2b;
const PLUM: u32 = 0x302343;
const LILAC: u32 = 0xb9a9d8;
const CREAM: u32 = 0xfff4d2;
const GOLD: u32 = 0xffca45;
const ORANGE: u32 = 0xe17a29;
const MINT: u32 = 0x5ff2c7;
const PINK: u32 = 0xff596c;

const HEART: &[&str] = &[
	"..pp...pp..",
	".phhpppppp.",
	"phwwhprrrrr",
	"phwhrrrrrrr",
	"prrrrrrrrrd",
	".rrrrrrrrd.",
	"..rrrrrrd..",
	"...rrrrd...",
	"....rrd....",
	".....d.....",
];
const BUNNY: &[&str] = &[
	"..ww.....ww..",
	".whhw...whhw.",
	".whhw...whhw.",
	".whhw...whhw.",
	".whhwwwwwhhw.",
	"..wwwwwwwww..",
	".wwwwwwwwwww.",
	".wwiwwwwwiww.",
	"wwwiwwwwwiwww",
	"whhwwpppwwhhw",
	"wwwwwwiwwwwww",
	".lvwwwwwwwvl.",
	"...vvvvvvv...",
];
const STAR: &[&str] =
	&["....g....", "...gwg...", "...gwg...", "gggwwgggg", ".ggggggg.", "..ggggo..", "..ggggo..", ".ggooogo.", ".o.....o."];

fn icon(ui: &mut Ui, x: i32, y: i32, image: &[&str], muted: bool) {
	for (dy, row) in image.iter().enumerate() {
		let mut pixels = row.as_bytes();
		let mut dx = 0;
		while let Some(&pixel) = pixels.first() {
			let count = pixels.iter().take_while(|&&p| p == pixel).count();
			let color = match pixel {
				b'w' => 0xfffbee,
				b'v' => 0xb6aad9,
				b'l' => 0xeae3ff,
				b'i' => INK,
				b'h' => 0xffb5bd,
				b'p' => PINK,
				b'r' => 0xff3049,
				b'd' => 0xb11f52,
				b'g' => GOLD,
				b'o' => ORANGE,

				_ => 0,
			};
			if color != 0 {
				let fill = if muted { 0x57476c } else { color };
				ui.rect(x + dx, y + dy as i32, count as i32, 1, fill);
			}
			dx += count as i32;
			pixels = &pixels[count..];
		}
	}
}

// Five pixels per row. Fixed advance keeps counters steady when digits change.
pub(crate) fn glyph(c: u8) -> [u8; 7] {
	match c {
		b'0' => [14, 27, 27, 27, 27, 27, 14],
		b'1' => [6, 14, 6, 6, 6, 6, 15],
		b'2' => [14, 27, 3, 6, 12, 24, 31],
		b'3' => [30, 3, 3, 14, 3, 3, 30],
		b'4' => [6, 14, 22, 22, 31, 6, 6],
		b'5' => [31, 24, 24, 30, 3, 3, 30],
		b'6' => [14, 24, 24, 30, 27, 27, 14],
		b'7' => [31, 3, 3, 6, 6, 12, 12],
		b'8' => [14, 27, 27, 14, 27, 27, 14],
		b'9' => [14, 27, 27, 15, 3, 3, 14],
		b'A' => [14, 27, 27, 31, 27, 27, 27],
		b'B' => [30, 27, 27, 30, 27, 27, 30],
		b'C' => [15, 24, 24, 24, 24, 24, 15],
		b'D' => [30, 27, 27, 27, 27, 27, 30],
		b'E' => [31, 24, 24, 30, 24, 24, 31],
		b'F' => [31, 24, 24, 30, 24, 24, 24],
		b'G' => [15, 24, 24, 27, 27, 27, 15],
		b'H' => [27, 27, 27, 31, 27, 27, 27],
		b'I' => [15, 6, 6, 6, 6, 6, 15],
		b'J' => [7, 3, 3, 3, 3, 27, 14],
		b'K' => [27, 27, 26, 28, 26, 27, 27],
		b'L' => [24, 24, 24, 24, 24, 24, 31],
		b'M' => [17, 27, 31, 31, 21, 17, 17],
		b'N' => [17, 25, 29, 31, 23, 19, 17],
		b'O' => [14, 27, 27, 27, 27, 27, 14],
		b'P' => [30, 27, 27, 30, 24, 24, 24],
		b'Q' => [14, 27, 27, 27, 27, 14, 3],
		b'R' => [30, 27, 27, 30, 28, 26, 27],
		b'S' => [15, 24, 24, 14, 3, 3, 30],
		b'T' => [31, 6, 6, 6, 6, 6, 6],
		b'U' => [27, 27, 27, 27, 27, 27, 14],
		b'V' => [27, 27, 27, 27, 27, 14, 4],
		b'W' => [17, 17, 21, 31, 31, 27, 17],
		b'X' => [27, 27, 14, 4, 14, 27, 27],
		b'Y' => [27, 27, 27, 14, 6, 6, 6],
		b'Z' => [31, 3, 6, 12, 24, 24, 31],
		b'-' => [0, 0, 0, 31, 0, 0, 0],
		b'+' => [0, 4, 4, 31, 4, 4, 0],
		b'!' => [14, 14, 14, 4, 0, 14, 14],
		b'/' => [1, 3, 2, 6, 4, 12, 8],
		_ => [0; 7],
	}
}

fn bitmap(ui: &mut Ui, x: i32, y: i32, rows: [u16; 7], scale: i32, color: u32) {
	for (dy, mut mask) in rows.into_iter().enumerate() {
		let mut dx = 0;
		while mask != 0 {
			let gap = mask.trailing_zeros();
			mask >>= gap;
			dx += gap as i32;
			let width = mask.trailing_ones();
			ui.rect(x + dx * scale, y + dy as i32 * scale, width as i32 * scale, scale, color);
			mask >>= width;
			dx += width as i32;
		}
	}
}

fn label(ui: &mut Ui, cx: i32, y: i32, text: &str, scale: i32, color: u32) {
	let mut x = cx - (text.len() as i32 * 6 - 1) * scale / 2;
	for c in text.bytes() {
		bitmap(ui, x, y, glyph(c).map(|row| u16::from(row.reverse_bits() >> 3)), scale, color);
		x += scale * 6;
	}
}

fn ammo_label(ui: &mut Ui, cx: i32, y: i32, ammo: Option<u16>, digits: usize, color: u32) {
	if let Some(rounds) = ammo {
		label(ui, cx, y, &format!("{rounds:0digits$}"), 1, color);
	} else {
		const INFINITY: [u16; 7] = [
			0b001111000111100,
			0b011001101100110,
			0b110000111000011,
			0b110000010000011,
			0b110000111000011,
			0b011001101100110,
			0b001111000111100,
		];
		bitmap(ui, cx - 7, y, INFINITY, 1, color);
	}
}

fn bevel(ui: &mut Ui, x: i32, y: i32, w: i32, h: i32, color: u32) {
	ui.rect(x + 2, y, w - 4, 1, color);
	ui.rect(x + 1, y + 1, w - 2, 1, color);
	ui.rect(x, y + 2, w, h - 4, color);
	ui.rect(x + 1, y + h - 2, w - 2, 1, color);
	ui.rect(x + 2, y + h - 1, w - 4, 1, color);
}

fn plaque(ui: &mut Ui, x: i32, y: i32, w: i32, h: i32) {
	bevel(ui, x, y + 2, w, h, 0x62160926);
	bevel(ui, x, y, w, h, INK);
	bevel(ui, x + 2, y + 2, w - 4, h - 4, 0x705684);
	bevel(ui, x + 2, y + 3, w - 4, h - 5, PLUM);
	ui.rect(x + 5, y + 2, 6, 1, LILAC);
}

fn weapon_icon(ui: &mut Ui, weapon: Weapon, x: i32, y: i32, size: i32) {
	// The pickup atlas aligns items by their feet. Center the artwork in
	// the HUD and fit the larger, unboxed pickups to the same silhouette.
	let (width, baseline) = match weapon {
		Weapon::Cake | Weapon::PixieDust => (35., 0.),
		Weapon::Toothpaste => (38., 7.),
		Weapon::Pie => (32., 3.),
		Weapon::Rock => (26., 5.),
		_ => (22., 4.),
	};
	let scale = size as f32 / width;
	let pos = Vec2f(x as f32, y as f32 - baseline * scale);
	ui.scaled_sprite(pos, Sprite::Weapon(weapon.id()).rect(0, 0, 0, false), scale, None);
}

const VITALS_WIDTH: i32 = 118;
const SCORE_WIDTH: i32 = 63;
const COUNTERS_WIDTH: i32 = SCORE_WIDTH + 26;

fn vitals(ui: &mut Ui, game: &Game, x: i32, y: i32) -> i32 {
	let player = &game.player;
	plaque(ui, x, y, VITALS_WIDTH, 42);

	const COLUMNS: u16 = 4;
	let hearts = game.max_hp() / HP_UNIT;
	let top = if hearts <= COLUMNS { 10 } else { 5 };
	for i in 0..hearts {
		let hx = x + 5 + i32::from(i % COLUMNS) * 13;
		let hy = y + top + i32::from(i / COLUMNS) * 11;
		icon(ui, hx, hy, HEART, i * HP_UNIT >= player.hp);
	}

	// Six slots stay in a fixed order even when some keys are missing.
	ui.rect(x + 57, y + 5, 1, 20, INK);
	for (i, &color) in KEY_COLORS.iter().enumerate() {
		let kx = x + 61 + (i as i32 % 3) * 10;
		let ky = y + 6 + (i as i32 / 3) * 10;
		let held = game.triggers.keys & (1 << i) != 0;
		key(ui, kx, ky, if held { color } else { 0x57476c });
	}

	let weapon = game.arsenal.current();
	ui.rect(x + 90, y + 5, 1, 20, INK);
	weapon_icon(ui, weapon, x + 103, y + 15, 20);
	bevel(ui, x + 4, y + 27, VITALS_WIDTH - 8, 11, INK);
	label(ui, x + 46, y + 29, weapon.name(), 1, CREAM);
	ui.rect(x + 90, y + 28, 1, 9, PLUM);
	ammo_label(ui, x + 103, y + 29, game.arsenal.ammo(), 3, GOLD);

	// Match the badge colors and keep the same order as timers expire.
	let mut bottom = y + 42;
	for (remaining, fill, shine) in [
		(player.power / POWER_DURATION, GOLD, 0xfff5aa),
		(player.shield / SHIELD_DURATION, 0x47e682, 0xb5ffca),
		(game.triggers.ship / Triggers::SHIP_DURATION, 0xff589c, 0xffc1de),
		(game.freeze / FREEZE_DURATION, 0x529cff, 0xacdeff),
	] {
		if remaining > 0. {
			let width = (remaining * (VITALS_WIDTH - 10) as f32).ceil() as i32;
			ui.rect(x + 3, bottom, VITALS_WIDTH - 6, 6, INK);
			ui.rect(x + 5, bottom + 1, width, 3, fill);
			ui.rect(x + 5, bottom + 1, width, 1, shine);
			bottom += 4;
		}
	}
	bottom + 2
}

fn counters(ui: &mut Ui, game: &Game, x: i32, y: i32, width: i32) -> i32 {
	let stacked = width == SCORE_WIDTH;
	let height = if stacked { 68 } else { 42 };
	plaque(ui, x, y, width, height);
	let footer = y + height - 15;
	bevel(ui, x + 4, footer, width - 8, 11, INK);

	// Mirror the weapon slot, or stack the 1UP below the score on narrow screens.
	let life = Sprite::Power(5).rect(0, 0, 0, false);
	if stacked {
		ui.sprite(x + 15, y + 40, life);
		label(ui, x + 42, y + 36, &format!("X{:02}", game.extra_lives), 1, CREAM);
	} else {
		ui.sprite(x + 15, y + 15, life);
		ui.rect(x + 27, y + 5, 1, 20, INK);
		ui.rect(x + 27, footer + 1, 1, 9, PLUM);
		label(ui, x + 15, footer + 2, &format!("{:02}", game.extra_lives), 1, CREAM);
	}

	let x = x + width - SCORE_WIDTH;
	label(ui, x + 31, footer + 2, &format!("AREA {}-{}", game.level.world + 1, game.level.area + 1), 1, LILAC);
	icon(ui, x + 6, y + 4, BUNNY, false);
	let rescued = format!("{:02}/{:02}", game.rescued, game.total);
	let color = if game.rescued == game.total { MINT } else { CREAM };
	label(ui, x + 40, y + 6, &rescued, 1, color);
	icon(ui, x + 8, y + 18, STAR, false);
	label(ui, x + 39, y + 18, &format!("{:06}", game.score), 1, GOLD);

	let mut bottom = y + height;
	if game.jawbreakers > 0 {
		bevel(ui, x + 2, bottom, 59, 17, INK);
		ui.sprite(x + 13, bottom + 8, Sprite::Coin.rect(0, 0, 0, false));
		label(ui, x + 39, bottom + 5, &format!("{:03}", game.jawbreakers), 1, CREAM);
		bottom += 17;
	}
	bottom
}

// Intersect the direction to the target with an inset viewport. Keep markers
// below the HUD in the corners, leaving the center of the upper edge free.
fn compass(ui: &mut Ui, d: Vec2f, vitals_bottom: i32, counters_left: i32, counters_bottom: i32, wheel_width: i32) {
	let center = ui.size.cast::<f32>() * 0.5;
	let bounds = (center - Vec2f::dup(24.)).max(Vec2f::dup(1.));
	let scale = (d.x.abs() / bounds.x).max(d.y.abs() / bounds.y);
	if scale <= 0. {
		return;
	}
	let p = center + d / scale;
	let x = (p.x.round() as i32).max(wheel_width + 19);
	let mut y = p.y.round() as i32;
	const REACH: i32 = 18;
	if x < VITALS_WIDTH + 8 + REACH {
		y = y.max(vitals_bottom + 20);
	}
	if x > counters_left - REACH {
		y = y.max(counters_bottom + 20);
	}
	bevel(ui, x - 9, y - 9, 19, 19, INK);
	bevel(ui, x - 8, y - 8, 17, 17, PLUM);
	icon(ui, x - 6, y - 6, BUNNY, false);

	// Eight-way chevron. Mirror a north- or northeast-pointing glyph.
	let vertical = d.y.abs() > d.x.abs();
	let diagonal = d.x.abs().min(d.y.abs()) > d.x.abs().max(d.y.abs()) * 0.414;
	let sx = if d.x > 0. { 1 } else { -1 };
	let sy = if d.y > 0. { 1 } else { -1 };

	for (r, fill) in [(2, INK), (1, GOLD)] {
		for k in -4i32..=4 {
			let v = 16 - k.abs();
			let (dx, dy) = if diagonal {
				(13 - k.max(0), 13 + k.min(0))
			} else if vertical {
				(k, v)
			} else {
				(v, k)
			};
			ui.rect(x + sx * dx - r, y + sy * dy - r, 2 * r + 1, 2 * r + 1, fill);
		}
	}
}

// A small diagonal key, repeated on the map in its matching slot color.
fn key(ui: &mut Ui, x: i32, y: i32, color: u32) {
	ui.rect(x + 3, y, 5, 5, color);
	ui.rect(x + 4, y + 1, 3, 3, INK);
	ui.rect(x + 2, y + 4, 2, 2, color);
	ui.rect(x + 1, y + 5, 2, 2, color);
	ui.rect(x, y + 6, 2, 2, color);
	ui.rect(x + 2, y + 7, 1, 1, color);
}

// Collapse walkable pixels into horizontal runs. Map samples and markers
// share the same scale so that a rectangular playfield keeps its aspect.
fn chart(ui: &mut Ui, game: &Game, cx: i32, cy: i32, side: i32) {
	let terrain = &game.level.terrain;
	let scale = side as f32 / terrain.width.max(terrain.height) as f32;
	let w = (terrain.width as f32 * scale).round() as i32;
	let h = (terrain.height as f32 * scale).round() as i32;
	let (x, y) = (cx - w / 2, cy - h / 2);
	plaque(ui, x - 7, y - 7, w + 14, h + 14);
	bevel(ui, x - 3, y - 3, w + 6, h + 6, INK);
	for dy in 0..h {
		let mut start = 0;
		let mut run = INK;
		for dx in 0..=w {
			let tile = Vec2f(dx as f32 + 0.5, dy as f32 + 0.5) / scale;
			let bits = terrain.bits(tile);
			let fill = if dx == w || bits & 15 != 0 {
				INK
			} else if bits & 0x30 != 0 {
				0x83405a // damaging or lethal
			} else if bits & 0x100 != 0 {
				0x9672ac // moving lanes
			} else if bits & 0x80 != 0 {
				0x455789 // water
			} else {
				0x457679
			};
			if fill != run {
				if run != INK {
					ui.rect(x + start, y + dy, dx - start, 1, run);
				}
				(run, start) = (fill, dx);
			}
		}
	}

	let point = |pos: Vec2f| (x + (pos.x * scale) as i32, y + (pos.y * scale) as i32);
	for portal in game.level.objects.iter().filter(|o| o.kind == 17 && o.params[0] == 0) {
		let (px, py) = point(portal.pos);
		ui.rect(px - 2, py - 2, 5, 5, INK);
		ui.rect(px - 1, py - 1, 3, 3, 0x68e4ff);
		ui.rect(px, py, 1, 1, INK);
	}
	for item in &game.triggers.items {
		let Some(&color) = KEY_COLORS.get(item.params[0] as usize) else { continue };
		if item.kind == 19 {
			let (px, py) = point(item.pos);
			bevel(ui, px - 5, py - 5, 10, 10, INK);
			key(ui, px - 4, py - 4, color);
		} else if let Some(pos) = item.door_center() {
			let (px, py) = point(pos);
			ui.rect(px - 3, py - 4, 7, 8, INK);
			ui.rect(px - 1, py - 3, 3, 3, color);
			ui.rect(px, py - 2, 1, 2, INK);
			ui.rect(px - 2, py, 5, 3, color);
		}
	}
	for item in &game.pickups {
		if !matches!(item.kind, thcore::PickupKind::Bunny) {
			continue;
		}
		let (px, py) = point(item.pos);
		ui.rect(px - 2, py - 2, 5, 5, INK);
		ui.rect(px - 1, py - 1, 3, 3, CREAM);
		ui.rect(px - 1, py - 3, 1, 2, CREAM);
		ui.rect(px + 1, py - 3, 1, 2, CREAM);
	}
	let (px, py) = point(game.player.pos);
	bevel(ui, px - 4, py - 4, 9, 9, INK);
	ui.rect(px - 3, py - 1, 7, 3, MINT);
	ui.rect(px - 1, py - 3, 3, 7, MINT);
}

fn map_menu(ui: &mut Ui, game: &Game, heading: &str, touch: bool) {
	let (width, height) = (ui.size.x, ui.size.y);
	let stacked = width < 320 || height > width;
	// The sound and fullscreen buttons sit at the top right. Resume and map
	// stay at the bottom, so the chart alone can use the top left corner.
	let margin = if touch { width.min(height) / 5 } else { 0 };
	let available = height - 2 * margin;
	let compact = if stacked { available < 380 } else { touch && available < 154 };
	let h = if compact { 94 } else { 154 };
	let bottom = if stacked && !touch { (width / 3).min((height - 370).max(0)) } else { 0 };
	let side = if stacked { (width - 30).min(available - bottom - h - 38) } else { (width - 214).min(height - margin - 30) }
		.clamp(24, 235);
	let (cx, y) = if stacked {
		let top = (height - bottom - side - h - 22) / 2;
		chart(ui, game, width / 2, top + 7 + side / 2, side);
		(width / 2, top + side + 22)
	} else {
		let left = (width - side - 198) / 2;
		chart(ui, game, left + 7 + side / 2, (height - margin) / 2, side);
		(left + side + 110, (height - h) / 2)
	};

	plaque(ui, cx - 88, y, 176, h);
	label(ui, cx, y + 8, heading, 1, LILAC);
	if compact {
		label(ui, cx, y + 20, "PAUSED", 1, GOLD);
		let (move_fire, switch_map) = if touch {
			("LEFT PAD TO MOVE", "RIGHT PAD TO FIRE")
		} else {
			("WASD MOVE    MOUSE FIRE", "Q/E SWITCH    TAB MAP")
		};
		label(ui, cx, y + 33, move_fire, 1, CREAM);
		label(ui, cx, y + 44, switch_map, 1, CREAM);
	} else {
		banner(ui, cx, y, "PAUSED", GOLD);
		label(ui, cx, y + 45, "SAVE ALL THE BUNNIES", 1, CREAM);
		ui.rect(cx - 74, y + 58, 148, 1, 0x63496e);
		let bindings = if touch {
			[("MOVE", "LEFT PAD"), ("FIRE", "RIGHT PAD"), ("SWITCH", "ARROW BUTTON"), ("MAP", "MAP BUTTON")]
		} else {
			[("MOVE", "WASD / LEFT STICK"), ("FIRE", "MOUSE / RIGHT STICK"), ("SWITCH", "Q/E / X/Y"), ("MAP", "TAB / START")]
		};
		for (i, (action, binding)) in bindings.iter().enumerate() {
			let line = y + 65 + i as i32 * 11;
			label(ui, cx - 74 + action.len() as i32 * 3, line, action, 1, GOLD);
			label(ui, cx + 74 - binding.len() as i32 * 3, line, binding, 1, CREAM);
		}
		ui.rect(cx - 74, y + 111, 148, 1, 0x63496e);
	}
	label(ui, cx - 52, y + h - 35, "YOU", 1, MINT);
	label(ui, cx, y + h - 35, "BUNNIES", 1, CREAM);
	label(ui, cx + 52, y + h - 35, "KEYS", 1, GOLD);
	prompt(ui, cx, y + h - 21, if touch { "TAP PLAY TO RESUME" } else { "FIRE TO RESUME" }, GOLD);
}

fn banner(ui: &mut Ui, cx: i32, y: i32, title: &str, color: u32) {
	label(ui, cx, y + 25, title, 2, INK);
	label(ui, cx, y + 23, title, 2, color);
	icon(ui, cx - 73, y + 25, STAR, false);
	icon(ui, cx + 64, y + 25, STAR, false);
}

fn prompt(ui: &mut Ui, cx: i32, y: i32, text: &str, color: u32) {
	bevel(ui, cx - 67, y, 134, 14, INK);
	label(ui, cx, y + 3, text, 1, CREAM);
	for side in [-1, 1] {
		ui.rect(cx + side * 60 - 1, y + 5, 3, 3, color);
	}
}

fn overlay(ui: &mut Ui, game: &Game, touch: bool) {
	let level = &game.level;
	let world = crate::themes::THEMES[level.world].name;
	let heading = format!("{}-{}  {}", level.world + 1, level.area + 1, world);
	ui.rect(0, 0, ui.size.x, ui.size.y, 0x96100928);
	if game.status != Status::Dead {
		return map_menu(ui, game, &heading, touch);
	}

	let (cx, y) = (ui.size.x / 2, ui.size.y / 2 - 49);
	plaque(ui, cx - 88, y, 176, 99);
	label(ui, cx, y + 8, &heading, 1, LILAC);
	banner(ui, cx, y, "TRY AGAIN", PINK);
	icon(ui, cx - 49, y + 49, BUNNY, false);
	label(ui, cx - 22, y + 52, &format!("{}/{}", game.rescued, game.total), 1, CREAM);
	icon(ui, cx + 1, y + 51, STAR, false);
	label(ui, cx + 32, y + 52, &format!("{:06}", game.score), 1, GOLD);
	prompt(ui, cx, y + 78, "FIRE TO RETRY", PINK);
}

pub(super) fn draw(
	ui: &mut Ui,
	game: &Game,
	cam: &Camera,
	view: View,
	target: Option<Vec2f>,
	wheel: &WeaponWheel,
	touch: bool,
) {
	if view == View::Play && matches!(game.status, Status::Tally | Status::Won) {
		return bonus::draw(ui, game);
	}
	if !game.status.finished() && view == View::Paused {
		// Keep the player and the scene around them clear for screenshots.
		let (cx, y) = (ui.size.x / 2, ui.size.y - 36);
		ui.rect(0, 0, ui.size.x + 1, ui.size.y + 1, 0x620a0616);
		label(ui, cx, y + 2, "PAUSED", 2, INK);
		label(ui, cx, y, "PAUSED", 2, CREAM);
		return;
	}
	if view == View::Map || game.status.finished() {
		overlay(ui, game, touch);
		return;
	}
	if let Some(line) = game.speech() {
		let feet = game.player.pos.vec3(game.player_height());
		let pose = if game.triggers.ship > 0. {
			Sprite::Ship
		} else if game.player.liquid.is_some() {
			Sprite::Swim
		} else if game.player.frog > 0. {
			Sprite::Frog
		} else {
			Sprite::Hero
		};
		let head = cam.project(feet + UP * pose.height(game.level.world));
		ui.speech(head, line);
	}
	// Stack lives when the two panels would leave less than three pixels per gap.
	let width = if ui.size.x < VITALS_WIDTH + COUNTERS_WIDTH + 9 { SCORE_WIDTH } else { COUNTERS_WIDTH };
	let margin = ((ui.size.x - VITALS_WIDTH - width) / 3).clamp(1, 8);
	let vitals_bottom = vitals(ui, game, margin, 8);
	let left = ui.size.x - width - margin;
	let bottom = counters(ui, game, left, 8, width);
	let wheel_width = wheel.draw(ui, game, vitals_bottom, touch);
	if let Some(position) = target {
		compass(ui, position, vitals_bottom, left, bottom, wheel_width);
	}
}
