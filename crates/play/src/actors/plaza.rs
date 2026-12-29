use super::*;
use std::f32::consts::TAU;

// Two faces meet along the midrib. Roll the blade through the breeze
// so it catches the light, then briefly turns edge-on as it falls.
fn leaf(effects: &mut Sprites, p: Vec3f, phase: f32, alpha: f32) {
	let (s, c) = (phase * 0.62).sin_cos();
	let (tilt, roll) = phase.sin_cos();
	let axis = Vec3f(c, s, tilt * 0.47) * 0.123;
	let width = Vec3f(-s * roll, c * roll, tilt) * 0.049;
	for (sign, color) in [(1., 0xc3bb40), (-1., 0x798431)] {
		let tint = rgb(color).vec4(alpha);
		let edge = width * sign + Vec3f::Z * 0.017;
		for offset in [-axis, edge - axis * 0.29, edge + axis * 0.31, -axis, edge + axis * 0.31, axis] {
			effects.0.push(Vertex { pos: p + offset, tint, kind: 2., ..Vertex::default() });
		}
	}
}

pub(super) fn atmosphere(effects: &mut Sprites, cam: &Camera, level: &Level, t: f32) {
	// Each small patch of jungle has a repeatable drift and phase.
	// A pan or a change of aspect ratio never relocates a mote.
	const PATCH: f32 = 2.6;
	for (cell, mut rng) in patches(cam, PATCH) {
		let base = (cell + Vec2f(rng.uniform(0.1..0.9), rng.uniform(0.1..0.9))) * PATCH;
		let p = base.vec3(level.height(base));
		if !cam.visible(p + Vec3f::Z * 1.65, 2.5) {
			continue;
		}
		let seed = rng.uniform(0.0..1.0);
		let a = seed * TAU + t * rng.uniform(0.64..1.2);
		let drift = Vec2f(a.sin() * 0.6, (a * 1.31).cos() * 0.26);
		let kind = rng.uniform(0..32);
		if kind < 3 {
			let age = (seed + t * 0.19).fract();
			let offset = drift + Vec2f(1.7, 0.58) * (age - 0.5);
			let height = 3.65 * (1. - age) + 0.09 * (a * 3.).sin();
			let fade = (6. * age.min(1. - age)).min(0.86);
			leaf(effects, p + offset.vec3(height), a * 3.6, fade);
		} else if kind == 3 {
			let center = p + drift.vec3(0.66 + 0.20 * (a * 2.1).sin());
			let wing = 0.039 + 0.022 * (t * 32. + seed).sin();
			for side in [-1., 1.] {
				effects.spark(center + Vec3f::X * (side * wing * 0.76), wing, 0xffc95b);
			}
			effects.spark(center, 0.034, 0x492c25);
		} else {
			let center = p + drift.vec3(1.44 + (a * 0.8).cos());
			let pulse = 0.49 + 0.38 * (a * 1.67).sin();
			let size = Vec2f::dup(0.022 + 0.023 * pulse);
			effects.quad(center, size, Vec2f::ZERO, Vec2f::ZERO, rgb(0xffe6a3).vec4(pulse), 2.);
		}
	}
}
