//! Furnishings on the flat leads of the keep. Heights are relative to
//! the continuous stone cap, including where the rooms below change tier.
use super::*;

const GILT: u32 = 0xffc667;
const INK: u32 = 0x231942;
const LAPIS: u32 = 0x244689;
const IVORY: u32 = 0xffe6ac;
const OAK: u32 = 0x9f4d36;
const WINE: u32 = 0xb51d53;
const SILVER: u32 = 0xc3caea;

// An eight-point compass set flush into the paving. Each long ray is
// split along the spine, like the gold tooling on the standing books.
pub(crate) fn compass(m: &mut Mesh, p: Vec3f, r: f32) {
	m.lathe(
		p,
		32,
		&[
			(0.005, r, 0x714553),
			(0.019, r * 0.98, GILT),
			(0.019, r * 0.95, INK),
			(0.019, r * 0.91, 0x825448),
			(0.019, r * 0.88, LAPIS),
			(0.019, 0., 0),
		],
	);
	for i in 0..16 {
		let d = radial(turn(i, 16));
		let u = Z.cross(d);
		let q = p + Z * 0.026;
		if i % 2 == 0 {
			let tip = q + d * r * if i % 4 == 0 { 0.91 } else { 0.68 };
			for sign in [-1., 1.] {
				let corner = q + (d * 0.30 + u * sign * 0.124) * r;
				m.triangle([q, corner, tip], if sign < 0. { IVORY } else { 0xc87c34 });
			}
		} else {
			let center = q + d * r * 0.72;
			let a = d * r * 0.102;
			let b = u * r * 0.043;
			m.quad([center - a, center - b, center + a, center + b], MOON);
		}
	}
	m.lathe(p, 12, &[(0.028, r * 0.173, INK), (0.032, r * 0.15, GILT), (0.037, r * 0.11, 0x54d9fb), (0.043, 0., 0)]);
}

// A brass armillary. Bands have a bright bevel and a darker return
// so even an almost edge-on orbit reads against the moon.
fn orbit(m: &mut Mesh, p: Vec3f, axis: Vec3f, r: f32, phase: f32, color: u32) {
	let u = axis.cross(Y).norm();
	let v = axis.cross(u);
	let ray = |a: f32| u * a.cos() + v * a.sin();
	let ring = |i| {
		let d = ray(turn(i, 28));
		[p + d * (r - 0.042), p + d * r + axis * 0.056, p + d * (r + 0.042), p + d * r - axis * 0.056]
	};
	for i in 0..28 {
		let a = ring(i);
		let b = ring(i + 1);
		for (j, c) in [GILT, 0xffffba, 0xd78b3e, 0x99504b].into_iter().enumerate() {
			let k = (j + 1) % 4;
			m.quad([a[j], a[k], b[k], b[j]], c);
		}
	}
	m.light(0.46, |m| ellipsoid(m, p + ray(phase) * r, Vec3f::dup(0.156), color, 9, Finish::Paint));
}

pub(crate) fn armillary(m: &mut Mesh, p: Vec3f) {
	compass(m, p, 1.43);
	m.lathe(
		p,
		12,
		&[
			(0.039, 0.84, INK),
			(0.14, 0.79, GILT),
			(0.2, 0.69, PLUM),
			(0.29, 0.59, LAPIS),
			(0.44, 0.32, GILT),
			(0.58, 0.31, INK),
			(0.58, 0., 0),
		],
	);
	let moon = p + Z * 1.78;
	let pole = Vec3(0.32, 0.19, 1.).norm();
	m.rod(p + Z * 0.51, moon, 0.083, GILT, 8);
	m.rod(moon - pole * 1.14, moon + pole * 1.36, 0.061, GOLD, 8);
	m.light(0.52, |m| m.star(moon + pole * 1.46, 0.245, LIGHT));
	orbit(m, moon, pole, 1.28, 3.54, 0xff427f);
	orbit(m, moon, pole.cross(X).norm(), 1.08, 0.41, MOON);
	orbit(m, moon, pole.cross(Y).norm(), 0.89, 2.1, 0xffbc41);
	let first = m.triangles.len();
	ellipsoid(m, moon, Vec3f::dup(0.61), MOON, 16, Finish::Paint);
	for v in m.triangles[first..].iter_mut().flatten() {
		let t = (v.normal.dot(Vec3(-0.65, 0.1, 0.76)) + 0.22).clamp(0., 1.);
		v.glow = 0.12 + 0.41 * t;
		v.color = if t < 0.2 {
			0x2533a6
		} else if t > 0.67 {
			0x98e7fe
		} else {
			MOON
		};
	}
	m.lamp(moon - Z * 0.55, 0x3790b3);
}

fn candle(m: &mut Mesh, p: Vec3f, h: f32) {
	m.lathe(p, 7, &[(0., 0.19, INK), (0.08, 0.19, GOLD), (0.14, 0.104, IVORY), (h, 0.096, 0xd48547), (h, 0., 0)]);
	m.light(0.88, |m| m.lathe(p + Z * h, 6, &[(0., 0.051, 0xff7426), (0.103, 0.092, LIGHT), (0.33, 0., 0)]));
}

// Thick curved leaves of an illuminated manuscript. The painted lines
// follow the page curl all the way to the raised fore-edge.
pub(crate) fn lectern(m: &mut Mesh, p: Vec3f) {
	m.lathe(
		p,
		8,
		&[
			(-0.034, 1.05, INK),
			(0.12, 1.05, GILT),
			(0.2, 0.86, OAK),
			(0.29, 0.54, 0x643143),
			(0.78, 0.44, WINE),
			(0.86, 0.65, GILT),
			(0.94, 0.76, OAK),
			(1., 0., 0),
		],
	);
	let center = p + Z * 1.03;
	let page = |x: f32, y: f32, h: f32| center + Vec3(x, y, h - 0.28 * y + 0.08 * x.abs());
	for sign in [-1., 1.] {
		let sheet = |x: f32, y: f32| page(sign * x, y, 0.274 + 0.175 * (x * 2.35).sin());
		for (z, w, h, c) in
			[(-0.13, 1.38, 1.01, INK), (-0.062, 1.38, 1.01, GOLD), (0.006, 1.38, 1.01, WINE), (0.074, 1.29, 0.93, 0xd7a169)]
		{
			let hi = if z > 0.07 { 0.198 } else { z + 0.068 };
			let edge = |x, y| page(sign * x, y, z);
			let a = edge(0., -h);
			let b = edge(w, -h);
			let d = edge(0., h);
			let e = edge(w, h);
			let lift = Z * (hi - z);
			m.quad([b, e, e + lift, b + lift], c);
			m.quad([d, e, e + lift, d + lift], c);
			m.quad([a + lift, b + lift, e + lift, d + lift], c);
		}
		for i in 0..8 {
			let a = i as f32 * 0.16;
			let b = a + 0.16;
			m.quad(
				[sheet(a, -0.928), sheet(b, -0.928), sheet(b, 0.928), sheet(a, 0.928)],
				if i == 0 { 0xedc687 } else { IVORY },
			);
			m.quad([sheet(a, 0.928), sheet(b, 0.928), page(sign * b, 0.928, 0.19), page(sign * a, 0.928, 0.19)], 0xf4cb86);
			for j in 0..7 {
				if i == 0 || i == 7 || (j % 3 == 0 && i == 6) || (sign < 0. && j < 3) {
					continue;
				}
				let y = j as f32 * 0.218 - 0.666;
				let line = |x, y| sheet(x, y) + Z * 0.012;
				m.quad([line(a, y), line(a, y + 0.048), line(b, y + 0.048), line(b, y)], if j == 0 { WINE } else { 0x774039 });
			}
		}
		let edge = sheet(1.28, 0.928);
		let foot = page(1.28 * sign, 0.928, 0.19);
		let span = Y * 1.856 - Z * (1.856 * 0.28);
		m.quad([foot, edge, edge - span, foot - span], 0xd49853);
		let tray = p + X * (1.56 * sign) - Y * 0.25;
		candle(m, tray, 0.93);
		candle(m, tray + X * (0.29 * sign) + Y * 0.34, 0.58);
		m.lamp(tray + Z * 1.08, 0xff9d43);
	}
	for sign in [-1., 1.] {
		let q = |x: f32, y| page(sign * x, y, 0.293 + 0.175 * (x * 2.35).sin());
		m.quad([q(1.13, -0.81), q(1.16, -0.81), q(1.16, 0.81), q(1.13, 0.81)], GOLD);
		for i in 1..7 {
			let x = i as f32 * 0.16;
			for y in [-0.826, 0.81] {
				m.quad([q(x, y), q(x + 0.16, y), q(x + 0.16, y + 0.025), q(x, y + 0.025)], GOLD);
			}
		}
	}
	for i in 0..16 {
		let tip = |i: usize| {
			let d = radial(turn(i, 16)) * [0.296, 0.093, 0.204, 0.093][i % 4];
			page(-0.676 + d.x, -0.415 + d.y, 0.47)
		};
		m.triangle([page(-0.676, -0.415, 0.49), tip(i), tip(i + 1)], if i % 2 == 0 { PLUM } else { LAPIS });
	}
	let tail = page(0., 0.91, 0.307);
	for side in [-1., 1.] {
		m.quad([tail, tail + X * side * 0.11, tail + Vec3(0.11 * side, 0.21, -0.63), tail + Vec3(0., 0.21, -0.5)], WINE);
	}
}

// A low stone trough or a clipped bay tree, planted with luminous roses.
pub(crate) fn garden(m: &mut Mesh, p: Vec3f, seed: u32, tree: bool) {
	let leaf = [0x147064, 0x269077, 0x44975b, 0x72b967];
	if tree {
		m.lathe(
			p,
			10,
			&[
				(-0.02, 0.46, INK),
				(0.14, 0.53, GILT),
				(0.23, 0.41, PLUM),
				(0.61, 0.68, LAPIS),
				(0.71, 0.71, GILT),
				(0.78, 0.69, INK),
				(0.78, 0., 0),
			],
		);
		m.rod(p + Z * 0.72, p + Z * 1.72, 0.117, OAK, 7);
		for i in 0..3 {
			let q = p + Z * (1.63 + i as f32 * 0.43);
			let r = 0.76 - i as f32 * 0.186;
			ellipsoid(m, q, Vec3(r, r, 0.60), leaf[i + 1], 10, Finish::Leaf);
			for j in 0..6 {
				let d = radial(turn(j, 6) + i as f32 * 0.69);
				m.bead(q + d * r * 0.91, 0.123, 0.14, leaf[(j + i) % 3 + 1], 5);
			}
		}
		m.light(0.35, |m| m.star(p + Z * 3.13, 0.219, GILT));
	} else {
		for (z, w, h, c) in
			[(0.064, 2.77, 0.18, SHADE), (0.286, 2.58, 0.28, STONE), (0.45, 2.73, 0.076, GILT), (0.53, 2.85, 0.129, 0x957f9e)]
		{
			m.block(p + Z * z, Vec3(w, 0.94 + (w - 2.6), h), c);
		}
	}
	let mut rng = urandom::seeded(seed as u64);
	for i in 0..9 {
		let d = radial(turn(i, 9));
		let q = if tree {
			p + d * 0.58 + Z * 0.87
		} else {
			p + Vec3(i as f32 * 0.29 - 1.16, if i % 2 == 0 { 0.213 } else { -0.213 }, 0.66)
		};
		let r = rng.uniform(0.26..0.37);
		m.bead(q, r, 0.269, leaf[i % 3], 6);
		for j in 0..3 {
			let dir = radial(turn(j, 3) + i as f32);
			let tip = q + dir * 0.478 + Z * rng.uniform(-0.30..0.38);
			let mid = q + dir * 0.28 + Z * 0.174;
			let width = Z.cross(dir) * 0.154;
			for sign in [-1., 1.] {
				m.quad([q, mid + width * sign - Z * 0.1, tip, mid], leaf[if sign < 0. { 3 } else { 2 }]);
			}
		}
		let bud = q + Z * 0.245 + d * 0.066;
		let petal = [0xff427e, 0xff78d3, 0xa69aff, 0x7befff][(seed as usize / 3 + i % 2) % 4];
		m.light(0.41, |m| {
			for j in 0..5 {
				let dir = radial(turn(j, 5));
				let w = Z.cross(dir) * 0.108;
				let edge = bud + dir * 0.135 + Z * 0.06;
				m.quad([bud, edge - w, edge + dir * 0.067 + Z * 0.075, edge + w], petal);
			}
			m.bead(bud + Z * 0.067, 0.068, 0.079, LIGHT, 5);
		});
	}
}

pub(crate) fn stores(m: &mut Mesh, p: Vec3f) {
	for (x, y) in [(-0.68, 0.39), (-0.20, -0.566)] {
		let q = p + X * x + Y * y;
		let first = m.triangles.len();
		m.lathe(
			q,
			12,
			&[(-0.05, 0.408, OAK), (0.62, 0.516, 0x9a512b), (1.21, 0.416, 0x4c2634), (1.24, 0.36, 0xc77a40), (1.24, 0., 0)],
		);
		for v in m.triangles[first..].iter_mut().flatten() {
			v.finish = Finish::Timber;
		}
		for (h, r) in [(0.15, 0.464), (0.58, 0.532), (1.07, 0.467)] {
			m.lathe(q, 12, &[(h - 0.06, r, 0x453951), (h + 0.053, r, 0xa39cae), (h + 0.07, r - 0.039, 0)]);
		}
		for side in [-1., 1.] {
			let mid = q + Z * 1.247 + X * (0.122 * side);
			m.rod(mid - Y * 0.322, mid + Y * 0.322, 0.012, 0x763636, 4);
		}
		m.bead(q + Z * 1.257 + Y * 0.19, 0.092, 0.043, 0x632431, 6);
	}
	let tray = p + Vec3(0.716, 0.274, 0.094);
	m.block(tray, Vec3(1.22, 1.22, 0.211), 0x6f3b35);
	for layer in 0..3 {
		for i in 0..3 - layer {
			for j in 0..3 - layer {
				let off = |k: usize| (k as f32 - 1. + layer as f32 * 0.5) * 0.39;
				let c = tray + Vec3(off(i), off(j), 0.29 + 0.279 * layer as f32);
				ellipsoid(m, c, Vec3f::dup(0.199), 0x424463, 8, Finish::Paint);
				m.bead(c + Vec3(-0.063, 0.025, 0.18), 0.048, 0.031, 0xaabadd, 5);
			}
		}
	}
}

pub(crate) fn rack(m: &mut Mesh, p: Vec3f) {
	m.block(p + Z * 0.111, Vec3(2.44, 1.034, 0.283), 0x60303a);
	m.block(p + Z * 1.08, Vec3(2.34, 0.22, 0.21), OAK);
	for sign in [-1., 1.] {
		let foot = p + X * (sign * 0.99);
		m.block(foot + Z * 0.786, Vec3(0.19, 0.26, 1.096), OAK);
		m.bead(foot + Z * 1.39, 0.154, 0.17, GOLD, 7);
		let hilt = p + X * (sign * 0.72) + Z * 0.184 + Y * 0.126;
		let tip = p - X * (sign * 1.114) + Z * 1.96 + Y * 0.14;
		let axis = (tip - hilt).norm();
		let across = Y.cross(axis);
		m.rod(hilt, tip, 0.068, 0xdf8336, 7);
		m.rod(tip - axis * 0.181, tip, 0.109, GILT, 8);
		for side in [-1., 1.] {
			let edge = tip + across * (0.199 * side);
			let peak = tip + axis * 0.586;
			m.triangle([edge, tip + Y * 0.092, peak], if side < 0. { SILVER } else { 0x756fa1 });
			m.triangle([edge, tip + Y * 0.092, tip - axis * 0.134], 0x928494);
		}
	}
	let boss = p + Vec3(0., 0.595, 1.04);
	let point = |x, z| boss + Vec3(x, z * -0.68 - 0.115, z);
	let edge =
		[point(-0.69, 0.49), point(0., 0.675), point(0.69, 0.49), point(0.59, -0.216), point(0., -0.814), point(-0.59, -0.216)];
	for i in 0..6 {
		let a = edge[i];
		let b = edge[(i + 1) % 6];
		m.triangle([boss, a, b], if i % 2 == 0 { WINE } else { 0xe82549 });
		m.rod(a, b, 0.045, GILT, 5);
	}
	let mut emblem = Mesh::default();
	emblem.star(O, 0.41, IVORY);
	let front = (Y + Z * 0.68).norm();
	m.light(0.35, |m| m.part(&emblem, boss + front * 0.046, 1., |v| X * v.x + front * v.y + X.cross(front) * v.z));
}

// Short tapestries fit even the low walls of the upper halls.
pub(crate) fn banner(m: &mut Mesh, cap: Vec3f, drop: f32, color: u32) {
	let p = cap + Y * 0.68 - Z * 0.226;
	m.rod(p - X * 0.62, p + X * 0.62, 0.036, GILT, 6);
	for side in [-1., 1.] {
		m.bead(p + X * (side * 0.62), 0.076, 0.084, GOLD, 6);
		m.rod(p + X * (side * 0.35), p + X * (side * 0.35) - Y * 0.22, 0.048, INK, 5);
	}
	let length = drop - 0.44;
	let point = |i: usize, t: f32| {
		let x = i as f32 / 4. - 1.;
		p + Vec3(x * 0.465, 0.042 * (x * TAU).cos(), -t * (length - x.abs() * 0.32))
	};
	for i in 0..8 {
		let stripe = if i == 0 || i == 7 { GILT } else { color };
		m.quad([point(i, 0.), point(i + 1, 0.), point(i + 1, 0.94), point(i, 0.94)], stripe);
		m.quad([point(i, 0.94), point(i + 1, 0.94), point(i + 1, 1.), point(i, 1.)], GILT);
	}
	m.light(0.35, |m| m.star(p + Y * 0.067 - Z * (length * 0.4), 0.246, IVORY));
	m.bead(point(4, 1.), 0.071, 0.113, GOLD, 6);
}

// Leaves folded about a central vein, alternating along each runner.
// Hang below the projecting ledge, clear of the masonry and windows.
pub(crate) fn ivy(m: &mut Mesh, cap: Vec3f, seed: u32) {
	let mut rng = urandom::seeded(seed as u64);
	for strand in 0..3 {
		let mut p = cap + Vec3((strand as f32 - 1.) * 0.302, 0.552, 0.093);
		let count = if strand == 1 { 10 } else { 5 + (seed.rotate_left(strand) % 4) };
		for j in 0..count {
			let side: f32 = if j % 2 == 0 { -1. } else { 1. };
			let dir = if j == 0 { Vec3(0., 0.128, -0.034) } else { Vec3(rng.uniform(-0.056..0.056), 0., -0.21) };
			let root = p + dir;
			m.quad([p - X * 0.019, p + X * 0.019, root + X * 0.019, root - X * 0.019], 0x246448);
			let r: f32 = if j + 1 == count { 0.72 } else { 1. };
			let mid = root + Vec3(side * 0.106, 0.092, -0.127) * r;
			let tip = root + Vec3(side * 0.19, 0.06, -0.332) * r;
			let span = Vec3(0.133, 0., 0.082 * side) * r;
			let paint = [0x239961, 0x458936, 0x36ab87, 0x5ca54b][(j + strand) as usize % 4];
			for sign in [-1., 1.] {
				let corner = mid + span * sign - Y * 0.065;
				m.quad([root, corner, tip, mid], if sign < 0. { paint } else { tint(paint, 0.7) });
			}
			if j == 2 + strand {
				m.light(0.4, |m| m.bead(mid + Y * 0.045, 0.076, 0.098, 0xee6b9b, 5));
			}
			p = root;
		}
	}
}

// A pair of warm coach lamps hangs from the outer jambs of each gate.
// The wings of the bomb door and their debris use the inner arch.
pub(crate) fn gate_lamps(m: &mut Mesh, cap: Vec3f) {
	for sign in [-1., 1.] {
		let base = cap + Vec3(2.18 * sign, 0.54, -1.04);
		let hook = base + Y * 0.63;
		m.rod(base - Y * 0.14, hook, 0.059, INK, 7);
		m.rod(base - Z * 0.513, hook - Y * 0.12, 0.048, INK, 6);
		m.bead(hook, 0.097, 0.114, GOLD, 7);
		m.rod(hook, hook - Z * 0.293, 0.039, GILT, 6);
		let c = hook - Z * 0.826;
		m.lathe(
			c,
			6,
			&[
				(-0.71, 0., GOLD),
				(-0.56, 0.104, INK),
				(-0.416, 0.297, GILT),
				(-0.342, 0.297, 0x793d47),
				(0.27, 0.314, INK),
				(0.327, 0.415, 0x445484),
				(0.544, 0.122, GILT),
				(0.602, 0.041, 0),
			],
		);
		for i in 0..6 {
			let d = radial(turn(i, 6));
			let e = radial(turn(i + 1, 6));
			let a = c + d * 0.32 - Z * 0.34;
			let b = c + e * 0.32 - Z * 0.34;
			let h = Z * 0.61;
			m.light(0.83, |m| m.quad([a, b, b + h, a + h], if i % 2 == 0 { 0xff9a32 } else { LIGHT }));
			m.rod(a, a + h, 0.034, INK, 4);
		}
		m.lamp(c, 0xff9637);
	}
}
