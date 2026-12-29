//! Toys from the Games Gallery checkout display.
use super::*;

const WHITE: u32 = 0xfff8ea;
const INK: u32 = 0x171637;
const STEEL: u32 = 0x575886;
const SILVER: u32 = 0xbec6ed;
const CYAN: u32 = 0x5dfff6;
const BLUE: u32 = 0x1762dc;
const PINK: u32 = 0xff2889;
const RED: u32 = 0xe72738;
const BRASS: u32 = 0xffba24;

fn enamel(m: &mut Mesh, p: Vec3f, radius: Vec3f, color: u32) {
	ellipsoid(m, p, radius, color, 12, Finish::Paint);
}

// Chromium tin soldier in the conical party hat. One gripper is raised
// above the shoulder so its silhouette reads even from the far camera.
fn robot(m: &mut Mesh) {
	for s in [-1., 1.] {
		let p = X * (0.25 * s);
		m.lathe(
			p,
			10,
			&[
				(0.14, 0.19, BLUE),
				(0.28, 0.16, STEEL),
				(0.37, 0.16, SILVER),
				(0.60, 0.17, INK),
				(0.68, 0.15, BLUE),
				(1.01, 0.21, STEEL),
			],
		);
		enamel(m, p + Vec3(0., 0.08, 0.16), Vec3(0.25, 0.36, 0.16), RED);
		enamel(m, p + Z * 0.585, Vec3f::dup(0.19), WHITE);

		let shoulder = Vec3(s * 0.57, 0., 1.48);
		let elbow = Vec3(s * 0.99, if s > 0. { 0.04 } else { 0.21 }, 1.34);
		let wrist = if s > 0. { Vec3(1.11, 0.04, 1.89) } else { Vec3(-1.14, 0.62, 1.20) };
		let d = (wrist - elbow).norm();
		let side = d.cross(Y).norm();
		m.rod(shoulder, elbow, 0.117, STEEL, 9);
		m.rod(elbow, wrist, 0.139, SILVER, 9);
		enamel(m, shoulder, Vec3f::dup(0.214), WHITE);
		enamel(m, elbow, Vec3f::dup(0.163), BLUE);
		m.rod(wrist - d * 0.13, wrist, 0.174, BLUE, 10);
		m.rod(wrist, wrist + d * 0.12, 0.195, PINK, 10);
		for jaw in [-1., 1.] {
			let base = wrist + d * 0.07 + side * (0.08 * jaw);
			let hinge = wrist + d * 0.22 + side * (0.17 * jaw);
			m.rod(base, hinge, 0.074, INK, 6);
			m.rod(hinge, hinge + d * 0.154 - side * (jaw * 0.075), 0.058, STEEL, 6);
		}
	}
	m.lathe(
		O,
		16,
		&[
			(0.82, 0., STEEL),
			(0.90, 0.40, SILVER),
			(1.15, 0.56, WHITE),
			(1.20, 0.57, BLUE),
			(1.32, 0.57, SILVER),
			(1.55, 0.52, WHITE),
			(1.71, 0.39, STEEL),
			(1.74, 0.21, BLUE),
			(1.91, 0.21, INK),
		],
	);
	m.rod(Vec3(0., 0.43, 1.475), Vec3(0., 0.56, 1.475), 0.19, INK, 14);
	m.light(0.32, |m| m.rod(Vec3(0., 0.56, 1.475), Vec3(0., 0.58, 1.475), 0.153, PINK, 14));
	m.star(Vec3(0., 0.59, 1.475), 0.125, WHITE);

	let head = Z * 2.26;
	enamel(m, head, Vec3(0.544, 0.51, 0.51), SILVER);
	enamel(m, head + Y * 0.275 + Z * 0.073, Vec3(0.51, 0.30, 0.253), INK);
	for s in [-1., 1.] {
		let ear = head + X * (0.50 * s);
		m.rod(ear - X * (0.046 * s), ear + X * (0.069 * s), 0.183, BLUE, 12);
		m.rod(ear + X * (0.069 * s), ear + X * (0.103 * s), 0.102, BRASS, 8);
		let eye = head + Vec3(0.184 * s, 0.547, 0.101);
		m.light(0.85, |m| enamel(m, eye, Vec3(0.066, 0.046, 0.122), CYAN));
		m.rod(head + Vec3(0., 0.451, -0.215), head + Vec3(0.126 * s, 0.45, -0.157), 0.028, INK, 7);
	}
	m.lathe(
		Z * 2.58,
		16,
		&[
			(0., 0.45, STEEL),
			(0.042, 0.48, BRASS),
			(0.11, 0.46, BLUE),
			(0.37, 0.27, 0x369df9),
			(0.43, 0.23, BLUE),
			(0.70, 0.037, 0),
		],
	);
	m.light(0.44, |m| enamel(m, Z * 3.27, Vec3f::dup(0.10), PINK));
}

pub(super) fn toy(m: &mut Mesh) {
	miniature(m, O, 0.395, robot);
}

fn stack(m: &mut Mesh) {
	m.lathe(O, 24, &[(0., 1.02, STEEL), (0.052, 1.12, SILVER), (0.19, 1.12, WHITE), (0.26, 1.02, WHITE), (0.26, 0., 0)]);
	m.rod(Z * 0.24, Z * 2.45, 0.205, BRASS, 16);
	enamel(m, Z * 2.48, Vec3(0.22, 0.22, 0.15), WHITE);
	for (i, c) in [PINK, 0x833bef, 0x136bff, 0x23db70, 0xffdc16, 0xff7819].into_iter().enumerate() {
		let r = 1.01 - 0.10 * i as f32;
		let p = Z * (0.45 + i as f32 * 0.355);
		m.lathe(
			p,
			26,
			&[
				(-0.15, 0.23, tint(c, 0.72)),
				(-0.18, r - 0.18, tint(c, 0.77)),
				(-0.13, r - 0.055, c),
				(-0.065, r, c),
				(0.065, r, tint(c, 1.10)),
				(0.138, r - 0.056, tint(c, 1.20)),
				(0.18, r - 0.16, c),
				(0.18, 0.306, tint(c, 0.81)),
				(0.12, 0.23, tint(c, 0.67)),
				(-0.15, 0.23, 0),
			],
		);
	}
}

fn saucer(m: &mut Mesh) {
	// Stereo with twin slotted speakers, cassette door and piano keys.
	m.block(Z * 0.46, Vec3(2.40, 1.23, 0.80), STEEL);
	m.block(Z * 0.51, Vec3(2.45, 1.26, 0.67), SILVER);
	m.block(Vec3(0., 0.65, 0.44), Vec3(0.87, 0.06, 0.36), INK);
	m.block(Vec3(0., 0.69, 0.44), Vec3(0.65, 0.023, 0.21), STEEL);
	for side in [-1., 1.] {
		let reel = Vec3(side * 0.197, 0.71, 0.44);
		m.rod(reel, reel + Y * 0.022, 0.079, WHITE, 10);
		m.rod(reel, reel + Y * 0.028, 0.041, INK, 7);
		let speaker = Vec3(side * 0.82, 0.633, 0.50);
		m.block(speaker, Vec3(0.61, 0.046, 0.55), INK);
		for j in -2..=2 {
			m.block(speaker + Vec3(0., 0.04, j as f32 * 0.097), Vec3(0.53, 0.04, 0.051), 0x729ed9);
		}
	}
	for i in 0..6 {
		m.block(Vec3(0.14 * i as f32 - 0.35, 0.652, 0.736), Vec3(0.112, 0.095, 0.086), if i == 0 { RED } else { WHITE });
	}

	let center = Z * 1.59;
	m.lathe(
		center,
		32,
		&[
			(-0.54, 0., BLUE),
			(-0.40, 0.43, STEEL),
			(-0.23, 0.92, SILVER),
			(-0.10, 1.23, INK),
			(-0.032, 1.27, BLUE),
			(0.045, 1.27, SILVER),
			(0.23, 1.02, WHITE),
			(0.28, 0.77, STEEL),
			(0.34, 0.72, INK),
			(0.34, 0., 0),
		],
	);
	m.light(0.56, |m| m.lathe(center, 24, &[(-0.56, 0., CYAN), (-0.56, 0.36, CYAN), (-0.40, 0.39, 0)]));
	for i in 0..14 {
		let d = radial(turn(i, 14));
		let light = center + d * 1.14 + Z * 0.153;
		enamel(m, light, Vec3f::dup(0.135), STEEL);
		let c = [PINK, BRASS, CYAN][i % 3];
		m.light(0.75, |m| enamel(m, light + d * 0.042 + Z * 0.045, Vec3f::dup(0.108), c));
	}
	// Painted reflections on the dome and a tiny beacon.
	m.lathe(
		center,
		26,
		&[
			(0.34, 0.716, 0x44469f),
			(0.41, 0.703, 0x2868bf),
			(0.61, 0.63, 0x268fd3),
			(0.79, 0.50, 0x4bbff0),
			(0.91, 0.34, 0x97eaff),
			(0.99, 0.11, SILVER),
			(1., 0., 0),
		],
	);
	enamel(m, center + Vec3(-0.29, 0.424, 0.762), Vec3(0.142, 0.071, 0.081), WHITE);
	enamel(m, center + Vec3(-0.456, 0.421, 0.632), Vec3f::dup(0.049), WHITE);
	m.rod(center + Z * 0.97, center + Z * 1.29, 0.033, STEEL, 7);
	m.light(0.7, |m| enamel(m, center + Z * 1.30, Vec3f::dup(0.096), PINK));
}

fn hydrant(m: &mut Mesh) {
	const DARK: u32 = 0x941631;
	m.lathe(
		O,
		20,
		&[
			(0., 0.526, DARK),
			(0.084, 0.533, RED),
			(0.15, 0.50, DARK),
			(0.15, 0.405, RED),
			(0.23, 0.39, RED),
			(0.30, 0.319, RED),
			(1.092, 0.319, DARK),
			(1.13, 0.404, RED),
			(1.24, 0.399, DARK),
			(1.31, 0.355, BRASS),
			(1.43, 0.323, BRASS),
			(1.55, 0.205, 0xffdb40),
			(1.58, 0., 0),
		],
	);
	m.rod(Z * 1.53, Z * 1.68, 0.117, RED, 6);
	for i in 0..10 {
		let d = radial(turn(i, 10));
		m.rod(d * 0.46 + Z * 0.142, d * 0.46 + Z * 0.19, 0.037, SILVER, 6);
		m.rod(d * 0.363 + Z * 1.30, d * 0.30 + Z * 1.465, 0.032, 0xffda28, 6);
	}
	for d in [X, -X, Y] {
		let p = Z * if d == Y { 0.64 } else { 0.87 };
		m.rod(p, p + d * 0.49, 0.163, RED, 12);
		m.rod(p + d * 0.45, p + d * 0.53, 0.217, DARK, 14);
		m.rod(p + d * 0.53, p + d * 0.57, 0.184, SILVER, 14);
		m.rod(p + d * 0.57, p + d * 0.59, 0.141, BLUE, 14);
		m.rod(p + d * 0.59, p + d * 0.64, 0.075, INK, 6);
	}
}

// Relief letters and inlaid face panels share the same local axes.
fn alphabet(m: &mut Mesh) {
	let center = Z * 0.59;
	m.block(center, Vec3f::dup(1.18), 0xffc575);
	for (normal, across, up, paint, letter) in
		[(Y, X, Z, RED, "B"), (X, -Y, Z, BLUE, "A"), (-X, Y, Z, BLUE, "C"), (Z, X, -Y, 0x9333da, "D")]
	{
		let first = m.triangles.len();
		m.block(Y * 0.59, Vec3(1.18, 0.056, 1.18), paint);
		m.block(Y * 0.62, Vec3(0.975, 0.018, 0.975), WHITE);
		lettering(m, Y * 0.629, letter, 0.114, Y, paint);
		for v in m.triangles[first..].iter_mut().flatten() {
			v.pos = center + normal * v.pos.y + across * v.pos.x + up * v.pos.z;
		}
	}
}

pub(super) fn spinning_top(m: &mut Mesh) {
	let origin = Vec3(0., 0., 0.436);
	let axis = Vec3(0.46, 0., 0.888);
	let ray = |i| Y.cross(axis) * turn(i, 24).cos() + Y * turn(i, 24).sin();
	let profile = [(-0.355, 0.069), (-0.085, 0.49), (0., 0.56), (0.12, 0.50), (0.227, 0.35), (0.37, 0.12)];
	for i in 0..24 {
		let c = [RED, BRASS, BLUE][i / 2 % 3];
		for (j, pair) in profile.windows(2).enumerate() {
			let at = |d: Vec3f, k: usize| origin + axis * pair[k].0 + d * pair[k].1;
			m.quad(
				[at(ray(i), 0), at(ray(i + 1), 0), at(ray(i + 1), 1), at(ray(i), 1)],
				if j == 0 { tint(c, 0.72) } else { c },
			);
		}
	}
	m.rod(origin - axis * 0.44, origin + axis * 0.414, 0.095, STEEL, 10);
	m.rod(origin - axis * 0.062, origin + axis * 0.041, 0.57, BLUE, 24);
	m.rod(origin + axis * 0.348, origin + axis * 0.612, 0.111, 0x38d678, 10);
}

fn die(m: &mut Mesh, color: u32, values: [usize; 3]) {
	let center = Z * 0.35;
	let face = |normal: Vec3f, corner: Vec3f| center + normal * 0.35 + corner * 0.297;
	for (axis, u, v, value) in [(Z, X, Y, values[0]), (Y, Z, X, values[1]), (X, Y, Z, values[2])] {
		for sign in [-1., 1.] {
			let n = axis * sign;
			let a = u * sign;
			m.quad([-a - v, a - v, a + v, v - a].map(|d| face(n, d)), color);
			for edge in [u, -u] {
				let t = n.cross(edge);
				m.quad([face(n, edge - t), face(edge, n - t), face(edge, n + t), face(n, edge + t)], color);
			}
			let count = if sign < 0. { 7 - value } else { value };
			for (i, (x, y)) in [(-1., -1.), (1., 1.), (-1., 1.), (1., -1.), (-1., 0.), (1., 0.)].into_iter().enumerate() {
				if i < count / 2 * 2 {
					let p = center + n * 0.349 + (u * x + v * y) * 0.176;
					m.rod(p, p + n * 0.009, 0.067, WHITE, 9);
				}
			}
			if count % 2 == 1 {
				m.rod(center + n * 0.349, center + n * 0.358, 0.072, WHITE, 9);
			}
		}
	}
	for a in [X, -X] {
		for b in [Y, -Y] {
			for c in [Z, -Z] {
				let mut points = [face(a, b + c), face(b, a + c), face(c, a + b)];
				if a.cross(b).dot(c) < 0. {
					points.swap(1, 2);
				}
				m.triangle(points, color);
			}
		}
	}
}

pub(super) fn build(m: &mut Mesh) {
	// Narrow chamfers keep the glossy floor legible at grazing angles.
	for y in 0..6 {
		for x in 0..12 {
			let center = Vec3(0.64 * (x as f32 - 5.5), 0.64 * (y as f32 - 3.2), 0.);
			let c = if (x + y) % 2 == 0 { 0x212245 } else { 0xede7fa };
			let corners = [-X - Y, X - Y, X + Y, Y - X];
			let top = corners.map(|d| center + d * 0.308 + Z * 0.024);
			m.quad(top, c);
			for i in 0..4 {
				let j = (i + 1) % 4;
				m.quad([center + corners[i] * 0.32, center + corners[j] * 0.32, top[j], top[i]], tint(c, 0.72));
			}
		}
	}
	for (x, y, angle, scale, model) in [
		(-2.61, -1.05, 0., 1., stack as fn(&mut Mesh)),
		(-0.12, -1.02, -0.07, 0.98, saucer),
		(2.42, -0.88, 0.075, 0.985, robot),
		(-2.83, 0.57, 0.39, 0.97, alphabet),
		(-1.11, 0.69, -0.15, 0.97, hydrant),
		(0.49, 0.75, -0.25, 1., spinning_top),
		(2.95, 0.68, -0.36, 1., |m| die(m, RED, [5, 3, 1])),
		(2.01, 0.90, 0.18, 0.78, |m| die(m, BLUE, [2, 6, 3])),
	] {
		let mut piece = Mesh::default();
		model(&mut piece);
		place(m, &piece, Vec3(x, y, 0.024), scale, angle);
	}
}
