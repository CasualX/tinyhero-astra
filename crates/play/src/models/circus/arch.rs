//! Walk-through clown face, centered between floor tiles 111 and 112.
//! The openings under the brows and inside the white lip are hollow.
use super::*;

const FACE: u32 = 0xffc28d;
const WHITE: u32 = 0xfff9ef;
const ROUGE: u32 = 0xf91328;
const GREEN: u32 = 0x45e813;

fn hair(m: &mut Mesh, base: Vec3f, dir: Vec3f, length: f32, color: u32) {
	let sideways = dir.cross(Y);
	oval(m, base, Vec3f::dup(0.31), 0x32b939);
	let tip = base + dir * length - sideways * 0.16 + Y * 0.16;
	let edge = |j| {
		let (s, c) = turn(j, 8).sin_cos();
		base + (sideways * c + Y * s) * 0.27
	};
	for j in 0..8 {
		m.triangle([edge(j), edge(j + 1), tip], if j < 4 { color } else { 0x18a328 });
	}
}

fn face(m: &mut Mesh) {
	for sign in [-1., 1.] {
		let x = X * sign;
		let p = |u, v, w| x * u + Y * v + Z * w;
		for i in 0..8 {
			let a = (i as f32 + 0.5) * PI / 16.;
			let dir = x * a.sin() + Z * a.cos();
			hair(m, p(a.sin() * 1.95, 0.04, 0.40 + a.cos() * 1.64), dir, if i % 2 == 0 { 0.78 } else { 0.55 }, GREEN);
		}
		for i in 0..8 {
			hair(m, p(2.01, 0.28, 0.56 - i as f32 * 0.39), x * 0.91 + Z * 0.43, 0.79, 0x5df625);
		}
		// Forehead, temples and the ridge below the eye socket.
		sweep(
			m,
			&[
				(p(0., 0., 1.61), 0.52, 0.62),
				(p(0.54, 0., 1.62), 0.54, 0.63),
				(p(1.06, 0., 1.51), 0.51, 0.56),
				(p(1.47, 0., 1.28), 0.46, 0.55),
				(p(1.69, 0., 0.93), 0.43, 0.55),
				(p(1.77, 0., 0.51), 0.40, 0.54),
				(p(1.61, 0., -0.18), 0.47, 0.55),
			],
			FACE,
		);
		oval(m, p(0.88, 0., 0.02), Vec3(1., 0.53, 0.34), FACE);
		// A gold rim outlines each cutout even against the carpet.
		sweep(
			m,
			&[
				(p(0.45, 0.27, 0.49), 0.082, 0.093),
				(p(0.55, 0.33, 0.91), 0.085, 0.095),
				(p(0.84, 0.39, 1.12), 0.083, 0.095),
				(p(1.14, 0.40, 1.08), 0.083, 0.095),
				(p(1.36, 0.37, 0.91), 0.081, 0.095),
				(p(1.43, 0.36, 0.68), 0.082, 0.094),
				(p(1.35, 0.33, 0.38), 0.082, 0.095),
				(p(1.06, 0.32, 0.21), 0.079, 0.091),
				(p(0.75, 0.37, 0.18), 0.08, 0.09),
			],
			0xffb636,
		);
		// Drooping green eyebrows, tapered at both ends.
		sweep(
			m,
			&[
				(p(0.25, 0.48, 1.31), 0.04, 0.04),
				(p(0.36, 0.53, 1.37), 0.26, 0.27),
				(p(0.60, 0.55, 1.43), 0.39, 0.36),
				(p(0.95, 0.55, 1.42), 0.40, 0.38),
				(p(1.29, 0.54, 1.30), 0.36, 0.33),
				(p(1.54, 0.52, 1.09), 0.30, 0.28),
				(p(1.65, 0.45, 0.87), 0.19, 0.17),
				(p(1.66, 0.39, 0.75), 0.025, 0.025),
			],
			GREEN,
		);
		sweep(
			m,
			&[
				(p(0.30, 0.60, 0.39), 0.13, 0.14),
				(p(0.53, 0.60, 0.45), 0.178, 0.178),
				(p(0.72, 0.58, 0.36), 0.18, 0.18),
				(p(0.80, 0.55, 0.18), 0.16, 0.17),
				(p(0.79, 0.49, 0.025), 0.105, 0.11),
			],
			0xf20b21,
		);

		// The cheeks flare around the mouth and narrow at the feet.
		sweep(
			m,
			&[
				(p(1.51, 0., 0.47), 0.24, 0.38),
				(p(1.54, 0., 0.04), 0.52, 0.57),
				(p(1.58, 0., -0.58), 0.59, 0.65),
				(p(1.63, 0., -1.40), 0.58, 0.64),
				(p(1.56, 0., -2.14), 0.55, 0.59),
				(p(1.49, 0., -2.71), 0.46, 0.48),
				(p(1.40, 0., -3.02), 0.38, 0.43),
				(p(1.29, 0., -3.37), 0.24, 0.35),
			],
			WHITE,
		);
		sweep(
			m,
			&[
				(p(1.33, 0.38, 0.04), 0.05, 0.06),
				(p(1.46, 0.49, -0.18), 0.23, 0.20),
				(p(1.62, 0.48, -0.58), 0.36, 0.32),
				(p(1.64, 0.47, -1.12), 0.45, 0.41),
				(p(1.64, 0.46, -1.49), 0.44, 0.42),
				(p(1.62, 0.45, -1.91), 0.385, 0.36),
				(p(1.60, 0.37, -2.36), 0.27, 0.30),
				(p(1.54, 0.26, -2.68), 0.12, 0.15),
				(p(1.46, 0.24, -2.86), 0.041, 0.042),
			],
			ROUGE,
		);
		sweep(
			m,
			&[
				(p(0., 0.61, -0.23), 0.13, 0.15),
				(p(0.33, 0.62, -0.19), 0.14, 0.15),
				(p(0.75, 0.63, -0.09), 0.15, 0.16),
				(p(1.04, 0.64, -0.13), 0.15, 0.17),
				(p(1.22, 0.67, -0.32), 0.15, 0.17),
				(p(1.28, 0.68, -0.65), 0.155, 0.165),
				(p(1.18, 0.69, -1.40), 0.14, 0.16),
				(p(1.19, 0.68, -1.88), 0.13, 0.15),
				(p(1.35, 0.63, -2.36), 0.13, 0.15),
				(p(1.32, 0.59, -2.70), 0.14, 0.15),
				(p(1.13, 0.51, -2.96), 0.16, 0.17),
				(p(0.97, 0.36, -3.46), 0.16, 0.17),
			],
			WHITE,
		);
	}
	oval(m, Z * 0.98, Vec3(0.52, 0.60, 1.13), FACE);
	let nose = Vec3(0., 0.84, 0.54);
	let start = m.triangles.len();
	let profile: [_; 13] = std::array::from_fn(|i| {
		let (s, c) = (PI * i as f32 / 12.).sin_cos();
		(-c * 0.56, s.max(0.) * 0.56, 0xff0a22)
	});
	m.lathe(nose, 24, &profile);
	for v in m.triangles[start..].iter_mut().flatten() {
		v.normal = (v.pos - nose).norm();
	}
	m.light(0.45, |m| oval(m, nose + Vec3(-0.17, 0.462, 0.264), Vec3(0.095, 0.048, 0.083), 0xffcbad));
}

pub(crate) fn arch(m: &mut Mesh) {
	let center = X * 0.5;
	let start = m.triangles.len();
	tilt(m, center + Z * 2.60, 33., face);
	// The tilted head sits below the top of the tent roofs.
	for v in m.triangles[start..].iter_mut().flatten() {
		v.pos.z *= 0.89;
		v.normal.z /= 0.89;
	}
	// A low, split tongue forms a mat across the continuous carpet.
	let mat = center + Y * 1.52;
	oval(m, mat, Vec3(1.02, 1.15, 0.027), 0xa40957);
	for s in [-1., 1.] {
		oval(m, mat + X * s * 0.36 + Z * 0.01, Vec3(0.59, 1.05, 0.043), 0xff2694);
		m.contact(mat + X * s * 1.5, 0.83, 0.81);
	}
	oval(m, mat + Y * 0.76 + Z * 0.016, Vec3(0.84, 0.37, 0.033), 0xff409b);
}
