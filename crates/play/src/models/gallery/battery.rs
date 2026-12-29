//! Rolling cells in the Games Gallery. The sleeve is built upright around Z,
//! then mounted across the direction of travel, with the copper end on the left.
use super::*;
use std::sync::LazyLock;
use thcore::BatteryImpact;

const RADIUS: f32 = 0.39;
const END: f32 = 0.754;
const COPPER: u32 = 0xff7722;
const COBALT: u32 = 0x1e2aef;
const STEEL: u32 = 0x94a2bc;
const CHROME: u32 = 0xecf5ff;
const CRUSH: f32 = 0.055;

static SLEEVE: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	m.lathe(
		O,
		28,
		&[
			(-END, 0.35, 0xa54217),
			(-0.716, RADIUS, COPPER),
			(-0.34, RADIUS, 0xffc267),
			(-0.312, RADIUS, INK),
			(-0.288, RADIUS, COBALT),
			(0.644, RADIUS, 0x5979ff),
			(0.668, RADIUS, 0x192291),
			(0.72, RADIUS, INK),
			(END, 0.35, 0),
		],
	);
	for v in m.triangles.iter_mut().flatten() {
		v.normal = v.pos.xy().norm().vec3(0.);
		v.finish = Finish::Candy;
	}

	// Wrap the printing around the cylinder. The lightning bolt on the
	// reverse makes the motion legible between passes of the wordmark.
	let wrap = |x: f32, y: f32| radial(-y / RADIUS) * (RADIUS + 0.004) + Z * x;
	let mut stripe = |x: f32, y: f32, w: f32, h: f32, color| {
		m.quad([wrap(x, y), wrap(x + w, y), wrap(x + w, y + h), wrap(x, y + h)], color);
	};
	for (i, c) in b"PANGEA".iter().enumerate() {
		for (j, bits) in crate::hud::glyph(*c).into_iter().enumerate() {
			for k in 0..5 {
				if bits & (16 >> k) != 0 {
					let x = -0.256 + (i * 6 + k) as f32 * 0.025;
					stripe(x, (j as f32 - 3.5) * 0.034, 0.025, 0.034, CHROME);
				}
			}
		}
	}
	for y in [0., PI * RADIUS] {
		stripe(-0.641, y - 0.036, 0.244, 0.072, INK);
		stripe(-0.555, y - 0.122, 0.072, 0.086, INK);
		stripe(-0.555, y + 0.036, 0.072, 0.086, INK);
		stripe(0.359, y + 0.17, 0.234, 0.055, GOLD);
	}
	// Narrow bands follow the curve without cutting back through the foil.
	let bands = [
		(-0.25, -0.225),
		(-0.135, -0.012),
		(-0.015, 0.198),
		(0.105, 0.41),
		(-0.07, 0.23),
		(0.14, 0.35),
		(0.35, 0.47),
		(0.56, 0.59),
	];
	for (i, pair) in bands.windows(2).enumerate() {
		let a = PI * RADIUS + (3.5 - i as f32) * 0.05;
		let b = a - 0.05;
		m.quad([wrap(pair[0].0, a), wrap(pair[0].1, a), wrap(pair[1].1, b), wrap(pair[1].0, b)], GOLD);
	}
	m
});

// Separate crimped steel terminals double as the largest pieces of debris.
fn terminal(positive: bool) -> Mesh {
	let mut m = Mesh::default();
	m.lathe(
		O,
		20,
		&[
			(-0.02, 0., INK),
			(-0.02, 0.35, STEEL),
			(0.003, 0.376, CHROME),
			(0.032, 0.342, STEEL),
			(0.032, 0.287, INK),
			(0.012, 0.267, STEEL),
			(0.012, 0.207, CHROME),
			(0.024, 0.19, STEEL),
			(0.024, 0., 0),
		],
	);
	if positive {
		m.lathe(
			O,
			16,
			&[(0.024, 0.15, INK), (0.042, 0.128, STEEL), (0.10, 0.128, CHROME), (0.12, 0.102, STEEL), (0.12, 0., 0)],
		);
	}
	m
}

static POSITIVE: LazyLock<Mesh> = LazyLock::new(|| terminal(true));
static NEGATIVE: LazyLock<Mesh> = LazyLock::new(|| terminal(false));

pub(crate) fn battery(m: &mut Mesh, heading: Vec2f, distance: f32, age: f32) {
	let side = if heading.y > 0. { -1. } else { 1. };
	let (s, c) = (distance / RADIUS).sin_cos();
	let roll = |p: Vec3f| Vec3(s * p.x + c * side * p.y, side * p.z, c * p.x - s * side * p.y);
	let t = ((age - CRUSH) / (BatteryImpact::DURATION - CRUSH)).max(0.);
	// The dent springs out as the terminals recoil from the wall.
	let crush = (age / CRUSH).min(1.) * (1. - t * 8.).max(0.);
	let center = Vec3(0.12 * crush, 0., RADIUS * (1. + 0.18 * crush));
	let squash = |p: Vec3f| p * Vec3(1. - 0.36 * crush, 1., 1. + 0.18 * crush);
	if age < CRUSH {
		m.part(&SLEEVE, center, 1., |p| squash(roll(p)));
		for sign in [-1., 0., 1.] {
			m.contact(Y * (0.48 * sign), 0.54, 0.72);
		}
	}

	let size = (1. - t * t).max(0.);
	for (sign, cap) in [(-1., &*POSITIVE), (1., &*NEGATIVE)] {
		let lateral = sign * side;
		let arc = t * (1. - t);
		let p = center + Vec3(-(1.22 + sign * 0.25) * t, lateral * (END + 0.72 * t), (2.1 + sign * 0.51) * arc - RADIUS * t);
		let (sin, cos) = (lateral * 9. * t).sin_cos();
		m.part(cap, p, 1., |v| {
			let q = squash(roll(Vec3(v.x, v.y, v.z * sign)));
			Vec3(q.x, q.y * cos - q.z * sin, q.z * cos + q.y * sin) * size
		});
		if t > 0. {
			m.contact(p, 0.4 * size, 0.43 * size);
		}
	}
	if age < CRUSH {
		return;
	}

	// The wrapper tears into curled strips and scatters back into the lane.
	for i in 0..8 {
		let a = turn(i, 8);
		let (sin, cos) = a.sin_cos();
		let p = center + Vec3(-t * (1.27 + 0.65 * cos), sin * (0.55 + t), (2. + sin) * t * (1. - t) - RADIUS * t);
		let u = radial(a + 11. * t) * (0.19 * size);
		let v = (Z * (13. * t + a).cos() + radial(a + 11. * t + PI * 0.5) * (13. * t + a).sin()) * (0.10 * size);
		let paint = if sin * side < -0.5 { COPPER } else { COBALT };
		m.quad([p - u - v, p + u - v, p + u + v, p - u + v], paint);
		m.triangle([p - u + v, p + u + v, p + v + Z * (0.11 * size)], tint(paint, 1.4));
	}
}

#[test]
fn battery_rolls_on_its_sleeve_and_breaks_back_into_the_lane() {
	let mut mesh = Mesh::default();
	for dir in [Vec2f::Y, -Vec2f::Y] {
		for i in 0..=32 {
			mesh.clear();
			battery(&mut mesh, dir, turn(i, 32) * RADIUS, 0.);
			let bottom = mesh.triangles.iter().flatten().map(|v| v.pos.z).fold(f32::INFINITY, f32::min);
			assert!(bottom.abs() < 0.005);
			assert!(mesh.triangles.iter().flatten().any(|v| v.color == COPPER));
		}
		for tick in 0..(BatteryImpact::DURATION / thcore::DT) as usize {
			mesh.clear();
			battery(&mut mesh, dir, 0.73, tick as f32 * thcore::DT);
			for face in &mesh.triangles {
				let [a, b, c] = face.map(|v| v.pos);
				assert!((b - a).cross(c - a).len_sqr() > 0.);
				for p in [a, b, c] {
					assert!(p.z >= -0.005 && p.x < 0.40, "tick {tick}: {p:?}");
				}
			}
		}
		assert!(mesh.contacts.iter().all(|c| c.center.x < 0.));
	}
}
