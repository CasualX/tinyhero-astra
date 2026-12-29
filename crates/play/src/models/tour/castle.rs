//! Fairy Tale Trail. The keep, gate and drawbridge use the same masonry
//! and timberwork as the full-sized level, with islands cut to fit the moat.
use super::*;
use crate::models::fairy::{bridge, castle};

const STONE: u32 = 0xb9b5d2;
const SLATE: u32 = 0x665d83;
const IVORY: u32 = 0xffefcf;
const BLUE: u32 = 0x296cc5;
const RED: u32 = 0xe82039;
const INK: u32 = 0x221b45;
const TURF: f32 = 0.31;

// A contour of foam just proud of the water, a jagged rock face and
// grass spilling over the rim. A squarer profile supports the corner towers.
fn island(m: &mut Mesh, center: Vec2f, size: Vec2f, h: f32, square: bool) {
	let n = if square { 36 } else { 22 };
	let section = |i: usize| {
		let angle = turn(i % n, n);
		let dir = radial(angle).xy();
		let wave = (angle * 5. + center.x).cos() + 0.51 * (angle * 9. - center.y).sin();
		let extent = if square { (dir.x.powi(6) + dir.y.powi(6)).powf(-1. / 6.) } else { 1. };
		let d = size * dir * (extent + wave * 0.053);
		let at = |r: f32, z| (center + d * r).vec3(z);
		let fall = 0.07 * (angle * 7. + center.x).sin();
		[at(1.09, 0.009), at(1., 0.014), at(0.94 + fall, h * 0.53), at(0.87, h * (0.78 + fall)), at(0.79, h)]
	};
	let mut a = section(0);
	for i in 1..=n {
		let b = section(i);
		let rock = [0x775067, 0x926660, 0xb47762, 0x987274, 0x654e64][i % 5];
		for (j, color) in [0x65e7f9, rock, tint(rock, 1.25), 0x389540].into_iter().enumerate() {
			m.quad([a[j], b[j], b[j + 1], a[j + 1]], color);
		}
		m.triangle([a[4], b[4], center.vec3(h)], 0x74c648);
		a = b;
	}
}

// Clustered crowns, with red apples and shaded branches visible below.
fn apple_tree(m: &mut Mesh, base: Vec3f, scale: f32) {
	miniature(m, base, scale, |m| {
		m.lathe(O, 7, &[(-0.02, 0.14, 0x753324), (0.16, 0.083, 0x8e4a29), (0.72, 0.053, 0)]);
		for i in 0..5 {
			let dir = radial(turn(i, 5) + 0.44);
			let p = dir * 0.217 + Z * if i % 2 == 0 { 0.69 } else { 0.78 };
			m.rod(Z * 0.33, p, 0.041, 0x783822, 5);
			let leaf = [0x45b42e, 0x6acd36, 0x248b38, 0x43ac2b, 0x76ce30][i];
			ellipsoid(m, p, Vec3(0.25, 0.24, 0.26), leaf, 7, Finish::Leaf);
			if i != 3 {
				m.bead(p + dir * 0.215 - Z * 0.072, 0.065, 0.075, RED, 6);
			}
		}
		ellipsoid(m, Z * 0.94, Vec3(0.35, 0.33, 0.32), 0x89d739, 8, Finish::Leaf);
	});
}

fn round_tower(m: &mut Mesh, foot: Vec3f, height: f32) {
	let p = foot + Z * height;
	m.lathe(
		p,
		16,
		&[
			(-height, 0.34, SLATE),
			(0.13 - height, 0.34, STONE),
			(0.22 - height, 0.28, 0xaba7c3),
			(-0.25, 0.28, SLATE),
			(-0.17, 0.34, BLUE),
			(-0.09, 0.34, GOLD),
			(-0.06, 0.34, STONE),
			(0., 0.35, SLATE),
			(0., 0., 0),
		],
	);
	for i in 0..8 {
		let out = radial(turn(i, 8));
		let u = Z.cross(out) * 0.072;
		let a = p + out * 0.35;
		let b = p + out * 0.212;
		let up = Z * 0.15;
		let rim = [a - u, a + u, b + u, b - u];
		for j in 0..4 {
			let k = (j + 1) % 4;
			m.quad([rim[j], rim[k], rim[k] + up, rim[j] + up], STONE);
		}
		m.quad(rim.map(|v| v + up), IVORY);
		if i % 2 == 0 {
			let q = p + out * 0.284 - Z * 0.57;
			m.quad([q - u, q + u, q + u + Z * 0.16, q - u + Z * 0.16], INK);
			m.triangle([q - u + Z * 0.16, q + u + Z * 0.16, q + Z * 0.24], INK);
			m.light(0.6, |m| {
				let p = q + out * 0.006 + Z * 0.024;
				let u = u * 0.4;
				m.quad([p - u, p + u, p + u + Z * 0.13, p - u + Z * 0.13], LIGHT);
			});
		}
	}
}

fn keep(m: &mut Mesh) {
	let front = Vec3(0., -0.07, TURF);
	m.block(front + Vec3(0., -0.69, 0.36), Vec3(2.84, 1.64, 0.74), 0x918aa8);
	// Offset alternate courses and put a cap on each stone in the wall walk.
	for i in 0..7 {
		m.block(front + Vec3(i as f32 * 0.34 - 1.02, -1.39, 0.794), Vec3(0.33, 0.21, 0.124), STONE);
		m.block(front + Vec3(i as f32 * 0.34 - 1.02, -1.39, 0.876), Vec3(0.31, 0.24, 0.04), IVORY);
	}
	for side in [-1., 1.] {
		for i in 0..6 {
			for j in 0..4 {
				let d = i as f32 * 0.12 + 0.066;
				let offset = (j as f32 - 1.5 + 0.4 * (i % 2) as f32) * 0.28;
				let block = front + Vec3(1.43 * side, offset - 0.69, d);
				let stone = [STONE, 0xacaac8, 0xc8bfd2][(i + j) % 3];
				m.block(block, Vec3(0.055, 0.273, 0.114), stone);
				if j < 3 {
					m.block(front + Vec3((1.05 + offset) * side, 0.129, d), Vec3(0.266, 0.039, 0.114), stone);
				}
			}
		}
		let p = front + X * (1.38 * side);
		let rear = p - Y * 1.38;
		round_tower(m, p, 1.01);
		round_tower(m, rear, 1.54);
		miniature(m, rear + Z * 1.54, 0.35, |m| castle::pennant(m, O, 1.62));
		let wall = p - Y * 0.69;
		m.block(wall + Z * 0.79, Vec3(0.25, 1.26, 0.12), BLUE);
		for i in 0..4 {
			m.block(wall + Vec3(0., i as f32 * 0.245 - 0.37, 0.91), Vec3(0.23, 0.14, 0.16), STONE);
		}
		let banner = front + Vec3(0.945 * side, 0.168, 0.70);
		let end = banner - Z * 0.39;
		m.rod(banner - X * 0.15, banner + X * 0.15, 0.024, GOLD, 6);
		m.quad([banner - X * 0.116, banner + X * 0.116, end + X * 0.116, end - X * 0.116], RED);
		m.triangle([end - X * 0.116, end + X * 0.116, end - Z * 0.10], 0xbb1232);
		m.star(banner + Vec3(0., 0.008, -0.196), 0.091, GOLD);
	}

	// Storybook keep with a tall, tiered violet roof and a brass finial.
	let keep = Vec3(0., -1.08, 1.55);
	m.lathe(keep, 14, &[(-0.57, 0.48, SLATE), (-0.45, 0.48, STONE), (-0.1, 0.36, STONE), (0., 0.36, 0)]);
	miniature(m, keep, 0.48, |m| castle::turret(m, O));
	miniature(m, keep + Z * 1.18, 0.35, |m| castle::pennant(m, O, 1.45));

	gatehouse(m, front);
}

// The gatehouse in the playfield stands over a movable door. Close it
// with a recessed blue double gate and riveted brass straps here.
fn gatehouse(m: &mut Mesh, front: Vec3f) {
	let gate = front + Z * 1.07;
	m.block(gate - Z * 0.48, Vec3(1.52, 0.258, 0.98), SLATE);
	miniature(m, gate, 0.275, |m| castle::gatehouse(m, O));
	let sill = front + Y * 0.155;
	for i in 0..10 {
		let x = (i as f32 - 4.5) * 0.083;
		let h = 0.83 + 0.244 * (1. - (x / 0.425).powi(2)).sqrt();
		m.block(sill + Vec3(x, 0., h * 0.5), Vec3(0.078, 0.015, h), if i % 2 == 0 { BLUE } else { 0x26458d });
	}
	for sign in [-1., 1.] {
		let leaf = sill + Vec3(0.21 * sign, 0.023, 0.);
		for z in [0.26, 0.67] {
			m.block(leaf + Z * z, Vec3(0.37, 0.024, 0.05), INK);
			for dx in [-0.13, 0.13] {
				m.bead(leaf + Vec3(dx, 0.021, z), 0.025, 0.025, GOLD, 6);
			}
		}
		m.bead(sill + Vec3(0.082 * sign, 0.038, 0.47), 0.04, 0.047, GOLD, 7);
	}
}

pub(super) fn build(m: &mut Mesh) {
	island(m, Vec2f(0., -0.8), Vec2f(1.99, 1.32), TURF, true);
	keep(m);
	for side in [-1., 1.] {
		island(m, Vec2f(side * 2.98, -0.90), Vec2f(0.84, 1.27), 0.3, false);
		island(m, Vec2f(side * 2.51, 0.75), Vec2f(0.81, 0.58), 0.23, false);
		for (x, y, s) in [(2.79, -1.34, 1.22), (3.24, -0.65, 0.86), (2.76, -0.49, 0.72)] {
			apple_tree(m, Vec3(side * x, y, 0.3), s + 0.12 * side);
		}
		apple_tree(m, Vec3(side * 2.7, 0.75, 0.23), 0.63 - 0.10 * side);

		// Side crossings run diagonally to the orchard islands.
		miniature(m, Vec3(side * 1.98, 0.45, 0.32), 0.153, |m| {
			let start = m.triangles.len();
			bridge(m, O, 2, 4., -2.20);
			let (s, c) = side.sin_cos();
			for v in m.triangles[start..].iter_mut().flatten() {
				let q = v.pos;
				v.pos = Vec3(q.x * c + q.y * s, q.y * c - q.x * s, q.z);
			}
		});
		for (x, y, z) in [(2.41, -0.79, 0.3), (3.36, -1.13, 0.3), (2.93, -0.20, 0.3), (2.99, 0.59, 0.23), (2.49, 1.02, 0.23)] {
			let p = Vec3(side * x, y, z);
			ellipsoid(m, p, Vec3(0.16, 0.13, 0.18), 0x25843a, 6, Finish::Leaf);
			ellipsoid(m, p - X * 0.12, Vec3(0.119, 0.1, 0.12), 0x50ac33, 6, Finish::Leaf);
			for i in 0..3 {
				m.bead(p + radial(turn(i, 3)) * 0.089 + Z * 0.14, 0.037, 0.045, [0xff7595, IVORY, GOLD][i], 5);
			}
		}
	}
	miniature(m, Vec3(0., 0.816, 0.316), 0.171, |m| bridge(m, O, 4, 3.8, -1.95));
	m.block(Vec3(0., 1.34, 0.14), Vec3(0.65, 0.24, 0.28), SLATE);
	m.block(Vec3(0., 1.43, 0.216), Vec3(0.62, 0.14, 0.072), STONE);
	for (x, y) in
		[(-3.55, 0.9), (-3.28, 0.16), (-1.35, 0.91), (-0.86, 0.64), (0.85, 0.87), (1.4, 1.21), (3.5, 0.81), (3.12, 1.24)]
	{
		for (dx, dy, w) in [(0., 0., 0.27), (0.09, 0.07, 0.13)] {
			let p = Vec3(x + dx, y + dy, 0.015);
			let a = X * (w * 0.51);
			let b = Y * (w * 0.092);
			m.quad([p - a, p - b, p + a, p + b], 0xc0ffff);
		}
	}
}

// Turned wooden guards in red shakos, blue trousers and white gloves.
pub(super) fn toy(m: &mut Mesh) {
	for side in [-1., 1.] {
		let foot = X * (side * 0.094);
		m.lathe(
			foot,
			10,
			&[(0.01, 0.076, INK), (0.166, 0.076, GOLD), (0.19, 0.078, 0x1678dd), (0.40, 0.098, BLUE), (0.48, 0.075, 0)],
		);
		ellipsoid(m, foot + Vec3(0., 0.043, 0.054), Vec3(0.085, 0.143, 0.054), INK, 10, Finish::Leather);
		let shoulder = Vec3(0.19 * side, 0., 0.715);
		let cuff = Vec3(0.253 * side, 0.045, 0.45);
		m.rod(shoulder, cuff, 0.065, 0x1979ca, 9);
		m.rod(cuff, cuff + Z * 0.06, 0.074, GOLD, 9);
		ellipsoid(m, cuff - Z * 0.039, Vec3(0.074, 0.071, 0.078), IVORY, 9, Finish::Paint);
		m.bead(shoulder, 0.088, 0.053, GOLD, 10);
	}
	m.lathe(
		O,
		16,
		&[
			(0.375, 0., INK),
			(0.375, 0.207, RED),
			(0.43, 0.207, INK),
			(0.493, 0.19, 0xed2742),
			(0.697, 0.158, RED),
			(0.75, 0.171, INK),
			(0.78, 0.126, GOLD),
			(0.805, 0.11, 0),
		],
	);
	m.block(Vec3(0., 0.193, 0.46), Vec3(0.11, 0.032, 0.068), GOLD);
	for z in [0.54, 0.61, 0.68] {
		m.bead(Vec3(0., 0.253 - z * 0.13, z), 0.026, 0.026, GOLD, 8);
	}
	ellipsoid(m, Z * 0.923, Vec3(0.181, 0.171, 0.179), 0xffbd8c, 14, Finish::Paint);
	for side in [-1., 1.] {
		m.bead(Vec3(0.177 * side, 0., 0.92), 0.035, 0.053, 0xe68c62, 7);
		ellipsoid(m, Vec3(0.073 * side, 0.155, 0.936), Vec3(0.018, 0.015, 0.033), INK, 7, Finish::Paint);
		m.bead(Vec3(0.112 * side, 0.133, 0.886), 0.026, 0.025, 0xe45549, 7);
		ellipsoid(m, Vec3(0.042 * side, 0.159, 0.867), Vec3(0.048, 0.026, 0.019), 0x6e3327, 7, Finish::Paint);
	}
	m.bead(Vec3(0., 0.174, 0.9), 0.038, 0.036, 0xff986b, 8);
	ellipsoid(m, Vec3(0., 0.112, 1.031), Vec3(0.195, 0.138, 0.027), INK, 12, Finish::Paint);
	m.lathe(
		O,
		16,
		&[
			(1.015, 0.18, INK),
			(1.06, 0.183, GOLD),
			(1.084, 0.183, RED),
			(1.268, 0.199, GOLD),
			(1.297, 0.199, RED),
			(1.316, 0.174, RED),
			(1.316, 0., 0),
		],
	);
	m.star(Vec3(0., 0.193, 1.171), 0.088, GOLD);
	let rifle = Vec3(-0.34, 0.02, 0.);
	m.rod(rifle + Z * 0.03, rifle + Z * 0.65, 0.042, 0x8c4128, 8);
	m.rod(rifle + Z * 0.64, rifle + Z * 1.12, 0.027, INK, 8);
	m.rod(rifle + Z * 1.08, rifle + Z * 1.12, 0.036, GOLD, 8);
	m.lathe(rifle, 6, &[(1.12, 0.043, 0xb3cde5), (1.33, 0., 0)]);
}
