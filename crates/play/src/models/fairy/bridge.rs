//! A timber footbridge running north to south. The deck sits on the
//! walkable plane. Only the exposed span has posts and guard rails.
use super::*;

const IRON: u32 = 0x39314c;
const BEAM: u32 = 0x743124;
const BRASS: u32 = 0xf3a137;

pub(crate) fn bridge(m: &mut Mesh, center: Vec3f, width: usize, span: f32, water: f32) {
	let mut rng = urandom::seeded(737);
	let half = width as f32 * 0.5;
	let reach = span * 0.5 + 2.;
	let colors = [0xce5e2c, 0xbc4922, 0xdf7334, 0xac4025, 0xcb5525, 0xeb803c];
	// Long boards run with the path, as in the original drawing.
	m.block(center - Z * 0.095, Vec3(width as f32, reach * 2., 0.21), 0x401c23);
	for i in 0..width * 3 {
		let p = center + X * ((i as f32 + 0.5) / 3. - half);
		let wood = *rng.choose(&colors).unwrap();
		let height = rng.uniform(0.038..0.055);
		let start = m.triangles.len();
		let a = X * 0.145;
		let b = Y * (reach - 0.032);
		let top = p + Z * height;
		m.quad([top - a - b, top + a - b, top + a + b, top - a + b], wood);
		for sign in [-1., 1.] {
			let edge = p + X * (0.164 * sign) + Z * 0.011;
			let lip = top + a * sign;
			m.quad([edge - Y * reach, edge + Y * reach, lip + b, lip - b], tint(wood, 0.74));
			let end = p + Y * (reach * sign) + Z * 0.011;
			let lip = top + b * sign;
			m.quad([end - X * 0.164, end + X * 0.164, lip + a, lip - a], tint(wood, 0.65));
		}
		let offset = rng.uniform(0.0..10.);
		for v in m.triangles[start..].iter_mut().flatten() {
			v.finish = Finish::Timber;
			v.uv = (v.pos - p).xy() + Vec2f(i as f32, offset);
		}
		for sign in [-1., 1.] {
			let bolt = top + Y * (sign * (reach - 0.18));
			m.bead(bolt, 0.038, 0.017, IRON, 6);
		}
	}

	for sign in [-1., 1.] {
		let edge = center + X * (sign * half);
		m.block(edge - Z * 0.21, Vec3(0.19, span, 0.42), BEAM);
		// The iron shoes and piles stand over blocked water. Keep the
		// approaches open so the player can enter from either side.
		let side = edge + X * (0.12 * sign);
		for y in [-span * 0.44, 0., span * 0.44] {
			post(m, side + Y * y, water, y != 0.);
		}
		for y in [-1., 1.] {
			let a = side;
			let b = side + Y * (span * 0.44 * y);
			m.rod(a - Z * 1.18, b - Z * 0.23, 0.105, BEAM, 6);
			m.rod(a + Z * 0.34, b + Z * 0.81, 0.064, 0xa4552d, 6);
			m.rod(a + Z * 0.81, b + Z * 0.34, 0.064, 0xba6232, 6);
		}
		m.block(side + Z * 0.31, Vec3(0.12, span * 0.88, 0.115), BEAM);
		m.block(side + Z * 0.9, Vec3(0.18, span * 0.88, 0.16), 0xa94222);
		m.block(side + Z * 0.99, Vec3(0.145, span * 0.88, 0.04), 0xf88a36);
		// Riveted iron straps cinch the ends to the transverse beams.
		let end = center + Y * (sign * span * 0.44);
		m.block(end - Z * 0.22, Vec3(width as f32, 0.31, 0.32), BEAM);
		for x in [-1., 1.] {
			let p = end + X * (x * (half - 0.56));
			m.block(p + Z * 0.052, Vec3(1.12, 0.17, 0.038), IRON);
			for dx in [-0.39, 0., 0.39] {
				m.bead(p + X * dx + Z * 0.073, 0.045, 0.024, BRASS, 6);
			}
		}
	}
}

fn post(m: &mut Mesh, p: Vec3f, water: f32, lamp: bool) {
	m.lathe(
		p,
		8,
		&[
			(water - 0.08, 0.22, 0x522536),
			(-0.49, 0.22, IRON),
			(-0.32, 0.23, BEAM),
			(0., 0.215, IRON),
			(0.14, 0.224, BRASS),
			(0.19, 0.20, 0xb95324),
			(0.84, 0.18, IRON),
			(1.01, 0.21, BRASS),
			(1.07, 0.22, 0x692a32),
			(1.14, 0., 0),
		],
	);
	if lamp {
		let base = p + Z * 1.13;
		m.lamp(base + Z * 0.16, 0xff8138);
		m.light(1., |m| m.bead(base + Z * 0.16, 0.15, 0.22, 0xffde74, 8));
		m.lathe(base, 8, &[(0.31, 0.218, BRASS), (0.35, 0.218, 0x473384), (0.52, 0.064, BRASS), (0.59, 0., 0)]);
	} else {
		m.bead(p + Z * 1.14, 0.13, 0.14, BRASS, 8);
	}
}

// One tile of a continuing span. Keep the grain and butt joints in
// deck coordinates so boards run across chunk and tile boundaries.
pub(crate) fn boards(m: &mut Mesh, along: Vec3f, out: Vec3f, length: usize, row: usize) {
	m.block(-Z * 0.095, Vec3(1., 1., 0.19), 0x492436);
	for i in 0..3 {
		let board = row * 3 + i;
		let joint = (length + board * 3) % 5;
		let seed = (length + board * 3) / 5 + board * 17;
		let wood = [0xbb562c, 0xcf6731, 0xa54a29, 0xbc4b32, 0xdd733d, 0xc45d30, 0x96402b][seed % 7];
		let height = 0.04 + 0.006 * (seed % 3) as f32;
		let p = out * ((i as f32 - 1.) / 3.);
		let a = along * if joint == 0 { 0.477 } else { 0.5 };
		let b = along * if joint == 4 { 0.477 } else { 0.5 };
		let wide = out * 0.148;
		let top = p + Z * height;
		let start = m.triangles.len();
		m.quad([top - a - wide, top + b - wide, top + b + wide, top - a + wide], wood);
		for side in [-1., 1.] {
			let edge = p + out * (side * 0.166);
			m.quad([edge - along * 0.5, edge + along * 0.5, top + b + wide * side, top - a + wide * side], tint(wood, 0.65));
		}
		for v in m.triangles[start..].iter_mut().flatten() {
			v.finish = Finish::Timber;
			v.uv = Vec2f((v.pos - p).dot(out) + board as f32, v.pos.dot(along) + length as f32);
		}
		if joint == 0 || joint == 4 {
			let d = if joint == 0 { -1. } else { 1. };
			m.bead(top + along * (d * 0.38), 0.033, 0.016, IRON, 4);
		}
	}
}

pub(crate) fn railing(m: &mut Mesh, along: Vec3f, edge: Vec3f, length: usize, foot: f32, ends: [bool; 2]) {
	let out = edge.norm();
	let size = |w, h| along + out.abs() * w + Z * h;
	m.block(edge - Z * 0.22, size(0.26, 0.45), BEAM);
	m.block(edge + Z * 0.25, size(0.116, 0.12), 0xa44723);
	m.block(edge + Z * 0.80, size(0.2, 0.16), 0xb64c2e);
	m.block(edge + Z * 0.899, size(0.168, 0.04), 0xf5a445);
	let middle = edge + Z * 0.52;
	let brace = along * 0.50 + Z * if length % 2 == 0 { 0.23 } else { -0.23 };
	m.rod(middle - brace, middle + brace, 0.055, 0xf5a34d, 5);
	// The leading seam belongs to this section. Only the end of
	// a run also owns the trailing seam, including on short piers.
	for (i, end) in ends.into_iter().enumerate() {
		if !end && (i == 1 || length % 2 == 1) {
			continue;
		}
		let p = edge + along * (i as f32 - 0.5);
		let support = end || length % 4 == 0;
		post(m, p, if support { foot.min(-0.49) } else { -0.49 }, end || length % 6 == 0);
		if support && foot < -1. {
			for sign in [-1., 1.] {
				if end && (sign > 0.) == (i == 1) {
					continue;
				}
				m.rod(p + Z * foot.max(-1.41), p + along * (sign * 0.94) - Z * 0.20, 0.118, BEAM, 6);
			}
		}
	}
}

// A curb on the deck and a timber truss closing the approach at ground level.
pub(crate) fn gallery_beam(m: &mut Mesh, along: Vec3f, normal: Vec3f, length: usize, foot: f32) {
	let size = |w, h| along + normal.abs() * w + Z * h;
	m.block(-Z * 0.02, size(1., 0.37), BEAM);
	m.block(Z * 0.175, size(0.98, 0.06), 0xb7562b);
	let side = normal * 0.37;
	m.block(side - Z * 0.13, size(0.25, 0.48), 0x582335);
	m.block(side + Z * (foot + 0.26), size(0.25, 0.34), BEAM);
	let start = side - along * 0.5;
	let end = side + along * 0.5;
	let (low, high) = if length % 2 == 0 { (start, end) } else { (end, start) };
	m.rod(low + Z * (foot + 0.34), high - Z * 0.26, 0.115, 0xaa4e28, 6);
	if length % 2 == 0 {
		m.block(start + Z * (foot * 0.5), Vec3(0.24, 0.24, -foot), BEAM);
		m.block(start + Z * (foot + 0.37), Vec3(0.29, 0.29, 0.14), IRON);
		m.block(-along * 0.5 + Z * 0.207, along * 0.16 + normal.abs() + Z * 0.034, IRON);
		m.bead(start + Z * 0.224, 0.057, 0.028, BRASS, 6);
	}
}
