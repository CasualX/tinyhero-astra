//! A tabletop arcade stick built on the old octagonal island in 5-2.
use super::*;

const GASKET: u32 = 0x12142a;
const CASE: u32 = 0x30418a;
const CHROME: u32 = 0xb9dbef;
const RED: u32 = 0xe51639;

pub(crate) fn cabinet(m: &mut Mesh) {
	// Roll the two shell halves over the lip of a dark control panel.
	let profile = [
		(-0.02, 0.96, GASKET),
		(0.18, 0.96, METAL),
		(0.25, 1., CASE),
		(0.39, 1., GASKET),
		(0.45, 0.995, PORCELAIN),
		(0.54, 1., 0xc3caea),
		(1.09, 1., 0x727ba6),
		(1.13, 0.99, CASE),
		(1.21, 0.99, BLUE),
		(1.31, 1., CASE),
		(1.53, 1., 0x5266ac),
		(1.65, 0.975, CHROME),
		(1.67, 0.954, GASKET),
		(1.67, 0.91, MINT),
		(1.67, 0.899, 0x212449),
		(1.67, 0., 0),
	];
	let base = thcore::Arcade::BASE;
	for i in 0..8 {
		let a = base[i];
		let b = base[(i + 1) % 8];
		for pair in profile.windows(2) {
			let [(z, s, color), (h, t, _)] = [pair[0], pair[1]];
			let lo = [(a * s).vec3(z), (b * s).vec3(z)];
			let hi = [(a * t).vec3(h), (b * t).vec3(h)];
			if t == 0. {
				m.triangle([lo[0], lo[1], hi[0]], color);
			} else {
				m.light(if color == MINT { 0.64 } else { 0. }, |m| m.quad([lo[0], lo[1], hi[1], hi[0]], color));
			}
		}
		// Recessed cooling slots on the long facets.
		let u = (b - a).norm().vec3(0.);
		let n = u.cross(Z);
		for k in -4..=4 {
			let p = ((a + b) * 0.5).vec3(0.82) + u * (k as f32 * 0.215) + n * 0.009;
			let (x, y) = (u * 0.057, Z * 0.15);
			m.quad([p - x - y, p + x - y, p + x + y, p - x + y], GASKET);
		}
		let screw = (a * 0.853).vec3(1.67);
		m.rod(screw, screw + Z * 0.034, 0.096, CHROME, 10);
		m.block(screw + Z * 0.035, Vec3(0.129, 0.034, 0.012), INK);
	}
	// Screen-printed racing stripes. Keep clear of the beveled rim.
	for (y, c) in [(2.50, PINK), (2.81, ORANGE), (3.12, GOLD)] {
		let x = 5.78 - y;
		m.quad([Vec3(-x, y, 1.678), Vec3(x, y, 1.678), Vec3(x - 0.24, y + 0.24, 1.678), Vec3(-x + 0.24, y + 0.24, 1.678)], c);
	}
	for i in -1..=1 {
		let p = Vec3(i as f32 * 0.58, -3.22, 1.69);
		m.block(p, Vec3(0.48, 0.23, 0.05), GASKET);
		m.light(0.75, |m| m.block(p + Z * 0.038, Vec3(0.39, 0.135, 0.041), if i == 0 { PINK } else { MINT }));
	}
	let base = Vec3(-1.78, 0., 1.67);
	m.lathe(
		base,
		40,
		&[
			(0., 1.53, GASKET),
			(0.06, 1.51, CHROME),
			(0.115, 1.44, METAL),
			(0.115, 1.31, GASKET),
			(0.11, 1.20, 0x3c3a59),
			(0.22, 1.06, 0x151128),
			(0.27, 0.86, GASKET),
			(0.36, 0.97, 0x443f5c),
			(0.43, 0.94, 0x251d31),
			(0.48, 0.66, GASKET),
			(0.55, 0.76, 0x494667),
			(0.63, 0.71, 0x1e1a35),
			(0.67, 0.45, INK),
			(0.76, 0.49, METAL),
			(0.81, 0.39, GASKET),
			(0.81, 0., 0),
		],
	);
	for u in [X, Y, -X, -Y] {
		let q = base + u * 1.68 + Z * 0.014;
		let v = u.cross(Z) * 0.226;
		m.light(0.35, |m| m.triangle([q - v, q + v, q + u * 0.30], MINT));
	}
	let shaft = base + Z * 0.71;
	let knob = shaft + Vec3(-0.43, -0.32, 2.1);
	m.rod(shaft, knob, 0.252, CHROME, 20);
	m.rod(shaft.lerp(knob, 0.4), knob, 0.31, GASKET, 20);
	// A smooth lacquered ball with the reflection of a long ceiling tube.
	let start = m.triangles.len();
	m.lathe(
		knob,
		40,
		&(0..=20)
			.map(|i| {
				let angle = PI * i as f32 / 20.;
				(-1.11 * angle.cos(), 1.11 * angle.sin().max(0.), RED)
			})
			.collect::<Vec<_>>(),
	);
	for v in m.triangles[start..].iter_mut().flatten() {
		let n = (v.pos - knob).norm();
		v.normal = n;
		v.finish = Finish::Candy;
		let shine = n.dot(Vec3(-0.41, 0.12, 0.904)).max(0.);
		v.color = if shine > 0.975 {
			0xffddd0
		} else if shine > 0.93 {
			0xff7370
		} else {
			tint(RED, 0.76 + 0.38 * n.z)
		};
	}
	for (x, y, color) in [(1.27, -0.87, GOLD), (2.98, -0.51, MINT), (0.90, 0.87, PINK), (2.58, 1.21, BLUE)] {
		let p = Vec3(x, y, 1.67);
		m.lathe(
			p,
			32,
			&[
				(0., 0.858, GASKET),
				(0.08, 0.824, METAL),
				(0.13, 0.79, CHROME),
				(0.14, 0.74, GASKET),
				(0.14, 0.66, tint(color, 0.62)),
				(0.31, 0.66, color),
				(0.39, 0.61, tint(color, 1.22)),
				(0.414, 0.56, color),
				(0.397, 0.42, color),
				(0.37, 0., 0),
			],
		);
	}
}

// Round the twelve edges and clip the corners of a single resin die.
// Each face uses the same local coordinates for its ivory inlays.
pub(crate) fn die(m: &mut Mesh, red: bool) {
	let case = if red { 0xd21643 } else { 0xffeed6 };
	let ink = if red { 0xfff8dd } else { INK };
	let center = Z * 0.88;
	for (axis, u, v, num) in
		[(Z, X, Y, if red { 5 } else { 3 }), (Y, X, -Z, if red { 3 } else { 1 }), (X, Y, Z, if red { 1 } else { 5 })]
	{
		for sign in [-1., 1.] {
			let n = axis * sign;
			let p = center + n * 0.88;
			let q = u * 0.755;
			let r = v * 0.755;
			m.quad([p - q - r, p + q - r, p + q + r, p - q + r], case);
			for side in [-1., 1.] {
				let a = p + q * side;
				let b = center + n * 0.755 + u * (0.88 * side);
				m.quad([a - r, a + r, b + r, b - r], tint(case, 1.12));
			}
			let count = if sign > 0. { num } else { 7 - num };
			for i in -1..=1 {
				for j in -1..=1 {
					let corner = i != 0 && j != 0;
					let pip = match count {
						1 => i == 0 && j == 0,
						2 => corner && i == j,
						3 => i == j,
						4 => corner,
						5 => corner || i == 0 && j == 0,
						_ => i != 0,
					};
					if pip {
						let dot = p + (u * i as f32 + v * j as f32) * 0.46;
						m.rod(
							dot - n * 0.008,
							dot + n * 0.012,
							if count == 1 { 0.227 } else { 0.141 },
							if !red && count == 1 { RED } else { ink },
							14,
						);
					}
				}
			}
		}
	}
	for i in [-1., 1.] {
		for j in [-1., 1.] {
			for k in [-1., 1.] {
				let v = Vec3(i, j, k);
				let p = center + v * 0.755;
				m.triangle([p + X * (0.125 * i), p + Y * (0.125 * j), p + Z * (0.125 * k)], case);
			}
		}
	}
}

pub(crate) fn chips(m: &mut Mesh, count: usize, color: u32) {
	for j in 0..count {
		let p = Z * (j as f32 * 0.224);
		let shade = tint(color, 0.65);
		m.lathe(
			p,
			40,
			&[
				(0., 0.93, shade),
				(0.035, 0.98, color),
				(0.187, 0.98, shade),
				(0.224, 0.94, color),
				(0.224, 0.704, PORCELAIN),
				(0.224, 0.662, shade),
				(0.201, 0.62, color),
				(0.201, 0., 0),
			],
		);
		for i in 0..10 {
			let a = turn(i, 10) + j as f32 * 0.22;
			let u = radial(a);
			let v = u.cross(Z) * 0.09;
			let inside = p + u * 0.76 + Z * 0.228;
			let outside = p + u * 0.986 + Z * 0.228;
			m.quad([inside - v, inside + v, outside + v, outside - v], PORCELAIN);
			m.quad([outside - v, outside + v, outside + v - Z * 0.205, outside - v - Z * 0.205], PORCELAIN);
		}
	}
	if count > 0 {
		let p = Z * (count as f32 * 0.224 - 0.017);
		let point = |i| p + radial(turn(i, 10) - PI / 2.) * if i % 2 == 0 { 0.495 } else { 0.25 };
		for i in 0..10 {
			m.triangle([point(i), point(i + 1), p], PORCELAIN);
		}
	}
}

pub(crate) fn pit_stop(m: &mut Mesh) {
	for i in 0..3 {
		let p = Z * (i as f32 * 0.61);
		m.lathe(
			p,
			36,
			&[
				(0., 0.93, GASKET),
				(0.085, 1.08, 0x353048),
				(0.15, 1.12, INK),
				(0.261, 1.12, GASKET),
				(0.31, 1.089, INK),
				(0.36, 1.12, 0x29233e),
				(0.48, 1.12, 0x443c53),
				(0.578, 1.05, INK),
				(0.61, 0.977, if i == 2 { GOLD } else { INK }),
				(0.61, 0.927, 0x242238),
				(0.61, 0.73, GASKET),
				(0.534, 0.641, INK),
				(0.515, 0.641, METAL),
				(0.515, 0., 0),
			],
		);
	}
	m.rod(Z * 1.72, Z * 4.29, 0.075, CHROME, 10);
	m.bead(Z * 4.29, 0.115, 0.12, GOLD, 10);
	// A checkered fabric pennant trailing from the hub.
	let point = |x: usize, y: usize| {
		let t = x as f32 * 0.21;
		Vec3(t, 0.16 * (t * 3.1).sin(), 4.18 - y as f32 * 0.27 - 0.11 * t + 0.12 * (t * 3.1).sin())
	};
	for i in 0..8 {
		for j in 0..4 {
			let color = if (i + j) % 2 == 0 { PORCELAIN } else { INK };
			m.quad([point(i, j), point(i + 1, j), point(i + 1, j + 1), point(i, j + 1)], color);
		}
	}
}
