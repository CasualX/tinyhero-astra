//! The magician's hat. The planted crown compresses before the brim
//! springs up and settles at the rabbit's launch height.
use super::*;
use thcore::HAT_RIM;

const FELT: u32 = 0x191428;
const INK: u32 = 0x090619;
const SILK: u32 = 0xfff3e5;

fn pulse(t: f32, start: f32, peak: f32, end: f32) -> f32 {
	let x = if t < peak { (t - start) / (peak - start) } else { (end - t) / (end - peak) };
	let x = x.clamp(0., 1.);
	x * x * (3. - 2. * x)
}

pub(crate) fn magic_hat(m: &mut Mesh, charge: f32) {
	// Seven beats, driven entirely by the spawner's clock.
	let beat = charge * 7.;
	let squash = pulse(beat, 0., 2.1, 3.9);
	let stretch = pulse(beat, 3.1, 5.2, 7.);
	let magic = pulse(beat, 2.4, 5.9, 7.);
	let h = HAT_RIM * (1. - 0.48 * squash + 0.37 * stretch);
	let waist = 0.35 + 0.106 * squash - 0.063 * stretch;
	let brim = 0.57 + 0.046 * squash + 0.065 * stretch;
	let hole = 0.344 + 0.068 * magic;
	let band = h * 0.55;
	let ribbon = 0.09 + 0.054 * stretch - 0.036 * squash;
	let lining = tint(0x381b64, 0.65 + 1.6 * magic);

	// Continue the rolled brim down inside the hat to a recessed lining.
	let first = m.triangles.len();
	m.lathe(
		O,
		24,
		&[
			(0., 0.30, INK),
			(0.055, 0.366, 0x2d2343),
			(0.098, 0.369, FELT),
			(band - ribbon - 0.035, waist, 0x8678a7),
			(band - ribbon, waist + 0.014, SILK),
			(band + ribbon, waist + 0.014, 0xcbb7ee),
			(band + ribbon + 0.024, waist, FELT),
			(h - 0.122, hole + 0.044, INK),
			(h - 0.107, brim - 0.038, 0x302444),
			(h - 0.067, brim, 0x524067),
			(h - 0.025, brim - 0.004, 0x302645),
			(h, brim - 0.037, 0x63517c),
			(h - 0.005, brim - 0.059, 0x28213c),
			(h - 0.027, brim - 0.109, FELT),
			(h - 0.028, hole + 0.027, 0x51436c),
			(h - 0.046, hole, lining),
			(h - 0.16, hole - 0.047, 0x0b0516),
			(h * 0.38, waist * 0.62, 0x04020a),
			(h * 0.38, 0., 0),
		],
	);
	// Turn up the sides and dip the front of the brim. The inner
	// edge stays level at the launch point.
	for v in m.triangles[first..].iter_mut().flatten() {
		if v.pos.z > h - 0.12 {
			let edge = ((v.pos.xy().len() - hole) / (brim - hole)).clamp(0., 1.);
			v.pos.z += edge * (0.09 * (v.pos.x / brim).powi(2) - 0.048 * v.pos.y);
		}
	}
	// A gold clasp on the silver ribbon. The ribbon follows the crown.
	let pin = Vec3(-0.15, 0.94, 0.) * (waist + 0.035) + Z * band;
	m.bead(pin, 0.075, ribbon * 0.88, 0xa45523, 8);
	m.star(pin + Y * 0.064, 0.124, GOLD);
	m.contact(O, 0.68, 0.85);

	// Black lacquer, ivory tips and two fine ferrules. The wand stays put.
	let wand = |t: f32| Vec3(-0.195, 0.695, 0.065) + Vec3(0.81, -0.51, 0.) * t;
	m.rod(wand(0.), wand(1.), 0.041, INK, 8);
	for (tip, dir) in [(0., 1.), (1., -1.)] {
		m.rod(wand(tip), wand(tip + dir * 0.125), 0.045, SILK, 8);
		m.rod(wand(tip + dir * 0.125), wand(tip + dir * 0.16), 0.046, GOLD, 8);
	}

	// Small four-point flashes rise out of the brim just before release.
	for i in 0..3 {
		let t = (beat - 3.8 - i as f32 * 0.49) / 2.16;
		if !(0. ..1.).contains(&t) {
			continue;
		}
		let r = 0.104 * (PI * t).sin();
		if r < 0.003 {
			continue;
		}
		let p = radial(turn(i, 3) + t * 1.2) * (0.18 + 0.5 * t) + Z * (h + 0.04 + 0.54 * t);
		let up = (Z - Y).norm();
		let center = p + (Y + Z) * (r * 0.24);
		for s in [-1., 1.] {
			for v in [-1., 1.] {
				let corner = p + (X * s + up * v) * (r * 0.23);
				m.triangle([center, corner, p + X * (s * r * 0.87)], LIGHT);
				m.triangle([center, corner, p + up * (v * r * 1.38)], SILK);
			}
		}
	}
}

#[test]
fn the_hat_springs_back_to_the_launch_height_without_lifting_its_base() {
	let mut m = Mesh::default();
	let mut heights = Vec::new();
	for tick in 0..=70 {
		m.clear();
		magic_hat(&mut m, tick as f32 / 70.);
		let mut top = 0_f32;
		let mut bottom = f32::INFINITY;
		for tri in &m.triangles {
			let [a, b, c] = tri.map(|v| v.pos);
			assert!((b - a).cross(c - a).len_sqr() > 0.);
			for p in [a, b, c] {
				assert!(p.len_sqr().is_finite());
				bottom = bottom.min(p.z);
				top = top.max(p.z);
			}
		}
		assert_eq!(bottom, 0.);
		heights.push(top);
	}
	assert!((heights[0] - HAT_RIM).abs() < 0.1);
	assert!(heights[21] < HAT_RIM * 0.65);
	assert!(heights[52] > HAT_RIM * 1.3);
	assert_eq!(heights[70], heights[0]);
}
