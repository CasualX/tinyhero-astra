//! The little circus coupe drives along local +X. Keep the four wheels
//! on the road while the sprung body pitches and the doors swing out.
use super::*;
use std::sync::LazyLock;

const RUBBER: u32 = 0x18152b;
const CHROME: u32 = 0xe7eeff;
const WINE: u32 = 0x870b35;
const PAINT: u32 = 0xff1426;
const LEMON: u32 = 0xffdf12;
const GLASS: u32 = 0x8cffff;
// Keep the bumpers close to the car's gameplay radius of 0.96 tiles.
const SCALE: f32 = 0.85;
const RADIUS: f32 = 0.263;

fn enamel(m: &mut Mesh, p: Vec3f, r: Vec3f, color: u32) {
	ellipsoid(m, p, r, color, 10, Finish::Candy);
}

// Build the whitewall and hubcap face up, then roll the whole wheel
// about its axle, including the hub bolts and the stripe on the tire.
static WHEEL: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	m.lathe(
		O,
		16,
		&[
			(-0.104, 0., RUBBER),
			(-0.104, 0.22, 0x353149),
			(-0.077, RADIUS, RUBBER),
			(0.066, RADIUS, 0x383148),
			(0.10, 0.222, IVORY),
			(0.107, 0.159, 0x737799),
			(0.124, 0.13, PAINT),
			(0.151, 0.079, RED),
			(0.153, 0., 0),
		],
	);
	for i in 0..3 {
		m.bead(radial(turn(i, 3)) * 0.094 + Z * 0.147, 0.021, 0.012, CHROME, 5);
	}
	for i in 0..8 {
		let p = radial(turn(i, 8)) * (RADIUS + 0.001);
		let q = radial(turn(i, 8) + 0.10) * (RADIUS + 0.001);
		m.quad([p - Z * 0.06, q - Z * 0.06, q + Z * 0.06, p + Z * 0.06], 0x38364c);
	}
	m
});

// Rounded running boards over the two wheel arches. The outer lip
// curls down over the whitewall, leaving a dark well behind it.
fn fender(m: &mut Mesh, x: f32, side: f32) {
	let section = |i| {
		let a = 0.16 + (PI - 0.32) * i as f32 / 12.;
		let dir = Vec3(a.cos(), 0., a.sin());
		let p = Vec3(x, 0., RADIUS);
		let y = Y * side;
		[(0.31, 0.242), (0.338, 0.34), (0.36, 0.51), (0.347, 0.657), (0.295, 0.69), (0.284, 0.633)]
			.map(|(r, w)| p + dir * r + y * w)
	};
	for i in 0..12 {
		let (a, b) = (section(i), section(i + 1));
		for (j, color) in [GOLD, LEMON, 0xfff364, LEMON, 0xe68c11].into_iter().enumerate() {
			m.quad([a[j], a[j + 1], b[j + 1], b[j]], color);
		}
	}
}

// A hinged door with its own window, frame, waist molding and handle.
// Local origin is the hinge at the front of the cabin.
static DOOR: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	let p = Vec3(-0.294, 0., 0.);
	enamel(&mut m, p + Z * 0.561, Vec3(0.354, 0.085, 0.271), RED);
	enamel(&mut m, p + Z * 0.920, Vec3(0.343, 0.068, 0.295), PAINT);
	enamel(&mut m, p + Z * 0.920, Vec3(0.296, 0.106, 0.239), GLASS);
	m.rod(Vec3(-0.572, 0.053, 0.739), Vec3(-0.014, 0.053, 0.739), 0.032, WINE, 6);
	m.rod(Vec3(-0.484, 0.074, 0.657), Vec3(-0.375, 0.074, 0.657), 0.03, CHROME, 6);
	m.rod(Vec3(-0.444, 0.098, 0.905), Vec3(-0.346, 0.086, 1.055), 0.021, 0xe6ffff, 5);
	m
});

static BODY: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	m.block(Z * 0.284, Vec3(1.64, 0.83, 0.138), RUBBER);
	enamel(&mut m, Vec3(0., 0., 0.432), Vec3(1.035, 0.515, 0.239), WINE);
	// A plump bonnet, a round boot and a dark recess behind both doors.
	enamel(&mut m, Vec3(0.52, 0., 0.506), Vec3(0.554, 0.446, 0.346), PAINT);
	enamel(&mut m, Vec3(-0.605, 0., 0.498), Vec3(0.49, 0.469, 0.353), RED);
	m.block(Vec3(-0.077, 0., 0.548), Vec3(0.555, 0.733, 0.46), 0x380d2e);
	enamel(&mut m, Vec3(-0.09, 0., 0.845), Vec3(0.407, 0.367, 0.396), WINE);
	enamel(&mut m, Vec3(-0.09, 0., 1.142), Vec3(0.382, 0.431, 0.166), PAINT);
	// Convex windshield and smaller rear window under the curved roof.
	for s in [-1., 1.] {
		let window = Vec3(-0.09 + s * 0.293, 0., 0.956);
		let size = if s > 0. { 0.244 } else { 0.208 };
		enamel(&mut m, window, Vec3(0.151, 0.385, size + 0.035), RED);
		enamel(&mut m, window + X * (s * 0.04), Vec3(0.176, 0.352, size), GLASS);
		for y in [-0.15, -0.063] {
			m.rod(window + Vec3(s * 0.207, y, -0.008), window + Vec3(s * 0.177, y + 0.079, 0.146), 0.018, 0xe3ffff, 5);
		}
		fender(&mut m, 0.65, s);
		fender(&mut m, -0.65, s);
		m.rod(Vec3(-0.42, s * 0.445, 0.30), Vec3(0.40, s * 0.445, 0.30), 0.048, GOLD, 7);
		// Headlamp eyes under little yellow visors.
		let eye = Vec3(0.893, 0.472 * s, 0.577);
		enamel(&mut m, eye, Vec3(0.149, 0.153, 0.155), LEMON);
		oval(&mut m, eye + X * 0.065, Vec3(0.121, 0.122, 0.125), CHROME);
		oval(&mut m, eye + X * 0.141, Vec3(0.067, 0.086, 0.089), RUBBER);
		oval(&mut m, eye + Vec3(0.195, -0.027, 0.035), Vec3f::dup(0.028), 0xffffff);
		let tail = Vec3(-0.971, 0.32 * s, 0.48);
		m.rod(tail, tail - X * 0.049, 0.093, CHROME, 8);
		enamel(&mut m, tail - X * 0.058, Vec3(0.04, 0.071, 0.071), 0xff401e);
	}
	enamel(&mut m, Vec3(1.014, 0., 0.50), Vec3(0.070, 0.222, 0.29), CHROME);
	oval(&mut m, Vec3(1.044, 0., 0.50), Vec3(0.062, 0.196, 0.26), RUBBER);
	for i in -2..=2 {
		let y = i as f32 * 0.064;
		m.rod(Vec3(1.1, y, 0.345), Vec3(1.1, y, 0.65), 0.011, 0x717391, 4);
	}
	// The smiling bumper wraps around the nose.
	for sign in [-1., 1.] {
		let bumper = |i: f32| {
			let t = i / 8.;
			Vec3(sign * (1.125 - 0.19 * t * t), 0.55 * t, 0.226 + if sign > 0. { 0.195 * t * t } else { 0.04 * t * t })
		};
		for i in -8..8 {
			m.rod(bumper(i as f32), bumper((i + 1) as f32), 0.054, CHROME, 6);
		}
	}
	m.ground_shadow(0.5);
	m
});

pub(crate) fn clown_car(m: &mut Mesh, distance: f32, brake: f32, door: f32) {
	let distance = distance / SCALE;
	let (sin, cos) = (distance / RADIUS).sin_cos();
	let bounce = (distance * 8.).sin() * 0.018;
	let (s, c) = (brake * 0.086 + bounce).sin_cos();
	let pitch = |p: Vec3f| Vec3(c * p.x + s * p.z, p.y, c * p.z - s * p.x);
	let pivot = Z * 0.44;
	let origin = pivot - pitch(pivot) + Z * (bounce - 0.017 * brake);
	m.part(&BODY, origin, SCALE, pitch);
	m.contact(O, SCALE, 0.74);
	let (open, closed) = (door * door * (3. - 2. * door) * 1.24).sin_cos();
	for side in [-1., 1.] {
		let hinge = Vec3(0.205, 0.395 * side, 0.);
		m.part(&DOOR, origin + pitch(hinge), SCALE, |p| {
			pitch(Vec3(closed * p.x + open * p.y, side * (closed * p.y - open * p.x), p.z))
		});
		for x in [-0.65, 0.65] {
			let center = Vec3(x, side * 0.543, RADIUS);
			m.part(&WHEEL, center, SCALE, |p| Vec3(cos * p.x + sin * p.y, side * p.z, cos * p.y - sin * p.x));
			m.contact(center * SCALE, 0.39 * SCALE, 0.72);
		}
	}
}

#[test]
fn car_keeps_all_four_tires_on_the_ground_through_braking_and_release() {
	let mut mesh = Mesh::default();
	for i in 0..=32 {
		let t = i as f32 / 32.;
		mesh.clear();
		clown_car(&mut mesh, t * TAU * RADIUS * SCALE, 1. - t, t);
		let mut tires = [false; 4];
		for face in &mesh.triangles {
			let [a, b, c] = face.map(|v| v.pos);
			assert!((b - a).cross(c - a).len_sqr() > 0.);
			for &v in face {
				assert!(v.pos.len_sqr().is_finite() && v.pos.z >= -0.002);
				assert!(v.normal == O || (v.normal.len_sqr() - 1.).abs() < 0.001);
				if v.pos.z < 0.009 {
					tires[2 * usize::from(v.pos.x > 0.) + usize::from(v.pos.y > 0.)] = true;
				}
			}
		}
		assert!(tires.into_iter().all(|touching| touching));
	}
}
