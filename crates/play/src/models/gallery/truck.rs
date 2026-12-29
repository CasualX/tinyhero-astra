//! The Games Gallery lock is a lifted pickup, parked across the passage.
//! The wheels turn around local Y while the sprung body rocks independently.
use super::*;
use std::sync::LazyLock;

const RED: u32 = 0xff2022;
const WINE: u32 = 0x9d0921;
const SILL: u32 = 0x570b26;
const CHROME: u32 = 0xd4e7fc;
const RUBBER: u32 = 0x181724;
const RADIUS: f32 = 0.60;
const AXLE: f32 = 0.86;

// Face up until mounted. The raised chevrons run across the rounded
// shoulders so the rotation is visible even from directly above.
static WHEEL: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	m.lathe(
		O,
		20,
		&[
			(-0.25, 0., RUBBER),
			(-0.25, 0.48, 0x282736),
			(-0.18, 0.563, RUBBER),
			(0.18, 0.563, 0x383748),
			(0.25, 0.49, RUBBER),
			(0.27, 0.348, 0x403842),
			(0.29, 0.314, GOLD),
			(0.31, 0.25, 0xad4b0d),
			(0.275, 0.21, 0x401824),
			(0.275, 0.112, GOLD),
			(0.34, 0.086, CHROME),
			(0.35, 0., 0),
		],
	);
	for i in 0..14 {
		for side in [-1., 1.] {
			let edge = |angle: f32| {
				let dir = radial(angle);
				let tip = radial(angle + 0.17);
				[dir * 0.54, dir * RADIUS, tip * 0.58 + Z * (0.19 * side), tip * 0.465 + Z * (0.262 * side)]
			};
			let a = edge(turn(i, 14));
			let b = edge(turn(i, 14) + 0.23);
			m.quad([a[0], a[1], a[2], a[3]], RUBBER);
			m.quad([b[0], b[1], b[2], b[3]], RUBBER);
			m.quad([a[1], a[2], b[2], b[1]], 0x434150);
			m.quad([a[2], a[3], b[3], b[2]], 0x302e3a);
		}
	}
	for i in 0..5 {
		m.bead(radial(turn(i, 5)) * 0.167 + Z * 0.29, 0.038, 0.033, GOLD, 5);
	}
	for v in m.triangles.iter_mut().flatten() {
		v.pos.z *= 1.12;
		if v.color == GOLD || v.color == CHROME {
			v.glow = 0.33;
		}
	}
	m
});

// Pressed panels with clipped corners and a rolled highlight at the rim.
fn panel(m: &mut Mesh, p: Vec3f, size: Vec3f, color: u32) {
	let ring = |z: f32, inset: f32| {
		let x = size.x * 0.5 - inset;
		let y = size.y * 0.5 - inset;
		let r = 0.082 - inset;
		[(x - r, y), (-x + r, y), (-x, y - r), (-x, -y + r), (-x + r, -y), (x - r, -y), (x, -y + r), (x, y - r)]
			.map(|(x, y)| p + Vec3(x, y, z))
	};
	let base = ring(0., 0.);
	let shoulder = ring(size.z - 0.052, 0.);
	let cap = ring(size.z, 0.05);
	for i in 0..8 {
		let j = (i + 1) % 8;
		m.quad([base[i], base[j], shoulder[j], shoulder[i]], tint(color, 0.82));
		m.quad([shoulder[i], shoulder[j], cap[j], cap[i]], 0xff5132);
		m.triangle([cap[i], cap[j], p + Z * size.z], color);
	}
}

static BODY: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	m.block(Z * 0.83, Vec3(2.53, 0.78, 0.32), INK);
	m.block(Z * 1.04, Vec3(2.76, 1.08, 0.24), SILL);
	panel(&mut m, Z * 1.11, Vec3(2.86, 1.17, 0.37), RED);
	// A ribbed bed recessed between the tailgate and the gold roll bar.
	m.block(Vec3(-0.834, 0., 1.489), Vec3(1., 0.93, 0.028), SILL);
	for i in -3..=3 {
		m.block(Vec3(-0.84, i as f32 * 0.119, 1.511), Vec3(0.93, 0.057, 0.032), WINE);
	}
	m.block(Vec3(-1.38, 0., 1.49), Vec3(0.09, 1.08, 0.17), RED);
	// Blue-black wraparound glass with a sloping front screen.
	let screen = |s: f32| Vec3(0.70, 0.492 * s, 1.48);
	let brow = |s: f32| Vec3(0.43, 0.455 * s, 1.94);
	m.quad([screen(-1.), screen(1.), brow(1.), brow(-1.)], 0x5086ac);
	for (a, b) in [(-0.76, -0.5), (-0.42, -0.34)] {
		m.quad([screen(a), screen(b), brow(b + 0.29), brow(a + 0.29)].map(|p| p + X * 0.006), 0xb2edfa);
	}
	m.block(Vec3(-0.235, 0., 1.71), Vec3(0.09, 0.99, 0.51), WINE);
	panel(&mut m, Vec3(0.08, 0., 1.91), Vec3(0.79, 1.09, 0.16), RED);
	panel(&mut m, Vec3(1.038, 0., 1.46), Vec3(0.749, 1.02, 0.105), 0xf61615);
	m.block(Vec3(1.437, 0., 1.26), Vec3(0.04, 0.53, 0.25), INK);
	for z in [1.2, 1.28, 1.36] {
		m.block(Vec3(1.464, 0., z), Vec3(0.015, 0.49, 0.026), CHROME);
	}
	for s in [-1., 1.] {
		let p = |x, y: f32, z| Vec3(x, s * y, z);
		m.block(p(-0.83, 0.518, 1.51), Vec3(1.07, 0.114, 0.15), RED);
		m.quad([p(-0.22, 0.516, 1.48), screen(s), brow(s), p(-0.22, 0.466, 1.94)], 0x233555);
		m.rod(screen(s), brow(s), 0.047, WINE, 6);
		m.block(p(-0.09, 0.594, 1.36), Vec3(0.17, 0.032, 0.046), CHROME);
		m.block(p(0., 0.63, 0.89), Vec3(0.66, 0.185, 0.078), METAL);
		m.rod(p(-0.42, 0.51, 1.53), p(-0.42, 0.51, 2.095), 0.052, GOLD, 8);
		m.rod(p(-0.42, 0.51, 2.03), p(-0.78, 0.51, 1.56), 0.044, GOLD, 8);
		m.light(0.64, |m| {
			m.block(p(1.428, 0.396, 1.356), Vec3(0.055, 0.211, 0.155), LIGHT);
			m.block(p(-1.428, 0.415, 1.295), Vec3(0.04, 0.157, 0.216), 0xff1925);
		});
		m.block(X * (s * 1.432) + Z * 1.032, Vec3(0.145, 1.152, 0.156), CHROME);
		for x in [-AXLE, AXLE] {
			m.rod(p(x, 0.34, 0.64), p(x, 0.82, 0.64), 0.102, INK, 7);
			m.rod(p(x * 0.64, 0.49, 0.84), p(x, 0.68, 0.6), 0.056, RED, 6);
			// Gold mudguards sweep just over the inner tire shoulders.
			let arc = |i| {
				let a = 0.76 + (PI - 1.52) * i as f32 / 8.;
				let dir = Vec3(a.cos(), 0., a.sin());
				[(0.755, 0.54), (0.755, 0.681), (0.71, 0.731), (0.638, 0.731)].map(|(r, y)| p(x, y, RADIUS) + dir * r)
			};
			for i in 0..8 {
				let (a, b) = (arc(i), arc(i + 1));
				for (j, color) in [GOLD, 0xffdb51, 0xef8514].into_iter().enumerate() {
					m.quad([a[j], a[j + 1], b[j + 1], b[j]], color);
				}
			}
		}
	}
	m.rod(Vec3(-0.42, -0.51, 2.095), Vec3(-0.42, 0.51, 2.095), 0.055, GOLD, 8);
	// Narrow the shell between the tire shoulders. A little reflected
	// light keeps red lacquer and gold trim distinct in the blue shadows.
	for v in m.triangles.iter_mut().flatten() {
		v.pos.y *= 0.87;
		v.glow = v.glow.max(if v.color == GOLD || v.color == 0xffdb51 { 0.42 } else { 0.21 });
	}
	m
});

pub(crate) fn truck(t: f32) -> Mesh {
	let mut m = Mesh::default();
	// Squat, pull away to the right, then wind down to toy size before
	// reaching the next obstacle. Keep the shrinking tires on the floor.
	let run = ((t - 0.04) / 0.96).max(0.);
	let distance = 3.24 * run * (1.51 - 0.51 * run);
	let end = ((t - 0.51) / 0.49).max(0.);
	let scale = 1. - end * end * (3. - 2. * end);
	let squat = (PI * (t * 5.).min(1.)).sin();
	let lift = (PI * (run * 1.87).min(1.)).sin();
	let (s, c) = (0.12 * lift - 0.038 * squat).sin_cos();
	let pitch = |p: Vec3f| Vec3(c * p.x - s * p.z, p.y, c * p.z + s * p.x);
	let pivot = Z * 0.86;
	m.part(&BODY, pivot - pitch(pivot) + Z * (0.06 * lift - 0.057 * squat), scale, pitch);
	let (sin, cos) = (distance / RADIUS + 1.35 * (t * 4.).min(1.)).sin_cos();
	for side in [-1., 1.] {
		for x in [-AXLE, AXLE] {
			let center = Vec3(x, 0.829 * side, RADIUS);
			m.part(&WHEEL, center, scale, |p| Vec3(cos * p.x + sin * p.y, side * p.z, cos * p.y - sin * p.x));
		}
	}
	for v in m.triangles.iter_mut().flatten() {
		v.pos.x += distance;
	}
	m
}
