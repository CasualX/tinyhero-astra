//! Floor-mounted jack. The collar rides the spring, while the four
//! points of the jester's cap trail the movement of the head.
use super::*;

const INK: u32 = 0x210f32;
const PLUM: u32 = 0x780955;
const BERRY: u32 = 0xb31272;
const PEACH: u32 = 0xffc376;
const YELLOW: u32 = 0xffdf31;

fn face(m: &mut Mesh) {
	oval(m, O, Vec3(0.403, 0.302, 0.303), PEACH);
	oval(m, Vec3(0., 0.222, -0.132), Vec3(0.24, 0.069, 0.107), INK);
	oval(m, Vec3(0., 0.271, -0.174), Vec3(0.127, 0.032, 0.045), 0xff4c68);
	for s in [-1., 1.] {
		let x = X * s;
		oval(m, x * 0.257 + Vec3(0., 0.19, -0.075), Vec3(0.105, 0.06, 0.075), 0xff8953);
		// Upturned smile and two squeezed-shut eyes.
		m.rod(x * 0.14 + Vec3(0., 0.281, -0.14), x * 0.307 + Vec3(0., 0.212, -0.054), 0.018, INK, 6);
		let eye = x * 0.18 + Vec3(0., 0.274, 0.097);
		m.rod(eye, x * 0.105 + Vec3(0., 0.297, 0.025), 0.022, INK, 6);
		m.rod(eye, x * 0.273 + Vec3(0., 0.228, 0.049), 0.023, INK, 6);
	}
	ellipsoid(m, Vec3(0., 0.356, -0.036), Vec3(0.146, 0.139, 0.139), 0xff101c, 12, Finish::Candy);
	oval(m, Vec3(-0.047, 0.466, 0.031), Vec3(0.037, 0.022, 0.022), 0xfff6dc);
}

fn cap(m: &mut Mesh, lift: f32, flutter: f32) {
	oval(m, Vec3(0., -0.037, 0.19), Vec3(0.43, 0.345, 0.186), PLUM);
	oval(m, Vec3(0., 0.002, 0.177), Vec3(0.403, 0.302, 0.056), 0x4c0a49);
	for s in [-1., 1.] {
		let x = X * s;
		for upper in [true, false] {
			let (base, bend, tip, color) = if upper {
				let height = 0.41 + 0.14 * lift - 0.055 * s + 0.067 * flutter;
				(
					x * 0.215 + Z * 0.196,
					x * 0.454 + Z * height,
					x * 0.619 + Z * (height - 0.158 + 0.105 * flutter * s),
					if s > 0. { BERRY } else { PLUM },
				)
			} else {
				(
					x * 0.251 + Z * 0.19,
					x * 0.49 + Z * 0.12,
					x * 0.637 - Z * (0.262 - 0.118 * lift + 0.063 * flutter * s),
					if s < 0. { BERRY } else { PLUM },
				)
			};
			// Taper each bent point to its little brass bell.
			let center = (base + bend * 2. + tip) * 0.25;
			sweep(
				m,
				&[
					(base, 0.149, 0.202),
					(base.lerp(bend, 0.6), 0.127, 0.15),
					(center, 0.098, 0.103),
					(bend.lerp(tip, 0.54), 0.067, 0.071),
					(tip, 0.026, 0.028),
				],
				color,
			);
			oval(m, tip, Vec3f::dup(0.076), YELLOW);
			oval(m, tip + Vec3(-0.024, 0.049, 0.035), Vec3f::dup(0.025), LIGHT);
		}
	}
}

// A continuous helix with a gold upper edge and a shadowed return.
// Compress the pitch and the thickness of the ribbon together.
fn spring(m: &mut Mesh, end: Vec3f) {
	const STEPS: usize = 48;
	let section = |i| {
		let f = i as f32 / STEPS as f32;
		let height = (end.z - 0.024) * 0.095;
		let axis = end * f + Z * ((0.024 + height) * (1. - f));
		let ray = radial(turn(i, 12));
		[(0.107, -1.), (0.162, -0.76), (0.164, 0.29), (0.155, 0.84), (0.11, 1.)].map(|(r, h)| axis + ray * r + Z * (height * h))
	};
	let mut a = section(0);
	for i in 1..=STEPS {
		let b = section(i);
		for (j, color) in [PLUM, 0xff3299, YELLOW, 0xff9a18].into_iter().enumerate() {
			m.quad([a[j], b[j], b[j + 1], a[j + 1]], color);
		}
		a = b;
	}
}

fn ruff(m: &mut Mesh, neck: Vec3f) {
	let fold = |i| {
		let r = radial(turn(i, 20));
		neck + if i % 2 == 0 { r * 0.34 - Z * 0.065 } else { r * 0.22 + Z * 0.035 }
	};
	for i in 0..20 {
		m.triangle([neck + Z * 0.112, fold(i), fold(i + 1)], if i % 2 == 0 { 0x28d275 } else { 0x08875d });
		m.triangle([neck - Z * 0.074, fold(i + 1), fold(i)], 0x056649);
	}
}

pub(crate) fn jack_in_the_box(m: &mut Mesh, extension: f32, elapsed: f32) {
	// Only the little cyan hatch is visible on the first and last beat.
	m.contact(O, 0.53, 0.74);
	m.lathe(
		O,
		16,
		&[
			(0., 0.251, NAVY),
			(0.035, 0.285, 0x53e6ff),
			(0.052, 0.24, 0xb6ffff),
			(0.053, 0.20, INK),
			(0.024, 0.18, INK),
			(0.024, 0., 0),
		],
	);
	let reveal = (extension * 3.2).min(1.);
	if reveal < 0.01 {
		return;
	}
	let stretch = ((extension - 0.32) / 0.68).clamp(0., 1.);
	let beat = TAU * elapsed / 0.375;
	let neck = Vec3(0.088 * (beat * 0.5).sin(), -0.163, 1.28) * stretch + Z * 0.12;
	if stretch > 0.01 {
		spring(m, neck);
		ruff(m, neck);
	}
	let center = neck + Z * (0.354 * reveal);
	let start = m.triangles.len();
	// Tip the cap forward at the mouth, then throw the head back.
	tilt(m, O, 48. + 6. * beat.sin() - 64. * (1. - reveal), |m| {
		face(m);
		cap(m, stretch, (beat - 0.9).sin());
	});
	let (s, c) = (0.105 * (beat * 0.5).cos()).sin_cos();
	let roll = |p: Vec3f| Vec3(c * p.x + s * p.z, p.y, c * p.z - s * p.x);
	for v in m.triangles[start..].iter_mut().flatten() {
		v.pos = center + roll(v.pos) * reveal;
		v.normal = roll(v.normal);
	}
}

#[test]
fn jack_extends_from_a_fixed_hatch_and_folds_back_into_it() {
	let mut m = Mesh::default();
	let mut highest = 0_f32;
	for i in 0..=120 {
		let t = i as f32 / 120.;
		let lift = 1. - (2. * t - 1.).abs();
		m.clear();
		jack_in_the_box(&mut m, lift, t);
		let mut top = 0_f32;
		for tri in &m.triangles {
			let [a, b, c] = tri.map(|v| v.pos);
			assert!((b - a).cross(c - a).len_sqr() > 0.);
			for p in [a, b, c] {
				assert!(p.len_sqr().is_finite() && p.z >= 0., "lift {lift}, {p:?}");
				top = top.max(p.z);
			}
		}
		if lift == 0. {
			assert!(top < 0.06);
		}
		assert_eq!(m.contacts[0].center, O);
		highest = highest.max(top);
	}
	assert!((2. ..2.6).contains(&highest));
}
