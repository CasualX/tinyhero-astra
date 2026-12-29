//! Candy Cane Lane furniture, anchored to the solid cells of each prop.
use super::*;

// A rounded rectangle swept through a series of (height, inset, color)
// rings. The final color caps the top. The blanket has one folded corner.
pub(super) fn slab(m: &mut Mesh, p: Vec3f, width: f32, depth: f32, radius: f32, fold: f32, profile: &[(f32, f32, u32)]) {
	let ring = |z, inset: f32| -> [Vec3f; 12] {
		let (x, y) = (width * 0.5 - inset, depth * 0.5 - inset);
		// Keep a short straight edge even on the narrowest bench bevel.
		// Coincident corner endpoints would collapse the side triangles.
		let r = (radius - inset * 0.5).min(0.99 * x.min(y));
		std::array::from_fn(|i| {
			if i < 3 && fold > 0. {
				let f = i as f32 * 0.5;
				return p + Vec3(x - f * fold, y - (1. - f) * fold, z);
			}
			let (sx, sy) = [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)][i / 3];
			// Each corner turns a full quarter circle in two 45-degree steps.
			// The adjacent endpoints then line up with the straight icing.
			p + Vec3(sx * (x - r), sy * (y - r), z) + radial(turn(i - i / 3, 8)) * r
		})
	};
	let (z, inset, mut paint) = profile[0];
	let mut rim = ring(z, inset);
	for &(height, inset, color) in &profile[1..] {
		let next = ring(height, inset);
		for i in 0..12 {
			let j = (i + 1) % 12;
			m.quad([rim[i], rim[j], next[j], next[i]], paint);
		}
		rim = next;
		paint = color;
	}
	for i in 0..12 {
		m.triangle([Vec3(p.x, p.y, rim[i].z), rim[i], rim[(i + 1) % 12]], paint);
	}
}

#[test]
fn rounded_slab_has_straight_sides_between_tangent_points() {
	let mut m = Mesh::default();
	slab(&mut m, O, 5., 5., 0.48, 0., &[(0., 0., ICING), (1., 0., ICING)]);
	for side in [X, -X, Y, -Y] {
		for end in [-1., 1.] {
			let p = side * 2.5 + side.cross(Z) * (2.02 * end) + Z;
			assert!(m.triangles.iter().flatten().any(|v| v.pos.distance(p) < 0.0001));
		}
	}
}

pub(crate) fn bed(m: &mut Mesh) {
	let p = X + Y * 0.5;
	for sign in [-1., 1.] {
		m.contact(p + X * (0.66 * sign), 1.33, 0.46);
	}
	slab(
		m,
		p,
		2.96,
		1.96,
		0.25,
		0.,
		&[
			(-0.04, 0.05, 0x391e27),
			(0.08, 0., 0x613231),
			(0.17, 0., 0x935038),
			(0.21, 0.06, 0x502832),
			(0.21, 0.10, 0xffd48c),
			(0.28, 0.06, 0xffedb5),
			(0.46, 0.06, 0xfff3cd),
			(0.51, 0.12, ICING),
		],
	);
	let wafer = p - X * 0.32;
	slab(
		m,
		wafer,
		2.31,
		1.93,
		0.22,
		0.81,
		&[(0.50, 0.04, 0x47202a), (0.56, 0., 0x643032), (0.65, 0., 0x985139), (0.71, 0.065, 0x6a3830)],
	);
	// Dark dimple centers with a toasted lip catching the light.
	for row in 0..4 {
		for col in 0..4 {
			if row + col == 6 {
				continue;
			}
			let hole = wafer + Vec3((col as f32 - 1.5) * 0.55, (row as f32 - 1.5) * 0.447, 0.716);
			for i in 0..8 {
				let a = radial(turn(i, 8));
				let b = radial(turn(i + 1, 8));
				let lip = if i < 4 { 0x45202a } else { 0xae6440 };
				m.quad([hole + a * 0.134, hole + b * 0.134, hole + b * 0.093, hole + a * 0.093], lip);
				m.triangle([hole, hole + a * 0.093, hole + b * 0.093], 0x281623);
			}
		}
	}
	for sign in [-1., 1.] {
		let pillow = p + Vec3(1.075, 0.439 * sign, 0.);
		slab(
			m,
			pillow,
			0.626,
			0.85,
			0.21,
			0.,
			&[
				(0.50, 0.085, 0x87a5d4),
				(0.61, 0.008, 0xe3f8ff),
				(0.65, 0., 0xa9d2fa),
				(0.758, 0.044, 0xe0f3ff),
				(0.835, 0.15, 0xfffdff),
			],
		);
	}
}

pub(crate) fn bedside_drop(m: &mut Mesh, color: u32) {
	m.contact(O, 0.59, 0.47);
	gumdrop(m, O, 0.43, 0.70, color);
}

pub(crate) fn dresser(m: &mut Mesh) {
	let p = X * 0.5;
	slab(m, p - Y * 0.08, 1.94, 0.80, 0.1, 0., &[(-0.035, 0.04, 0x12528a), (0.14, 0., 0x1678a1), (1.72, 0., 0x28cde1)]);
	for sign in [-1., 1.] {
		let column = p + X * (0.47 * sign);
		m.contact(column, 0.86, 0.46);
		// Step back slightly so the four drawer pulls read separately from above.
		for i in 0..4 {
			let front = column + Vec3(0., 0.535 - 0.044 * i as f32, 0.285 + 0.395 * i as f32);
			m.light(0.29, |m| {
				m.block(front - Y * 0.12, Vec3(0.873, 0.24, 0.35), 0x25e6f4);
				m.block(front + Z * 0.143, Vec3(0.86, 0.028, 0.047), 0x9ffff6);
			});
			let pull = front + Y * 0.042;
			m.light(0.38, |m| {
				m.bead(pull, 0.082, 0.078, 0xff6bab, 8);
				m.bead(pull + Vec3(-0.027, 0.05, 0.047), 0.028, 0.025, 0xfff3ef, 5);
			});
		}
	}
	slab(
		m,
		p - Y * 0.045,
		1.997,
		0.92,
		0.13,
		0.,
		&[(1.66, 0.07, 0x1881ad), (1.71, 0., 0x4eedff), (1.82, 0., 0xc3ffff), (1.895, 0.08, 0x67f2ff)],
	);
	for i in 0..6 {
		m.bead(p + Vec3((i as f32 - 2.5) * 0.309, 0.353, 1.737), 0.16, 0.12, 0x69f5ff, 7);
	}
}

pub(crate) fn bench(m: &mut Mesh) {
	let p = X * 0.5;
	for x in [-1.25, 0., 1.25] {
		m.contact(p + X * x, 0.886, 0.45);
	}
	slab(
		m,
		p,
		3.98,
		0.985,
		0.41,
		0.,
		&[
			(-0.05, 0.12, 0xb85b26),
			(0.15, 0., 0xec8938),
			(0.84, 0., 0xffac4d),
			(1.027, 0.082, 0xffd479),
			(1.124, 0.218, 0xffd984),
		],
	);
}

pub(crate) fn pedestal(m: &mut Mesh, p: Vec3f) {
	m.contact(p, 0.9, 0.46);
	for sign in [-1., 1.] {
		m.bead(p + Vec3(sign * 0.715, 0., 0.24), 0.275, 0.24, 0xff303c, 8);
	}
	m.lathe(
		p,
		12,
		&[
			(-0.04, 0.63, 0xa8223f),
			(0.095, 0.72, 0xf83349),
			(0.19, 0.65, 0xff7b5c),
			(0.25, 0.34, 0xd02246),
			(0.5, 0.31, 0xff485c),
			(0.6, 0.704, 0),
		],
	);
}

// A candy-studded oven spanning the 3 x 2 hearth. The opening recedes
// into the chocolate lining, with a raised sugar rim around the arch.
pub(crate) fn fireplace(m: &mut Mesh) {
	let p = Y * 0.5;
	let blue = 0x46c9ed;
	let frost = 0x93f1ff;
	let gems = [0xff3559, 0x93e429, 0xfecc22, 0x7742db, 0x218eff, 0xff51ab];
	let sweet = |m: &mut Mesh, center, i: usize| {
		m.light(0.18, |m| m.bead(center, 0.154, 0.15, gems[i % gems.len()], 8));
		m.bead(center + Vec3(-0.052, 0.084, 0.094), 0.041, 0.038, 0xfff9ef, 5);
	};
	slab(m, p, 2.998, 2., 0.33, 0., &[(-0.055, 0.05, 0x24779c), (0.14, 0., blue), (0.27, 0.064, 0xb6f8ff)]);
	// A dark hearth under the arch stays visible from the high camera.
	m.block(p + Y * 0.504 + Z * 0.276, Vec3(1.17, 0.84, 0.026), 0x171731);
	m.block(p + Y * 0.878 + Z * 0.29, Vec3(1.18, 0.14, 0.03), 0x245592);
	m.block(p - Y * 0.43 + Z * 0.96, Vec3(2.42, 1., 1.62), 0x241938);
	for sign in [-1., 1.] {
		let pillar = p + X * (1.025 * sign);
		m.contact(pillar, 1.27, 0.49);
		slab(m, pillar, 0.934, 1.958, 0.23, 0., &[(0.18, 0.023, blue), (0.70, 0., frost), (1.72, 0.04, frost)]);
		for i in 0..3 {
			sweet(m, pillar + Vec3(0.147 * sign, 0.945, 0.42 + 0.416 * i as f32), i + if sign > 0. { 0 } else { 3 });
		}
	}
	let spring = p + Z * 0.82;
	let arch = |i, r: f32| {
		let (s, c) = (PI * i as f32 / 12.).sin_cos();
		spring + X * (r * c) + Z * (r * s)
	};
	for i in 0..12 {
		let a = arch(i, 0.579);
		let b = arch(i + 1, 0.579);
		let top = |v: Vec3f| Vec3(v.x, v.y, 1.736);
		let front = Y * 0.959;
		m.quad([a, b, b + front, a + front], 0x275286);
		m.quad([a + front, b + front, top(b) + front, top(a) + front], frost);
		m.rod(a + front, b + front, 0.071, 0xe3fbff, 7);
		if i % 2 == 0 {
			sweet(m, arch(i + 1, 0.824) + front, i / 2 + 1);
		}
	}
	slab(m, p, 3., 1.97, 0.36, 0., &[(1.59, 0., blue), (1.76, 0., frost), (2.12, 0.16, 0xc3faff), (2.31, 0.394, 0x83e7ff)]);
	for i in 0..7 {
		sweet(m, p + Vec3((i as f32 - 3.) * 0.392, 0.854, 1.992), i + 3);
	}
	let flue = p - Y * 0.14;
	m.lathe(
		flue,
		16,
		&[
			(2.18, 0.761, blue),
			(2.45, 0.63, frost),
			(3.48, 0.58, blue),
			(3.57, 0.67, frost),
			(3.686, 0.63, 0xe2fbff),
			(3.699, 0.432, 0x244575),
			(3.39, 0.402, 0x1e1831),
			(3.38, 0., 0),
		],
	);
	for i in 0..16 {
		let angle = turn(i, 8) + if i >= 8 { 0.39 } else { 0. };
		sweet(m, flue + radial(angle) * 0.617 + Z * (2.63 + 0.52 * (i / 8) as f32), i);
	}
}
