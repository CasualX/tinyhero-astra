use std::collections::HashSet;

use cvmath::Vec2f;
use gilrs::{Axis, Button, EventType, Gilrs};
use thplay::Input;
use winit::event::{MouseButton, MouseScrollDelta};
use winit::keyboard::KeyCode;

#[derive(Default)]
pub struct Controls {
	keys: HashSet<KeyCode>,
	left_mouse: bool,
	cursor: Option<Vec2f>,
	mouse_aim: bool,
	scroll: f32,
	// Keep taps that start and end between consecutive redraws.
	taps: Input,
}

impl Controls {
	pub fn key(&mut self, code: KeyCode, pressed: bool) {
		use KeyCode::*;
		if pressed {
			if !self.keys.insert(code) {
				return;
			}
			match code {
				Space | Enter => self.taps.fire = true,
				Escape => self.taps.pause = true,
				Tab => self.taps.map = true,
				KeyR => self.taps.restart = true,
				KeyQ => self.taps.switch = -1,
				KeyE => self.taps.switch = 1,
				_ => {}
			}
		} else {
			self.keys.remove(&code);
		}
	}

	pub fn mouse(&mut self, button: MouseButton, pressed: bool) {
		if button == MouseButton::Left {
			self.left_mouse = pressed;
			self.mouse_aim |= pressed;
			self.taps.fire |= pressed;
		}
	}

	pub fn cursor(&mut self, position: Option<Vec2f>) {
		self.cursor = position;
		self.mouse_aim = position.is_some();
	}

	pub fn relative_motion(&mut self, delta: Vec2f, size: Vec2f) {
		let pos = self.cursor.unwrap_or(size * 0.5) + delta;
		self.cursor(Some(Vec2f(pos.x.clamp(0., size.x), pos.y.clamp(0., size.y))));
	}

	pub fn wheel(&mut self, delta: MouseScrollDelta) {
		// Trackpads deliver fractional movement over many events.
		self.scroll += match delta {
			MouseScrollDelta::LineDelta(_, y) => y,
			MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
		};
		if self.scroll.abs() >= 1.0 {
			self.taps.switch = if self.scroll > 0.0 { -1 } else { 1 };
			self.scroll = self.scroll.fract();
		}
	}

	pub fn sample(&mut self, pads: Option<&mut Gilrs>) -> Input {
		use KeyCode::*;
		let mut input = std::mem::take(&mut self.taps);
		let key = |k| self.keys.contains(&k);
		let axis = |a, b| key(b) as i32 as f32 - key(a) as i32 as f32;
		input.movement = Vec2f(axis(KeyA, KeyD), axis(KeyW, KeyS));
		input.aim = Vec2f(axis(ArrowLeft, ArrowRight), axis(ArrowUp, ArrowDown));
		input.fire |= self.left_mouse || key(Space) || key(Enter);
		input.pause |= key(Escape);
		input.map |= key(Tab);
		input.restart |= key(KeyR);

		if let Some(pads) = pads {
			while let Some(event) = pads.next_event() {
				if let EventType::ButtonPressed(button, _) = event.event {
					match button {
						Button::West => input.switch = -1,
						Button::North => input.switch = 1,
						_ => {}
					}
				}
			}
			for (_, pad) in pads.gamepads() {
				let button = |b| pad.is_pressed(b);
				let axis = |a, b| button(b) as i32 as f32 - button(a) as i32 as f32;
				let dpad = Vec2f(axis(Button::DPadLeft, Button::DPadRight), axis(Button::DPadUp, Button::DPadDown));
				let left = stick(pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY));
				let right = stick(pad.value(Axis::RightStickX), pad.value(Axis::RightStickY));
				if left != Vec2f::ZERO || dpad != Vec2f::ZERO || button(Button::South) || button(Button::RightTrigger2) {
					self.mouse_aim = false;
				}
				if input.movement == Vec2f::ZERO {
					input.movement = if dpad != Vec2f::ZERO { dpad } else { left };
				}
				if input.aim == Vec2f::ZERO {
					input.aim = right;
				}
				input.fire |= button(Button::South) || button(Button::RightTrigger2);
				input.pause |= button(Button::Select);
				input.map |= button(Button::Start) || button(Button::RightTrigger);
			}
		}
		// Releasing the right stick should not snap back to an idle mouse.
		if input.aim != Vec2f::ZERO {
			self.mouse_aim = false;
		}
		if self.mouse_aim || self.left_mouse {
			input.cursor = self.cursor;
		}
		input.movement /= input.movement.len().max(1.0);
		input.aim /= input.aim.len().max(1.0);
		input
	}
}

// Gilrs reports up as positive Y. Remap the radial dead zone continuously.
fn stick(x: f32, y: f32) -> Vec2f {
	const DEAD: f32 = 0.18;
	let v = Vec2f(x, -y);
	let len = v.len();
	if len <= DEAD { Vec2f::ZERO } else { v * ((len.min(1.0) - DEAD) / ((1.0 - DEAD) * len)) }
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn independent_sticks() {
		let mut controls = Controls::default();
		for key in [KeyCode::KeyW, KeyCode::KeyA, KeyCode::ArrowDown] {
			controls.key(key, true);
		}
		let input = controls.sample(None);
		assert!((input.movement.len() - 1.0).abs() < 1e-5);
		assert!(input.movement.x < 0.0 && input.movement.y < 0.0);
		assert_eq!(input.aim, Vec2f(0.0, 1.0));
		assert_eq!(stick(0.01, -0.02), Vec2f::ZERO);
		assert_eq!(stick(0.0, -1.0), input.aim);
	}

	#[test]
	fn quick_tap_survives_until_next_frame() {
		let mut controls = Controls::default();
		controls.mouse(MouseButton::Left, true);
		controls.mouse(MouseButton::Left, false);
		assert!(controls.sample(None).fire);
		assert!(!controls.sample(None).fire);
	}

	#[test]
	fn tab_and_escape_survive_short_taps_independently() {
		let mut controls = Controls::default();
		for key in [KeyCode::Tab, KeyCode::Escape] {
			controls.key(key, true);
			controls.key(key, false);
			let frame = controls.sample(None);
			assert_eq!(frame.map, key == KeyCode::Tab);
			assert_eq!(frame.pause, key == KeyCode::Escape);
			let next = controls.sample(None);
			assert!(!next.pause && !next.map);
		}
	}

	#[test]
	fn weapon_keys_switch_once_per_press() {
		let mut controls = Controls::default();
		controls.key(KeyCode::KeyQ, true);
		assert_eq!(controls.sample(None).switch, -1);
		controls.key(KeyCode::KeyQ, true);
		assert_eq!(controls.sample(None).switch, 0);
		controls.key(KeyCode::KeyQ, false);
		controls.key(KeyCode::KeyE, true);
		controls.key(KeyCode::KeyE, false);
		assert_eq!(controls.sample(None).switch, 1);
		assert_eq!(controls.sample(None).switch, 0);
	}

	#[test]
	fn wheel_accumulates_trackpad_motion_and_ignores_horizontal_scroll() {
		let mut controls = Controls::default();
		let pixels = MouseScrollDelta::PixelDelta(winit::dpi::PhysicalPosition::new(0.0, 20.0));
		controls.wheel(pixels);
		assert_eq!(controls.sample(None).switch, 0);
		controls.wheel(pixels);
		assert_eq!(controls.sample(None).switch, -1);
		controls.wheel(MouseScrollDelta::LineDelta(3.0, 0.0));
		assert_eq!(controls.sample(None).switch, 0);
		controls.wheel(MouseScrollDelta::LineDelta(0.0, -1.0));
		assert_eq!(controls.sample(None).switch, 1);
		assert_eq!(controls.sample(None).switch, 0);
	}

	#[test]
	fn locked_mouse_can_aim_back_from_the_window_edge() {
		let mut controls = Controls::default();
		let size = Vec2f(640., 480.);
		controls.relative_motion(Vec2f(42., -10.), size);
		assert_eq!(controls.sample(None).cursor, Some(Vec2f(362., 230.)));
		controls.relative_motion(Vec2f(800., -900.), size);
		assert_eq!(controls.sample(None).cursor, Some(Vec2f(640., 0.)));
		controls.relative_motion(Vec2f(-2., 4.), size);
		assert_eq!(controls.sample(None).cursor, Some(Vec2f(638., 4.)));
	}

	#[test]
	fn stale_cursor_does_not_override_keyboard_aim() {
		let mut controls = Controls::default();
		let cursor = Some(Vec2f(160.0, 100.0));
		controls.cursor(cursor);
		assert_eq!(controls.sample(None).cursor, cursor);
		controls.key(KeyCode::ArrowUp, true);
		controls.sample(None);
		controls.key(KeyCode::ArrowUp, false);
		assert_eq!(controls.sample(None).cursor, None);
		controls.mouse(MouseButton::Left, true);
		assert_eq!(controls.sample(None).cursor, cursor);
	}
}
