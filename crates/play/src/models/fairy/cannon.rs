//! Toy artillery in the middle halls. The barrels, wheel rims and rolls
//! of paper caps use the same turned profile on different axes.
use super::*;

const IRON: u32 = 0x332d46;
const STEEL: u32 = 0x8889a3;
const BRASS: u32 = 0xf6a947;
const RED: u32 = 0xf42338;

fn turned(m: &mut Mesh, p: Vec3f, axis: Vec3f, profile: &[(f32, f32, u32)]) {
	let start = m.triangles.len();
	m.lathe(O, 16, profile);
	let u = axis.cross(Z).norm();
	let v = axis.cross(u);
	for vert in m.triangles[start..].iter_mut().flatten() {
		let q = vert.pos;
		vert.pos = p + u * q.x + v * q.y + axis * q.z;
	}
}

fn wheel(m: &mut Mesh, p: Vec3f) {
	turned(
		m,
		p,
		Y,
		&[
			(-0.1, 0.368, 0x85482a),
			(-0.1, 0.49, IRON),
			(-0.078, 0.535, STEEL),
			(0.08, 0.535, BRASS),
			(0.117, 0.49, 0xc56a32),
			(0.117, 0.38, 0x8e4625),
			(-0.1, 0.368, 0),
		],
	);
	for i in 0..8 {
		let (s, c) = turn(i, 8).sin_cos();
		let d = X * c + Z * s;
		m.rod(p + d * 0.095, p + d * 0.41, 0.053, 0xe29248, 5);
	}
	m.rod(p - Y * 0.14, p + Y * 0.15, 0.168, IRON, 9);
	m.rod(p - Y * 0.18, p + Y * 0.19, 0.105, BRASS, 8);
}

pub(crate) fn artillery(gun: &thcore::Cannon) -> Mesh {
	let mut mesh = Mesh::default();
	cannon(&mut mesh, gun.facing, gun.cork);
	mesh
}

fn cannon(m: &mut Mesh, sign: f32, cork: bool) {
	let fwd = X * sign;
	let axle = Y * 0.27 + Z * 0.535;
	let pivot = Y * 0.18 + Z * 0.94;
	m.contact(axle, 1.08, 0.94);
	for side in [-1., 1.] {
		let d = Y * side;
		wheel(m, axle + d * 0.64);
		m.rod(axle + d * 0.43, pivot + d * 0.43, 0.138, 0xb05d31, 6);
		m.rod(pivot + d * 0.43, pivot + d * 0.59, 0.158, BRASS, 8);
		m.rod(axle + d * 0.4, -fwd * 0.98 + d * 0.31 + Z * 0.10, 0.11, 0xab572d, 5);
	}
	m.rod(axle - Y * 0.67, axle + Y * 0.67, 0.105, IRON, 8);
	let axis = (fwd + Z * 0.62 + Y * 0.075).norm();
	turned(
		m,
		pivot,
		axis,
		&[
			(-0.98, 0., STEEL),
			(-0.90, 0.213, IRON),
			(-0.79, 0.19, 0x615973),
			(-0.63, 0.396, IRON),
			(-0.55, 0.445, BRASS),
			(-0.47, 0.449, 0x534969),
			(-0.42, 0.431, 0x3e3951),
			(0.46, 0.368, BRASS),
			(0.52, 0.382, 0x524963),
			(0.57, 0.354, IRON),
			(0.83, 0.36, 0x635d79),
			(0.91, 0.454, IRON),
			(1.04, 0.46, BRASS),
			(1.09, 0.41, 0xba6930),
			(1.09, 0.309, 0x1e1830),
			(1.01, 0.282, 0x0e0a1a),
			(0.69, 0.274, 0x100b1b),
			(0.69, 0., 0),
		],
	);
	let cap = pivot + Z * 0.4 - fwd * 0.19;
	m.block(cap, Vec3(0.34, 0.30, 0.19), 0xb21125);
	m.bead(cap + Z * 0.11, 0.117, 0.088, RED, 7);
	let hammer = cap - fwd * 0.63;
	m.rod(hammer - Z * 0.6, hammer, 0.093, STEEL, 6);
	m.rod(hammer, hammer + fwd * 0.28, 0.09, STEEL, 6);
	m.block(hammer + fwd * 0.25, Vec3(0.18, 0.27, 0.19), 0xaba9b6);
	if cork {
		turned(m, pivot, axis, &[(1.03, 0.28, 0xab532b), (1.51, 0.35, 0xf5ab51), (1.55, 0.31, 0xc17a36), (1.55, 0., 0)]);
		let knot = pivot + axis * 1.56;
		m.bead(knot, 0.10, 0.10, RED, 6);
		let mut previous = knot;
		for i in 1..=12 {
			let t = i as f32 / 12.;
			let p = knot.lerp(axle + Y * 0.54, t) + fwd * (t * (1. - t) * 1.6) + Y * (t * (1. - t) * 2.)
				- Z * ((t * PI).sin() * 0.72);
			m.rod(previous, p, 0.031, if i % 2 == 0 { RED } else { GOLD }, 5);
			previous = p;
		}
	}
}

// A roll with two raised primers on the loose end.
pub(crate) fn roll(m: &mut Mesh) {
	let p = Z * 0.39;
	m.contact(O, 0.57, 0.9);
	m.rod(p - Y * 0.33, p + Y * 0.33, 0.39, 0xd91329, 12);
	m.rod(p + Y * 0.33, p + Y * 0.35, 0.26, 0x8e1136, 12);
	m.rod(p + Y * 0.35, p + Y * 0.36, 0.17, RED, 10);
	m.block(Z * 0.76 - Y * 0.13, Vec3(0.77, 0.64, 0.042), RED);
	for x in [-0.19, 0.19] {
		m.bead(Vec3(x, -0.17, 0.803), 0.136, 0.08, 0xa20c26, 8);
	}
}

pub(crate) fn packet(m: &mut Mesh) {
	let p = Z * 0.53;
	m.contact(O, 1.36, 0.86);
	turned(
		m,
		p,
		X,
		&[
			(-1.32, 0., 0xdad7c8),
			(-1.29, 0.49, 0x85869c),
			(-1.11, 0.53, 0x3458b9),
			(-0.32, 0.535, 0xffefd7),
			(0.41, 0.535, RED),
			(1.14, 0.535, 0xa30e34),
			(1.25, 0.49, 0xe9b479),
			(1.25, 0., 0),
		],
	);
	// White stepped lettering on the paper band, tilted towards the camera.
	let up = (Z - Y).norm();
	let face = (Y + Z).norm();
	let letters = [[7, 4, 4, 4, 7], [2, 5, 7, 5, 5], [6, 5, 6, 4, 4], [7, 4, 7, 1, 7]];
	for (i, glyph) in letters.iter().enumerate() {
		let q = p + face * 0.542 + X * ((i as f32 - 1.5) * 0.46);
		let u = X * 0.208;
		let v = up * 0.308;
		m.quad([q - u - v, q + u - v, q + u + v, q - u + v], 0x27223e);
		for (y, &bits) in glyph.iter().enumerate() {
			for x in 0..3 {
				if bits & (4 >> x) == 0 {
					continue;
				}
				let r = q + face * 0.01 + X * ((x as f32 - 1.) * 0.104) + up * ((2. - y as f32) * 0.104);
				let (a, b) = (X * 0.052, up * 0.052);
				m.quad([r - a - b, r + a - b, r + a + b, r - a + b], 0xfff1de);
			}
		}
	}
}
