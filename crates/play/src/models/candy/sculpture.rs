//! The frozen menagerie in the entrance court of Candy Cane Lane.
use super::*;
use thcore::IceFigure;

const BLUE: u32 = 0x2995de;
const CYAN: u32 = 0x52d8ff;
const FROST: u32 = 0xbafaff;
const INDIGO: u32 = 0x143479;
const BERRY: u32 = 0xf02c58;
const TOP: f32 = 1.30;

pub(crate) fn sculpture(figure: IceFigure) -> Mesh {
	let mut m = Mesh::default();
	plinth(&mut m);
	let mut carving = Mesh::default();
	match figure {
		IceFigure::Bunny => bunny(&mut carving),
		IceFigure::Bear => bear(&mut carving),
		IceFigure::Penguin => penguin(&mut carving),
	}
	// A seated pose leans back a little to show the chest from the rink.
	let (s, c) = 0.38f32.sin_cos();
	m.part(&carving, Vec3(0., 0.39, TOP + 0.13), 1., |p| Vec3(p.x, c * p.y - s * p.z, s * p.y + c * p.z));
	m
}

fn plinth(m: &mut Mesh) {
	let size = IceFigure::WIDTH as f32;
	furniture::slab(
		m,
		O,
		size,
		size,
		0.48,
		0.,
		&[
			(-0.04, 0.12, 0x3574af),
			(0.06, 0., 0x6dcdf8),
			(0.15, 0.01, 0xdcffff),
			(0.21, 0.09, 0x4e1f37),
			(0.30, 0.06, 0x8c4236),
			(0.53, 0.06, 0x632638),
			(0.56, 0.08, 0xffcb93),
			(0.63, 0.08, 0x632638),
			(0.66, 0.06, 0x8c4236),
			(0.92, 0.06, 0x552139),
			(1., 0.10, 0x73cdf2),
			(1.05, 0.06, 0xbdfbff),
			(1.16, 0., 0xffffff),
			(1.26, 0.10, 0xa2f8ff),
			(TOP, 0.28, 0x62e1ff),
		],
	);
	for i in 0..4 {
		let dir = radial(turn(i, 4));
		let along = dir.cross(Z);
		m.contact(dir * 1.86, 1.54, 0.64);
		m.contact((dir + along) * 1.97, 1.04, 0.66);
		// A smooth scalloped frosting skirt, tucked under the bevel.
		let section = |j| {
			let t = j as f32 / 64.;
			let drop = (0.5 - 0.5 * (TAU * 8. * t).cos()) * (0.12 + 0.06 * (TAU * 3. * t).cos());
			let p = dir * (size * 0.5) + along * (4.04 * (t - 0.5));
			[
				p + Z * 1.16,
				p + dir * 0.012 + Z * (1.04 - drop),
				p - dir * 0.025 + Z * (1. - drop),
				p - dir * 0.08 + Z * (1.02 - drop),
			]
		};
		let mut a = section(0);
		for j in 1..=64 {
			let b = section(j);
			for (k, color) in [0xb6faff, 0x6fd4fa, 0x3e84c3].into_iter().enumerate() {
				m.quad([a[k], b[k], b[k + 1], a[k + 1]], color);
			}
			a = b;
		}
		for side in [0, 64] {
			m.quad(section(side), 0x98e7ff);
		}
		snowflake(m, (dir + along) * 1.71 + Z * (TOP + 0.014));
	}
	let first = m.triangles.len();
	m.lathe(
		Z * TOP,
		24,
		&[(-0.02, 1.64, BLUE), (0.055, 1.60, FROST), (0.12, 1.51, 0x307fbe), (0.14, 1.32, 0x419fd3), (0.14, 0., 0)],
	);
	for v in m.triangles[first..].iter_mut().flatten() {
		v.finish = Finish::Ice;
	}
}

fn snowflake(m: &mut Mesh, p: Vec3f) {
	for i in 0..6 {
		let d = radial(turn(i, 6));
		m.rod(p, p + d * 0.46, 0.036, 0xeeffff, 5);
		for sign in [-1., 1.] {
			m.rod(p + d * 0.22, p + d * 0.34 + d.cross(Z) * (sign * 0.12), 0.025, FROST, 4);
		}
	}
}

// Retain the chisel planes while softening their edges for the moving glints.
fn ice(m: &mut Mesh, p: Vec3f, radii: Vec3f, color: u32, lean: f32) {
	let first = m.triangles.len();
	ellipsoid(m, O, radii, color, 12, Finish::Ice);
	let (s, c) = lean.sin_cos();
	let rotate = |v: Vec3f| Vec3(c * v.x + s * v.z, v.y, c * v.z - s * v.x);
	for face in &mut m.triangles[first..] {
		let [a, b, c] = face.map(|v| v.pos);
		let flat = (b - a).cross(c - a).norm();
		for v in face {
			v.pos = p + rotate(v.pos);
			v.normal = rotate(v.normal.lerp(flat, 0.44).norm());
			v.finish = Finish::Ice;
		}
	}
}

fn head(m: &mut Mesh, at: Vec3f, color: u32, detail: impl FnOnce(&mut Mesh)) {
	let mut h = Mesh::default();
	ice(&mut h, O, Vec3(0.93, 0.79, 0.83), color, 0.);
	detail(&mut h);
	for sign in [-1., 1.] {
		let p = Vec3(sign * 0.37, 0.72, 0.10);
		ellipsoid(&mut h, p, Vec3(0.115, 0.11, 0.16), INDIGO, 9, Finish::Candy);
		h.bead(p + Vec3(-0.026, 0.094, 0.064), 0.046, 0.046, 0xffffff, 6);
	}
	let (s, c) = 0.51f32.sin_cos();
	m.part(&h, at, 1., |p| Vec3(p.x, c * p.y - s * p.z, s * p.y + c * p.z));
}

fn sitting(m: &mut Mesh, color: u32) {
	ice(m, Z * 0.94, Vec3(0.94, 0.84, 1.08), color, 0.);
	ice(m, Vec3(0., 0.47, 0.93), Vec3(0.70, 0.44, 0.79), FROST, 0.);
	for sign in [-1., 1.] {
		ice(m, Vec3(0.67 * sign, 0.68, 0.25), Vec3(0.44, 0.48, 0.54), CYAN, sign * 0.31);
		ice(m, Vec3(0.69 * sign, 1.08, 0.28), Vec3(0.25, 0.12, 0.32), FROST, sign * 0.31);
		ice(m, Vec3(0.75 * sign, 0.50, 1.14), Vec3(0.30, 0.37, 0.58), color, sign * 0.47);
	}
}

fn bunny(m: &mut Mesh) {
	sitting(m, CYAN);
	head(m, Vec3(0., 0.18, 2.01), CYAN, |h| {
		for sign in [-1., 1.] {
			let ear = Vec3(sign * 0.68, -0.07, 1.08);
			let lean = sign * 0.36;
			ice(h, ear, Vec3(0.34, 0.27, 0.89), CYAN, lean);
			ice(h, ear + Y * 0.19, Vec3(0.21, 0.12, 0.68), 0x767deb, lean);
			ice(h, Vec3(sign * 0.20, 0.71, -0.20), Vec3(0.30, 0.24, 0.26), FROST, 0.);
			h.block(Vec3(sign * 0.067, 0.88, -0.417), Vec3(0.105, 0.12, 0.17), 0xfaffff);
		}
		h.bead(Vec3(0., 0.95, -0.08), 0.13, 0.11, BERRY, 7);
	});
	polish(m, |m| {
		let knot = Vec3(0., 0.99, 1.31);
		for sign in [-1., 1.] {
			let tip = knot + X * sign * 0.40;
			let upper = tip + Z * 0.25;
			let lower = tip - Z * 0.25;
			let fold = tip + Y * 0.13;
			m.triangle([knot, upper, fold], 0xff5476);
			m.triangle([knot, lower, fold], BERRY);
			m.triangle([fold, upper, lower], 0xa30442);
			m.triangle([knot, upper, lower], 0xc40940);
		}
		m.bead(knot + Y * 0.11, 0.14, 0.14, 0xff8990, 8);
	});
}

fn bear(m: &mut Mesh) {
	sitting(m, BLUE);
	head(m, Vec3(0., 0.16, 2.12), CYAN, |h| {
		for sign in [-1., 1.] {
			let ear = Vec3(sign * 0.72, 0., 0.57);
			ice(h, ear, Vec3(0.40, 0.25, 0.40), BLUE, 0.);
			ice(h, ear + Y * 0.18, Vec3(0.25, 0.12, 0.25), FROST, 0.);
		}
		ice(h, Vec3(0., 0.71, -0.20), Vec3(0.46, 0.31, 0.34), FROST, 0.);
		h.bead(Vec3(0., 1.01, -0.11), 0.19, 0.14, INDIGO, 9);
	});
	// Cut a ruby heart with two lobes and a bevel around its perimeter.
	let heart = Vec3(0., 1.06, 1.09);
	let outline = [(0., 0.22), (0.16, 0.37), (0.35, 0.37), (0.50, 0.22), (0.50, 0.04), (0.40, -0.13), (0., -0.51)];
	polish(m, |m| {
		for sign in [-1., 1.] {
			let rim = outline.map(|(x, z)| Vec3(x * sign, 0., z));
			for edge in rim.windows(2) {
				let (a, b) = (heart + edge[0], heart + edge[1]);
				let c = heart + edge[1] * 0.79 + Y * 0.12;
				let d = heart + edge[0] * 0.79 + Y * 0.12;
				m.quad([a, b, c, d], if a.z > heart.z { 0xff7482 } else { 0xae0633 });
				m.triangle([c, d, heart + Y * 0.17], 0xf5103a);
				m.triangle([a, b, heart - Y * 0.23], 0x91052b);
			}
		}
	});
	for sign in [-1., 1.] {
		ice(m, Vec3(sign * 0.57, 0.95, 1.07), Vec3(0.23, 0.20, 0.24), CYAN, 0.);
	}
}

fn penguin(m: &mut Mesh) {
	ice(m, Z * 1.04, Vec3(0.93, 0.86, 1.20), INDIGO, 0.);
	ice(m, Vec3(0., 0.49, 0.97), Vec3(0.73, 0.45, 0.94), FROST, 0.);
	for sign in [-1., 1.] {
		ice(m, Vec3(sign * 0.44, 0.60, 0.08), Vec3(0.41, 0.57, 0.18), CYAN, 0.);
		ice(m, Vec3(sign * 1.01, 0., 1.23), Vec3(0.30, 0.39, 0.83), BLUE, sign * 0.90);
	}
	head(m, Vec3(0., 0.09, 2.19), BLUE, |h| {
		for sign in [-1., 1.] {
			ice(h, Vec3(sign * 0.30, 0.53, 0.), Vec3(0.45, 0.24, 0.54), FROST, 0.);
		}
		h.bead(Vec3(0., 0.89, -0.11), 0.24, 0.16, 0xffac20, 6);
	});
	polish(m, |m| {
		ellipsoid(m, Z * 1.65, Vec3(1., 0.97, 0.28), BERRY, 16, Finish::Candy);
		ellipsoid(m, Vec3(0.48, 0.87, 1.22), Vec3(0.22, 0.14, 0.56), BERRY, 9, Finish::Candy);
	});
}

#[test]
fn carvings_fit_their_plinths() {
	for figure in [IceFigure::Bear, IceFigure::Penguin, IceFigure::Bunny] {
		let m = sculpture(figure);
		for face in &m.triangles {
			let [a, b, c] = face.map(|v| v.pos);
			assert!((b - a).cross(c - a).len_sqr() > 1e-12);
			for v in face {
				assert!(v.normal.len_sqr().is_finite());
				assert!(v.pos.x.abs().max(v.pos.y.abs()) <= IceFigure::WIDTH as f32 * 0.5 + 0.03);
			}
		}
	}
}
