use super::*;
use std::f32::consts::{PI, TAU};

// Each patch scatters a flake of powdered sugar. Wrapping only the vertical
// motion keeps the drift independent of the camera and the gameplay RNG.
pub(super) fn atmosphere(effects: &mut Sprites, cam: &Camera, level: &Level, t: f32) {
	const PATCH: f32 = 2.85;
	for (cell, mut rng) in patches(cam, PATCH) {
		let base = (cell + Vec2f(rng.uniform(0.1..0.9), rng.uniform(0.1..0.9))) * PATCH;
		let phase = rng.uniform(0.0..1.0);
		let age = (phase + t * rng.uniform(0.14..0.23)).fract();
		let breeze = t * 0.94 + TAU * phase;
		let drift = Vec2f(0.41 * breeze.sin() + age * 0.6, 0.29 * (breeze * 0.81).cos());
		let p = (base + drift).vec3(level.height(base) + (1. - age) * 3.8);
		if cam.visible(p, 0.3) {
			let r = rng.uniform(0.068..0.15);
			let alpha = (PI * age).sin();
			let tint = Vec4f(1., 0.98, 1., 0.88 * alpha);
			effects.quad(p, Vec2f::dup(r), Vec2f::dup(-1.), Vec2f::dup(2.), tint, 1.);
		}
		// Only the scalding chocolate gives off steam. The ordinary
		// chocolate currents and the walkable caramel stay clear.
		if level.pool(base.x as i32, base.y as i32) && level.terrain.bits(base) & TileAttr::HURT != 0 {
			let foot = waterline(level, base);
			if cam.visible(foot, 2.) {
				steam(effects, foot, t, phase);
			}
		}
	}
}

fn steam(effects: &mut Sprites, foot: Vec3f, t: f32, phase: f32) {
	let age = (phase + t * 0.43).fract();
	for i in 0..5 {
		let a = age - i as f32 * 0.1;
		if a <= 0. {
			break;
		}
		let curl = 0.13 * (a * 8. + phase * TAU).sin();
		let p = foot + Vec3f(curl + a * 0.23, 0., 0.19 + a * 1.26);
		let size = Vec2f(0.21, 0.36) + Vec2f::dup(a * 0.41);
		effects.spot(p, size, 0xffe6d3, 0.42 * (PI * a).sin() * (PI * age).sin());
	}
}

impl Sprites {
	pub(super) fn slosh(&mut self, level: &Level, s: &Slosh) {
		let depth = Caramel::at(level, s.pos);
		if depth <= 0. {
			return;
		}
		let u = s.age / Slosh::LIFETIME;
		let fade = (1. - u) * (s.age / 0.04).min(1.) * depth / Caramel::DEPTH;
		let phase = s.pos.x * 17. + s.pos.y * 11.;
		let side = Vec2f(-s.forward.y, s.forward.x);
		let center = s.pos + crate::camera::UP.xy() * (depth / crate::camera::UP.z);
		let floor = level.height(s.pos);

		// Drag a thick crescent behind each foot. The trough, lit crest and
		// gently trailing outer edge settle back into the bank together.
		let section = |i: usize| {
			let f = i as f32 / 20.;
			let a = 0.55 + (TAU - 1.1) * f;
			let dir = s.forward * (0.78 * a.cos()) + side * a.sin();
			let radius = 0.18 + 0.62 * u * (2. - u) + 0.035 * (phase + 4. * a).sin();
			let xy = center + dir * radius;
			let bank = Caramel::at(level, xy);
			let weight = fade * (bank / Caramel::DEPTH) * (PI * f).sin().max(0.).sqrt();
			let crest = 0.11 * weight * (1. + 0.32 * (3. * a + phase).cos());
			let vertex = |offset, lift, color, alpha| Vertex {
				pos: (xy + dir * offset).vec3(floor + bank + 0.018 + lift),
				tint: rgb(color).vec4(alpha * weight),
				kind: 2.,
				..Vertex::default()
			};
			[
				vertex(-0.15, 0., 0x7d280f, 0.),
				vertex(-0.055, 0.01, 0x6d200b, 0.95),
				vertex(0., crest, 0xffde8a, 1.),
				vertex(0.055, crest * 0.65, 0xf58a32, 0.85),
				vertex(0.15, 0., 0xda5a1b, 0.),
			]
		};
		let mut prev = section(0);
		for i in 1..=20 {
			let next = section(i);
			for j in 0..4 {
				self.0.extend([prev[j], prev[j + 1], next[j + 1], prev[j], next[j + 1], next[j]]);
			}
			prev = next;
		}

		// A pair of heavy beads flick out sideways and fall before the wave dies away.
		for sign in [-1., 1.] {
			let roll = (phase + sign).sin();
			let t = s.age / (0.29 + roll * 0.055);
			if t < 1. {
				let arc = 4. * t * (1. - t);
				let xy = center + side * (sign * (0.17 + t * 0.49)) - s.forward * (0.19 * t);
				let p = xy.vec3(floor + depth + (0.36 + 0.12 * roll) * arc);
				self.drop(p, (0.17 + 0.045 * roll) * arc.sqrt() * depth / Caramel::DEPTH);
			}
		}
	}
}
