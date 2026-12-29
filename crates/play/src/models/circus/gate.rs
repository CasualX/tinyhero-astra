//! The carnival bouncer braces his palms on the padded walls.
//! Local +Y faces the approaching player, with soles on z = 0.
use super::*;

const INK: u32 = 0x190e24;
const SCARLET: u32 = 0xff1428;
const CRIMSON: u32 = 0xa60620;
const APPLE: u32 = 0x73e124;
const VIOLET: u32 = 0xaf5aff;
const FACE: Vec3f = Vec3(0., -0.507, 3.75);

fn hair(m: &mut Mesh) {
	oval(m, Vec3(0., -0.18, 0.12), Vec3(0.74, 0.53, 0.78), 0x790822);
	for i in -5i32..=5 {
		let angle = i as f32 * 0.351;
		let dir = X * angle.sin() + Z * angle.cos();
		let across = dir.cross(Y);
		let p = dir * 0.68 + Z * 0.063;
		let length = if i % 2 == 0 { 0.408 } else { 0.329 };
		// Flame-shaped locks with a raised ridge on the lit face.
		sweep(
			m,
			&[
				(p - dir * 0.24 - Y * 0.12, 0.115, 0.138),
				(p - across * 0.042, 0.207, 0.25),
				(p + dir * 0.135 - across * 0.025, 0.166, 0.196),
				(p + dir * 0.26 + across * 0.048, 0.078, 0.117),
				(p + dir * length + across * 0.073 - Y * 0.063, 0.012, 0.015),
			],
			if i % 2 == 0 { SCARLET } else { 0xe50a22 },
		);
		sweep(
			m,
			&[
				(p - across * 0.095 + Y * 0.237, 0.012, 0.01),
				(p + dir * 0.12 - across * 0.063 + Y * 0.213, 0.029, 0.025),
				(p + dir * 0.278 + across * 0.056 + Y * 0.112, 0.007, 0.008),
			],
			0xff6057,
		);
	}
	// The curl falls over the white forehead.
	sweep(
		m,
		&[
			(Vec3(-0.177, 0.226, 0.82), 0.035, 0.068),
			(Vec3(-0.14, 0.41, 0.654), 0.066, 0.077),
			(Vec3(0.038, 0.526, 0.558), 0.108, 0.112),
			(Vec3(0.083, 0.58, 0.445), 0.118, 0.112),
			(Vec3(0.038, 0.61, 0.376), 0.092, 0.082),
			(Vec3(-0.032, 0.61, 0.363), 0.047, 0.061),
			(Vec3(-0.101, 0.602, 0.422), 0.012, 0.013),
		],
		0xe81133,
	);
}

fn snarl(m: &mut Mesh) {
	// A projecting red lip loops around the clenched teeth.
	sweep(
		m,
		&[
			(Vec3(-0.48, 0.375, -0.23), 0.025, 0.032),
			(Vec3(-0.345, 0.48, -0.327), 0.108, 0.09),
			(Vec3(-0.22, 0.53, -0.437), 0.161, 0.107),
			(Vec3(0., 0.545, -0.465), 0.183, 0.11),
			(Vec3(0.22, 0.53, -0.437), 0.161, 0.107),
			(Vec3(0.345, 0.48, -0.327), 0.108, 0.09),
			(Vec3(0.48, 0.375, -0.23), 0.025, 0.032),
		],
		SCARLET,
	);
	oval(m, Vec3(0., 0.627, -0.408), Vec3(0.312, 0.088, 0.112), INK);
	for i in -2i32..=2 {
		let bend = (i * i) as f32;
		let tooth = Vec3(0.092 * i as f32, 0.715 - 0.009 * bend, -0.398 - 0.008 * bend);
		m.block(tooth, Vec3(0.081, 0.044, 0.091 - 0.006 * bend), IVORY);
	}
	oval(m, Vec3(0., 0.675, -0.567), Vec3(0.108, 0.022, 0.024), 0xff7162);
}

fn head(m: &mut Mesh) {
	let first = m.triangles.len();
	hair(m);
	oval(m, Vec3(0., 0., 0.134), Vec3(0.563, 0.555, 0.67), ENAMEL);
	oval(m, Vec3(0., 0.176, -0.252), Vec3(0.503, 0.394, 0.506), IVORY);
	for sign in [-1., 1.] {
		let p = |x: f32, y, z| Vec3(x * sign, y, z);
		oval(m, p(0.351, 0.386, -0.18), Vec3(0.186, 0.141, 0.171), ENAMEL);
		sweep(
			m,
			&[
				(p(0.148, 0.553, -0.207), 0.019, 0.02),
				(p(0.283, 0.528, -0.167), 0.045, 0.041),
				(p(0.41, 0.469, -0.094), 0.046, 0.048),
				(p(0.514, 0.321, 0.027), 0.014, 0.018),
			],
			0xfb632d,
		);
		// Navy greasepaint under an angular red brow.
		let eye = p(0.238, 0.493, 0.014);
		oval(m, eye, Vec3(0.205, 0.119, 0.163), 0x11112b);
		oval(m, eye + Y * 0.053, Vec3(0.176, 0.094, 0.123), 0x1265cf);
		oval(m, eye + Y * 0.102, Vec3(0.126, 0.062, 0.066), ENAMEL);
		let pupil = eye + p(-0.031, 0.155, -0.007);
		oval(m, pupil, Vec3(0.068, 0.043, 0.065), 0x070b21);
		m.light(0.65, |m| oval(m, pupil + Vec3(-0.023, 0.041, 0.022), Vec3f::dup(0.024), ENAMEL));
		sweep(
			m,
			&[
				(p(0.041, 0.621, 0.032), 0.046, 0.046),
				(p(0.155, 0.626, 0.081), 0.084, 0.063),
				(p(0.303, 0.546, 0.151), 0.099, 0.092),
				(p(0.446, 0.389, 0.214), 0.074, 0.067),
				(p(0.529, 0.287, 0.327), 0.015, 0.017),
			],
			INK,
		);
		sweep(
			m,
			&[
				(p(0.053, 0.60, 0.097), 0.046, 0.065),
				(p(0.192, 0.583, 0.159), 0.075, 0.079),
				(p(0.339, 0.489, 0.233), 0.062, 0.068),
				(p(0.507, 0.258, 0.36), 0.012, 0.018),
			],
			0xe7361d,
		);
	}
	snarl(m);
	let nose = Vec3(0., 0.699, -0.155);
	oval(m, nose, Vec3(0.204, 0.192, 0.179), SCARLET);
	oval(m, nose + Vec3(-0.065, 0.162, 0.079), Vec3(0.053, 0.032, 0.037), 0xffefcf);
	bake_shading(
		m,
		first,
		&[
			(O, 0.54),
			(nose, 0.19),
			(Vec3(0., 0.56, -0.437), 0.18),
			(Vec3(-0.238, 0.55, 0.17), 0.138),
			(Vec3(0.238, 0.55, 0.17), 0.138),
			(Vec3(0., 0.54, 0.47), 0.137),
		],
	);
	// Draw the face out into the long, white carnival mask.
	let scale = Vec3(0.886, 1., 1.09);
	for v in m.triangles[first..].iter_mut().flatten() {
		v.pos *= scale;
		if v.normal != O {
			v.normal = (v.normal / scale).norm();
		}
	}
}

// Work from the shoulder to the big rolled cuff. Keep the elbow above
// the palm, bracing the glove against the wooden edge of the opening.
fn arm(m: &mut Mesh, sign: f32) {
	let p = |x: f32, y, z| Vec3(sign * x, y, z);
	let wrist = p(1.76, -0.178, 3.54);
	sweep(
		m,
		&[
			(p(0.45, -0.54, 2.77), 0.284, 0.371),
			(p(0.716, -0.63, 3.059), 0.355, 0.402),
			(p(0.903, -0.707, 3.49), 0.368, 0.381),
			(p(1.082, -0.711, 3.75), 0.356, 0.371),
			(p(1.216, -0.662, 3.825), 0.32, 0.338),
			(p(1.363, -0.576, 3.78), 0.315, 0.325),
			(p(1.554, -0.393, 3.619), 0.326, 0.336),
			(wrist, 0.233, 0.242),
		],
		APPLE,
	);
	let axis = (wrist - p(1.36, -0.58, 3.8)).norm();
	for (a, b, r, c) in [
		(-0.273, -0.225, 0.333, 0x263628),
		(-0.227, -0.131, 0.36, GOLD),
		(-0.134, -0.035, 0.359, IVORY),
		(-0.039, 0.014, 0.341, 0xb7a5a6),
	] {
		m.rod(wrist + axis * a, wrist + axis * b, r, c, 16);
	}
	oval(m, wrist + axis * 0.053, Vec3(0.274, 0.255, 0.272), ENAMEL);
	tilt(m, wrist, 48., |m| {
		oval(m, p(0.244, 0., 0.047), Vec3(0.334, 0.157, 0.295), ENAMEL);
		for (dx, dz, bend) in [(0.447, 0.505, 0.104), (0.651, 0.473, 0.081), (0.817, 0.32, 0.117), (0.744, -0.186, 0.038)] {
			let a = p(0.272, 0., dz * 0.34);
			let end = p(dx, 0.012, dz);
			let knuckle = a.lerp(end, 0.57) + Z * bend;
			sweep(m, &[(a, 0.125, 0.114), (knuckle, 0.104, 0.102), (end, 0.093, 0.085)], ENAMEL);
			oval(m, end, Vec3(0.095, 0.087, 0.096), ENAMEL);
		}
		for (x, z) in [(0.272, 0.164), (0.399, 0.113)] {
			m.rod(p(x, 0.144, z), p(x + 0.039, 0.127, z + 0.076), 0.019, 0x6a6275, 6);
		}
	});
}

fn tie(m: &mut Mesh) {
	let pink = 0xff35a6;
	// Ridged silk with the dots laid along its slope.
	let knot = Vec3(0., 0.199, 3.05);
	let belly = Vec3(0., 0.59, 1.71);
	let top = knot - Z * 0.15;
	let tip = Vec3(0., 0.683, 1.27);
	for s in [-1., 1.] {
		let a = top + X * (0.105 * s);
		let b = belly + X * (0.267 * s);
		let ridge = belly + Y * 0.075;
		m.quad([a, b, ridge, top + Y * 0.064], if s < 0. { 0xffb443 } else { 0xff822e });
		m.triangle([b, ridge, tip], 0xff822e);
		m.rod(a, b, 0.023, 0xb51b60, 6);
		m.rod(b, tip, 0.022, 0xd32066, 6);
	}
	oval(m, knot, Vec3(0.196, 0.205, 0.19), pink);
	oval(m, knot + Vec3(-0.066, 0.131, 0.117), Vec3(0.086, 0.058, 0.06), GOLD);
	for (t, x, r) in [(0.23, 0.035, 0.097), (0.61, -0.085, 0.11), (0.96, 0.062, 0.13)] {
		tilt(m, top.lerp(belly, t) + X * x + Y * 0.066, 26., |m| oval(m, O, Vec3(r, 0.033, r), pink));
	}
}

fn leg(m: &mut Mesh, sign: f32) {
	let p = |x: f32, y, z| Vec3(x * sign, y, z);
	// A turned-out toe over a dark sole.
	let toe = p(0.828, 0.368, 0.333);
	oval(m, p(0.723, 0.233, 0.137), Vec3(0.566, 0.625, 0.151), INK);
	oval(m, p(0.59, -0.058, 0.384), Vec3(0.43, 0.512, 0.342), CRIMSON);
	oval(m, toe, Vec3(0.52, 0.535, 0.33), SCARLET);

	// Baggy trousers gather into a narrow ankle.
	let cloth = m.triangles.len();
	sweep(
		m,
		&[
			(p(0.577, -0.14, 0.534), 0.283, 0.32),
			(p(0.57, -0.124, 0.67), 0.36, 0.421),
			(p(0.578, -0.08, 0.75), 0.347, 0.386),
			(p(0.596, -0.08, 0.842), 0.439, 0.481),
			(p(0.612, -0.066, 0.95), 0.516, 0.542),
			(p(0.632, -0.089, 1.134), 0.539, 0.554),
			(p(0.615, -0.147, 1.301), 0.52, 0.548),
			(p(0.594, -0.206, 1.434), 0.481, 0.537),
			(p(0.51, -0.319, 1.667), 0.398, 0.453),
			(p(0.436, -0.383, 1.852), 0.349, 0.378),
		],
		VIOLET,
	);
	// Deepen the gathers at the waistband and ankle, keeping a
	// broad satin highlight down the front of the knee.
	for v in m.triangles[cloth..].iter_mut().flatten() {
		let crown = (1. - ((v.pos.z - 1.11) * 1.62).powi(2)).max(0.);
		let shine = v.normal.y.max(0.).powi(3);
		v.color = tint(v.color, 0.40 + crown * (0.30 + 0.57 * shine));
	}
}

fn details(m: &mut Mesh) {
	for s in [-1., 1.] {
		tilt(m, Vec3(s * 0.69, 0.265, 1.81), 48., |m| {
			oval(m, O, Vec3(0.135, 0.079, 0.12), 0x38214b);
			oval(m, Y * 0.036, Vec3(0.103, 0.061, 0.096), 0xffda73);
			oval(m, Y * 0.088, Vec3(0.043, 0.014, 0.039), 0xae6326);
		});
		oval(m, Vec3(s * 0.828 - 0.058, 0.57, 0.621), Vec3(0.102, 0.062, 0.032), 0xff7162);
	}
	tilt(m, Vec3(0.689, 0.385, 1.273), 34., |m| {
		oval(m, O, Vec3(0.249, 0.069, 0.222), 0x65245f);
		oval(m, Y * 0.017, Vec3(0.229, 0.066, 0.205), IVORY);
		for i in 0..5 {
			let a = turn(i, 5);
			oval(m, Vec3(a.cos() * 0.13, 0.075, a.sin() * 0.116), Vec3(0.052, 0.023, 0.05), SCARLET);
		}
	});
	tilt(m, Vec3(-0.826, 0.198, 3.04), 51., |m| {
		oval(m, O, Vec3(0.283, 0.103, 0.29), 0x602135);
		oval(m, Y * 0.045, Vec3(0.253, 0.095, 0.256), 0xffdf21);
		for s in [-1., 1.] {
			oval(m, Vec3(s * 0.094, 0.137, 0.059), Vec3(0.033, 0.023, 0.051), INK);
		}
		sweep(
			m,
			&[
				(Vec3(-0.151, 0.118, -0.02), 0.015, 0.017),
				(Vec3(-0.096, 0.124, -0.095), 0.026, 0.024),
				(Vec3(0., 0.13, -0.123), 0.028, 0.026),
				(Vec3(0.096, 0.124, -0.095), 0.026, 0.024),
				(Vec3(0.151, 0.118, -0.02), 0.015, 0.017),
			],
			INK,
		);
	});
}

pub(crate) fn clown() -> Mesh {
	let mut m = Mesh::default();
	oval(&mut m, Vec3(0., -0.412, 1.662), Vec3(0.945, 0.705, 0.485), 0x592194);
	oval(&mut m, Vec3(0., -0.529, 2.425), Vec3(0.891, 0.831, 0.989), 0x48bf17);
	for s in [-1., 1.] {
		leg(&mut m, s);
		arm(&mut m, s);
		let p = |x: f32, y, z| Vec3(x * s, y, z);
		sweep(
			&mut m,
			&[
				(p(0.689, 0.21, 1.749), 0.097, 0.064),
				(p(0.737, 0.141, 2.127), 0.107, 0.082),
				(p(0.737, 0.078, 2.626), 0.112, 0.093),
				(p(0.64, -0.085, 3.295), 0.094, 0.091),
			],
			SCARLET,
		);
		sweep(
			&mut m,
			&[
				(p(0.173, 0.334, 1.647), 0.052, 0.074),
				(p(0.47, 0.321, 1.78), 0.079, 0.081),
				(p(0.732, 0.147, 1.935), 0.096, 0.096),
				(p(0.943, -0.133, 2.046), 0.042, 0.047),
			],
			0x592485,
		);
		// Golden lapels wrap up behind the jaw and meet the knot.
		let point = p(0.29, 0.347, 2.694);
		let fold = p(0.492, 0.165, 3.166);
		let edge = p(0.625, -0.215, 3.49);
		let back = p(0.444, -0.51, 3.57);
		let notch = p(0.18, 0.254, 3.065);
		m.triangle([point, fold, edge], 0xdb8424);
		m.triangle([point, notch, fold], 0xffed94);
		m.triangle([fold, notch, edge], 0xffea8c);
		m.triangle([edge, notch, back], 0xffe682);
		sweep(&mut m, &[(point, 0.016, 0.022), (fold, 0.069, 0.07), (edge, 0.065, 0.066), (back, 0.052, 0.058)], 0xffce44);
	}
	bake_shading(
		&mut m,
		0,
		&[
			(FACE, 0.736),
			(Vec3(0., -0.506, 2.426), 0.788),
			(Vec3(0., 0.25, 2.978), 0.206),
			(Vec3(0., 0.538, 1.798), 0.257),
			(Vec3(-0.63, -0.089, 1.134), 0.509),
			(Vec3(0.63, -0.089, 1.134), 0.509),
			(Vec3(-0.826, 0.198, 3.04), 0.253),
		],
	);
	// Keep the saturated costume colors visible in the wall shadow.
	for v in m.triangles.iter_mut().flatten() {
		v.glow = v.glow.max(0.16);
	}
	m.light(0.47, tie);
	m.light(0.5, details);
	tilt(&mut m, FACE, 49., head);
	m
}
