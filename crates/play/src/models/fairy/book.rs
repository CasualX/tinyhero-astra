//! A standing storybook. The covers run along X, with the binding at +X.
use super::*;
use thcore::Book;

const LEATHER: u32 = 0xd35423;
const EDGE: u32 = 0x69232a;
const GILT: u32 = 0xffc356;

pub(crate) fn storybook(book: &Book) -> Mesh {
	let mut m = Mesh::default();
	let left = -book.width * 0.5;
	let curve = book.spine();
	let hinge = curve[0].x;
	let height = 5.6 + (book.width - 7.) * 0.35;
	for sign in [-1., 1.] {
		cover(&mut m, left, hinge, height, sign);
	}
	spine(&mut m, &curve, height);
	pages(&mut m, book, &curve, height - 0.16);
	for v in m.triangles.iter_mut().flatten() {
		if v.color == GILT {
			v.glow = 0.26;
		}
	}
	for i in 0..book.width as usize {
		m.contact(X * (left + 0.5 + i as f32), 1.65, 0.53);
	}
	m
}

fn cover(m: &mut Mesh, left: f32, hinge: f32, h: f32, sign: f32) {
	let width = hinge - left;
	let middle = (left + hinge) * 0.5;
	let start = m.triangles.len();
	m.block(Vec3(middle, sign * 0.9, h * 0.5), Vec3(width, 0.2, h), LEATHER);
	for v in m.triangles[start..].iter_mut().flatten() {
		v.finish = Finish::Leather;
		v.uv = Vec2f(v.pos.x, v.pos.z);
	}
	// Raised lip, recessed hinge and gold tooling on the two boards.
	m.block(Vec3(middle, sign * 0.9, h), Vec3(width, 0.16, 0.05), 0xd77737);
	m.block(Vec3(hinge - 0.15, sign, h * 0.5), Vec3(0.10, 0.03, h), EDGE);
	for (inset, gauge, color) in [(0.32, 0.12, EDGE), (0.32, 0.045, GILT), (0.49, 0.026, 0xf09837)] {
		let y = sign * if color == EDGE { 1.007 } else { 1.022 };
		let span = width - 0.23 - 2. * inset;
		for side in [-1., 1.] {
			let x = middle - 0.115 + side * span * 0.5;
			m.block(Vec3(x, y, h * 0.5), Vec3(gauge, 0.012, h - 2. * inset), color);
			let z = h * 0.5 + side * (h * 0.5 - inset);
			m.block(Vec3(middle - 0.115, y, z), Vec3(span + gauge, 0.012, gauge), color);
		}
	}
	let face = Vec3(middle - 0.115, sign * 1.035, h * 0.5);
	for i in 0..4 {
		let dx = if i & 1 == 0 { -1. } else { 1. };
		let dz = if i & 2 == 0 { -1. } else { 1. };
		let p = face + X * (dx * (width * 0.5 - 0.6)) + Z * (dz * (h * 0.5 - 0.49));
		m.triangle([p, p - X * (dx * 0.52), p - Z * (dz * 0.52)], GILT);
	}
	// A pressed eight-point star with alternate light and dark facets.
	let ray = |i| {
		let (s, c) = turn(i, 16).sin_cos();
		face + (X * c + Z * s) * [1.13, 0.31, 0.69, 0.31][i % 4]
	};
	for i in 0..16 {
		m.triangle([face + Y * (sign * 0.10), ray(i), ray(i + 1)], if i % 2 == 0 { GILT } else { 0xc97827 });
	}
}

fn spine(m: &mut Mesh, curve: &[Vec2f], h: f32) {
	let hinge = X * curve[0].x;
	for pair in curve.windows(2) {
		let [a, b] = [pair[0].vec3(0.) - hinge, pair[1].vec3(0.) - hinge];
		let band = |m: &mut Mesh, z: f32, r: f32, top: f32, end: f32, paint| {
			let p = hinge + Z * z;
			let q = hinge + Z * top;
			m.quad([p + a * r, p + b * r, q + b * end, q + a * end], paint);
		};
		let start = m.triangles.len();
		band(m, 0., 1., h, 1., LEATHER);
		for v in m.triangles[start..].iter_mut().flatten() {
			v.finish = Finish::Leather;
		}
		for z in [0.27, h * 0.24, h * 0.76, h - 0.27] {
			band(m, z - 0.105, 1., z - 0.036, 1.05, EDGE);
			band(m, z - 0.036, 1.05, z + 0.036, 1.05, GILT);
			band(m, z + 0.036, 1.05, z + 0.105, 1., 0xd97c3b);
		}
		band(m, h, 1., h, 0.8, 0xd77737);
		band(m, h, 0.8, h - 0.18, 0.8, EDGE);
	}
}

// Each leaf runs across the top and down the exposed fore-edge. Bow the
// paper inward between the boards and darken the folds near the binding.
fn pages(m: &mut Mesh, book: &Book, curve: &[Vec2f], h: f32) {
	let mut rng = urandom::seeded(901);
	let hinge = Vec2f(curve[0].x, 0.);
	let mut edge = |p: Vec2f| {
		let bound = hinge.lerp(p, 0.8);
		let free = book.fore_edge(bound.y);
		[free.vec3(0.), free.vec3(h + rng.uniform(-0.021..0.021)), bound.vec3(h - 0.02)]
	};
	let mut a = edge(curve[0]);
	for pair in curve.windows(2) {
		for (t, color) in [(0.23, 0xe4b879), (0.6, 0xfff1cd), (1., 0xffe6af)] {
			let b = edge(pair[0].lerp(pair[1], t));
			m.quad([a[0], b[0], b[1], a[1]], tint(color, 0.89));
			m.quad([a[1], b[1], b[2], a[2]], color);
			a = b;
		}
	}
}
