//! A tiny sandstone oasis. The dinosaur on the shelf is the same mold as
//! the big one by the lagoon, with fewer segments on the round parts.
use super::*;

pub(super) fn toy(m: &mut Mesh) {
	dinosaur(m, 8);
}

fn dinosaur(m: &mut Mesh, segments: usize) {
	const JADE: u32 = 0x16b551;
	const LIME: u32 = 0x7be837;
	const CREAM: u32 = 0xffec94;
	const CORAL: u32 = 0xff3957;
	const INK: u32 = 0x25183f;
	let round = |m: &mut Mesh, p, r, color| ellipsoid(m, p, r, color, segments, Finish::Paint);

	// Curl the tail out to the side, tapering the dorsal plates to match.
	let rings = [
		(Vec3(0., -0.10, 0.39), 0.19),
		(Vec3(0.24, -0.19, 0.32), 0.16),
		(Vec3(0.42, -0.22, 0.34), 0.11),
		(Vec3(0.56, -0.20, 0.43), 0.077),
		(Vec3(0.64, -0.18, 0.57), 0.042),
		(Vec3(0.66, -0.15, 0.65), 0.013),
	];
	for (i, &(p, r)) in rings[1..5].iter().enumerate() {
		let plate = p + (Z - X * (0.25 * (i + 1) as f32)) * r;
		round(m, plate, Vec3(0.53, 0.35, 0.75) * r, CORAL);
	}
	let rim = |i: usize, k| {
		let (p, r) = rings[i];
		let axis = rings[(i + 1).min(5)].0 - rings[i.saturating_sub(1)].0;
		let up = axis.cross(Y).norm();
		let (sin, cos) = turn(k, segments).sin_cos();
		let normal = Y * sin + up * cos;
		let color = if cos < -0.45 { CREAM } else { JADE };
		Vertex { normal, ..Vertex::new(p + normal * r, color) }
	};
	for i in 0..5 {
		for j in 0..segments {
			let a = rim(i, j);
			let b = rim(i + 1, j);
			let c = rim(i + 1, j + 1);
			let d = rim(i, j + 1);
			m.triangles.extend([[a, b, c], [a, c, d]]);
		}
	}
	round(m, rings[5].0, Vec3f::dup(0.014), JADE);

	round(m, Vec3(0., -0.06, 0.43), Vec3(0.30, 0.27, 0.35), JADE);
	round(m, Vec3(-0.02, 0.11, 0.45), Vec3(0.211, 0.144, 0.276), CREAM);
	round(m, Vec3(-0.06, -0.035, 0.75), Vec3(0.196, 0.196, 0.266), JADE);
	round(m, Vec3(-0.06, 0.097, 0.737), Vec3(0.119, 0.091, 0.208), CREAM);
	for side in [-1., 1.] {
		round(m, Vec3(side * 0.18, -0.036, 0.242), Vec3(0.144, 0.17, 0.188), JADE);
		round(m, Vec3(side * 0.19, 0.063, 0.106), Vec3(0.16, 0.201, 0.106), LIME);
		for i in -1i32..=1 {
			let p = Vec3(side * 0.19 + i as f32 * 0.083, 0.226 - i.abs() as f32 * 0.032, 0.064);
			round(m, p, Vec3(0.043, 0.056, 0.048), CREAM);
		}
		let elbow = Vec3(side * 0.24, 0.097, 0.57);
		let paw = Vec3(side * 0.351, 0.185, if side < 0. { 0.718 } else { 0.488 });
		m.rod(elbow, paw, 0.078, JADE, segments);
		round(m, elbow, Vec3f::dup(0.087), JADE);
		round(m, paw, Vec3f::dup(0.098), LIME);
		for i in -1i32..=1 {
			let p = paw + Vec3(i as f32 * 0.054, 0.067, -side * (0.072 - 0.023 * i.abs() as f32));
			round(m, p, Vec3(0.031, 0.036, 0.042), LIME);
		}
	}

	// Set the eyes high and tilt the smile up so it reads from above too.
	let start = m.triangles.len();
	let head = Vec3(-0.11, 0.03, 1.005);
	for (y, z, r) in [
		(-0.198, -0.274, 0.091f32),
		(-0.211, -0.092, 0.11),
		(-0.217, 0.08, 0.12),
		(-0.131, 0.201, 0.121),
		(-0.015, 0.246, 0.087),
	] {
		round(m, head + Vec3(0., y, z), Vec3(0.59, 0.93, 1.) * r, CORAL);
	}
	round(m, head, Vec3(0.299, 0.232, 0.235), JADE);
	round(m, head + Vec3(0., 0.202, -0.11), Vec3(0.242, 0.184, 0.116), CREAM);
	round(m, head + Vec3(0., 0.246, -0.077), Vec3(0.245, 0.168, 0.092), 0x5c1634);
	round(m, head + Vec3(0., 0.371, -0.121), Vec3(0.107, 0.046, 0.037), 0xff4874);
	round(m, head + Vec3(0., 0.269, 0.019), Vec3(0.272, 0.184, 0.108), LIME);
	for side in [-1., 1.] {
		let eye = head + Vec3(side * 0.122, 0.166, 0.147);
		round(m, eye - Y * 0.041, Vec3(0.126, 0.10, 0.142), JADE);
		round(m, eye, Vec3(0.106, 0.101, 0.13), 0xfffcf4);
		let pupil = eye + Vec3(-side * 0.009, 0.081, 0.026);
		round(m, pupil, Vec3(0.067, 0.043, 0.091), 0x12679b);
		round(m, pupil + Y * 0.023 + Z * 0.01, Vec3(0.051, 0.03, 0.074), INK);
		m.light(0.45, |m| round(m, pupil + Vec3(-0.018, 0.047, 0.041), Vec3f::dup(0.022), 0xffffff));
		round(m, head + Vec3(side * 0.093, 0.393, 0.092), Vec3(0.027, 0.024, 0.018), 0x176233);
		round(m, head + Vec3(side * 0.245, 0.121, -0.019), Vec3(0.045, 0.05, 0.036), 0xff8353);
		m.lathe(head + Vec3(side * 0.166, 0.36, 0.), 6, &[(-0.123, 0., 0xfff8d7), (-0.049, 0.031, 0xfff8d7), (0., 0.023, 0)]);
	}
	let (s, c) = 0.19_f32.sin_cos();
	let tilt = |p: Vec3f| Vec3(p.x, c * p.y - s * p.z, s * p.y + c * p.z);
	for v in m.triangles[start..].iter_mut().flatten() {
		v.pos = head + tilt(v.pos - head);
		v.normal = tilt(v.normal);
	}
}

// A narrow chasm between wind-worn pillars, with a bright lip on each ledge.
fn mesa(m: &mut Mesh, x: f32, y: f32, width: f32, depth: f32, height: f32) {
	let start = m.triangles.len();
	m.lathe(
		O,
		13,
		&[
			(-0.02, 1., 0x9a3729),
			(0.12, 0.94, 0xce502a),
			(0.37, 0.87, 0xe37535),
			(0.425, 0.81, 0xffac5b),
			(0.45, 0.74, 0x943124),
			(0.51, 0.73, 0xb9412a),
			(0.74, 0.66, 0xeb692b),
			(0.815, 0.62, 0x913331),
			(0.868, 0.73, 0xda5b2e),
			(0.956, 0.695, 0xff9949),
			(1., 0.55, 0xffbd69),
			(1., 0., 0),
		],
	);
	for v in m.triangles[start..].iter_mut().flatten() {
		let p = v.pos;
		let ridge = (p.x * 5. + p.y * 3. + x * 2.).sin();
		let r = 1. + 0.08 * ridge;
		v.pos = Vec3(x + width * (p.x * r + 0.13 * p.z * x.sin()), y + depth * p.y * r, height * p.z + 0.048 * p.x);
		v.color = tint(v.color, 0.94 + 0.12 * ridge);
	}
}

fn lagoon(m: &mut Mesh) {
	let center = Vec3(-1.28, 0.40, 0.065);
	let edge = |i| {
		let a = turn(i, 43);
		let r = 1. + 0.072 * (4. * a).sin() + 0.033 * (9. * a).cos();
		radial(a) * r * Vec3(1.71, 0.835, 0.)
	};
	for i in 0..43 {
		let bank = |k| {
			let d = edge(k);
			[center + d * 1.11 - Z * 0.071, center + d * 1.043, center + d, center + d * 0.89, center + d * 0.62]
		};
		let a = bank(i);
		let b = bank(i + 1);
		for (j, color) in [0xb9672d, 0xffcb70, 0x68f9e3, 0x18cedc].into_iter().enumerate() {
			m.quad([a[j], b[j], b[j + 1], a[j + 1]], color);
		}
		m.triangle([center, a[4], b[4]], 0x108bd6);
	}

	// Individual strips curl over the edge with slightly different falls.
	let lip = Vec3(-1.39, -1.29, 1.75);
	let cross = |k: usize| {
		let x = k as f32 / 12. - 0.5;
		let swell = 0.038 * (x * 19.).sin();
		[
			lip + Vec3(x * 0.82, -0.49, -0.076),
			lip + Vec3(x * 0.92, 0.29, -0.004),
			lip + Vec3(x * 0.97, 0.65, 0.015 + swell),
			lip + Vec3(x, 0.917, -0.105 + swell),
			lip + Vec3(x * 0.98, 1.062 + swell, -0.345),
			lip + Vec3(x * 0.91, 1.197 + swell, -0.81),
			lip + Vec3(x * 0.87, 1.28 - swell, -1.41),
			lip + Vec3(x * 1.04, 1.42 + swell, -1.64),
		]
	};
	for i in 0..12 {
		let a = cross(i);
		let b = cross(i + 1);
		for (j, color) in [0x17a3d8, 0x29daed, 0x91fcfe, 0x55e6f4, 0x19bbee, 0x1999ed, 0x94fcfe].into_iter().enumerate() {
			let light = [0.98, 1.32, 0.90, 1.16, 1.07][i % 5];
			m.quad([a[j], b[j], b[j + 1], a[j + 1]], tint(color, light));
		}
		if i % 2 == 0 {
			let j = 4 + i % 3;
			let top = a[j] + Y * 0.026;
			let end = top + (a[j + 1] - a[j]) * (0.38 + 0.048 * i as f32);
			m.rod(top, end, 0.018, 0xa9ffff, 5);
		}
	}
	for i in 0..15 {
		let wave = (i as f32 * 2.8).cos();
		let p = Vec3(-1.94 + 0.077 * i as f32, 0.154 + 0.063 * wave, 0.17);
		ellipsoid(
			m,
			p,
			Vec3(0.126, 0.125, 0.122 + 0.046 * wave),
			if i % 3 == 0 { 0x8beefc } else { 0xdcfffc },
			6,
			Finish::Paint,
		);
		m.bead(p + Vec3(0.114 * wave, 0.09, 0.153 + 0.106 * wave), 0.031, 0.042, 0xecfeff, 5);
	}
	for i in 0..16 {
		let a = i as f32 * 2.4;
		let p = center + Vec3(1.19 * a.cos(), 0.55 * a.sin(), 0.012);
		let x = X * (0.117 + 0.038 * (5. * a).sin());
		let y = Y * 0.033;
		m.quad([p - x, p - y, p + x, p + y], 0x9ffff6);
		let arc = |k| Vec3(-1.39, 0.135, 0.073) + radial(turn(k, 32)) * Vec3(0.77, 0.36, 0.);
		m.rod(arc(i), arc(i + 1), 0.019, 0x68f9e3, 4);
	}
}

pub(super) fn build(m: &mut Mesh) {
	for (x, y, w, d, h) in [
		(-1.26, -1.31, 1.17, 0.95, 1.65),
		(-2.27, -1.48, 0.78, 0.87, 2.38),
		(-2.56, -0.796, 0.62, 0.73, 1.21),
		(-1.955, -0.56, 0.35, 0.51, 0.73),
		(-0.51, -1.52, 0.71, 0.83, 2.72),
		(-0.61, -0.68, 0.51, 0.635, 1.475),
		(0.24, -1.18, 0.93, 0.81, 0.968),
		(1.93, -1.46, 0.94, 0.84, 1.31),
		(2.66, -1.28, 0.86, 0.84, 0.71),
	] {
		mesa(m, x, y, w, d, h);
	}
	lagoon(m);
	let mut mascot = Mesh::default();
	dinosaur(&mut mascot, 15);
	place(m, &mascot, Vec3(1.37, -0.024, 0.), 2.435, 0.34);

	for (kind, items) in [
		(
			"palm",
			&[
				(-3.04, -1.28, 0., 0.93, 0.12),
				(-3.46, -0.48, 0., 0.61, 1.47),
				(-2.62, 0.49, 0., 0.38, 1.87),
				(2.75, -1.29, 0.64, 0.82, 2.45),
				(3.21, -0.74, 0., 0.702, 1.02),
				(3.48, 0.51, 0., 0.45, 2.978),
			][..],
		),
		(
			"bloom",
			&[
				(-3.42, 0.676, 0., 0.88, -0.5),
				(-0.315, 0.852, 0., 0.508, 1.5),
				(3.09, 0.71, 0., 0.751, 0.44),
				(-2.25, -1.45, 2.35, 0.452, 0.),
			],
		),
		(
			"fern",
			&[
				(-2.64, -0.31, 0., 0.92, 0.17),
				(-0.23, -0.62, 0., 0.94, 0.82),
				(2.43, 0.41, 0., 0.55, 0.),
				(-1.92, -0.57, 0.715, 0.44, 1.1),
				(-0.61, -0.68, 1.46, 0.57, 1.83),
				(-0.64, -1.56, 2.69, 0.487, 0.21),
			],
		),
	] {
		let model = jurassic::summit(kind);
		for &(x, y, z, scale, angle) in items {
			place(m, &model, Vec3(x, y, z), scale, angle);
		}
	}

	// Pebble banks and a clutch of speckled eggs by the dinosaur's feet.
	for (x, y, r) in [
		(-2.71, 0.886, 0.25),
		(-2.38, 1.107, 0.15),
		(-2.171, 1.154, 0.086),
		(-0.037, 0.587, 0.233),
		(0.14, 0.815, 0.14),
		(0.23, 1., 0.08),
		(3.48, 1.075, 0.23),
	] {
		jurassic::boulder(m, Vec3(x, y, r * 0.226), Vec3(1., 0.836, 0.78) * r, x, [0x823933, 0xb85727, 0xd97536, 0xffb05c]);
	}
	for (x, y, r) in [(2.421, 0.823, 0.208), (2.766, 0.931, 0.171), (2.528, 1.125, 0.126)] {
		let p = Vec3(x, y, r * 1.265);
		ellipsoid(m, p, Vec3(1., 1., 1.384) * r, 0xfff9d1, 10, Finish::Shell);
		for i in 0..6 {
			let a = turn(i, 6);
			let z = if i % 2 == 0 { 0.6 } else { 0.043 };
			let mark = p + (radial(a) * (0.90 - 0.18 * z) + Z * z) * r;
			m.bead(mark, r * 0.219, r * 0.26, 0x04b997, 7);
		}
	}
}
