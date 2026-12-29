//! The sandpit has a crab-shaped vinyl surround in two sizes. Its padded
//! rim, claws and face occupy different rows of the collision footprint.
use super::*;
use crate::themes::Tile;

const RED: u32 = 0xff241c;
const SHADE: u32 = 0xb30821;
const SEAM: u32 = 0x810d22;
const HEIGHT: f32 = 0.46;

pub(crate) fn is_crab(id: u16) -> bool {
	// Includes the painted drop shadow. Leave clean sand underneath.
	matches!(id, 901..=904 | 922..=924 | 930..=931 | 941..=944 | 949..=951
		| 961..=965 | 969..=971 | 981..=985 | 990..=991 | 1002..=1005 | 1009..=1011
		| 1022..=1031 | 1042..=1051 | 1062..=1071)
}

fn vinyl(m: &mut Mesh, p: Vec3f, size: Vec3f, color: u32) {
	ellipsoid(m, p, size, color, 12, Finish::Candy);
}

// Sweep an inflated cross section. Elbows share the exact same profile
// as the straight sections at the cell edges, including through chunks.
fn tube(m: &mut Mesh, steps: usize, path: impl Fn(f32) -> (Vec3f, Vec3f, f32)) {
	const N: usize = 16;
	let ring = |f| -> [Vertex; N] {
		let (center, side, radius) = path(f);
		std::array::from_fn(|i| {
			let (s, c) = turn(i, N).sin_cos();
			let normal = side * c + Z * s;
			let pos = center + normal * radius;
			let color = tint(RED, 0.88 + 0.16 * s + 0.14 * s.min(0.));
			Vertex { normal, finish: Finish::Candy, ..Vertex::new(pos, color) }
		})
	};
	let mut a = ring(0.);
	for step in 1..=steps {
		let b = ring(step as f32 / steps as f32);
		for i in 0..N {
			let j = (i + 1) % N;
			m.triangles.push([a[i], a[j], b[j]]);
			m.triangles.push([a[i], b[j], b[i]]);
		}
		a = b;
	}
}

fn claw(m: &mut Mesh, sign: f32) {
	// The larger finger curves underneath its partner. A narrow wedge
	// of sand shows between the pincers.
	let inward = -X * sign;
	vinyl(m, -Y * 0.52 + Z * 0.54, Vec3(0.40, 0.38, 0.42), SHADE);
	vinyl(m, inward * 0.15 - Y * 0.57 + Z * 0.90, Vec3(0.29, 0.31, 0.28), RED);
	vinyl(m, inward * 0.21 + Z * 0.49, Vec3(0.70, 0.57, 0.48), RED);
	for top in [true, false] {
		let bend = if top { -0.31 } else { 0.39 };
		let tip = if top { 1.52 } else { 1.83 };
		let at = |t: f32| inward * (0.32 + t * (tip - 0.32)) + Y * (bend * (0.42 + 2.4 * t * (1. - t))) + Z * (0.52 + 0.10 * t);
		tube(m, 7, |t| {
			let side = (at(t + 0.01) - at(t - 0.01)).cross(Z).norm();
			(at(t), side, 0.08 + 0.35 * (1. - t) * (1. - t * 0.48))
		});
		vinyl(m, at(1.), Vec3f::dup(0.08), RED);
	}
}

fn face(m: &mut Mesh, wide: bool) {
	let head = -Y * 0.70 + Z * 0.51;
	vinyl(m, head, Vec3(1.48, 0.74, 0.58), RED);
	let front = Y * 0.73 + Z * 0.68;
	for sign in [-1., 1.] {
		let eye = head + X * (0.72 * sign) + front * 0.53;
		vinyl(m, eye, Vec3(0.43, 0.41, 0.43), SHADE);
		vinyl(m, eye + front * 0.12, Vec3f::dup(0.37), RED);
		vinyl(m, eye + front * 0.23, Vec3f::dup(0.30), 0xfff9d6);
		let pupil = eye + front * 0.42 - X * (sign * 0.047);
		vinyl(m, pupil, Vec3f::dup(0.17), 0x200d26);
		vinyl(m, pupil + front * 0.14 + Z * 0.042 - X * 0.05, Vec3f::dup(0.053), 0xffffff);

		// The wider version has two extra tiles in each arm.
		for i in 0..(if wide { 11 } else { 6 }) {
			let t = i as f32 * 0.4;
			let p = Vec3(sign * (1.31 + (t - 1.).max(0.)), -0.64 + t.min(1.), 0.38);
			vinyl(m, p, Vec3(0.26, 0.24, 0.28), if i % 2 == 0 { SHADE } else { RED });
		}
	}
	// The grin faces forward and up towards the player.
	let smile = head + front * 0.61;
	vinyl(m, smile, Vec3(0.36, 0.19, 0.22), SEAM);
	vinyl(m, smile + front * 0.076 + Y * 0.04, Vec3(0.30, 0.16, 0.15), 0xffedcc);
	vinyl(m, smile + front * 0.11 + Z * 0.084 - Y * 0.04, Vec3(0.33, 0.145, 0.15), SHADE);
}

pub(crate) fn build(t: Tile<'_>, m: &mut Mesh) {
	let p = Z * HEIGHT;
	match t.id {
		923 | 924 | 949 | 1023..=1029 => tube(m, 1, |f| (p + X * (f - 0.5), Y, 0.49)),
		922 | 950 | 1022 | 1030 => {
			let x = if matches!(t.id, 922 | 1022) { X } else { -X };
			let y = if t.id < 1000 { Y } else { -Y };
			tube(m, 7, |f| {
				let (s, c) = (PI * 0.5 * f).sin_cos();
				let side = x * c + y * s;
				(p + (x + y - side) * 0.5, side, 0.49)
			});
		}
		942 | 970 | 962 | 964 | 982 | 990 | 1002 | 1004 | 1010 => {
			tube(m, 1, |f| (p + Y * (f - 0.5), X, 0.49));
			if matches!(t.id, 964 | 1004) {
				let end = if t.id == 964 { Y } else { -Y };
				m.rod(p + end * 0.44, p + end * 0.505, 0.493, SHADE, 16);
				m.rod(p + end * 0.505, p + end * 0.518, 0.42, RED, 16);
			}
			if matches!(t.id, 942 | 970 | 982 | 990) {
				let out = if matches!(t.id, 942 | 982) { -X } else { X };
				vinyl(m, p + out * 0.55, Vec3(0.55, 0.39, 0.38), SHADE);
				vinyl(m, p + out * 0.95, Vec3(0.43, 0.34, 0.33), RED);
				vinyl(m, p + out * 1.28, Vec3(0.19, 0.20, 0.22), SHADE);
			}
		}
		902 | 904 | 930 => {
			// A row of scalloped seams across the back of the shell.
			let pad = p + Y * 0.28;
			vinyl(m, pad, Vec3(0.63, 0.79, 0.52), SHADE);
			vinyl(m, pad + Z * 0.16, Vec3(0.53, 0.68, 0.48), RED);
			vinyl(m, pad + Y * 0.42 + Z * 0.36, Vec3(0.36, 0.33, 0.26), SHADE);
			vinyl(m, pad + Y * 0.47 + Z * 0.39, Vec3(0.30, 0.29, 0.25), RED);
		}
		1042 => claw(m, -1.),
		1050 => claw(m, 1.),
		1046 => face(m, t.neighbor(2, 0).is_some_and(|n| n.id == 1066)),
		_ => {}
	}
	// Continue the fine grain across joins. A soft warm reflection follows
	// the inflated contours around the elbows and each scallop.
	for v in m.triangles.iter_mut().flatten() {
		v.uv = v.pos.xy() + Vec2f(t.x as f32, t.y as f32) + Vec2f(0.43, -0.87) * v.pos.z;
		if v.color >> 16 > 115 && v.color & 255 < 64 {
			let shine = v.normal.dot(Vec3(-0.33, -0.34, 0.88)).max(0.).powi(12);
			v.color += ((shine * 94.) as u32) << 8 | (shine * 64.) as u32;
			v.glow = 0.14 + 0.20 * shine;
		}
	}
}
