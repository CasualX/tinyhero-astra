//! A tiny midway. The doorway and mirrored statues are cast from the
//! full-size sculptures, with two pleated canvas pavilions behind them.
use super::*;

const CYAN: u32 = 0x00dbf3;
const PINK: u32 = 0xff0095;
const VIOLET: u32 = 0x510c62;
const ROSE: u32 = 0xf32a59;
const DECK: f32 = 0.145;

fn pavilion(m: &mut Mesh) {
	// Each gusset runs from the finial down into one scallop, with
	// a fuller ridge in the middle and a rolled gold hem on the edge.
	const PANELS: usize = 16;
	for i in 0..PANELS {
		let color = if i % 2 == 0 { PINK } else { CYAN };
		let seam = |j| {
			let d = radial(turn(j, 2 * PANELS));
			let fold = (j % 2) as f32;
			[
				d * 0.065 + Z * 2.71,
				d * 0.34 + Z * (2.31 + 0.043 * fold),
				d * 0.77 + Z * (2.025 + 0.093 * fold),
				d * (1.22 + 0.035 * fold) + Z * (1.85 + 0.086 * fold),
				d * (1.36 + 0.045 * fold) + Z * (1.72 + 0.033 * fold),
				d * (1.35 + 0.055 * fold) + Z * (1.52 - 0.17 * fold),
				d * (1.34 + 0.055 * fold) + Z * (1.48 - 0.17 * fold),
			]
		};
		let a = radial(turn(i, PANELS));
		let b = radial(turn(i + 1, PANELS));
		for j in 0..2 {
			let left = seam(2 * i + j);
			let right = seam(2 * i + j + 1);
			for (k, ink) in [color, color, color, color, tint(color, 0.84), GOLD].into_iter().enumerate() {
				m.quad([left[k], left[k + 1], right[k + 1], right[k]], ink);
			}
		}
		if (2..6).contains(&i) {
			// Recessed mouth of the tent.
			m.quad([a * 0.72, b * 0.72, b * 0.86 + Z * 1.98, a * 0.86 + Z * 1.98], 0x140925);
			m.quad([a * 0.66 + Z * 0.01, b * 0.66 + Z * 0.01, b * 1.29 + Z * 0.01, a * 1.29 + Z * 0.01], 0x360d4a);
		} else {
			let skirt = |d| [d * 1.32, d * 1.06 + Z * 0.7, d * 1.22 + Z * 1.83];
			let [l, u, v] = skirt(a);
			let [r, w, x] = skirt(b);
			m.quad([l, r, w, u], tint(color, 0.88));
			m.quad([u, w, x, v], tint(color, 0.69));
		}
	}
	// Tiebacks pull the flaps aside in two cascading pleats.
	for sign in [-1., 1.] {
		let at = |x: f32, y, z| Vec3(sign * x, y, z);
		let knot = at(0.82, 0.88, 0.65);
		for i in 0..4 {
			let edge = |j| {
				let t = j as f32 / 4.;
				let bulge = if j % 2 == 1 { 0.076 } else { 0. };
				[
					at(0.52 + t * 0.57, 1.22 - t * 0.51 + bulge, 0.),
					knot + at((t - 0.5) * 0.25, 0.3 * bulge, 0.),
					at(0.3 + t * 0.82, 1.18 - t * 0.58 + bulge, 1.61),
				]
			};
			let [a, b, c] = edge(i);
			let [d, e, f] = edge(i + 1);
			let color = [CYAN, 0x793bb4, PINK, 0xa21580][i];
			m.quad([a, b, e, d], color);
			m.quad([b, c, f, e], color);
		}
		m.bead(knot, 0.145, 0.105, GOLD, 8);
		m.rod(knot, knot + at(0.12, 0.15, -0.22), 0.024, GOLD, 5);
		m.bead(knot + at(0.12, 0.15, -0.22), 0.058, 0.10, GOLD, 6);
	}

	let crest = Vec3(0., 1.38, 1.85);
	ellipsoid(m, crest, Vec3(0.39, 0.102, 0.29), GOLD, 12, Finish::Paint);
	ellipsoid(m, crest + Y * 0.051, Vec3(0.33, 0.096, 0.23), 0xda4c0a, 12, Finish::Paint);
	m.light(0.48, |m| m.star(crest + Y * 0.159, 0.187, LIGHT));

	m.rod(Z * 2.62, Z * 3.45, 0.04, GOLD, 7);
	m.bead(Z * 2.7, 0.13, 0.11, GOLD, 8);
	m.bead(Z * 3.46, 0.087, 0.092, GOLD, 7);
	let flag = [Vec3(0., 0., 3.42), Vec3(0.3, -0.08, 3.32), Vec3(0.62, 0.04, 3.34), Vec3(0.95, -0.1, 3.47)];
	for (i, pair) in flag.windows(2).enumerate() {
		let [a, b] = [pair[0], pair[1]];
		m.quad([a, b, b - Z * 0.38, a - Z * 0.38], [0x00ac62, 0x34f962, 0x18dd37][i]);
	}
}

fn midway(m: &mut Mesh) {
	let center = Vec3(0., -0.55, DECK);
	m.block(center - Z * 0.079, Vec3(7.54, 3.68, 0.134), VIOLET);
	m.block(center - Z * 0.036, Vec3(7.58, 3.72, 0.054), GOLD);
	let corner = center - Vec3(3.6, 1.8, 0.);
	for i in 0..18 {
		for j in 0..9 {
			let p = corner + Vec3(i as f32, j as f32, 0.) * 0.4;
			let color = if (i + j) % 2 == 0 { ROSE } else { 0x1ec7c9 };
			m.quad([p, p + X * 0.393, p + (X + Y) * 0.393, p + Y * 0.393], color);
		}
	}
	// A gold-edged carpet leads through the clown arch.
	let carpet = Vec3(0., 0.30, DECK + 0.012);
	m.block(carpet, Vec3(1.39, 1.96, 0.018), GOLD);
	m.block(carpet + Z * 0.011, Vec3(1.23, 1.96, 0.01), 0xb80646);

	for side in [-1., 1.] {
		let p = Vec3(side * 3.04, 0.32, DECK);
		m.lathe(p, 18, &[(0., 0.74, VIOLET), (0.064, 0.74, GOLD), (0.112, 0.71, 0x206aba), (0.113, 0., 0)]);
		miniature(m, p + Z * 0.116, 0.68, |m| circus::rabbit(m, -side));
		let pole = Vec3(side * 3.42, -1.72, DECK);
		m.rod(pole, pole + Z * 1.87, 0.046, GOLD, 7);
		m.bead(pole + Z * 1.87, 0.135, 0.14, 0xff5b33, 8);
		m.light(0.45, |m| m.star(pole + Z * 2.12, 0.24, LIGHT));
	}
	// Pennants strung in a gentle arc behind the two peaks.
	let wire = |i| {
		let t = i as f32 / 10. - 1.;
		Vec3(3.42 * t, -1.72, 1.67 + 0.31 * t * t)
	};
	for i in 0..20 {
		let (a, b) = (wire(i), wire(i + 1));
		m.rod(a, b, 0.012, GOLD, 4);
		m.triangle([a, b, (a + b) * 0.5 - Z * 0.36], [CYAN, ROSE, GOLD][i % 3]);
	}
	// Small chase lights along the front edge of the stage.
	m.light(0.67, |m| {
		for i in -12..=12 {
			let bulb = Vec3(i as f32 * 0.30, 1.295, 0.06);
			m.bead(bulb, 0.047, 0.047, if i % 2 == 0 { LIGHT } else { CYAN }, 5);
		}
	});
}

pub(super) fn build(m: &mut Mesh) {
	midway(m);
	miniature(m, Vec3(-1.28, -0.915, DECK), 0.9, pavilion);
	miniature(m, Vec3(1.39, -0.93, DECK), 0.72, pavilion);
	miniature(m, Vec3(-0.14, 0.46, DECK + 0.035), 0.28, |m| {
		circus::arch(m);
		for side in [-1., 1.] {
			let eye = Vec3(0.5 + 0.96 * side, -0.46, 2.78);
			ellipsoid(m, eye, Vec3(0.55, 0.41, 0.48), 0x1e0a37, 10, Finish::Paint);
			m.light(0.6, |m| m.bead(eye + Vec3(-0.06, 0.34, 0.23), 0.11, 0.11, LIGHT, 6));
		}
	});
}

// A wind-up music box with a brass crank and a spring-loaded jester.
pub(super) fn toy(m: &mut Mesh) {
	m.block(Z * 0.25, Vec3(0.84, 0.77, 0.5), 0xca0e75);
	for h in [0.042, 0.464] {
		m.block(Z * h, Vec3(0.892, 0.824, 0.082), GOLD);
		m.block(Z * h, Vec3(0.904, 0.835, 0.043), VIOLET);
	}
	for sign in [-1., 1.] {
		for y in [-0.365, 0.365] {
			m.block(Vec3(sign * 0.398, y, 0.25), Vec3(0.066, 0.067, 0.369), CYAN);
		}
		m.star(Vec3(sign * 0.248, 0.39, 0.244), 0.073, LIGHT);
	}
	m.star(Vec3(0., 0.391, 0.25), 0.174, GOLD);
	let handle = Vec3(0.537, 0., 0.25);
	m.rod(handle - X * 0.14, handle, 0.038, VIOLET, 6);
	m.rod(handle, handle + Z * 0.20, 0.032, GOLD, 6);
	m.rod(handle + Z * 0.20, handle + Vec3(0.131, 0., 0.20), 0.052, ROSE, 8);
	// Lean the spring out of the lid to meet the low aisle camera.
	miniature(m, Vec3(0., -0.08, 0.497), 0.478, |m| {
		let first = m.triangles.len();
		circus::jack_in_the_box(m, 0.747, 0.137);
		let (s, c) = 0.49_f32.sin_cos();
		let lean = |p: Vec3f| Vec3(p.x, c * p.y + s * p.z, c * p.z - s * p.y);
		for v in m.triangles[first..].iter_mut().flatten() {
			v.pos = lean(v.pos);
			v.normal = lean(v.normal);
		}
	});
}
