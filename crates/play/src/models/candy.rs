use super::*;
pub(crate) mod canes;
pub(crate) mod displays;
pub(crate) mod furniture;
pub(crate) mod pastry;
mod sculpture;
pub(crate) use sculpture::sculpture;

const ICING: u32 = 0xfff1cf;
const RASPBERRY: u32 = 0xe02355;
const MINT: u32 = 0x32d4bf;
const CHOCOLATE: u32 = 0x733547;
const SPRINKLES: [u32; 5] = [MINT, 0xff6497, 0x9664dd, 0xffce2f, RASPBERRY];

pub(crate) fn polish(m: &mut Mesh, draw: impl FnOnce(&mut Mesh)) {
	let first = m.triangles.len();
	draw(m);
	for v in m.triangles[first..].iter_mut().flatten() {
		v.finish = Finish::Candy;
	}
}

fn candy_cane(m: &mut Mesh, p: Vec3f, radius: f32, height: f32) {
	let edge = |i, j| {
		let z = (j as f32) * height / 7.;
		let a = turn(i, 8) + z / radius;
		p + radial(a) * radius + Z * z
	};
	for i in 0..8 {
		let color = if i % 4 < 2 { RASPBERRY } else { ICING };
		for j in 0..7 {
			m.quad([edge(i, j), edge(i + 1, j), edge(i + 1, j + 1), edge(i, j + 1)], color);
		}
	}
}

// A pinwheel of five ribbons swept over a curved candy disc.
fn lollipop(m: &mut Mesh) {
	let p = Z * 2.13 - Y * 0.36;
	m.rod(-Z * 0.15, p, 0.12, ICING, 8);
	m.bead(Z * 0.12, 0.29, 0.25, MINT, 8);
	let axis = (Y + Z * 0.72).norm();
	let up = X.cross(axis);
	let point = |i, r: f32, d: f32| {
		let (s, c) = (turn(i, 20) + r * 2.4).sin_cos();
		p + axis * d + (X * c + up * s) * r
	};
	let face = |i, r: f32| point(i, r, 0.30 - 0.21 * r * r);
	for i in 0..20 {
		let color = [RASPBERRY, 0xff4669, ICING, ICING][i % 4];
		m.triangle([p + axis * 0.30, face(i, 0.10), face(i + 1, 0.10)], color);
		for j in 1..9 {
			let r = j as f32 * 0.10;
			m.quad([face(i + 1, r), face(i + 1, r + 0.10), face(i, r + 0.10), face(i, r)], color);
		}
		let a = |i| point(i, 0.93, 0.061);
		let b = |i| point(i, 0.93, -0.092);
		m.quad([face(i, 0.9), face(i + 1, 0.9), a(i + 1), a(i)], ICING);
		m.quad([a(i), a(i + 1), b(i + 1), b(i)], RASPBERRY);
		m.triangle([b(i), b(i + 1), p - axis * 0.22], color);
	}
	let knot = Z * 0.74 - Y * 0.022;
	for sign in [-1., 1.] {
		m.triangle([knot, knot + X * (0.39 * sign) + Z * 0.21, knot + X * (0.41 * sign) - Z * 0.17], MINT);
	}
	m.bead(knot, 0.13, 0.11, 0xfdb333, 6);
}

fn gumdrop(m: &mut Mesh, p: Vec3f, r: f32, h: f32, color: u32) {
	let first = m.triangles.len();
	m.lathe(
		p,
		9,
		&[
			(-0.15, r * 0.85, tint(color, 0.76)),
			(h * 0.15, r, color),
			(h * 0.72, r * 0.77, tint(color, 1.15)),
			(h * 0.93, r * 0.54, tint(color, 1.19)),
			(h, 0., 0),
		],
	);
	gumdrop_glaze(m, first, p, r, h);
}

// Keep the low-poly outline and let the highlight travel over the curved
// shoulder, replacing the painted white dot on the front of the sweet.
pub(crate) fn gumdrop_glaze(m: &mut Mesh, first: usize, p: Vec3f, r: f32, h: f32) {
	for v in m.triangles[first..].iter_mut().flatten() {
		let d = v.pos - p;
		v.normal = (d.xy() / r).vec3(2.4 * (d.z / h - 0.52).max(0.) + 0.09).norm();
		v.finish = Finish::Candy;
	}
}

fn cottage(m: &mut Mesh) {
	m.block(Z * 0.58, Vec3(1.86, 1.70, 1.49), 0xc86b37);
	for sign in [-1., 1.] {
		let eave = X * (1.17 * sign) + Z * 1.24;
		let peak = Z * 2.31;
		let side = Y * 1.08;
		m.triangle([Y * (0.85 * sign) + Z * 1.29 - X, Y * (0.85 * sign) + Z * 1.29 + X, Y * (0.85 * sign) + peak], 0xc86b37);
		m.quad([peak - side, eave - side, eave + side, peak + side], CHOCOLATE);
		m.rod(eave - side, eave + side, 0.132, ICING, 7);
		for i in 0..5 {
			let y = Y * (i as f32 - 2.) * 0.422;
			m.rod(peak + y, eave + y, 0.043, 0xa65252, 4);
			m.bead(eave + y - Z * 0.049, 0.149, 0.177, ICING, 5);
			for j in 0..2 {
				let candy = peak + (eave - peak) * (0.29 + 0.36 * j as f32) + y + Z * 0.065;
				m.bead(candy, 0.13, 0.115, SPRINKLES[(i + 2 * j) % 5], 5);
			}
		}
		m.rod(peak + side, eave + side, 0.114, ICING, 7);
		candy_cane(m, X * (0.89 * sign) + Y * 0.81 - Z * 0.10, 0.116, 1.43);
	}
	m.rod(Z * 2.31 - Y * 1.09, Z * 2.31 + Y * 1.09, 0.135, ICING, 8);
	// A biscuit door with a golden handle, and a circular attic window.
	m.block(Z * 0.41 + Y * 0.88, Vec3(0.76, 0.17, 0.85), CHOCOLATE);
	m.rod(Z * 0.78 + Y * 0.87, Z * 0.78 + Y * 0.965, 0.38, CHOCOLATE, 12);
	m.bead(Vec3(0.225, 0.985, 0.49), 0.081, 0.081, GOLD, 6);
	m.rod(Z * 1.55 + Y * 0.85, Z * 1.55 + Y * 0.94, 0.31, ICING, 10);
	m.light(0.8, |m| m.rod(Z * 1.55 + Y * 0.94, Z * 1.55 + Y * 0.96, 0.248, LIGHT, 10));
	let p = Z * 1.55 + Y * 0.97;
	m.block(p, Vec3(0.57, 0.056, 0.056), CHOCOLATE);
	m.block(p, Vec3(0.056, 0.056, 0.57), CHOCOLATE);
}

pub(super) fn build(m: &mut Mesh, kind: PropKind) {
	match kind {
		PropKind::Tree => polish(m, lollipop),
		PropKind::Rock => {
			gumdrop(m, Vec3(0.17, -0.18, 0.), 0.56, 0.96, 0xae55e3);
			gumdrop(m, Vec3(-0.34, 0.14, 0.), 0.40, 0.72, MINT);
			gumdrop(m, Vec3(0.32, 0.34, 0.), 0.33, 0.51, 0xff4c83);
		}
		PropKind::Bush => {
			for (i, color) in SPRINKLES.into_iter().enumerate() {
				let p = radial(turn(i, SPRINKLES.len())) * 0.26 + Z * 0.072;
				m.bead(p, 0.23, 0.22, color, 5);
			}
			m.bead(Z * 0.24, 0.22, 0.24, ICING, 7);
		}
		PropKind::Lamp => {
			candy_cane(m, -Z * 0.10, 0.117, 1.12);
			m.bead(Z * 0.86, 0.21, 0.094, MINT, 7);
			m.light(1., |m| m.bead(Z * 1.12, 0.25, 0.29, LIGHT, 9));
			m.bead(Z * 1.38, 0.10, 0.11, RASPBERRY, 7);
		}
		PropKind::Landmark => cottage(m),
		_ => unreachable!(),
	}
}

/// A pair of striped piers and wafer pavers mark each tunnel mouth,
/// visible from the grass even when looking down on the ice deck.
pub(crate) fn passage(m: &mut Mesh, outside: f32, end: f32, height: f32) {
	let wafer = if end == 0. { 0xf3b65c } else { 0xbf6132 };
	m.block(Z * 0.012, Vec3f(0.992, 0.986, 0.044), CHOCOLATE);
	m.block(Z * 0.036, Vec3f(0.932, 0.923, 0.032), wafer);
	if outside == 0. {
		return;
	}
	for n in 1..=2 {
		let p = X * (outside * n as f32);
		m.block(p, Vec3f(0.99, 0.985, 0.06), CHOCOLATE);
		m.block(p + Z * 0.028, Vec3f(0.93, 0.92, 0.046), wafer);
		if end == 0. {
			// A white icing chevron points under the deck.
			for sign in [-1., 1.] {
				let a = p + Y * sign * 0.32 + X * outside * 0.13 + Z * 0.058;
				let b = p - X * outside * 0.17 + Z * 0.058;
				let d = X * outside * 0.14;
				m.quad([a, b, b + d, a + d], ICING);
			}
		}
	}
	if end != 0. {
		let foot = X * (outside * 0.57) + Y * (end * 0.45);
		candy_cane(m, foot, 0.16, height);
		m.bead(foot + Z * 0.15, 0.23, 0.19, CHOCOLATE, 9);
		m.light(0.48, |m| m.bead(foot + Z * height, 0.215, 0.18, 0xffd460, 10));
	}
}
