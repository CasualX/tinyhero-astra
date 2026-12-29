//! Paired sculptures at the circus entrances. Sculpt the west rabbit
//! facing into the passage, then reflect the entire pose for the east.
use super::*;

const FELT: u32 = 0x141321;
const FUR: u32 = 0xb9b7be;
const INK: u32 = 0x110e1c;

fn hat(m: &mut Mesh) {
	m.lathe(
		O,
		24,
		&[
			(-0.06, 0.49, FELT),
			(0.06, 0.56, 0x29233e),
			(0.12, 0.58, FELT),
			(0.30, 0.58, 0x757388),
			(0.34, 0.6, ENAMEL),
			(0.65, 0.62, 0xa39cb4),
			(0.72, 0.62, INK),
			(1.05, 0.64, 0x090816),
			(1.11, 0.91, 0x353044),
			(1.17, 0.95, FELT),
			(1.24, 0.94, 0x565064),
			(1.28, 0.88, 0x292538),
			(1.25, 0.65, 0x090715),
			(1.02, 0.58, 0x090715),
			(1.02, 0., 0),
		],
	);
}

// A folded rim around a recessed pink lining. The two leaves sweep
// in the same direction, with the nearer ear arching over the other.
fn ear(m: &mut Mesh, high: bool) {
	let [a, b, c] = if high {
		[Vec3(-0.46, -0.07, 0.35), Vec3(-0.46, -0.05, 1.18), Vec3(0.40, 0.01, 1.36)]
	} else {
		[Vec3(0.02, -0.19, 0.34), Vec3(0.56, -0.15, 1.05), Vec3(1.13, -0.08, 0.89)]
	};
	const STEPS: usize = 10;
	let ring = |i: usize| {
		let t = i as f32 / STEPS as f32;
		let center = a.lerp(b, t).lerp(b.lerp(c, t), t);
		let along = (b - a).lerp(c - b, t).norm();
		let side = along.cross(Y).norm();
		let width = 0.37 * (PI * t).sin().max(0.).powf(0.69) * (1. - 0.24 * t);
		let blush = (1. - (2. * t - 1.).powi(2)).max(0.);
		[
			(-1., 0., 0x36303f),
			(-0.81, 0.46, 0xe7e2e4),
			(-0.60, 0.58, 0x918c96),
			(-0.48, 0.37, INK),
			(-0.32, 0.31, 0xd0006b),
			(0., 0.27, 0xff38aa),
			(0.46, 0.31, 0xcb0f75),
			(0.60, 0.37, INK),
			(0.69, 0.52, 0x787580),
			(0.86, 0.44, FUR),
			(1., 0., 0x36303f),
			(0.67, -0.36, 0x747080),
			(0., -0.50, FUR),
			(-0.67, -0.36, 0x747080),
		]
		.map(|(x, y, color): (f32, f32, u32)| {
			let pos = center + (side * x + Y * y) * width;
			let lining = matches!(color, 0xd0006b | 0xff38aa | 0xcb0f75);
			let mut v = Vertex::new(pos, if lining { tint(color, blush * 1.25) } else { color });
			if lining {
				v.glow = 0.25;
			}
			v.normal = if lining { Y } else { (side * x + Y * (y * 2.)).norm() };
			v
		})
	};
	let mut prev = ring(0);
	for i in 1..=STEPS {
		let next = ring(i);
		for j in 0..prev.len() {
			let k = (j + 1) % prev.len();
			if i > 1 {
				m.triangles.push([prev[j], prev[k], next[k]]);
			}
			if i < STEPS {
				m.triangles.push([prev[j], next[k], next[j]]);
			}
		}
		prev = next;
	}
}

// Carry each curve all the way across the jaw so there is no
// center seam between the teeth.
fn grin(m: &mut Mesh) {
	sweep(
		m,
		&[
			(Vec3(-0.59, 0.407, -0.17), 0.015, 0.02),
			(Vec3(-0.56, 0.446, -0.235), 0.082, 0.055),
			(Vec3(-0.44, 0.536, -0.302), 0.126, 0.085),
			(Vec3(-0.24, 0.62, -0.383), 0.164, 0.117),
			(Vec3(0., 0.645, -0.43), 0.182, 0.115),
			(Vec3(0.24, 0.62, -0.383), 0.164, 0.117),
			(Vec3(0.44, 0.536, -0.302), 0.126, 0.085),
			(Vec3(0.56, 0.446, -0.235), 0.082, 0.055),
			(Vec3(0.59, 0.407, -0.17), 0.015, 0.02),
		],
		0x140912,
	);
	sweep(
		m,
		&[
			(Vec3(-0.488, 0.60, -0.302), 0.01, 0.01),
			(Vec3(-0.39, 0.646, -0.31), 0.059, 0.021),
			(Vec3(-0.21, 0.737, -0.414), 0.084, 0.029),
			(Vec3(0., 0.754, -0.488), 0.065, 0.019),
			(Vec3(0.21, 0.737, -0.414), 0.084, 0.029),
			(Vec3(0.39, 0.646, -0.31), 0.059, 0.021),
			(Vec3(0.488, 0.60, -0.302), 0.01, 0.01),
		],
		0xfb0c1a,
	);
	sweep(
		m,
		&[
			(Vec3(-0.66, 0.362, -0.18), 0.038, 0.042),
			(Vec3(-0.60, 0.393, -0.305), 0.079, 0.093),
			(Vec3(-0.469, 0.451, -0.429), 0.077, 0.108),
			(Vec3(-0.235, 0.56, -0.574), 0.075, 0.078),
			(Vec3(0., 0.578, -0.642), 0.065, 0.07),
			(Vec3(0.235, 0.56, -0.574), 0.075, 0.078),
			(Vec3(0.469, 0.451, -0.429), 0.077, 0.108),
			(Vec3(0.60, 0.393, -0.305), 0.079, 0.093),
			(Vec3(0.66, 0.362, -0.18), 0.038, 0.042),
		],
		ENAMEL,
	);
}

fn face(m: &mut Mesh) {
	oval(m, O, Vec3(0.74, 0.59, 0.70), FUR);
	oval(m, Vec3(0., 0.34, -0.33), Vec3(0.65, 0.36, 0.42), ENAMEL);
	grin(m);
	for sign in [-1., 1.] {
		let p = |x: f32, y, z| Vec3(sign * x, y, z);
		// Dark orbital recess, enamel eye and a small reflected highlight.
		let eye = p(0.315, 0.475, 0.14);
		oval(m, eye, Vec3(0.255, 0.145, 0.315), INK);
		oval(m, eye + Y * 0.063, Vec3(0.202, 0.129, 0.248), ENAMEL);
		let iris = eye + p(-0.035, 0.173, -0.043);
		oval(m, iris, Vec3(0.135, 0.073, 0.175), 0x2a88f7);
		oval(m, iris + p(-0.01, 0.034, -0.015), Vec3(0.091, 0.064, 0.151), INK);
		m.light(0.5, |m| oval(m, iris + Vec3(-0.035, 0.10, 0.053), Vec3f::dup(0.047), ENAMEL));
		// The underside of the projecting brow cuts across the eye.
		sweep(
			m,
			&[
				(p(0.025, 0.64, 0.115), 0.033, 0.045),
				(p(0.14, 0.655, 0.195), 0.074, 0.06),
				(p(0.35, 0.56, 0.40), 0.093, 0.09),
				(p(0.55, 0.345, 0.46), 0.058, 0.072),
				(p(0.65, 0.20, 0.40), 0.012, 0.024),
			],
			INK,
		);
		sweep(
			m,
			&[
				(p(0.045, 0.645, 0.176), 0.012, 0.013),
				(p(0.18, 0.67, 0.315), 0.051, 0.054),
				(p(0.35, 0.56, 0.495), 0.068, 0.078),
				(p(0.54, 0.335, 0.55), 0.017, 0.024),
			],
			ENAMEL,
		);
		// Pointed cheek tufts frame a wide upturned snarl.
		for (dx, dz) in [(0.69, 0.09), (0.8, -0.12)] {
			sweep(
				m,
				&[(p(0.33, 0.44, -0.33), 0.17, 0.16), (p(0.56, 0.40, -0.22), 0.156, 0.14), (p(dx, 0.31, dz), 0.009, 0.01)],
				ENAMEL,
			);
		}
		sweep(
			m,
			&[
				(p(0.14, 0.684, -0.18), 0.092, 0.117),
				(p(0.30, 0.603, -0.177), 0.069, 0.082),
				(p(0.49, 0.477, -0.097), 0.085, 0.088),
				(p(0.61, 0.376, -0.147), 0.056, 0.064),
				(p(0.69, 0.33, -0.19), 0.022, 0.022),
			],
			ENAMEL,
		);
		m.block(p(0.078, 0.777, -0.348), Vec3(0.123, 0.127, 0.157), ENAMEL);
		oval(m, p(0.16, 0.68, -0.185), Vec3(0.167, 0.155, 0.13), ENAMEL);
	}
	oval(m, Vec3(0., 0.725, -0.089), Vec3(0.224, 0.175, 0.152), INK);
	oval(m, Vec3(0., 0.799, -0.086), Vec3(0.181, 0.123, 0.101), 0xec2189);
	oval(m, Vec3(0., 0.714, 0.024), Vec3(0.191, 0.14, 0.099), 0x635961);
	sweep(
		m,
		&[
			(Vec3(-0.44, 0.18, 0.58), 0.035, 0.045),
			(Vec3(-0.22, 0.34, 0.62), 0.106, 0.124),
			(Vec3(0.01, 0.41, 0.535), 0.129, 0.113),
			(Vec3(0.28, 0.57, 0.43), 0.076, 0.10),
			(Vec3(0.58, 0.58, 0.555), 0.009, 0.012),
		],
		ENAMEL,
	);
}

fn bust(m: &mut Mesh) {
	oval(m, Vec3(-0.10, -0.24, 1.9), Vec3(0.75, 0.59, 0.99), FUR);
	oval(m, Vec3(0., 0.31, 1.775), Vec3(0.40, 0.33, 0.54), ENAMEL);
	for sign in [-1., 1.] {
		let p = |x: f32, y, z| Vec3(x * sign - 0.08, y, z);
		sweep(
			m,
			&[
				(p(0.22, -0.35, 2.58), 0.166, 0.18),
				(p(0.40, -0.29, 2.45), 0.277, 0.30),
				(p(0.59, -0.165, 2.23), 0.348, 0.373),
				(p(0.682, -0.054, 2.09), 0.342, 0.338),
				(p(0.72, 0.08, 1.94), 0.313, 0.324),
				(p(0.714, 0.19, 1.84), 0.289, 0.303),
				(p(0.67, 0.32, 1.77), 0.268, 0.286),
				(p(0.557, 0.43, 1.715), 0.238, 0.259),
				(p(0.39, 0.54, 1.68), 0.216, 0.24),
				(p(0.26, 0.63, 1.65), 0.186, 0.2),
			],
			FUR,
		);
		let wrist = p(0.39, 0.58, 1.68);
		oval(m, wrist, Vec3(0.247, 0.258, 0.244), 0x473e51);
		oval(m, wrist + Y * 0.05, Vec3(0.237, 0.252, 0.233), ENAMEL);
		let paw = p(0.256, 0.712, 1.64);
		oval(m, paw, Vec3(0.237, 0.235, 0.235), ENAMEL);
		for dx in [-0.122, 0., 0.122] {
			oval(m, paw + Vec3(dx, 0.12, -0.059), Vec3(0.096, 0.123, 0.144), ENAMEL);
		}
	}
}

pub(crate) fn rabbit(m: &mut Mesh, inward: f32) {
	const HEAD: Vec3f = Vec3(0.14, -0.05, 2.86);
	let base = Vec3(inward * 0.14, 0.12, 0.);
	m.contact(base, 1.05, 0.92);
	let first = m.triangles.len();
	hat(m);
	let body = m.triangles.len();
	bust(m);
	bake_shading(
		m,
		body,
		&[
			(HEAD, 0.685),
			(Vec3(-0.10, -0.18, 1.9), 0.73),
			(Vec3(0., 0.32, 1.71), 0.41),
			(Vec3(-0.75, 0.23, 1.89), 0.33),
			(Vec3(0.59, 0.23, 1.89), 0.33),
			(Vec3(-0.33, 0.73, 1.66), 0.25),
			(Vec3(0.17, 0.73, 1.66), 0.25),
			(Vec3(0., 0., 0.62), 0.86),
		],
	);
	let yaw = |v: Vec3f, angle: f32| {
		let (s, c) = angle.sin_cos();
		Vec3(c * v.x + s * v.y, c * v.y - s * v.x, v.z)
	};
	for v in m.triangles[body..].iter_mut().flatten() {
		v.pos = yaw(v.pos, 0.32);
		v.normal = yaw(v.normal, 0.32);
	}
	// Pitch the face up to meet the camera. Turn the muzzle farther
	// into the passage while leaving the arched ears in silhouette.
	tilt(m, HEAD, 51., |m| {
		ear(m, true);
		ear(m, false);
		let head = m.triangles.len();
		face(m);
		bake_shading(
			m,
			head,
			&[
				(O, 0.68),
				(Vec3(0., 0.69, -0.14), 0.195),
				(Vec3(-0.23, 0.55, 0.40), 0.182),
				(Vec3(0.23, 0.55, 0.40), 0.182),
				(Vec3(0., 0.32, -0.33), 0.4),
			],
		);
		let (s, c) = 0.345f32.sin_cos();
		let turn = |v| {
			let p = yaw(v, 0.695);
			Vec3(c * p.x + s * p.z, p.y, c * p.z - s * p.x)
		};
		for v in m.triangles[head..].iter_mut().flatten() {
			v.pos = turn(v.pos);
			v.normal = turn(v.normal);
		}
	});
	let mirror = Vec3(inward, 1., 1.);
	for v in m.triangles[first..].iter_mut().flatten() {
		v.pos = base + v.pos * mirror;
		v.normal = v.normal * mirror;
	}
}

#[test]
fn mirrored_statues_keep_their_shading_and_nonzero_faces() {
	let mut west = Mesh::default();
	let mut east = Mesh::default();
	rabbit(&mut west, 1.);
	rabbit(&mut east, -1.);
	let mirror = Vec3(-1., 1., 1.);
	assert_eq!(west.triangles.len(), east.triangles.len());
	for (left, right) in west.triangles.iter().zip(&east.triangles) {
		let [a, b, c] = left.map(|v| v.pos);
		assert!((b - a).cross(c - a).len_sqr() > 1e-12);
		for (v, w) in left.iter().zip(right) {
			assert_eq!(v.pos * mirror, w.pos);
			assert_eq!(v.normal * mirror, w.normal);
			assert_eq!(v.color, w.color);
		}
	}
}
