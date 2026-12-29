use super::*;
mod book;
pub(crate) mod bridge;
pub(crate) mod cannon;
pub(crate) mod castle;
pub(crate) mod terrace;
pub(crate) use book::storybook;
pub(crate) use bridge::bridge;

const MOON: u32 = 0x80f6fb;
const SHADE: u32 = 0x312a64;
const STONE: u32 = 0xaf91ce;
const PLUM: u32 = 0x7d36b1;

// A clipped, bevelled stone. The two half-axes lie in the exposed face,
// so the same profile works for both the coping and the courses below it.
pub(crate) fn stone(m: &mut Mesh, p: Vec3f, u: Vec3f, v: Vec3f, depth: f32, color: u32, seed: u32) {
	let n = u.cross(v).norm();
	let chip = |i| 0.14 + ((seed >> i) & 7u32) as f32 * 0.055;
	let rim = [
		-u + v * (chip(0) - 1.),
		u * (chip(3) - 1.) - v,
		u * (1. - chip(6)) - v,
		u + v * (chip(9) - 1.),
		u + v * (1. - chip(12)),
		u * (1. - chip(15)) + v,
		u * (chip(18) - 1.) + v,
		-u + v * (1. - chip(21)),
	];
	let face = rim.map(|r| Vertex::new(p + r * 0.79 + n * depth, color));
	let base = rim.map(|r| Vertex::new(p + r, tint(color, 0.47)));
	for i in 0..8 {
		let j = (i + 1) % 8;
		m.triangles.push([base[i], base[j], face[j]]);
		m.triangles.push([base[i], face[j], face[i]]);
	}
	for i in 1..7 {
		m.triangles.push([face[0], face[i], face[i + 1]]);
	}
}

// Wide, luminous gills and raised flecks on the cap.
fn mushroom(m: &mut Mesh, p: Vec3f, size: f32, color: u32, big: bool) {
	let rings = if big { 12 } else { 6 };
	m.lathe(
		p,
		rings,
		&[
			(-0.15, 0.31 * size, STONE),
			(0.23 * size, 0.31 * size, 0xefbfda),
			(1.11 * size, 0.17 * size, 0xc283ce),
			(1.38 * size, 0.39 * size, 0xc283ce),
		],
	);
	m.light(0.6, |m| {
		m.lathe(
			p,
			rings,
			&[(1.37 * size, 0.16 * size, 0xff86d7), (1.54 * size, 1.05 * size, 0xffc7eb), (1.63 * size, 1.10 * size, 0)],
		)
	});
	m.lathe(
		p,
		rings,
		&[
			(1.63 * size, 1.10 * size, color),
			(1.94 * size, 0.92 * size, tint(color, 1.14)),
			(2.28 * size, 0.54 * size, tint(color, 1.29)),
			(2.42 * size, 0., 0),
		],
	);
	if big {
		m.light(0.55, |m| {
			for i in 0..10 {
				let dir = radial(turn(i, 10));
				let mark = if i % 2 == 0 { dir * 0.91 + Z * 1.94 } else { dir * 0.52 + Z * 2.28 };
				m.bead(p + mark * size, 0.159 * size, 0.090 * size, 0xffcfeb, 5);
			}
			m.bead(p + Z * (size * 2.4), 0.17 * size, 0.058 * size, 0xffcfeb, 6);
		});
	}
}

fn quartz(m: &mut Mesh, p: Vec3f, axis: Vec3f, r: f32, color: u32) {
	for i in 0..5 {
		let dir = radial(turn(i, 5)) * r;
		let next = radial(turn(i + 1, 5)) * r;
		let face = tint(color, [1.01, 0.84, 1.1, 0.74, 0.95][i]);
		m.quad([p + dir, p + next, p + axis + next, p + axis + dir], face);
		m.light(0.57, |m| m.triangle([p + axis + dir, p + axis + next, p + axis * 1.37], tint(face, 1.22)));
	}
}

fn tower(m: &mut Mesh, p: Vec3f, r: f32, h: f32) {
	m.lathe(
		p,
		10,
		&[
			(-0.21, r * 1.15, SHADE),
			(0.21, r * 1.15, 0x8065ad),
			(0.31, r, STONE),
			(h - 0.31, r, 0x7867b3),
			(h - 0.19, r * 1.19, GOLD),
			(h - 0.12, r * 1.19, SHADE),
			(h, r * 1.51, PLUM),
			(h + 0.58 * r, r * 1.02, 0xae4ad2),
			(h + 2.42 * r, 0., 0),
		],
	);
	m.light(0.58, |m| m.bead(p + Z * (h + 2.39 * r), 0.21 * r, 0.27 * r, GOLD, 7));
	for i in 0..5 {
		let dir = radial(turn(i, 5) + 0.31);
		let base = p + Z * (h - 0.31 - 1.42 * r);
		// Dark recess and a slender lit arch on alternating facets.
		let side = Z.cross(dir);
		let mut window = |depth: f32, w: f32, color: u32, glow: f32| {
			let a = base + dir * (r * depth);
			let b = a + Z * (0.62 * r);
			let side = side * (r * w);
			m.light(glow, |m| {
				m.quad([a - side, a + side, b + side, b - side], color);
				m.triangle([b - side, b + side, b + Z * (r * 0.29)], color);
			});
		};
		window(0.97, 0.255, SHADE, 0.);
		window(0.993, 0.166, LIGHT, 0.93);
	}
}

fn castle(m: &mut Mesh) {
	m.lathe(O, 10, &[(-0.24, 1.27, SHADE), (0.37, 1.14, 0x8364b3), (0.45, 0.97, STONE), (0.45, 0., 0)]);
	m.block(Z * 0.83, Vec3(1.61, 1.26, 1.28), STONE);
	m.block(Z * 1.39, Vec3(1.70, 1.33, 0.19), GOLD);
	for sign in [-1., 1.] {
		tower(m, Vec3(sign * 0.79, 0.38, 0.), 0.36, 1.70);
	}
	tower(m, -Y * 0.31, 0.56, 2.11);
	let peak = Z * 3.46 - Y * 0.31;
	m.rod(peak, peak + Z * 0.66, 0.036, GOLD, 5);
	let tip = peak + Vec3(0.79, -0.36, 0.46);
	let fold = peak + Vec3(0.37, -0.22, 0.48);
	m.quad([peak + Z * 0.25, peak + Z * 0.66, fold + Z * 0.19, fold - Z * 0.14], 0xe8367c);
	m.triangle([fold + Z * 0.19, fold - Z * 0.14, tip], 0xfc70a0);
	for i in -1..=1 {
		m.block(Vec3(i as f32 * 0.29, 0.55, 1.53), Vec3(0.18, 0.17, 0.28), STONE);
	}
	let base = Y * 0.67 + Z * 0.59;
	m.block(base, Vec3(0.63, 0.14, 0.82), SHADE);
	m.rod(base + Z * 0.36, base + Z * 0.36 + Y * 0.07, 0.315, SHADE, 10);
	m.light(0.75, |m| m.star(base + Z * 0.31 + Y * 0.082, 0.245, MOON));
}

pub(super) fn build(m: &mut Mesh, kind: PropKind) {
	match kind {
		PropKind::Tree => {
			mushroom(m, O, 1., 0xc0379a, true);
			mushroom(m, Vec3(0.31, 0.29, 0.), 0.32, PLUM, false);
		}
		PropKind::Bush => {
			mushroom(m, -X * 0.155, 0.24, 0xb954de, false);
			mushroom(m, X * 0.16 + Y * 0.11, 0.17, 0xf360ab, false);
		}
		PropKind::Rock => {
			m.bead(O, 0.68, 0.54, 0x6a559e, 7);
			m.light(0.17, |m| {
				quartz(m, -Z * 0.05, Vec3(0.14, -0.26, 1.03), 0.33, 0x57b8ec);
				quartz(m, -X * 0.089, Vec3(-0.48, 0.14, 0.64), 0.26, 0x8679eb);
				quartz(m, Y * 0.22, Vec3(0.31, 0.23, 0.58), 0.228, 0x63e5d8);
			});
		}
		PropKind::Lamp => {
			m.lathe(
				O,
				7,
				&[
					(-0.16, 0.24, SHADE),
					(0.19, 0.24, GOLD),
					(0.26, 0.14, PLUM),
					(0.71, 0.12, GOLD),
					(0.87, 0.23, SHADE),
					(0.87, 0., 0),
				],
			);
			m.lamp(Z * 1.13, 0xff8138);
			m.light(1., |m| m.bead(Z * 1.13, 0.26, 0.36, 0xffcb64, 6));
			m.lathe(O, 7, &[(1.36, 0.26, GOLD), (1.43, 0.26, PLUM), (1.73, 0., 0)]);
		}
		PropKind::Landmark => castle(m),
		_ => unreachable!(),
	}
}
