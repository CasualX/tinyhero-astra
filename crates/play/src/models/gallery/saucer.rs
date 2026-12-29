//! A tin flying saucer. Local +X is the nose, with three flared
//! engine bells at the stern and a separate clear canopy.
use super::*;
use std::sync::LazyLock;

const RED: u32 = 0xed1831;
const STEEL: u32 = 0xb9c5d6;
const LENSES: [u32; 6] = [0xffce36, 0x40f7ff, 0xff3983, 0x65ff63, 0xff5523, 0x836bff];

pub(crate) static BODY: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	m.lathe(
		O,
		40,
		&[
			(-0.31, 0., INK),
			(-0.31, 0.53, 0x52466d),
			(-0.24, 0.79, 0x880e2d),
			(-0.15, 1.09, RED),
			(-0.11, 1.17, 0xff3144),
			(-0.052, 1.18, INK),
			(-0.019, 1.17, 0xf9fcff),
			(0.026, 1.16, STEEL),
			(0.295, 0.82, 0xe7eeff),
			(0.32, 0.77, INK),
			(0.33, 0.72, 0x7996b1),
			(0.36, 0.686, 0xd5e9f7),
			(0.355, 0.64, 0x263859),
			(0.18, 0.57, 0x12132d),
			(0.18, 0., 0),
		],
	);
	for v in m.triangles.iter_mut().flatten() {
		if v.color == STEEL || v.color == 0xe7eeff {
			v.finish = Finish::Alloy;
			v.normal = v.pos.xy().norm().vec3(1.04 + v.pos.z * 1.6).norm();
		}
	}
	// Recessed sockets and small brass fasteners between the running lights.
	for i in 0..12 {
		let ray = radial(turn(i, 12));
		let p = ray * 0.985 + Z * 0.16;
		let n = ray * 0.62 + Z * 0.78;
		m.rod(p - n * 0.024, p + n * 0.032, 0.124, INK, 12);
		m.rod(p + n * 0.032, p + n * 0.046, 0.104, STEEL, 12);
		let rivet = radial(turn(i, 12) + PI / 12.);
		m.rod(rivet * 0.98 + Z * 0.14, rivet * 0.998 + Z * 0.179, 0.026, GOLD, 6);
	}
	let mut bell = Mesh::default();
	bell.lathe(
		O,
		16,
		&[
			(0., 0.105, 0x770927),
			(0.25, 0.118, RED),
			(0.29, 0.14, 0x930e27),
			(0.33, 0.134, RED),
			(0.47, 0.187, 0xff4846),
			(0.51, 0.193, 0x8b1033),
			(0.51, 0.143, INK),
			(0.45, 0.116, ORANGE),
			(0.45, 0., 0),
		],
	);
	for i in -1..=1 {
		m.part(&bell, Vec3(-0.95, i as f32 * 0.38, 0.05), 1., |p| Vec3(-p.z, p.y, p.x));
	}
	// Seat back, cushion and steering yoke.
	ellipsoid(&mut m, Vec3(-0.29, 0., 0.34), Vec3(0.17, 0.36, 0.225), 0x962040, 14, Finish::Leather);
	for side in [-1., 1.] {
		let grip = Vec3(0.37, side * 0.21, 0.44);
		m.rod(Vec3(0.47, side * 0.2, 0.18), grip, 0.033, METAL, 6);
		m.bead(grip, 0.065, 0.062, RED, 8);
	}
	m
});

pub(crate) static CANOPY: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	let center = Z * 0.329;
	let r = Vec3(0.668, 0.668, 0.803);
	m.lathe(
		center,
		32,
		&(0..=10)
			.map(|i| {
				let angle = PI * 0.05 * i as f32;
				(r.z * angle.sin(), (r.x * angle.cos()).max(0.), 0x78edff)
			})
			.collect::<Vec<_>>(),
	);
	for v in m.triangles.iter_mut().flatten() {
		v.normal = ((v.pos - center) / r / r).norm();
		v.finish = Finish::Glass;
	}
	m
});

static LENS: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	ellipsoid(&mut m, O, Vec3f::dup(0.091), 0, 10, Finish::Paint);
	m
});

pub(crate) fn lights(m: &mut Mesh, t: f32, power: f32, throttle: f32) {
	// Run down opposite banks in pairs during the last three seconds.
	// Keep the pilot and metal at their normal brightness throughout.
	let warning = ((1. - power) * 6.).clamp(0., 1.);
	let hot = Vec3(255., 58. + 116. * power, 20.);
	let bulb = |rgb: u32, charge: f32| {
		let [_, r, g, b] = rgb.to_be_bytes();
		let c = Vec3(r as f32, g as f32, b as f32).lerp(hot, warning) * charge;
		u32::from_be_bytes([0, c.x as u8, c.y as u8, c.z as u8])
	};
	for i in 0..12 {
		let ray = radial(turn(i, 12));
		let p = ray * 1.013 + Z * 0.202;

		let charge = (power * 6. - (i % 6) as f32).clamp(0., 1.);
		let paint = bulb(LENSES[i % 6], 0.28 + 0.72 * charge);
		m.triangles.extend(
			LENS.triangles
				.iter()
				.map(|tri| tri.map(|v| Vertex { pos: p + v.pos, color: paint, finish: Finish::Indicator, ..v })),
		);
	}
	let start = m.triangles.len();
	for i in -1..=1 {
		let length = 0.07 + throttle * (0.23 + 0.04 * (t * 31. + i as f32 * 2.).sin());
		let p = Vec3(-1.43, i as f32 * 0.38, 0.05);
		ellipsoid(m, p - X * (length * 0.62), Vec3(length, 0.104, 0.104), bulb(0x46dfff, 1.), 10, Finish::Paint);
	}
	for v in m.triangles[start..].iter_mut().flatten() {
		v.finish = Finish::Indicator;
	}
}
