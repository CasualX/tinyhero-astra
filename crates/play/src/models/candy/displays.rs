//! Confectionery displays. Large stands live in the closed gardens.
//! Smaller versions balance on the footprint of a single gumdrop.
use super::*;

const BERRY: u32 = 0xff5481;
const VANILLA: u32 = 0xffdd9b;
const COCOA: u32 = 0x592136;
const CHERRY: u32 = 0xda123b;
const TEAL: u32 = 0x138caa;
const SKY: u32 = 0x90f4ff;

#[derive(Clone, Copy)]
pub(crate) enum Display {
	Cake,
	Sundae,
	Machine,
	Fountain,
	Macarons,
}

impl Display {
	pub(crate) fn draw(self, m: &mut Mesh, seed: u32, scale: f32) {
		let first = m.triangles.len();
		let flavor = [BERRY, MINT, 0xad79ff, 0xffae32][seed as usize % 4];
		let radius = match self {
			Self::Cake => {
				cake(m, flavor);
				2.3
			}
			Self::Sundae => {
				sundae(m, flavor);
				0.82
			}
			Self::Machine => {
				machine(m);
				0.75
			}
			Self::Fountain => {
				fountain(m);
				2.43
			}
			Self::Macarons => {
				macarons(m, seed);
				0.72
			}
		};
		for v in m.triangles[first..].iter_mut().flatten() {
			v.pos *= scale;
		}
		m.contact(O, radius * scale, 0.62);
	}
}

// A fluted piping tip twists and lifts away, leaving a curl at the peak.
fn cream(m: &mut Mesh, p: Vec3f, size: f32) {
	let point = |i: usize, h: f32, r: f32| {
		let d = radial(turn(i, 12) + h * 1.65);
		p + (d * (if i % 2 == 0 { r } else { r * 0.7 }) + Z * h + X * (0.25 * h * h)) * size
	};
	for i in 0..12 {
		let edge = |h, r| [point(i, h, r), point(i + 1, h, r)];
		let [a, b] = edge(0., 0.74);
		let [c, d] = edge(0.27, 1.);
		let [e, f] = edge(0.65, 0.73);
		m.quad([a, b, d, c], VANILLA);
		m.quad([c, d, f, e], ICING);
		m.triangle([e, f, point(i, 1.22, 0.)], 0xfffff0);
	}
}

pub(crate) fn rosette(m: &mut Mesh, base: Vec3f) {
	cream(m, base, 0.32);
	let p = base + Z * 0.33;
	polish(m, |m| m.bead(p, 0.142, 0.15, CHERRY, 7));
	for sign in [-1., 1.] {
		let mid = p + X * (sign * 0.2) - Z * 0.064;
		let tip = mid + X * (sign * 0.18) + Z * 0.09;
		for side in [-1., 1.] {
			m.triangle([p, mid + Y * (side * 0.105), tip], if side > 0. { 0x3bb974 } else { 0x86ed87 });
		}
	}
}

// The scalloped lower edge hangs over the sponge, or over the ice cream.
fn glaze(m: &mut Mesh, p: Vec3f, r: f32, depth: f32, paint: u32) {
	let n = if r > 1. { 40 } else { 24 };
	let rim = |i: usize| {
		let d = radial(turn(i, n));
		let drip = [0.35, 0.82, 1., 0.82][i % 4] * if (i / 4) % 2 == 0 { 1. } else { 0.73 };
		[p + d * r - Z * (drip * depth), p + d * r, p + d * (r - 0.09) + Z * 0.073]
	};
	polish(m, |m| {
		for i in 0..n {
			let [a, b, c] = rim(i);
			let [d, e, f] = rim((i + 1) % n);
			m.quad([a, d, e, b], paint);
			m.quad([b, e, f, c], paint);
			m.triangle([c, f, p + Z * 0.073], paint);
		}
	});
}

fn cake(m: &mut Mesh, flavor: u32) {
	polish(m, |m| m.lathe(O, 26, &[(-0.06, 1.96, TEAL), (0.14, 2.1, GOLD), (0.23, 2.07, ICING), (0.25, 0., 0)]));
	for (i, (r, jam, frosting)) in [(1.81, CHERRY, flavor), (1.22, COCOA, ICING), (0.7, CHERRY, flavor)].into_iter().enumerate()
	{
		let p = Z * (0.24 + i as f32 * 0.84);
		m.lathe(
			p,
			24,
			&[(0., r - 0.04, 0xc96b37), (0.10, r, VANILLA), (0.3, r, jam), (0.4, r, ICING), (0.47, r, VANILLA), (0.78, r, 0)],
		);
		glaze(m, p + Z * 0.76, r + 0.044, 0.26, frosting);
		if i < 2 {
			let count = 12 - i * 4;
			for j in 0..count {
				let pos = p + radial(turn(j, count)) * (r - 0.25) + Z * 0.828;
				cream(m, pos, 0.216);
				polish(m, |m| m.bead(pos + Z * 0.208, 0.122, 0.128, if j % 2 == 0 { CHERRY } else { 0x48329d }, 6));
			}
		}
	}
	for i in 0..3 {
		let p = Z * 2.71 + radial(turn(i, 3) - PI * 0.5) * 0.37;
		candy_cane(m, p, 0.096, 0.72);
		let wick = p + Z * 0.72;
		m.rod(wick, wick + Z * 0.125, 0.024, COCOA, 5);
		m.light(0.76, |m| m.lathe(wick, 7, &[(0.055, 0., 0xff7814), (0.15, 0.126, GOLD), (0.25, 0.104, LIGHT), (0.46, 0., 0)]));
	}
}

fn macarons(m: &mut Mesh, seed: u32) {
	let colors = [0xff8953, MINT, BERRY, 0xad75f5, GOLD];
	for i in 0..(2 + seed as usize % 3) {
		let c = colors[(seed as usize % 5 + i) % 5];
		let lip = tint(c, 0.76);
		let p = Z * (i as f32 * 0.47) + radial(i as f32 * 2.4) * 0.052;
		m.lathe(
			p,
			10,
			&[
				(-0.02, 0.325, lip),
				(0.078, 0.467, c),
				(0.136, 0.474, lip),
				(0.18, 0.427, ICING),
				(0.254, 0.431, lip),
				(0.3, 0.48, c),
				(0.397, 0.45, tint(c, 1.08)),
				(0.458, 0.338, c),
				(0.48, 0., 0),
			],
		);
	}
}

// Toasted wafer sticks, with the spiral baked into the shell.
fn wafer(m: &mut Mesh, a: Vec3f, b: Vec3f) {
	let axis = (b - a).norm();
	let u = axis.cross(Y).norm();
	let v = axis.cross(u);
	let point = |i, j| {
		let t = j as f32 / 10.;
		let (s, c) = (turn(i, 8) + t * 8.).sin_cos();
		a.lerp(b, t) + (u * c + v * s) * 0.124
	};
	for i in 0..8 {
		for j in 0..10 {
			m.quad(
				[point(i, j), point(i + 1, j), point(i + 1, j + 1), point(i, j + 1)],
				if i % 4 < 2 { 0xb75328 } else { VANILLA },
			);
		}
		m.triangle([b, point(i, 10), point(i + 1, 10)], COCOA);
	}
}

fn sundae(m: &mut Mesh, flavor: u32) {
	polish(m, |m| {
		m.lathe(
			O,
			14,
			&[
				(-0.07, 0.46, TEAL),
				(0.09, 0.49, SKY),
				(0.19, 0.22, TEAL),
				(0.63, 0.18, MINT),
				(0.72, 0.43, TEAL),
				(1.06, 0.82, 0x60dbed),
				(1.25, 0.90, ICING),
				(1.33, 0.87, COCOA),
				(1.34, 0., 0),
			],
		);
		for i in 0..12 {
			let d = radial(turn(i, 12));
			m.rod(d * 0.43 + Z * 0.72, d * 0.873 + Z * 1.225, 0.035, SKY, 4);
		}
	});
	for (i, c) in [flavor, BERRY, VANILLA].into_iter().enumerate() {
		let p = Z * 1.45 + radial(turn(i, 3) + 0.4) * 0.464;
		ellipsoid(m, p, Vec3(0.525, 0.525, 0.54), c, 10, Finish::Paint);
	}
	ellipsoid(m, Z * 1.99, Vec3(0.621, 0.621, 0.34), flavor, 12, Finish::Paint);
	glaze(m, Z * 2.26, 0.55, 0.28, COCOA);
	cream(m, Z * 2.33, 0.372);
	let cherry = Z * 2.73 + X * 0.038;
	polish(m, |m| ellipsoid(m, cherry, Vec3f::dup(0.196), CHERRY, 9, Finish::Candy));
	m.rod(cherry, cherry + Vec3(0.2, -0.1, 0.43), 0.025, 0x56893c, 5);
	wafer(m, Vec3(-0.28, -0.47, 1.39), Vec3(-1.04, -0.62, 2.93));
	wafer(m, Vec3(0.34, -0.35, 1.46), Vec3(0.88, -0.67, 2.64));
}

// The colored balls form the globe. Two curved reflections trace its
// outside, avoiding a translucent shell in the opaque scenery pass.
fn machine(m: &mut Mesh) {
	polish(m, |m| {
		m.lathe(
			O,
			16,
			&[
				(-0.06, 0.46, 0x601535),
				(0.1, 0.50, CHERRY),
				(0.21, 0.48, GOLD),
				(0.26, 0.44, CHERRY),
				(0.95, 0.36, 0x80102d),
				(1.04, 0.53, GOLD),
				(1.13, 0.54, TEAL),
				(1.16, 0., 0),
			],
		);
		// Recess the globe slightly to keep the crank visible from above.
		let center = Z * 1.77 - Y * 0.106;
		ellipsoid(m, center, Vec3f::dup(0.699), 0x22638b, 13, Finish::Candy);
		let colors = [GOLD, 0x66ee32, BERRY, 0x7846f1, 0xff603a, SKY];
		for (j, (h, n)) in [(-0.46, 9), (-0.19, 12), (0.12, 12), (0.40, 10), (0.586, 6)].into_iter().enumerate() {
			let radius = (0.694f32.powi(2) - h * h).sqrt();
			for i in 0..n {
				let dir = radial(turn(i, n) + 0.26 * j as f32);
				let ball = center + dir * radius + Z * h;
				ellipsoid(m, ball, Vec3f::dup(0.189), colors[(i * 5 + j * 3) % 6], 6, Finish::Candy);
			}
		}
		m.lathe(
			center,
			16,
			&[(0.54, 0.53, COCOA), (0.60, 0.62, GOLD), (0.67, 0.60, CHERRY), (0.806, 0.42, 0xfe3358), (0.86, 0., 0)],
		);
		m.bead(center + Z * 0.88, 0.114, 0.116, GOLD, 8);
		for (x, h) in [(-0.45, 0.53), (0.55, 0.32)] {
			let pos = |i: usize, side: f32| {
				let z = i as f32 * h / 4.;
				let u = x * (1. - z * z) + side * 0.054;
				center + Vec3(u, (0.8 - z * z - u * u).sqrt(), z)
			};
			for i in 0..4 {
				m.quad([pos(i, -1.), pos(i, 1.), pos(i + 1, 1.), pos(i + 1, -1.)], 0xeaffff);
			}
		}
	});
	// Brass coin plate, crank and recessed chute.
	m.rod(Vec3(0., 0.32, 0.75), Vec3(0., 0.44, 0.75), 0.211, GOLD, 10);
	m.block(Vec3(0., 0.476, 0.75), Vec3(0.316, 0.10, 0.086), ICING);
	m.block(Vec3(0., 0.426, 0.361), Vec3(0.30, 0.065, 0.185), 0x3e1934);
	m.block(Vec3(0., 0.447, 0.28), Vec3(0.36, 0.118, 0.064), GOLD);
}

fn fountain(m: &mut Mesh) {
	polish(m, |m| {
		m.lathe(
			O,
			28,
			&[
				(-0.05, 1.52, COCOA),
				(0.15, 1.73, GOLD),
				(0.22, 1.67, TEAL),
				(0.39, 1.48, MINT),
				(0.68, 2.1, TEAL),
				(0.81, 2.12, GOLD),
				(0.86, 1.95, COCOA),
				(0.74, 1.84, 0x85341d),
				(0.74, 0., 0),
			],
		);
		for i in 0..18 {
			m.bead(radial(turn(i, 18)) * 2.08 + Z * 0.714, 0.097, 0.098, ICING, 6);
		}
	});
	// Bowls overflow in three curtains, with a foam ridge where each
	// sheet hits the pool below. The shader runs along the vertical axis.
	let first = m.triangles.len();
	for (i, r) in [1.32, 0.9, 0.49].into_iter().enumerate() {
		let p = Z * (0.74 + i as f32 * 0.85);
		m.lathe(
			p,
			24,
			&[
				(-0.012, r + 0.19, 0x9a4930),
				(0.064, r + 0.103, 0xb85e3b),
				(0.044, r, 0x662025),
				(0.34, r - 0.09, 0x742519),
				(0.68, r - 0.064, 0x913520),
				(0.8, r - 0.1, 0xab4a2d),
				(0.85, r - 0.19, 0x803322),
				(0.85, 0., 0),
			],
		);
	}
	m.lathe(Z * 3.28, 12, &[(0., 0.28, 0x873423), (0.19, 0.17, 0xb14b26), (0.32, 0., 0)]);
	// Arcs of chocolate break up the concentric sheets.
	for i in 0..6 {
		let d = radial(turn(i, 6) + 0.25);
		let across = Z.cross(d);
		let ring = |j| {
			let t = j as f32 / 7.;
			let p = d * (0.1 + 0.93 * t) + Z * (3.46 + t * (1.76 - 3.64 * t));
			let normal = (Z * 0.93 - d * (1.76 - 7.28 * t)).norm();
			std::array::from_fn::<_, 6, _>(|k| {
				let (s, c) = turn(k, 6).sin_cos();
				p + (normal * c + across * s) * (0.098 - 0.042 * t)
			})
		};
		let mut a = ring(0);
		for j in 1..=7 {
			let b = ring(j);
			for k in 0..6 {
				let n = (k + 1) % 6;
				m.quad([a[k], a[n], b[n], b[k]], 0x88341e);
			}
			a = b;
		}
		m.bead(d * 1.03 + Z * 1.595, 0.126, 0.107, 0xb85e3b, 8);
	}
	for v in m.triangles[first..].iter_mut().flatten() {
		v.finish = Finish::Fondue;
	}
	for i in 0..5 {
		let d = radial(turn(i, 5) + 0.4);
		wafer(m, d * 1.66 + Z * 0.7, d * 2.15 + Z * 1.68);
	}
}

// An inset sweet counter with a bowed fabric awning. The valance
// projects over the pavement, leaving room to walk past the counter.
pub(crate) fn counter(m: &mut Mesh, seed: u32) {
	let stripe = [0xe62653, 0x11a3ae, 0x844ed5, 0xf16823][seed as usize % 4];
	m.block(Vec3(0., 0.51, 1.08), Vec3(2.87, 0.07, 1.56), COCOA);
	m.light(0.27, |m| m.block(Vec3(0., 0.55, 1.18), Vec3(2.6, 0.04, 1.21), 0xffab39));
	for sign in [-1., 1.] {
		let p = X * (sign * 1.35) + Y * 0.57;
		candy_cane(m, p + Z * 0.28, 0.106, 1.82);
		m.bead(p + Z * 0.36, 0.137, 0.092, GOLD, 7);
	}
	for i in 0..2 {
		let p = Vec3(0., 0.61, 0.5 + i as f32 * 0.56);
		m.block(p, Vec3(2.66, 0.27, 0.12), 0x82354b);
		m.block(p + Y * 0.14, Vec3(2.64, 0.024, 0.046), GOLD);
		for j in 0..6 {
			let color = SPRINKLES[(j + i * 3) % 5];
			let jar = p + Z * 0.064 + X * ((j as f32 - 2.5) * 0.406);
			m.lathe(
				jar,
				7,
				&[
					(0., 0.122, CHOCOLATE),
					(0.06, 0.14, color),
					(0.25, 0.14, color),
					(0.3, 0.093, GOLD),
					(0.36, 0.11, ICING),
					(0.36, 0., 0),
				],
			);
		}
	}
	for i in 0..9 {
		let x = (i as f32 - 4.) * 0.33;
		let c = if i % 2 == 0 { stripe } else { ICING };
		let d = X * 0.165;
		let mut prev = Vec3(x, -0.41, 2.44);
		let back = Vec3(x, -0.41, 1.84);
		for (y, z) in [(0.22, 2.32), (0.57, 2.18), (0.86, 1.97), (0.86, 1.86)] {
			let p = Vec3(x, y, z);
			m.quad([prev - d, prev + d, p + d, p - d], c);
			if i == 0 || i == 8 {
				let side = if i == 0 { -d } else { d };
				m.triangle([back + side, prev + side, p + side], stripe);
			}
			prev = p;
		}
		for j in 0..4 {
			let hem = |k| {
				let (s, c) = turn(k, 8).sin_cos();
				prev + (X * c - Z * s) * 0.165
			};
			m.triangle([prev, hem(j), hem(j + 1)], c);
		}
	}
}

pub(crate) fn peppermint_post(m: &mut Mesh) {
	m.lathe(
		O,
		10,
		&[
			(0.22, 0.31, COCOA),
			(0.51, 0.33, GOLD),
			(0.56, 0.26, TEAL),
			(0.68, 0.166, MINT),
			(1.24, 0.12, GOLD),
			(1.33, 0.27, COCOA),
			(1.41, 0.20, 0),
		],
	);
	let center = Z * 1.7;
	let axis = (Y + Z * 0.94).norm();
	let up = X.cross(axis);
	let point = |i, r: f32| {
		let (s, c) = (turn(i, 20) + r * 2.7).sin_cos();
		center + (X * c + up * s) * r + axis * (0.175 - r * r * 0.43)
	};
	for i in 0..20 {
		let paint = if i % 4 < 2 { CHERRY } else { ICING };
		m.triangle([point(i, 0.), point(i, 0.14), point(i + 1, 0.14)], paint);
		for (a, b) in [(0.14, 0.285), (0.285, 0.43)] {
			m.quad([point(i, a), point(i, b), point(i + 1, b), point(i + 1, a)], paint);
		}
		let (a, b) = (point(i, 0.43), point(i + 1, 0.43));
		m.quad([a, b, b - axis * 0.18, a - axis * 0.18], ICING);
		m.triangle([a - axis * 0.18, b - axis * 0.18, center - axis * 0.15], CHERRY);
	}
}
