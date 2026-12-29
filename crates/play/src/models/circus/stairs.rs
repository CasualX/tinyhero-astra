//! A single flight, anchored on the middle tile of its uppermost row.
//! The checkerboard landing and the foot on the carpet both bow outwards.
use super::*;
use thcore::STOREY;

const MAPLE: u32 = 0xffb954;
const HONEY: u32 = 0xd07123;
const BERRY: u32 = 0xd6095e;
const INK: u32 = 0x401342;
const RUN: f32 = 2.;
const STEPS: usize = 5;
const RISE: f32 = STOREY / STEPS as f32;

pub(crate) fn stairs(m: &mut Mesh) {
	let origin = Vec3(0., -0.5, STOREY / RUN * 0.5);
	let first = m.triangles.len();
	// The dark riser tucks under a rolled, overhanging maple nose.
	// Keep the flat of each tread centered on the collision incline.
	for index in 0..STEPS {
		let end = index + 1 == STEPS;
		let y = index as f32 * RUN / STEPS as f32;
		let z = -(index as f32 + 0.5) * RISE;
		let cross = |i: usize| {
			let t = i as f32 / 6. - 1.;
			let bow = 1. - t * t;
			let width = if end { 1.39 } else { 1.32 };
			let back = Vec3(t * width, y - 0.025, z);
			let front = back + Y * (0.326 + bow * if end { 0.127 } else { 0.067 });
			[
				(back, MAPLE),
				(front, 0xffdc83),
				(front + Vec3(0., 0.059, -0.026), MAPLE),
				(front + Vec3(0., 0.083, -0.083), HONEY),
				(front + Vec3(0., 0.049, -0.13), INK),
				(front + Vec3(0., 0.005, -0.15), BERRY),
				(front + Vec3(0., 0.018, -0.24), 0x8e0849),
				(front + Vec3(0., 0., -RISE - 0.04), INK),
				(back - Z * (RISE + 0.04), INK),
			]
		};
		let mut a = cross(0);
		for i in 1..=12 {
			let b = cross(i);
			for k in 1..a.len() {
				m.quad([a[k - 1].0, b[k - 1].0, b[k].0, a[k].0], a[k - 1].1);
			}
			a = b;
		}
	}
	// Half-round landing, flush with the upper floor at its back.
	for i in 0..16 {
		let arc = |i| {
			let (s, c) = (PI * i as f32 / 16.).sin_cos();
			Vec3(1.34 * c, -0.31 * s, 0.021)
		};
		let (a, b) = (arc(i), arc(i + 1));
		m.triangle([Z * 0.021, b, a], MAPLE);
		m.quad([a, b, b * 1.04 - Z * 0.025, a * 1.04 - Z * 0.025], HONEY);
	}
	m.block(Vec3(0., 0.01, -0.135), Vec3(2.65, 0.08, 0.30), BERRY);

	// Sinuous solid cheeks with a blue inner stripe. Sweep the top rail
	// along the same curve so its ends curl down around the flight.
	for sign in [-1., 1.] {
		let section = |i: usize| {
			let t = i as f32 / 32.;
			let wave = (TAU * 2. * t).sin();
			let x = 1.29 + 0.060 * wave;
			let y = -0.11 + (RUN + 0.17) * t;
			let z = (-y / RUN).clamp(-1., 0.) * STOREY;
			let crown = z + 0.51 + 0.068 * wave - 0.27 * (2. * t - 1.).powi(10);
			let p = |dx, h| Vec3(sign * (x + dx), y, h);
			[
				(p(-0.115, z - 0.52), INK),
				(p(-0.115, crown - 0.22), BLUE),
				(p(-0.136, crown - 0.13), HONEY),
				(p(-0.139, crown - 0.067), MAPLE),
				(p(-0.078, crown - 0.015), 0xffda81),
				(p(0., crown), MAPLE),
				(p(0.097, crown - 0.029), HONEY),
				(p(0.171, crown - 0.12), 0xaa4523),
				(p(0.159, crown - 0.21), BERRY),
				(p(0.159, -STOREY - 0.02), INK),
			]
		};
		let mut a = section(0);
		for i in 1..=32 {
			let b = section(i);
			for k in 1..a.len() {
				m.quad([a[k - 1].0, a[k].0, b[k].0, b[k - 1].0], a[k - 1].1);
			}
			a = b;
		}
		for i in [0, 32] {
			let end = section(i);
			let p = end[5].0;
			ellipsoid(m, p - Z * 0.15, Vec3(0.156, 0.18, 0.15), MAPLE, 12, Finish::Timber);
			m.quad([end[0].0, end[2].0, end[7].0, end[9].0], BERRY);
		}
	}
	for v in m.triangles[first..].iter_mut().flatten() {
		v.pos += origin;
		if matches!(v.color, MAPLE | HONEY | 0xffdc83 | 0xffda81) {
			v.finish = Finish::Timber;
			v.uv = if v.pos.x.abs() > 1.12 { v.pos.xy() } else { Vec2f(v.pos.y + 0.3 * v.pos.z, v.pos.x) };
		}
	}
}
