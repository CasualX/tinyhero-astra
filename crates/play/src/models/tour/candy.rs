//! Candy Cane Lane. Three waffle towers overlook the frosted cake maze.
use super::*;

const CREAM: u32 = 0xfff6df;
const RED: u32 = 0xf51b42;
const DROPS: [u32; 7] = [0xffc21b, 0xff2a99, 0x3278ff, 0x51e62b, 0x9936ee, RED, 0x11e9eb];

fn cone(m: &mut Mesh, p: Vec3f, h: f32, icing: u32) {
	let rim = p + Z * h;
	m.lathe(
		p,
		18,
		&[
			(0., 0.21, 0xad4f29),
			(0.06, 0.24, 0xffb655),
			(h - 0.06, 0.48, 0xb35821),
			(h, 0.56, 0xffcb76),
			(h + 0.095, 0.56, 0xe9933b),
			(h + 0.16, 0.46, 0xb95632),
			(h + 0.17, 0., 0),
		],
	);
	// Toasted diamond recesses. Alternate half a cell at each row.
	let rows = (h * 8.).round() as usize;
	let waffle = |i, j, bias| {
		let t = j as f32 / rows as f32;
		p + radial(turn(i, 18)) * (0.255 + 0.25 * t + bias) + Z * (0.07 + (h - 0.14) * t)
	};
	for j in 1..rows {
		for i in 0..9 {
			let col = 2 * i + (j % 2);
			let a = waffle(col, j - 1, 0.);
			let b = waffle(col + 1, j, 0.);
			let c = waffle(col, j + 1, 0.);
			let d = waffle(col + 17, j, 0.);
			let center = waffle(col, j, -0.024);
			m.triangle([a, b, center], 0xffbc62);
			m.triangle([b, c, center], 0xd57334);
			m.triangle([c, d, center], 0xbe5d2d);
			m.triangle([d, a, center], 0xffde8a);
		}
	}

	// Pipe the ice cream in a single tapered coil around a soft core.
	ellipsoid(m, rim + Z * 0.42, Vec3(0.52, 0.52, 0.47), icing, 14, Finish::Candy);
	let coil = |t: f32| {
		let ray = radial(TAU * (3. * t - 0.25));
		let radius = 0.28 * (1. - t * t * 0.60);
		let center = rim + Z * (0.25 + 1.04 * t) + ray * (0.405 * (1. - t * t));
		(center, radius, ray)
	};
	let point = |i, j| {
		let (center, r, ray) = coil(i as f32 / 45.);
		let (s, c) = turn(j, 10).sin_cos();
		center + (ray * c + Z * s) * r * if j % 2 == 0 { 1. } else { 0.88 }
	};
	for i in 0..45 {
		for j in 0..10 {
			m.quad(
				[point(i, j), point(i + 1, j), point(i + 1, j + 1), point(i, j + 1)],
				tint(icing, [1.12, 0.94, 1.07, 0.88, 0.78, 0.72, 0.65, 0.69, 0.77, 0.94][j]),
			);
		}
		if i % 3 == 0 {
			let (center, r, ray) = coil((i as f32 + 0.5) / 45.);
			let q = center + (ray * 0.84 + Z * 0.4) * r;
			let tilt = (Z.cross(ray) + (Z - ray * 0.45) * if i % 2 == 0 { 0.85 } else { -0.5 }) * 0.05;
			m.rod(q - tilt, q + tilt, 0.022, DROPS[i % DROPS.len()], 4);
		}
	}
	let cherry = rim + Z * 1.37;
	ellipsoid(m, cherry, Vec3f::dup(0.16), RED, 10, Finish::Candy);
	m.bead(cherry + Vec3(-0.066, 0.103, 0.096), 0.037, 0.032, CREAM, 5);
	m.rod(cherry + Z * 0.12, cherry + Vec3(0.125, -0.04, 0.30), 0.023, 0x713033, 5);
}

fn cane(m: &mut Mesh, p: Vec3f, height: f32, side: f32) {
	// Twist the stripes through the bend along the changing local tangent.
	let hook = |i: usize, j, color| {
		let a = (i as f32 - 20.).max(0.) * PI / 20.;
		let (s, c) = a.sin_cos();
		let axis = X * side;
		let center = p + axis * (0.235 * (1. - c)) + Z * (0.235 * s + height * i.min(20) as f32 / 20.);
		let (u, v) = (turn(j, 8) + i as f32 * 0.32).sin_cos();
		let normal = (axis * c - Z * s) * u + Y * v;
		Vertex { normal, finish: Finish::Candy, ..Vertex::new(center + normal * 0.095, color) }
	};
	for i in 0..40 {
		for j in 0..8 {
			let color = if j % 4 < 2 { CREAM } else { RED };
			let a = hook(i, j, color);
			let b = hook(i + 1, j, color);
			let c = hook(i + 1, j + 1, color);
			let d = hook(i, j + 1, color);
			m.triangles.extend([[a, b, c], [a, c, d]]);
		}
	}
	m.bead(p + X * side * 0.47 + Z * height, 0.093, 0.056, CREAM, 8);
	for i in 0..5 {
		m.bead(p + radial(turn(i, 5)) * 0.146 + Z * 0.075, 0.125, 0.132, 0x2bcafc, 5);
	}
}

fn balloons(m: &mut Mesh, p: Vec3f, h: f32) {
	for (i, offset) in [Vec3(-0.43, 0., -0.21), Vec3(0., 0.075, 0.13), Vec3(0.43, -0.09, -0.30)].into_iter().enumerate() {
		let center = p + offset + Z * h;
		let knot = center - Z * 0.41;
		m.rod(p, knot, 0.013, CREAM, 4);
		m.bead(p + X * (i as f32 - 1.) * 0.16 + Z * 0.08, 0.13, 0.128, DROPS[i], 6);
		m.lathe(knot, 7, &[(-0.055, 0.075, DROPS[i]), (0.05, 0.018, 0)]);
		ellipsoid(m, center, Vec3(0.33, 0.33, 0.417), DROPS[i], 10, Finish::Candy);
		ellipsoid(m, center + Vec3(-0.16, 0.21, 0.22), Vec3(0.052, 0.064, 0.092), CREAM, 5, Finish::Candy);
	}
}

fn cake(m: &mut Mesh, p: Vec3f, width: f32, depth: f32, h: f32, glaze: u32) {
	for (level, thickness, color, extra) in
		[(0., 0.36, 0x732f31, 0.), (0.36, 0.12, 0xffb15a, 0.), (0.48, 0.44, 0x923c30, 0.), (0.92, 0.08, glaze, 0.025)]
	{
		m.block(p + Z * ((level + thickness * 0.5) * h), Vec3(width + extra, depth + extra, thickness * h), color);
	}
	// Icing scallops and drips on the front and sides.
	for side in [Y, X, -X] {
		let (length, across) = if side == Y { (width, depth) } else { (depth, width) };
		let steps = (length * 6.).ceil() as usize;
		for i in 0..steps {
			let t = (i as f32 + 0.5) / steps as f32 - 0.5;
			let q = p + side * (across * 0.5 - 0.038) + Z.cross(side) * (t * length);
			let drip = if i % 4 == 2 { 0.168 } else { 0.074 };
			m.bead(q + Z * (h + 0.027 - drip), 0.103, drip, glaze, 6);
		}
	}
}

pub(super) fn build(m: &mut Mesh) {
	// The towers rise from a single golden cookie.
	let base = Vec3(-1.75, -1.05, 0.);
	m.lathe(base, 26, &[(0., 1.38, 0xac5024), (0.09, 1.41, 0xd78033), (0.16, 1.34, 0xf4ac54), (0.16, 0., 0)]);
	for i in 0..13 {
		let p = base + radial(turn(i, 13)) * 1.17 + Z * 0.16;
		m.bead(p, 0.084, 0.06, 0x66252c, 6);
	}
	m.bead(base + Y * 0.57 + Z * 0.16, 0.135, 0.086, 0x66252c, 7);
	cone(m, Vec3(-1.75, -1.70, 0.16), 1.46, 0xff72cf);
	cone(m, Vec3(-2.51, -0.51, 0.16), 1., 0x6ad8ff);
	cone(m, Vec3(-1.04, -0.64, 0.16), 0.89, 0x93dfff);

	cake(m, Vec3(1.42, -1.25, 0.), 1.82, 1.59, 0.64, 0x69edff);
	for i in 0..14 {
		let p = Vec3(0.69 + (i % 7) as f32 * 0.243, -0.75 - (i / 7) as f32 * 0.28, 0.65);
		let dir = radial(i as f32 * 1.95) * 0.072;
		m.rod(p - dir, p + dir, 0.023, DROPS[(i * 3) % 7], 5);
	}
	cane(m, Vec3(1.32, -1.53, 0.64), 1.36, -1.);
	cane(m, Vec3(1.61, -1.46, 0.64), 1.26, 1.);
	cane(m, Vec3(-3.38, -1.06, 0.), 1.65, -1.);
	cane(m, Vec3(-3.54, 0.79, 0.), 1.16, 1.);
	cane(m, Vec3(-2.38, 0.98, 0.), 1.04, -1.);

	for (x, y, w, d) in [
		(-1.45, 0.97, 0.34, 0.88),
		(0.12, 0.36, 3.48, 0.34),
		(1.69, 0.805, 0.34, 0.55),
		(0.525, 1.25, 2.67, 0.34),
		(-0.64, 0.89, 0.34, 0.38),
	] {
		cake(m, Vec3(x, y, 0.), w, d, 0.51, 0xff67ba);
	}
	balloons(m, Vec3(-0.09, -1.24, 0.), 2.15);
	balloons(m, Vec3(3.12, -1.45, 0.), 2.13);
	balloons(m, Vec3(2.85, 0.93, 0.), 1.64);
	for (i, (x, y)) in [
		(-3.58, -1.94),
		(-3.37, 0.12),
		(-2.03, 0.57),
		(-1.08, 0.78),
		(-0.1, 0.83),
		(0.52, 0.80),
		(1.2, 0.83),
		(0.05, -0.27),
		(0.18, -0.68),
		(2.17, 0.93),
		(2.57, 0.39),
		(2.05, -0.17),
		(3.39, -0.64),
		(3.61, 0.24),
		(3.54, 1.14),
		(3.17, 0.08),
		(3.76, -1.60),
		(0.27, -2.05),
	]
	.into_iter()
	.enumerate()
	{
		let p = Vec3(x, y, 0.);
		let color = DROPS[(i * 3) % DROPS.len()];
		m.lathe(p, 8, &[(0., 0.132, tint(color, 0.8)), (0.1, 0.13, color), (0.19, 0.091, tint(color, 1.1)), (0.23, 0., 0)]);
		m.bead(p + Vec3(-0.05, 0.07, 0.18), 0.032, 0.03, CREAM, 4);
	}
}

/// Coin-operated gumball dispenser. An open front reveals the candy behind
/// the two reflected streaks on the globe.
pub(super) fn toy(m: &mut Mesh) {
	const CHROME: u32 = 0xbcd8e4;
	const RIM: u32 = 0x961638;
	m.lathe(
		O,
		16,
		&[
			(0., 0.39, RIM),
			(0.055, 0.42, RED),
			(0.115, 0.42, 0xff4c46),
			(0.15, 0.37, 0xd61536),
			(0.52, 0.315, RIM),
			(0.54, 0.34, GOLD),
			(0.59, 0.345, RED),
			(0.63, 0.32, 0x572a49),
			(0.63, 0., 0),
		],
	);
	m.block(Vec3(0., 0.349, 0.323), Vec3(0.29, 0.083, 0.39), RIM);
	m.block(Vec3(0., 0.391, 0.323), Vec3(0.239, 0.015, 0.35), CHROME);
	m.block(Vec3(0., 0.403, 0.21), Vec3(0.17, 0.026, 0.085), 0x24112f);
	m.block(Vec3(0., 0.411, 0.36), Vec3(0.204, 0.052, 0.035), 0x53779c);
	m.block(Vec3(0., 0.405, 0.45), Vec3(0.085, 0.018, 0.022), 0x24112f);
	m.rod(Vec3(0., 0.39, 0.36), Vec3(0., 0.456, 0.36), 0.041, CREAM, 8);

	let center = Z * 0.889;
	ellipsoid(m, center, Vec3(0.331, 0.331, 0.346), 0x4688c8, 12, Finish::Candy);
	for (row, (r, z)) in [(0.287, 0.676), (0.335, 0.823), (0.327, 0.97), (0.24, 1.103)].into_iter().enumerate() {
		let n = if row == 3 { 9 } else { 12 };
		for i in 0..n {
			let p = radial(turn(i, n) + 0.23 * row as f32) * r + Z * z;
			m.bead(p, 0.089, 0.097, DROPS[(i + 3 * row) % DROPS.len()], 7);
		}
	}
	// Glass highlights follow the curvature, alternating broad and narrow.
	for (side, steps) in [(-1., 5), (1., 3)] {
		let edge = |i, sign: f32| {
			let t = i as f32 / steps as f32;
			let (s, c) = (t * 0.88 - 0.20).sin_cos();
			let a = side * (0.85 + sign * (0.035 + t * 0.086));
			center + (X * (c * a.sin()) + Y * (c * a.cos()) + Z * s) * 0.443
		};
		for i in 0..steps {
			m.quad([edge(i, -1.), edge(i, 1.), edge(i + 1, 1.), edge(i + 1, -1.)], 0xecffff);
		}
	}
	m.lathe(O, 16, &[(1.127, 0.31, RIM), (1.173, 0.33, RED), (1.224, 0.29, 0xff4c4a), (1.26, 0.09, GOLD), (1.26, 0., 0)]);
	m.bead(Z * 1.275, 0.086, 0.063, GOLD, 8);
}
