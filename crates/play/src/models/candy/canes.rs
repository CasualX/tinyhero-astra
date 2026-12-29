//! Paired peppermint hooks growing from a shared crown of frozen leaves.
use super::*;

const WHITE: u32 = 0xfffcfa;
const RED: u32 = 0xff1016;

pub(crate) fn pair(m: &mut Mesh) {
	cane(m, -1., 4.04, 0.135, 0.42, 1);
	cane(m, 1., 3.52, 0.165, 0.47, 6);
	for sign in [-1., 1.] {
		leaf(m, Vec3(0.68 * sign, -0.35, 0.), 0.24);
		leaf(m, Vec3(1.13 * sign, 0.65, 0.), 0.35);
	}
	leaf(m, Vec3(-0.09, 1.26, 0.), 0.37);
	m.contact(O, 0.91, 0.76);
}

fn cane(m: &mut Mesh, sign: f32, height: f32, radius: f32, bend: f32, stripe: usize) {
	const N: usize = 12;
	let foot = Vec3(sign * 0.11, sign * 0.11, 0.);
	let axis = Vec3(sign * 0.051, -0.18, 1.).norm();
	let outward = Y.cross(axis).norm() * sign;
	let front = axis.cross(outward) * sign;
	let shoulder = foot + axis * height;
	let hook = PI * bend;
	let tail = 0.34;

	// Advance the ribbon one sector per ring. A full revolution travels
	// the same distance along the straight shaft and around the crook.
	let length = height + hook + tail;
	let steps = (length / 0.074).round() as usize;
	let ring = |step: usize| -> [Vertex; N] {
		let d = length * step as f32 / steps as f32 - height;
		let (s, c) = (d.clamp(0., hook) / bend).sin_cos();
		let center = shoulder + axis * (d.min(0.) + bend * s - (d - hook).max(0.)) + outward * (bend * (1. - c));
		let side = outward * c - axis * s;
		std::array::from_fn(|i| {
			let (sin, cos) = turn((i + step) % N, N).sin_cos();
			let normal = side * cos + front * sin;
			Vertex { normal, ..Vertex::new(center + normal * radius, WHITE) }
		})
	};
	let mut a = ring(0);
	for step in 1..=steps {
		let b = ring(step);
		for i in 0..N {
			let j = (i + 1) % N;
			let color = if i < stripe { RED } else { WHITE };
			let [p, q, r, s] = [a[i], a[j], b[j], b[i]].map(|v| Vertex { color, ..v });
			m.triangles.push([p, q, s]);
			m.triangles.push([q, r, s]);
		}
		a = b;
	}
	let tip = shoulder + outward * (2. * bend) - axis * tail;
	ellipsoid(m, tip, Vec3f::dup(radius), if sign > 0. { RED } else { WHITE }, N, Finish::Candy);
}

// Fold each blade along a blue midrib. The side veins sweep toward the
// tip and break up the facets into bands of blue and frosted cyan.
fn leaf(m: &mut Mesh, reach: Vec3f, width: f32) {
	let across = Z.cross(reach).norm();
	let ridge = |t: f32| reach * t + Z * (0.35 - 0.29 * t + 0.25 * (PI * t).sin());
	let colors = [0x0661ea, 0x1acaff, 0x0383fb, 0x14e3fe, 0x53ffff, 0x0472fb, 0x19dfff, 0x7bffff, 0x04acff];
	for sign in [-1., 1.] {
		let section = |i: usize| {
			let t = i as f32 / colors.len() as f32;
			let w = (PI * t).sin().max(0.) * (1.22 - t * 0.45);
			let spine = ridge(t);
			let vein = if i % 3 == 2 { 0.07 } else { 0. };
			let edge = ridge(t + 0.12 * w) + (across * (sign * width) - Z * (0.18 + vein)) * w;
			let rib = spine + (across * (sign * 0.035) - Z * 0.045) * w;
			[spine, rib, rib.lerp(edge, 0.78) + Z * (0.04 * w), edge, edge - Z * (0.06 * w)]
		};
		let mut a = section(0);
		for (i, &color) in colors.iter().enumerate() {
			let b = section(i + 1);
			for (j, c) in [0x1167ed, color, 0x0981f4, 0x193ea2].into_iter().enumerate() {
				if i > 0 {
					m.triangle([a[j], a[j + 1], b[j]], c);
				}
				if i + 1 < colors.len() {
					m.triangle([b[j], a[j + 1], b[j + 1]], c);
				}
			}
			a = b;
		}
	}
	m.contact(reach * 0.62, width * 1.28, 0.58);
}
