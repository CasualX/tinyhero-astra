//! Slot-car hand throttle. The two raceways use the same head, return loop
//! and binding posts, with a different number of paired lead tiles between.
use super::{INK, X, Y, Z, models::Mesh};
use cvmath::Vec3f;

const FACE: f32 = 0.76;
const GREEN: u32 = 0x43dd28;
const LEADS: [(f32, u32); 2] = [(-1., 0xff233a), (1., 0x2755ff)];

// The grip leans further than the vented housing. Keep all the face
// details in this same skewed frame, including the screw at the heel.
fn at(u: f32, v: f32, z: f32) -> Vec3f {
	Vec3f(0.84 + u - 0.46 * v, -0.29 + v + 0.145 * u, z)
}

// Cross sections run from the nose down to the cable. Sweep the mould
// profile around their outline, then bridge each pair to close the face.
fn casting(m: &mut Mesh, sections: &[(f32, f32, f32)], profile: &[(f32, f32, u32)]) {
	let mut rim = Vec::with_capacity(sections.len() * 2);
	rim.extend(sections.iter().map(|&(v, l, _)| at(l, v, 0.)));
	rim.extend(sections.iter().rev().map(|&(v, _, r)| at(r, v, 0.)));
	let n = rim.len();
	let inset = |i: usize| {
		let a = (rim[i] - rim[(i + n - 1) % n]).cross(Z).norm();
		let b = (rim[(i + 1) % n] - rim[i]).cross(Z).norm();
		(a + b) / (1. + a.dot(b))
	};
	let normals: Vec<_> = (0..n).map(inset).collect();
	let mut ring = rim.clone();
	for &(height, bevel, paint) in profile {
		let next: Vec<_> = (0..n).map(|i| rim[i] + Z * height + normals[i] * bevel).collect();
		for i in 0..n {
			let j = (i + 1) % n;
			m.quad([ring[i], next[i], next[j], ring[j]], paint);
		}
		ring = next;
	}
	for i in 0..sections.len() - 1 {
		m.quad([ring[i], ring[n - i - 1], ring[n - i - 2], ring[i + 1]], profile.last().unwrap().2);
	}
}

pub(super) fn controller(m: &mut Mesh) {
	casting(
		m,
		&[
			(-1.04, -0.88, 0.88),
			(-1.00, -1.02, 1.02),
			(-0.88, -1.13, 1.13),
			(-0.73, -1.17, 1.17),
			(0.18, -1.17, 1.17),
			(0.31, -1.13, 1.12),
			(0.42, -1.03, 1.01),
			(0.48, -0.92, 0.85),
			(0.50, -0.90, 0.47),
			(0.56, -0.86, 0.31),
			(0.69, -0.84, 0.21),
			(0.87, -0.85, 0.18),
			(1.70, -1.01, 0.21),
			(2.26, -1.03, 0.205),
			(2.44, -0.99, 0.16),
			(2.55, -0.89, 0.055),
			(2.60, -0.72, -0.11),
		],
		&[
			(0.14, 0., 0x0b482e),
			(0.32, 0., 0x138137),
			(0.35, 0.024, 0x086535),
			(0.39, 0.024, 0x073932),
			(0.42, 0., 0x4fe843),
			(0.56, 0., 0x1aba32),
			(0.66, 0.025, 0x34df2c),
			(0.73, 0.107, 0x99ff53),
			(FACE, 0.17, GREEN),
		],
	);
	// A hooked trigger under the lip, with a grip surface at its tip.
	casting(
		m,
		&[(0.23, 0.11, 0.58), (0.63, 0.12, 0.57), (0.83, 0.22, 0.68), (0.92, 0.34, 0.87), (1.06, 0.61, 0.90)],
		&[(0.27, 0., 0x090d20), (0.36, 0.04, 0x414764), (0.39, 0.08, 0x20243b)],
	);
	for (u, v) in [(-0.70, 0.10), (0.69, 0.10), (-0.41, 2.22)] {
		let p = at(u, v, FACE);
		m.lathe(
			p,
			12,
			&[(0., 0.123, 0x2cab29), (0.02, 0.10, 0x122931), (0.02, 0.072, 0xb9c9dc), (0.04, 0.06, 0x8997a9), (0.04, 0., 0)],
		);
		for dir in [X, Y] {
			m.block(p + Z * 0.046, dir * 0.072 + Vec3f(0.028, 0.028, 0.014), INK);
		}
	}
	slot(m, -0.66, 0.68, 0.099, 0x091530);
	slot(m, -0.32, 0.61, 0.093, 0x0e2131);
	slot(m, -0.01, 0.34, 0.083, 0x80f837);
	for i in 0..5 {
		let v = 0.92 + i as f32 * 0.24;
		m.rod(at(-0.63, v, FACE), at(-0.095, v, FACE), 0.048, 0x64ed31, 8);
	}
	for &(u, v, r) in &[(0., -0.25, 1.53), (-0.39, 1., 0.90), (-0.42, 2., 0.92)] {
		m.contact(at(u, v, 0.), r, 0.7);
	}
	let heel = at(-0.41, 2.49, 0.34);
	let outlet = Vec3f(-0.99, 2.66, 0.125);
	m.rod(heel, outlet, 0.12, INK, 10);
	for i in 0..3 {
		let f = i as f32 * 0.24;
		m.rod(heel.lerp(outlet, f), heel.lerp(outlet, f + 0.135), 0.154, 0x363956, 10);
	}
	for (side, paint) in LEADS {
		let r = 0.505 - side * 0.06;
		let mut path = vec![Vec3f(-2. + side * 0.06, 1.5, 0.06)];
		for step in 0..=12 {
			let (s, c) = (std::f32::consts::PI * step as f32 / 12.).sin_cos();
			path.push(Vec3f(-1.495 - c * r, 2.64 + s * r, 0.063 + 0.065 * (-c).max(0.)));
		}
		wire(m, &path, paint);
	}
}

// A dark inset with a rolled edge catches the light along each slot.
fn slot(m: &mut Mesh, v: f32, half: f32, r: f32, paint: u32) {
	let edge = |i: usize, radius: f32, z| {
		let a = (i % 7) as f32 * std::f32::consts::PI / 6.;
		let sign = if i < 7 { 1. } else { -1. };
		at(sign * (half + a.sin() * radius), v - sign * a.cos() * radius, FACE + z)
	};
	for i in 0..14 {
		let j = (i + 1) % 14;
		let a = edge(i, r, 0.017);
		let b = edge(j, r, 0.017);
		m.quad([edge(i, r + 0.045, 0.), edge(j, r + 0.045, 0.), b, a], if i < 7 { 0x199533 } else { 0x8efd50 });
		m.triangle([at(0., v, FACE + 0.017), a, b], paint);
	}
}

// The rails terminate in a pair of brass screw terminals. Fan the wires
// out from the first cable tile to the two occupied sockets.
pub(super) fn terminals(m: &mut Mesh) {
	m.block(Z * 0.068, Vec3f(2.90, 0.99, 0.14), INK);
	m.block(Z * 0.14, Vec3f(2.80, 0.89, 0.044), 0x27273a);
	for i in 0..4 {
		let p = X * ((i as f32 - 1.5) * 0.7) - Y * 0.09 + Z * 0.16;
		m.lathe(
			p,
			12,
			&[(0., 0.20, INK), (0.055, 0.18, 0xa4551a), (0.14, 0.16, 0xffce52), (0.177, 0.13, 0xe59a26), (0.177, 0., 0)],
		);
		m.rod(p - X * 0.095 + Z * 0.18, p + X * 0.095 + Z * 0.18, 0.021, 0x662637, 5);
	}
	for (side, color) in LEADS {
		let x = 0.35 + side * 0.70;
		wire(
			m,
			&[
				Vec3f(x, 0., 0.26),
				Vec3f(x, 0.35, 0.24),
				Vec3f(x * 0.91, 0.58, 0.15),
				Vec3f(x * 0.70, 0.82, 0.061),
				Vec3f(x * 0.24, 1.08, 0.06),
				Vec3f(side * 0.06, 1.30, 0.06),
				Vec3f(side * 0.06, 1.50, 0.06),
			],
			color,
		);
	}
}

pub(super) fn lead(m: &mut Mesh, second: bool) {
	for (side, color) in LEADS {
		let path: [_; 7] = std::array::from_fn(|i| {
			let t = i as f32 / 6.;
			let bend = (t * std::f32::consts::PI).sin().powi(2) * if second { -0.085 } else { 0.085 };
			Vec3f(side * 0.06 + bend, t - 0.5, 0.06)
		});
		wire(m, &path, color);
	}
}

fn wire(m: &mut Mesh, path: &[Vec3f], color: u32) {
	let ring = |i: usize| {
		// Exact +/-X end frames keep the joints closed at tile boundaries
		// and follow the final turn back into the strain relief.
		let axis = if i == 0 {
			X
		} else if i + 1 == path.len() {
			X * (path[i].y - path[i - 1].y).signum()
		} else {
			(path[i + 1] - path[i - 1]).cross(Z).norm()
		};
		std::array::from_fn::<_, 8, _>(|j| {
			let (s, c) = (std::f32::consts::TAU * j as f32 / 8.).sin_cos();
			path[i] + (axis * c + Z * s) * 0.055
		})
	};
	let mut a = ring(0);
	for i in 1..path.len() {
		let b = ring(i);
		for j in 0..8 {
			let k = (j + 1) % 8;
			m.quad([a[j], b[j], b[k], a[k]], color);
		}
		a = b;
	}
}
