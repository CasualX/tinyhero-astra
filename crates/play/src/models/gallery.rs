use super::*;
pub(crate) mod arcade;
mod battery;
mod buoy;
pub(crate) mod crab;
mod eight_ball;
mod race_car;
mod robot;
pub(crate) mod saucer;
mod slinky;
mod spinning_top;
mod truck;
pub(crate) use battery::battery;
pub(crate) use buoy::buoy;
pub(crate) use eight_ball::eight_ball;
pub(crate) use race_car::race_car;
pub(crate) use robot::robot;
pub(crate) use slinky::slinky;
pub(crate) use spinning_top::spinning_top;
pub(crate) use truck::truck;

const INK: u32 = 0x191838;
const METAL: u32 = 0x525589;
const PORCELAIN: u32 = 0xe7eeff;
const MINT: u32 = 0x2dffdc;
const PINK: u32 = 0xff379b;
const ORANGE: u32 = 0xff6a24;
const BLUE: u32 = 0x3f79ec;

pub(crate) fn beach_ball(m: &mut Mesh) {
	let center = Z * 0.50;
	let first = m.triangles.len();
	ellipsoid(m, center, Vec3f::dup(0.54), PORCELAIN, 20, Finish::Candy);
	let tilt = |q: Vec3f| Vec3(q.x, 0.8 * q.y - 0.6 * q.z, 0.6 * q.y + 0.8 * q.z);
	let ball = &mut m.triangles[first..];
	let colors = [0xfff8eb, 0xff241a, 0x174dff, 0xffcc11, 0x16bd53];
	let panel = ball.len() / colors.len();
	for (section, color) in ball.chunks_mut(panel).zip(colors) {
		for v in section.iter_mut().flatten() {
			v.pos = center + tilt(v.pos - center);
			v.normal = tilt(v.normal);
			v.color = tint(color, 0.87 + v.normal.z * 0.13);
		}
	}
	m.bead(center + Vec3(0., -0.32, 0.42), 0.096, 0.068, PORCELAIN, 10);
	m.contact(O, 0.73, 0.74);
}

pub(crate) fn pail(m: &mut Mesh) {
	// A tapered, open pail tipped into the sand, its spade alongside.
	let mut shell = Mesh::default();
	shell.lathe(
		O,
		20,
		&[
			(-0.54, 0., 0x1548c1),
			(-0.54, 0.34, BLUE),
			(-0.47, 0.37, 0x1548c1),
			(-0.12, 0.40, PORCELAIN),
			(0.03, 0.42, BLUE),
			(0.41, 0.466, 0x1645ca),
			(0.42, 0.50, BLUE),
			(0.50, 0.51, 0x88cfff),
			(0.54, 0.45, 0x1b3399),
			(-0.46, 0.31, INK),
			(-0.46, 0., 0),
		],
	);
	let along = Vec3(-0.6, 0.8, 0.);
	let side = Vec3(0.8, 0.6, 0.);
	m.part(&shell, Z * 0.40, 1., |p| side * p.x + Z * p.y + along * p.z);
	let grip = Vec3(0.99, -0.18, 0.08);
	let scoop = grip + along * 0.78;
	m.rod(grip, scoop, 0.045, BLUE, 8);
	for sign in [-1., 1.] {
		m.rod(grip - along * 0.15 + side * (0.11 * sign), grip, 0.034, BLUE, 6);
	}
	let bar = grip - along * 0.15;
	m.rod(bar - side * 0.11, bar + side * 0.11, 0.039, BLUE, 6);
	m.quad(
		[scoop - side * 0.085, scoop + side * 0.085, scoop + side * 0.15 + along * 0.25, scoop - side * 0.15 + along * 0.25],
		BLUE,
	);
	m.contact(O, 0.76, 0.66);
}

fn display_robot(m: &mut Mesh) {
	m.lathe(O, 8, &[(-0.15, 0.45, INK), (0.14, 0.45, METAL), (0.24, 0.36, INK), (0.58, 0.36, METAL), (0.60, 0., 0)]);
	m.block(Z * 0.81, Vec3(0.94, 0.70, 0.73), BLUE);
	m.block(Z * 0.82 + Y * 0.36, Vec3(0.62, 0.07, 0.32), INK);
	for (i, c) in [MINT, GOLD, PINK].into_iter().enumerate() {
		m.light(0.95, |m| m.block(Vec3((i as f32 - 1.) * 0.18, 0.40, 0.82), Vec3(0.14, 0.027, 0.20), c));
	}
	for sign in [-1., 1.] {
		let p = Vec3(sign * 0.54, 0., 0.93);
		let q = Vec3(sign * 0.78, 0.12, if sign > 0. { 1.50 } else { 0.52 });
		m.bead(p, 0.21, 0.21, PORCELAIN, 7);
		m.rod(p, q, 0.127, METAL, 6);
		m.bead(q, 0.19, 0.20, ORANGE, 6);
	}
	// The screen and neon eyes are angled up toward the player.
	let pivot = Z * 1.23;
	let first = m.triangles.len();
	m.block(Z * 1.55, Vec3(1.11, 0.80, 0.82), PORCELAIN);
	m.block(Z * 1.55 + Y * 0.425, Vec3(0.94, 0.134, 0.62), INK);
	for sign in [-1., 1.] {
		m.light(1., |m| m.block(Vec3(sign * 0.215, 0.503, 1.58), Vec3(0.13, 0.056, 0.29), MINT));
		let p = X * (sign * 0.51) + Z * 1.55;
		m.rod(p, p + X * (sign * 0.12), 0.265, BLUE, 9);
		m.rod(p, p + X * (sign * 0.16), 0.183, ORANGE, 9);
	}
	m.light(0.77, |m| m.block(Vec3(0., 0.503, 1.39), Vec3(0.22, 0.044, 0.047), MINT));
	let (s, c) = 0.47f32.sin_cos();
	for v in m.triangles[first..].iter_mut().flatten() {
		let p = v.pos - pivot;
		v.pos = pivot + Vec3(p.x, p.y * c - p.z * s, p.z * c + p.y * s);
	}
	let tip = Vec3(-0.36, -0.41, 2.52);
	m.rod(Vec3(-0.15, -0.25, 1.77), tip, 0.041, INK, 5);
	m.light(0.85, |m| m.bead(tip, 0.14, 0.15, PINK, 7));
}

fn launch_pad(m: &mut Mesh) {
	m.lathe(O, 12, &[(-0.18, 1.29, INK), (0.21, 1.29, METAL), (0.33, 1.18, INK), (0.33, 0., 0)]);
	m.light(0.9, |m| {
		for i in 0..12 {
			let a = radial(turn(i, 12));
			let b = radial(turn(i + 1, 12));
			let base = Z * 0.34;
			m.quad([base + a * 1.08, base + b * 1.08, base + b * 1.14, base + a * 1.14], if i % 3 == 0 { PINK } else { MINT });
		}
	});
	m.light(0.26, |m| {
		m.lathe(
			O,
			12,
			&[
				(0.34, 0.51, METAL),
				(0.56, 0.36, INK),
				(0.78, 0.38, BLUE),
				(1.07, 0.57, PORCELAIN),
				(1.63, 0.73, PORCELAIN),
				(2.28, 0.68, BLUE),
				(2.42, 0.64, ORANGE),
				(2.89, 0.49, 0xff9632),
				(3.36, 0.24, ORANGE),
				(3.61, 0., 0),
			],
		)
	});
	for i in 0..3 {
		let dir = radial(turn(i, 3) - PI / 2.);
		let edge = Z.cross(dir) * 0.12;
		let corners = [dir * 0.37 + Z * 0.71, dir * 0.93 + Z * 0.35, dir * 1.06 + Z * 0.89, dir * 0.65 + Z * 1.75];
		for sign in [-1., 1.] {
			m.light(0.32, |m| m.quad(corners.map(|p| p + edge * sign), ORANGE));
		}
		for j in 0..4 {
			let a = corners[j];
			let b = corners[(j + 1) % 4];
			m.quad([a - edge, b - edge, b + edge, a + edge], 0xdb3728);
		}
		m.bead(dir * 0.94 + Z * 0.41, 0.20, 0.14, INK, 6);
	}
	// Raised porthole with two concentric rims.
	let center = Z * 1.83;
	m.rod(center, center + Y * 0.79, 0.43, INK, 12);
	m.rod(center + Y * 0.79, center + Y * 0.84, 0.36, GOLD, 12);
	m.light(0.68, |m| m.rod(center + Y * 0.84, center + Y * 0.89, 0.30, BLUE, 12));
	m.light(1., |m| m.star(center + Y * 0.9, 0.25, MINT));
}

fn joystick(m: &mut Mesh) {
	m.block(Z * 0.17, Vec3(1.04, 0.97, 0.59), INK);
	m.block(Z * 0.44, Vec3(1.06, 0.99, 0.15), METAL);
	m.light(0.7, |m| m.block(Z * 0.34, Vec3(1.05, 0.98, 0.06), PINK));
	let p = Vec3(-0.19, -0.054, 0.49);
	m.lathe(p, 8, &[(0., 0.238, INK), (0.155, 0.14, BLUE), (0.163, 0., 0)]);
	let knob = p + Vec3(-0.09, -0.06, 0.53);
	m.rod(p, knob, 0.087, PORCELAIN, 7);
	m.bead(knob, 0.21, 0.23, 0xee2940, 9);
	m.bead(knob + Vec3(-0.089, -0.077, 0.16), 0.061, 0.054, PORCELAIN, 5);
	for i in 0..2 {
		let p = Vec3(0.26, i as f32 * 0.35 - 0.18, 0.50);
		m.rod(p, p + Z * 0.08, 0.16, INK, 8);
		m.light(0.7, |m| m.rod(p + Z * 0.07, p + Z * 0.138, 0.124, if i == 0 { MINT } else { GOLD }, 8));
	}
}

pub(super) fn build(m: &mut Mesh, kind: PropKind) {
	match kind {
		PropKind::Tree => display_robot(m),
		PropKind::Rock => joystick(m),
		PropKind::Landmark => launch_pad(m),
		PropKind::Bush => {
			let p = Z * 0.19;
			m.block(p, Vec3(0.79, 0.44, 0.23), INK);
			m.block(p + Z * 0.16, Vec3(0.71, 0.33, 0.10), METAL);
			for i in 0..4 {
				let color = if i == 3 { PINK } else { MINT };
				m.light(0.69, |m| m.block(Vec3(i as f32 * 0.158 - 0.237, 0., 0.42), Vec3(0.112, 0.25, 0.056), color));
			}
			m.block(Z * 0.065, Vec3(0.54, 0.36, 0.19), BLUE);
		}
		PropKind::Lamp => {
			m.lathe(
				O,
				7,
				&[
					(-0.1, 0.23, INK),
					(0.22, 0.23, METAL),
					(0.33, 0.13, BLUE),
					(0.83, 0.13, INK),
					(0.87, 0.21, INK),
					(0.92, 0.21, MINT),
					(1.32, 0.21, INK),
					(1.42, 0.21, BLUE),
					(1.46, 0., 0),
				],
			);
			m.light(0.99, |m| m.lathe(O, 7, &[(0.97, 0.217, MINT), (1.28, 0.217, 0)]));
			m.light(0.89, |m| m.bead(Z * 1.46, 0.08, 0.10, PINK, 6));
		}
		_ => unreachable!(),
	}
}

pub(super) fn detail(m: &mut Mesh, variant: usize) {
	// Keep the circuit board quieter than the lit buttons and pickups.
	const TRACK: u32 = 0x459caf;
	const DIODE: u32 = 0xcd4ca3;
	match variant {
		0 => {
			for i in 0..3 {
				let p = X * (i as f32 - 1.) * 0.102;
				m.block(p + Z * 0.025, Vec3(0.061, 0.086, 0.15 - i as f32 * 0.034), TRACK);
			}
		}
		1 => {
			m.lathe(O, 6, &[(-0.036, 0.11, METAL), (0.045, 0.11, INK), (0.045, 0., 0)]);
			m.light(0.26, |m| m.lathe(O, 6, &[(0.045, 0.067, DIODE), (0.058, 0.068, DIODE), (0.058, 0., 0)]));
		}
		2 => {
			m.block(Z * 0.035, Vec3(0.29, 0.24, 0.138), INK);
			m.block(Z * 0.121, Vec3(0.16, 0.16, 0.043), METAL);
			for sign in [-1., 1.] {
				m.quad(
					[
						X * 0.14 * sign - Y * 0.12 + Z * 0.062,
						X * 0.14 * sign + Y * 0.12 + Z * 0.062,
						X * 0.18 * sign + Y * 0.12,
						X * 0.18 * sign - Y * 0.12,
					],
					GOLD,
				);
			}
		}
		_ => {
			m.lathe(O, 5, &[(-0.05, 0.10, BLUE), (0.056, 0.071, INK), (0.08, 0.09, 0)]);
			m.light(0.32, |m| m.bead(Z * 0.093, 0.077, 0.045, 0xe89952, 5));
		}
	}
}
