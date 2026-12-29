//! Wind-up tin soldier. All rigid parts face +X. The renderer turns the
//! entire toy to follow its heading, including the two boot shadows.
use super::*;
use std::sync::LazyLock;
use thcore::Robot;

const SILVER: u32 = 0xc3c6d6;
const SOCKET: u32 = 0x232242;
const CYAN: u32 = 0x079fd7;
const COBALT: u32 = 0x143485;
const GRIP: u32 = 0xee158f;

// Rotate a part in the sagittal plane, keeping its smooth normals.
fn pitch(angle: f32) -> impl Fn(Vec3f) -> Vec3f {
	let (s, c) = angle.sin_cos();
	move |p| Vec3(c * p.x - s * p.z, p.y, s * p.x + c * p.z)
}

static SHELL: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	ellipsoid(&mut m, O, Vec3(0.422, 0.425, 0.405), SILVER, 14, Finish::Alloy);
	m.lathe(O, 14, &[(-0.141, 0.4, SOCKET), (-0.117, 0.422, CYAN), (-0.074, 0.427, COBALT), (-0.054, 0.424, 0)]);
	// Recessed pink power cell and matching exhaust slots on the back.
	m.rod(X * 0.336, X * 0.425, 0.166, SOCKET, 12);
	m.rod(X * 0.425, X * 0.438, 0.135, 0x990660, 12);
	ellipsoid(&mut m, X * 0.44, Vec3(0.05, 0.113, 0.11), GRIP, 10, Finish::Paint);
	m.block(X * 0.49, Vec3(0.016, 0.105, 0.045), 0xffcfef);
	for z in [-0.015, 0.056, 0.127] {
		m.block(Vec3(-0.39, 0., z), Vec3(0.074, 0.227, 0.037), SOCKET);
	}
	for sign in [-1., 1.] {
		let p = Vec3(0., sign * 0.403, 0.077);
		m.rod(p - Y * (sign * 0.07), p + Y * (sign * 0.05), 0.153, COBALT, 10);
		ellipsoid(&mut m, p + Y * (sign * 0.054), Vec3f::dup(0.133), PORCELAIN, 8, Finish::Paint);
	}
	// The torso always leans by the same angle. Bake it once before posing.
	let tilt = pitch(0.24);
	for v in m.triangles.iter_mut().flatten() {
		v.pos = tilt(v.pos);
		v.normal = tilt(v.normal);
	}
	m
});

fn joint(radius: f32, sides: usize) -> Mesh {
	let mut m = Mesh::default();
	ellipsoid(&mut m, O, Vec3f::dup(radius), SILVER, sides, Finish::Paint);
	m
}

static KNEE: LazyLock<Mesh> = LazyLock::new(|| joint(0.135, 7));
static ELBOW: LazyLock<Mesh> = LazyLock::new(|| joint(0.116, 8));

static HEAD: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	ellipsoid(&mut m, O, Vec3(0.314, 0.324, 0.31), PORCELAIN, 14, Finish::Alloy);
	ellipsoid(&mut m, Vec3(0.196, 0., 0.035), Vec3(0.146, 0.284, 0.138), 0x11112a, 12, Finish::Paint);
	for sign in [-1., 1.] {
		let eye = Vec3(0.329, sign * 0.112, 0.049);
		let start = m.triangles.len();
		ellipsoid(&mut m, eye, Vec3(0.039, 0.049, 0.081), 0xff258e, 7, Finish::Paint);
		for v in m.triangles[start..].iter_mut().flatten() {
			v.finish = Finish::Indicator;
		}
		let ear = Y * sign;
		m.rod(ear * 0.283, ear * 0.349, 0.103, COBALT, 9);
		m.rod(ear * 0.349, ear * 0.366, 0.066, CYAN, 8);
	}
	m.block(Vec3(0.273, 0., -0.123), Vec3(0.058, 0.196, 0.065), SOCKET);

	// Spun blue cone with a rolled magenta rim and two brighter facets.
	m.lathe(O, 14, &[(0.127, 0.279, COBALT), (0.14, 0.357, GRIP), (0.182, 0.356, 0x861062), (0.195, 0.314, 0)]);
	for i in 0..14 {
		let a = radial(turn(i, 14));
		let b = radial(turn(i + 1, 14));
		let blue = match i {
			1 | 8 => 0x56e5ff,
			2 | 9 => 0x0480c6,
			_ => CYAN,
		};
		m.triangle([Z * 0.195 + a * 0.314, Z * 0.195 + b * 0.314, Z * 0.77], blue);
	}
	m
});

static BOOT: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	m.lathe(O, 9, &[(0.066, 0.113, COBALT), (0.171, 0.135, CYAN), (0.2, 0.119, SOCKET), (0.203, 0., 0)]);
	ellipsoid(&mut m, X * 0.056 + Z * 0.067, Vec3(0.212, 0.142, 0.067), SOCKET, 10, Finish::Paint);
	ellipsoid(&mut m, X * 0.061 + Z * 0.108, Vec3(0.206, 0.143, 0.089), CYAN, 10, Finish::Candy);
	m
});

static FOREARM: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	m.rod(O, X * 0.302, 0.081, SOCKET, 7);
	ellipsoid(&mut m, X * 0.127, Vec3(0.155, 0.111, 0.111), SILVER, 8, Finish::Paint);
	m.rod(X * 0.225, X * 0.313, 0.114, COBALT, 9);
	m.rod(X * 0.313, X * 0.365, 0.123, CYAN, 9);
	m
});

static JAW: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	let hinge = Vec3(0.091, 0., 0.058);
	m.rod(O, hinge, 0.055, 0xc50975, 6);
	m.rod(hinge, hinge + X * 0.158 - Z * 0.028, 0.046, GRIP, 6);
	m
});

// Mid-stance coincides with the footprint. In the first half of a step
// the planted foot cancels the body's travel. It lifts on the return.
fn foot(phase: f32, march: f32) -> (f32, f32) {
	let f = (phase + 0.25).fract();
	if f < 0.5 {
		((0.25 - f) * 2. * Robot::STEP * march, 0.)
	} else {
		let (s, c) = ((f - 0.5) * TAU).sin_cos();
		(-0.5 * Robot::STEP * c * march, 0.172 * s * s * march)
	}
}

pub(crate) fn robot(m: &mut Mesh, pose: Robot) {
	let march = pose.march;
	let (s, c) = (pose.stride * TAU).sin_cos();
	let bob = (0.062 * c * c - 0.037) * march;
	let sway = 0.034 * c * march;
	let body = Vec3(0., sway, 1.235 + bob);
	m.contact(O, 0.64, 0.51);
	m.part(&SHELL, body, 1., |p| p);
	m.rod(body + Z * 0.325, body + Z * 0.54, 0.126, COBALT, 10);
	m.rod(body + Z * 0.412, body + Z * 0.466, 0.142, CYAN, 10);
	// Keep the visor and cone in profile from the overhead camera.
	let head = body + Vec3(-0.032, sway * 0.44, 0.642 - 0.024 * march * s * s);
	let tilt = 0.11 + 0.35 * pose.heading.y;
	m.part(&HEAD, head, 1., pitch(tilt + 0.058 * march * s));

	for sign in [-1., 1.] {
		let phase = pose.stride + if sign > 0. { 0. } else { 0.5 };
		let (reach, lift) = foot(phase, march);
		let sole = Vec3(reach, sign * Robot::STANCE, lift);
		m.part(&BOOT, sole, 1., |p| p);
		m.contact(sole + X * 0.047, 0.257, 0.87 - 3.1 * lift);

		// Two equal links fold forward at the knee while the boot stays flat.
		let hip = body + Vec3(0., sign * Robot::STANCE, -0.344);
		let ankle = sole + Z * 0.165;
		let d = hip - ankle;
		let bend = (0.39f32.powi(2) - 0.25 * d.len_sqr()).max(0.).sqrt();
		let knee = (hip + ankle) * 0.5 + Y.cross(d).norm() * bend;
		m.rod(hip, knee, 0.106, METAL, 7);
		m.rod(knee, ankle, 0.098, SOCKET, 7);
		for p in [hip.lerp(knee, 0.37), knee, knee.lerp(ankle, 0.62)] {
			m.part(&KNEE, p, 1., |p| p);
		}

		// Each elbow pumps opposite its knee. The pincers open on the
		// forward stroke and snap shut as the arm swings back.
		let swing = sign * s * march;
		let shoulder = body + Vec3(0., sign * 0.462, 0.075);
		let elbow = shoulder + Vec3(0.23, sign * 0.117, -0.113 + 0.115 * swing);
		m.rod(shoulder, elbow, 0.091, METAL, 7);
		m.part(&ELBOW, elbow, 1., |p| p);
		let angle = 0.075 + 0.76 * swing + sign * 0.24 * (1. - march);
		let rotate = pitch(angle);
		m.part(&FOREARM, elbow, 1., &rotate);
		// Cant the forks out from the wrist, so both tines are visible
		// even when the toy marches directly towards the camera.
		let (roll, up) = (0.72 + 0.23 * swing).sin_cos();
		let across = Vec3(0., sign * roll, up);
		for jaw in [-1., 1.] {
			let pivot = elbow + rotate(X * 0.348 + across * (jaw * 0.063));
			let open = pitch(0.11 + 0.29 * swing);
			m.part(&JAW, pivot, 1., |p| {
				let q = open(p);
				rotate(X * q.x + across * (jaw * q.z) + Vec3(0., up, -sign * roll) * (jaw * q.y))
			});
		}
	}
}

#[test]
fn boots_alternate_without_sliding_or_leaving_the_ground_together() {
	let mut m = Mesh::default();
	for i in 0..40 {
		let stride = i as f32 / 40.;
		let pose = Robot { stride, march: 1., heading: radial(stride * TAU).xy() };
		m.clear();
		robot(&mut m, pose);
		let positions = m.triangles.iter().flatten().map(|v| v.pos);
		assert!(positions.clone().all(|p| p.len_sqr().is_finite() && p.z >= 0.));
		assert!(positions.clone().any(|p| p.z == 0.));
		let (reach, lift) = foot(stride, 1.);
		let (_, opposite) = foot(stride + 0.5, 1.);
		assert!(lift == 0. || opposite == 0.);
		if stride <= 0.25 {
			assert!((reach + stride * 2. * Robot::STEP).abs() < 0.0001);
		}
	}
}
