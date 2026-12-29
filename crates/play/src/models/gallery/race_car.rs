//! Slot racers face local +X. The stripe follows the molded panels, with
//! a break for the wraparound windshield and a second one over the engine.
use super::*;
use std::sync::LazyLock;
use thcore::RaceCar;

const BLUE: u32 = 0x008dff;
const EDGE: u32 = 0x32cfff;
const SILL: u32 = 0x103396;
const RUBBER: u32 = 0x101028;
const RADIUS: f32 = 0.129;
const WHEEL_OFFSET: Vec2f = cvmath::Vec2(0.336, 0.268);

static SHELL: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	// Chassis and flared wheel arches. Narrow the corners at both ends.
	let sections = [
		(-0.54, 0.234, 0.232),
		(-0.469, 0.304, 0.269),
		(-0.33, 0.315, 0.273),
		(-0.176, 0.288, 0.256),
		(0.173, 0.288, 0.256),
		(0.327, 0.315, 0.267),
		(0.455, 0.297, 0.231),
		(0.551, 0.228, 0.183),
	];
	let rail = |(x, w, h): (f32, f32, f32), side: f32| {
		[
			Vec3(x, side * (w - 0.045), 0.068),
			Vec3(x, side * w, 0.107),
			Vec3(x, side * w, h - 0.047),
			Vec3(x, side * (w - 0.056), h),
		]
	};
	for pair in sections.windows(2) {
		for side in [-1., 1.] {
			let a = rail(pair[0], side);
			let b = rail(pair[1], side);
			for (i, c) in [SILL, BLUE, EDGE].into_iter().enumerate() {
				m.quad([a[i], b[i], b[i + 1], a[i + 1]], c);
			}
		}
		let (x, w, z) = pair[0];
		let (x1, w1, z1) = pair[1];
		m.quad([Vec3(x, -w + 0.056, z), Vec3(x1, -w1 + 0.056, z1), Vec3(x1, w1 - 0.056, z1), Vec3(x, w - 0.056, z)], BLUE);
	}
	for end in [sections[0], sections[sections.len() - 1]] {
		let a = rail(end, -1.);
		let b = rail(end, 1.);
		for (i, c) in [RUBBER, SILL, BLUE].into_iter().enumerate() {
			m.quad([a[i], b[i], b[i + 1], a[i + 1]], c);
		}
	}

	// Blue skylight reflected at the top of the smoked glass.
	let cabin = [(-0.346, 0.239, 0.268), (-0.149, 0.192, 0.411), (0.063, 0.184, 0.411), (0.261, 0.219, 0.252)];
	for (i, pair) in cabin.windows(2).enumerate() {
		let (x, w, z) = pair[0];
		let (x1, w1, z1) = pair[1];
		let a = Vec3(x, -w, z);
		let b = Vec3(x1, -w1, z1);
		let c = Vec3(x1, w1, z1);
		let d = Vec3(x, w, z);
		let [a, b, c, d] = [a, b, c, d].map(|p| {
			let glass = if p.z > 0.4 { 0x23487c } else { 0x080f24 };
			Vertex { finish: Finish::Candy, ..Vertex::new(p, if i == 1 { BLUE } else { glass }) }
		});
		m.triangles.extend([[a, b, c], [a, c, d]]);
		for side in [-1., 1.] {
			let a = Vec3(x, w * side, z);
			let b = Vec3(x1, w1 * side, z1);
			m.quad([a, b, Vec3(x1, side * 0.25, 0.248), Vec3(x, side * 0.25, 0.248)], 0x0d1a42);
			m.rod(a, b, 0.016, EDGE, 5);
		}
	}
	// Asymmetric white racing stripe with a fine blue pinstripe.
	let stripe = |m: &mut Mesh, x: f32, z: f32, x1: f32, z1: f32| {
		for (a, b, c) in [(-0.132, -0.032, 0xf6ffff), (-0.009, 0.016, 0x89eaff)] {
			m.quad([Vec3(x, a, z), Vec3(x1, a, z1), Vec3(x1, b, z1), Vec3(x, b, z)], c);
		}
	};
	for pair in sections.windows(2) {
		let (x, _, z) = pair[0];
		let (x1, _, z1) = pair[1];
		if x1 <= -0.33 || x >= 0.173 {
			stripe(&mut m, x, z + 0.004, x1, z1 + 0.004);
		}
	}
	stripe(&mut m, -0.149, 0.415, 0.063, 0.415);
	for side in [-1., 1.] {
		m.rod(Vec3(-0.14, 0.19 * side, 0.401), Vec3(-0.194, 0.25 * side, 0.25), 0.018, BLUE, 5);
		m.block(Vec3(-0.47, side * 0.174, 0.314), Vec3(0.028, 0.028, 0.102), SILL);
		m.block(Vec3(-0.492, side * 0.294, 0.375), Vec3(0.10, 0.025, 0.058), EDGE);
		m.block(Vec3(0.106, side * 0.287, 0.293), Vec3(0.068, 0.073, 0.044), BLUE);
		// Inset headlamps and red tail lenses.
		let start = m.triangles.len();
		m.block(Vec3(-0.538, side * 0.158, 0.17), Vec3(0.032, 0.113, 0.066), 0xff1d28);
		m.block(Vec3(0.512, side * 0.186, 0.189), Vec3(0.088, 0.096, 0.046), 0xfff9bb);
		for v in m.triangles[start..].iter_mut().flatten() {
			v.finish = Finish::Indicator;
		}
	}
	m.block(Vec3(-0.492, 0., 0.367), Vec3(0.092, 0.574, 0.032), BLUE);
	m.block(Vec3(0.551, 0., 0.127), Vec3(0.019, 0.248, 0.061), RUBBER);
	m
});

static WHEEL: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	m.lathe(
		O,
		12,
		&[
			(-0.067, 0., RUBBER),
			(-0.067, RADIUS, RUBBER),
			(0.053, RADIUS, 0x2d3042),
			(0.073, 0.105, RUBBER),
			(0.074, 0.076, 0xffb028),
			(0.075, 0.054, INK),
			(0.075, 0., 0),
		],
	);
	m.block(Z * 0.076, Vec3(0.14, 0.028, 0.009), PORCELAIN);
	m
});

pub(crate) fn race_car(m: &mut Mesh, car: &RaceCar) {
	let (s, c) = (car.steering * 0.19).sin_cos();
	m.part(&SHELL, O, 1., |v| Vec3(v.x, v.y * c - v.z * s, v.z * c + v.y * s));
	let (s, c) = (car.distance / RADIUS).sin_cos();
	for x in [-WHEEL_OFFSET.x, WHEEL_OFFSET.x] {
		let (steer, straight) = if x > 0. { car.steering.sin_cos() } else { (0., 1.) };
		for side in [-1., 1.] {
			let center = Vec3(x, side * WHEEL_OFFSET.y, RADIUS);
			m.part(&WHEEL, center, 1., |v| {
				let dx = v.x * c + v.y * s;
				let dy = v.z * side;
				Vec3(dx * straight - dy * steer, dx * steer + dy * straight, v.y * c - v.x * s)
			});
		}
		m.contact(X * x, 0.49, 0.82);
	}
}
