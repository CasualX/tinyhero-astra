//! A short arc of the inventory, in mouse-wheel order (up = previous).
use super::{CREAM, GOLD, INK, LILAC, ORANGE, PLUM, Ui, ammo_label, bevel, weapon_icon};
use thcore::{Game, Status, Weapon};

#[derive(Default)]
pub(crate) struct WeaponWheel {
	until: f32,
	step: i8,
}

const DURATION: f32 = 1.65;
const TURN: f32 = 0.16;

impl WeaponWheel {
	pub fn show(&mut self, now: f32, step: i8) {
		self.until = now + DURATION;
		self.step = step.signum();
	}

	/// Return the space to keep clear for the compass on the left edge.
	pub fn draw(&self, ui: &mut Ui, game: &Game, vitals_bottom: i32, touch: bool) -> i32 {
		let left = self.until - game.time;
		let arsenal = &game.arsenal;
		if left <= 0. || game.status != Status::Playing || arsenal.preview(1).0 == arsenal.current() {
			return 0;
		}

		// With just two weapons both directions lead to the same alternative.
		let pair = arsenal.preview(-1).0 == arsenal.preview(1).0;
		let side = if self.step < 0 { -1 } else { 1 };
		let ease = (1. - (DURATION - left) / TURN).clamp(0., 1.).powi(3);
		let turn = if pair { 0. } else { ease * self.step as f32 };
		// Scrolls extend the lifetime without sliding the whole dial out and back in.
		let slide = (1. - left / TURN).max(0.).powi(3);
		// Bend the arc more tightly on short landscape screens. Keep the
		// previews below the vitals and above the left thumb pad.
		let bottom = if ui.size.x <= ui.size.y {
			ui.size.y
		} else if touch {
			ui.size.y * 64 / 100 // 33vmin pad and 3vmin inset
		} else {
			ui.size.y * 2 / 3
		};
		let top = (vitals_bottom + 18).max(74);
		let (rise, bend, preview, y) = if touch && bottom - top < 58 {
			// A full stack can leave only 55 pixels above the movement pad.
			(14, 32, 11, (vitals_bottom + bottom - 5) / 2)
		} else {
			let rise = ((bottom - top - 22) / 2).clamp(18, 38);
			(rise, 54 - rise, 14, (ui.size.y / 2).min(bottom - rise - 22).max(top + rise))
		};
		let nudge = if pair || self.step == 0 { ease * 8. } else { 0. };
		let x = 20 + bend - (slide * 84. + nudge).round() as i32;
		// Flatten the tips of tight arcs so the turn stays inside the same bounds.
		let radius = (bend * bend + rise * rise) as f32 / (2 * bend) as f32;
		let sweep = 2. * (bend as f32).atan2(rise as f32);
		let point = |t: f32| {
			let (s, c) = (t * sweep).sin_cos();
			(x + (radius * (c - 1.)).round() as i32, y + ((radius * s).round() as i32).clamp(-rise, rise))
		};
		for sign in [-1, 1] {
			if pair && sign != side {
				continue;
			}
			for (r, color) in [(3, INK), (1, LILAC)] {
				for i in 0..=48 {
					let (px, py) = point(i as f32 * sign as f32 / 48.);
					ui.rect(px - r, py - r, 2 * r + 1, 2 * r + 1, color);
				}
			}
		}

		// The outer slots enter and exit at the left edge. Draw the new
		// selection last so its gold rim stays in front during the turn.
		for offset in [-2, 2, -1, 1, 0] {
			if pair && offset != 0 && offset != side {
				continue;
			}
			let t = offset as f32 + turn;
			let distance = t.abs();
			if distance >= 2. {
				continue;
			}
			let (px, py) = point(t.clamp(-1., 1.));
			let (weapon, ammo) = arsenal.preview(offset);
			let exit = (40. * (distance - 1.).max(0.)).round() as i32;
			let radius = preview + (5. * (1. - distance).max(0.)).round() as i32;
			// Leave room for the ammo label as the selected slot grows.
			let py = if touch { py.min(bottom - radius - 6) } else { py };
			slot(ui, px - exit, py, radius, weapon, ammo, offset == 0);
		}
		x + 26
	}
}

fn disc(ui: &mut Ui, x: i32, y: i32, r: i32, color: u32) {
	for dy in -r..=r {
		let half = ((r * r - dy * dy) as f32).sqrt().round() as i32;
		ui.rect(x - half, y + dy, half * 2 + 1, 1, color);
	}
}

fn slot(ui: &mut Ui, x: i32, y: i32, radius: i32, weapon: Weapon, ammo: Option<u16>, selected: bool) {
	let rim = if selected { GOLD } else { LILAC };
	disc(ui, x, y + 1, radius + 1, INK);
	disc(ui, x, y, radius - 1, rim);
	disc(ui, x, y, radius - 3, if selected { PLUM } else { INK });

	weapon_icon(ui, weapon, x, y - 1, (radius - 6) * 2);

	let top = y + radius - 6;
	bevel(ui, x - 12, top, 25, 12, INK);
	if selected {
		bevel(ui, x - 11, top + 1, 23, 10, GOLD);
		for i in 0..5 {
			ui.rect(x + radius + 3 + i, y + i - 5, 1, 11 - 2 * i, INK);
			ui.rect(x + radius + 2 + i, y + i - 4, 1, 9 - 2 * i, if i == 0 { ORANGE } else { GOLD });
		}
	}
	ammo_label(ui, x, top + 2, ammo, 1, if selected { INK } else { CREAM });
}
