use super::*;

pub(super) fn atmosphere(effects: &mut Sprites, cam: &Camera, level: &Level, lanterns: &[Lamp], t: f32) {
	// Match the chase along the trim. The pool lies flat on the stage,
	// while the small halo faces the camera just above the glass.
	for &Lamp { center: p, color } in lanterns {
		if !cam.visible(p, 1.4) {
			continue;
		}
		let phase = (p.x + p.y - 1.) * std::f32::consts::FRAC_PI_3 - t * 1.82;
		let pulse = (0.5 + 0.5 * phase.cos()).powi(2);
		let spill = rgb(color).vec4((0.3 + pulse) * crate::render::GLOW_STRENGTH);
		effects.floor_wash(p - Vec3f::Z * 0.18, Vec2f::dup(1.38), 0., spill);
		let glass = p + crate::camera::BACK * 0.26;
		effects.spot(glass, Vec2f::dup(1.72), color, 0.27 + 0.52 * pulse);
		effects.spot(glass, Vec2f::dup(0.95), 0xfff3cc, 1.9 * pulse);
	}

	// A few paper slips fall through the light, pitching and twisting.
	// Each region keeps its own timing as the camera moves between tiers.
	const PATCH: f32 = 5.1;
	const PAPER: [u32; 5] = [0xffce36, 0xff5263, 0x49ffdb, 0xffefb5, 0xfa81cf];
	for (cell, mut rng) in patches(cam, PATCH) {
		let base = (cell + Vec2f(rng.uniform(0.1..0.9), rng.uniform(0.1..0.9))) * PATCH;
		let age = (rng.uniform(0.0..1.0) + t * rng.uniform(0.12..0.2)).fract();
		let a = rng.uniform(0.0..std::f32::consts::TAU) + t * rng.uniform(1.74..2.58);
		let (s, c) = a.sin_cos();
		let p = (base + Vec2f(0.56 * s, 0.36 * c)).vec3(level.height(base) + 4.6 * (1. - age));
		if !cam.visible(p, 0.2) {
			continue;
		}
		let (tilt, flip) = (a * 1.84).sin_cos();
		let u = Vec3f(c, s, 0.) * 0.061;
		let v = Vec3f(-s * tilt, c * tilt, flip) * 0.031;
		let color = rgb(*rng.choose(&PAPER).unwrap()) * (0.83 + 0.17 * tilt);
		let tint = color.vec4((age.min(1. - age) * 6.).min(0.85));
		for offset in [-u - v, u - v, u + v, -u - v, u + v, v - u] {
			effects.0.push(Vertex { pos: p + offset, tint, kind: 2., ..Vertex::default() });
		}
	}
}
