//! Modular pieces of the keep. Coordinates are relative to the coping,
//! so the trim stays continuous over different floor heights.
use super::*;

const LIMESTONE: u32 = 0xcac1cf;
const SLATE: u32 = 0x645e80;
const BRASS: u32 = 0xf6a947;

pub(crate) fn parapet(m: &mut Mesh, cap: Vec3f, out: Vec3f, merlon: bool) {
	let along = out.cross(Z);
	// A projecting drip ledge above a band of blue glazed tile.
	let mut last = cap + out * 0.495 - Z * 0.38;
	for (z, r, color) in [
		(-0.31, 0.54, SLATE),
		(-0.19, 0.54, 0x2669ac),
		(-0.13, 0.60, 0xb39275),
		(0.02, 0.60, 0x9389a5),
		(0.09, 0.53, LIMESTONE),
		(0.09, 0.11, 0xb8aebd),
		(-0.01, 0.05, SLATE),
	] {
		let p = cap + out * r + Z * z;
		let u = along * 0.5;
		m.quad([last - u, last + u, p + u, p - u], color);
		last = p;
	}
	if merlon {
		let p = cap + out * 0.32;
		let size = |w, d, h| along.abs() * w + out.abs() * d + Z * h;
		m.block(p + Z * 0.275, size(0.85, 0.5, 0.39), 0x998eab);
		m.block(p + Z * 0.48, size(0.94, 0.56, 0.1), SLATE);
		stone(m, p + Z * 0.53, along * 0.47, out * 0.28, 0.09, LIMESTONE, 0x113122);
	}
}

// Stepped supports on the long outer curtain walls. Short red
// hangings repeat the gatehouse colors at the head of each pier.
pub(crate) fn buttress(m: &mut Mesh, cap: Vec3f, out: Vec3f) {
	let along = out.cross(Z);
	let size = |w, d, h| along.abs() * w + out.abs() * d + Z * h;
	let p = cap + out * 0.49;
	for (z, w, d, h, stone) in [
		(-3.64, 1.08, 0.42, 0.45, SLATE),
		(-3.36, 0.99, 0.39, 0.12, LIMESTONE),
		(-2.87, 0.89, 0.32, 0.86, 0x9284a0),
		(-2.38, 0.95, 0.35, 0.12, LIMESTONE),
		(-1.28, 0.82, 0.26, 2.1, 0x887d98),
		(-0.33, 1., 0.36, 0.16, SLATE),
		(-0.18, 1.09, 0.38, 0.14, LIMESTONE),
	] {
		m.block(p + Z * z + out * (d * 0.5), size(w, d, h), stone);
	}
	let staff = p + out * 0.365 - Z * 0.42;
	m.rod(staff - along * 0.56, staff + along * 0.56, 0.053, GOLD, 6);
	let tip = staff - Z * 1.72;
	for sign in [-1., 1.] {
		let end = staff + along * (0.39 * sign);
		let corner = end - Z * 1.4;
		m.bead(end + along * (sign * 0.158), 0.073, 0.085, GOLD, 6);
		m.quad([staff, end, corner, tip], if sign < 0. { 0xf82e52 } else { 0xca1234 });
		m.rod(corner, tip, 0.025, GOLD, 4);
	}
	let center = staff - Z * 0.8 + out * 0.015;
	let a = along * 0.225;
	let b = Z * 0.35;
	m.quad([center + a, center + b, center - a, center - b], GOLD);
}

// A voussoir is a tapered stone cut to follow the arch. Its inner
// reveal and front face are visible from the path below.
fn arch(m: &mut Mesh, p: Vec3f, radius: f32, rise: f32, width: f32, depth: f32, stones: usize) {
	for i in 0..stones {
		let key = i == stones / 2;
		let lip = if key { width * 0.28 } else { 0. };
		let end = |t: f32, r: f32| {
			let (s, c) = (PI * t / stones as f32).sin_cos();
			p + X * ((radius + r) * c) + Z * ((rise + r) * s)
		};
		let a = i as f32 + 0.018;
		let b = i as f32 + 0.982;
		let rim = [end(a, 0.), end(a, width + lip), end(b, width + lip), end(b, 0.)];
		let front = rim.map(|q| q + Y * (depth + lip));
		m.quad(
			front,
			if key {
				0xffcf76
			} else if i % 2 == 0 {
				LIMESTONE
			} else {
				0xae9eb6
			},
		);
		for j in 0..4 {
			let k = (j + 1) % 4;
			m.quad([rim[j], rim[k], front[k], front[j]], if j == 1 { LIMESTONE } else { SLATE });
		}
	}
}

pub(crate) fn window(m: &mut Mesh, p: Vec3f, lit: bool) {
	if lit {
		m.lamp(p - Z * 0.19 + Y * 0.1, 0xff8138);
	}
	let sill = p - Z * 0.63;
	m.block(sill - Z * 0.06, Vec3(0.93, 0.36, 0.12), LIMESTONE);
	arch(m, p, 0.255, 0.32, 0.14, 0.13, 7);
	for sign in [-1., 1.] {
		m.block(sill + Vec3(sign * 0.325, 0.062, 0.315), Vec3(0.14, 0.14, 0.63), 0xa39cb3);
	}
	for (offset, r, color) in [(0.01, 0.26, 0x201c40), (0.03, 0.188, if lit { 0xffad48 } else { 0x7560cf })] {
		let q = p + Y * offset;
		let u = X * r;
		m.light(if offset > 0.01 && lit { 0.83 } else { 0. }, |m| {
			m.quad([q - u, q + u, q + u - Z * 0.63, q - u - Z * 0.63], color);
			for i in 0..6 {
				let at = |i| q + X * (r * (PI * i as f32 / 6.).cos()) + Z * (r * 1.26 * (PI * i as f32 / 6.).sin());
				m.triangle([q, at(i), at(i + 1)], color);
			}
		});
	}
	m.block(p + Vec3(0., 0.061, -0.21), Vec3(0.045, 0.043, 0.88), SHADE);
	m.block(p + Vec3(0., 0.064, -0.15), Vec3(0.4, 0.045, 0.047), SHADE);
}

pub(crate) fn turret(m: &mut Mesh, p: Vec3f) {
	// The drum drops below the parapet and masks its exposed ends.
	m.lathe(
		p,
		12,
		&[
			(-1.28, 0.51, SLATE),
			(-1.10, 0.65, 0xb2a3b6),
			(-1.03, 0.65, SLATE),
			(-0.96, 0.61, 0x9c94ac),
			(-0.29, 0.61, SLATE),
			(-0.16, 0.74, 0x346ab0),
			(-0.04, 0.74, LIMESTONE),
			(0.06, 0.77, SLATE),
			(0.17, 0.67, 0xbab0c1),
			(0.78, 0.67, BRASS),
			(0.86, 0.76, 0x382768),
			(0.94, 0.91, 0x332259),
			(1., 0.91, 0),
		],
	);
	for i in 0..8 {
		let n = radial(turn(i, 8));
		let u = Z.cross(n) * 0.081;
		let a = p + n * 0.674 + Z * 0.27;
		let b = a + Z * 0.30;
		m.quad([a - u, a + u, b + u, b - u], SHADE);
		m.triangle([b - u, b + u, b + Z * 0.095], SHADE);
		if i % 2 == 0 {
			m.light(0.7, |m| m.quad([a - u * 0.48, a + u * 0.48, b + u * 0.48, b - u * 0.48].map(|v| v + n * 0.006), 0xffbb4a));
		}
	}
	// Overlapping courses of violet slate, staggered by half a shingle.
	for (row, (z, r, top, end)) in
		[(1., 0.92, 1.31, 0.61), (1.27, 0.72, 1.63, 0.42), (1.59, 0.52, 1.95, 0.25), (1.91, 0.335, 2.38, 0.051)]
			.into_iter()
			.enumerate()
	{
		for i in 0..12 {
			let dir = |j| radial(turn(j, 12) + (row % 2) as f32 * PI / 12.);
			let a = p + Z * z;
			let b = p + Z * top;
			let (u, v) = (dir(i), dir(i + 1));
			let color = [0x6a42ac, 0x9963d2, 0x703bb1, 0x9960cc, 0x7846b6][(i + row) % 5];
			let a1 = a + u * r;
			let a2 = a + v * r;
			let b1 = b + u * end;
			let b2 = b + v * end;
			let start = m.triangles.len();
			m.quad([a1, a2, b2, b1], color);
			for v in m.triangles[start..].iter_mut().flatten() {
				v.color = tint(color, if v.pos.z == a.z { 1.24 } else { 0.48 });
			}
			let lip = |d: Vec3f| a + d * (r - 0.09) - Z * 0.065;
			m.quad([a + u * r, a + v * r, lip(v), lip(u)], 0x382462);
		}
	}
	m.lathe(p, 8, &[(2.16, 0.16, BRASS), (2.28, 0.12, 0xffdb62), (2.51, 0.03, 0)]);
	m.light(0.42, |m| m.bead(p + Z * 2.50, 0.113, 0.128, GOLD, 7));
}

pub(crate) fn gate_towers() -> [Vec3f; 2] {
	[-2.18, 2.18].map(|x| Vec3(x, -0.17, 0.33))
}

pub(crate) fn gatehouse(m: &mut Mesh, cap: Vec3f) {
	// Stay clear of the door's painted face and its flying panels.
	let p = cap + Y * 0.48 - Z * 0.88;
	// Stone watch platform spanning the top of the recessed door.
	let ledge = cap - Y * 0.17;
	m.block(ledge + Z * 0.182, Vec3(4.87, 1.66, 0.36), 0x897e9a);
	m.block(ledge + Z * 0.39, Vec3(4.96, 1.78, 0.094), LIMESTONE);
	for x in [-2., -1., 0., 1., 2.] {
		let stone_base = ledge + X * x + Z * 0.44;
		stone(m, stone_base, X * 0.49, Y * 0.85, 0.055, 0xad9fb6, 0x453132);
	}
	for offset in gate_towers() {
		turret(m, cap + offset);
	}
	arch(m, p, 1.5, 0.89, 0.325, 0.29, 13);
	for sign in [-1., 1.] {
		let pier = p + X * (1.69 * sign);
		for i in 0..6 {
			m.block(
				pier + Vec3(0., 0.12, -0.25 - i as f32 * 0.50),
				Vec3(0.36, 0.33, 0.477),
				if i % 2 == 0 { 0xb6adc4 } else { 0x958ca5 },
			);
		}
		m.block(pier + Y * 0.14, Vec3(0.525, 0.45, 0.158), LIMESTONE);
		m.block(pier + Y * 0.14 - Z * 2.85, Vec3(0.55, 0.43, 0.33), SLATE);
	}
}

pub(crate) fn pennant(m: &mut Mesh, cap: Vec3f, height: f32) {
	m.lathe(
		cap,
		8,
		&[(-0.04, 0.31, SLATE), (0.14, 0.30, LIMESTONE), (0.24, 0.17, BRASS), (0.32, 0.068, BRASS), (height, 0.045, 0)],
	);
	let peak = cap + Z * height;
	m.bead(peak, 0.127, 0.16, GOLD, 8);
	let mut prev = peak - Z * 0.17;
	for i in 1..=6 {
		let t = i as f32 / 6.;
		let wave = (t * 6.7).sin();
		let next = peak + Vec3(1.47 * t, 0.21 * wave - 0.19 * t, 0.11 * wave - 0.17);
		let paint = [0xff3755, 0xe92146, 0xb81240, 0xdc193e, 0xff3549, 0xca1040][i - 1];
		m.quad([prev, next, next - Z * 0.71, prev - Z * 0.71], paint);
		m.quad([prev, next, next - Z * 0.054, prev - Z * 0.054].map(|p| p + Y * 0.012), GOLD);
		prev = next;
	}
}

pub(crate) fn sentinel(m: &mut Mesh, p: Vec3f) {
	let start = m.triangles.len();
	m.lathe(Vec3f::ZERO, 8, &[(-0.12, 0.8, 0x40385b), (0.27, 0.8, 0x9693c3), (0.38, 0.74, 0x3c3c6b), (0.38, 0., 0)]);
	for side in [-1., 1.] {
		let p = X * (0.24 * side);
		m.block(p + Z * 0.73, Vec3f(0.32, 0.47, 0.72), 0x44405f);
		m.bead(p * 2.35 + Z * 1.68, 0.32, 0.32, 0x8489a3, 6);
		m.rod(p * 2.35 + Z * 1.68, p + Z * 1.3 + Y * 0.61, 0.16, 0x534969, 6);
	}
	m.lathe(
		Vec3f::ZERO,
		8,
		&[
			(0.98, 0.49, GOLD),
			(1.09, 0.41, 0x6a6e89),
			(1.78, 0.57, 0xa0a7c7),
			(1.93, 0.24, 0x292a50),
			(2.14, 0.39, 0x32304e),
			(2.28, 0.39, 0x8185a1),
			(2.6, 0.2, 0xb075cb),
			(2.72, 0., 0),
		],
	);
	m.bead(Z * 2.63, 0.14, 0.13, GOLD, 7);
	m.bead(Z * 2.88 - Y * 0.09, 0.17, 0.26, 0xfa4f92, 7);
	m.bead(Z * 2.97 - Y * 0.26, 0.14, 0.18, 0xc53389, 6);
	m.light(0.7, |m| m.block(Z * 2.18 + Y * 0.39, Vec3f(0.4, 0.04, 0.047), 0xff8e47));
	// Quartered shield and the point of the sword.
	let boss = Vec3(0.47, 0.72, 1.35);
	for sign in [-1., 1.] {
		let a = boss + X * (0.422 * sign);
		let u = Z * 0.36;
		let pale = 0xe9e0ca;
		let red = 0xe51e36;
		m.quad([boss, a, a + u, boss + u], if sign < 0. { red } else { pale });
		m.triangle([boss, a, boss - Z * 0.53], if sign < 0. { pale } else { red });
		m.rod(a + u, a, 0.034, GOLD, 5);
		m.rod(a, boss - Z * 0.53, 0.034, GOLD, 5);
	}
	m.bead(boss, 0.091, 0.091, GOLD, 6);
	let guard = Vec3(-0.46, 0.71, 1.26);
	m.rod(guard - X * 0.29, guard + X * 0.29, 0.054, GOLD, 6);
	let tip = guard + Vec3(0.40, 0.25, -1.11);
	for sign in [-1., 1.] {
		m.triangle([guard + X * sign * 0.097, tip, guard + Y * 0.056], if sign > 0. { 0xc6cade } else { 0x9284b3 });
	}
	for v in m.triangles[start..].iter_mut().flatten() {
		v.pos += p;
	}
	m.contact(p, 0.95, 0.73);
}
