use super::*;
pub(crate) mod creatures;
pub(crate) mod forest;

// Fold the leaf halves along an arched spine. Cut a wedge out of
// each side of the silhouette so the fronds read from overhead.
fn leaf(m: &mut Mesh, p: Vec3f, dir: Vec3f, lift: f32, drop: f32, width: f32, color: u32) {
	let side = Z.cross(dir).norm() * width;
	let mid = |t: f32| p + dir * t + Z * ((4. * lift) * (1. - t) + drop) * t;
	for sign in [-1., 1.] {
		let color = if sign < 0. { tint(color, 0.82) } else { color };
		let edge = |t, w: f32| mid(t) + (side * sign - Z * (width * 0.44)) * w;
		m.triangle([p, mid(0.35), edge(0.35, 1.)], color);
		m.quad([mid(0.35), mid(0.67), edge(0.74, 0.96), edge(0.35, 1.)], color);
		m.triangle([mid(0.67), mid(1.), edge(0.87, 0.55)], tint(color, 1.14));
		m.triangle([mid(0.67), edge(0.87, 0.55), edge(0.68, 0.36)], color);
	}
}

// A spray of leaves and two trailing stems at the edge of a planted shelf.
// The local positive Y axis points out over the cliff.
pub(crate) fn trailers() -> Mesh {
	let mut m = Mesh::default();
	for (i, s) in [-1., 1.].into_iter().enumerate() {
		let base = Vec3f(s * 0.14, -0.41, 0.02);
		let mut p = Vec3f(s * 0.19, 0.25, 0.04);
		leaf(&mut m, base, p - base, 0.21, -0.05, 0.155, 0x68bb31);
		for j in 0..(5 + 3 * i) {
			let next = p + Vec3f(0.046 * (j as f32 * 1.41).sin(), 0.012, -0.17);
			let d = X * 0.018;
			m.quad([p - d, p + d, next + d, next - d], 0x526321);
			let sign = if j % 2 == 0 { s } else { -s };
			let size = 1. - 0.056 * j as f32;
			let peak = p + Vec3f(0.14 * sign, 0.085, -0.08) * size;
			let end = p + Vec3f(0.25 * sign, 0.07, -0.245) * size;
			let mid = p + Vec3f(0.12 * sign, 0.112, -0.14) * size;
			m.triangle([p, peak, end], tint(0x91cd37, size));
			m.triangle([p, end, mid - X * (0.11 * sign * size)], tint(0x43a344, size));
			p = next;
		}
	}
	m
}

/// Worn stones with a broad crown. Varying the rotation also changes the
/// outline, so neighboring rocks never have to repeat the same silhouette.
pub(crate) fn boulder(m: &mut Mesh, center: Vec3f, radii: Vec3f, angle: f32, colors: [u32; 4]) {
	let first = m.triangles.len();
	let x = radial(angle);
	let y = Z.cross(x);
	let h = Z * radii.z;
	let ring = std::array::from_fn::<_, 10, _>(|i| {
		let a = turn(i, 10);
		let (s, c) = a.sin_cos();
		let wave = (3. * a + angle).sin();
		let ray = (x * (c * radii.x) + y * (s * radii.y)) * (1. + 0.08 * wave);
		[
			center + ray * 0.74 - h * 0.78,
			center + ray - h * 0.18,
			center + ray * 0.94 + h * (0.45 + 0.12 * wave),
			center + ray * (0.69 + 0.08 * c) + h * (0.86 + 0.045 * s),
		]
	});
	for i in 0..ring.len() {
		let a = ring[i];
		let b = ring[(i + 1) % ring.len()];
		m.triangle([center - h, b[0], a[0]], colors[0]);
		for j in 0..3 {
			m.quad([a[j], b[j], b[j + 1], a[j + 1]], colors[j]);
		}
		m.triangle([a[3], b[3], center + h], colors[3]);
	}
	// The ellipsoid gradient is continuous across the rings, including
	// the shared top vertex. Keep the four strata of painted rock.
	let squared = radii * radii;
	for v in m.triangles[first..].iter_mut().flatten() {
		let d = v.pos - center;
		v.normal = (x * (d.dot(x) / squared.x) + y * (d.dot(y) / squared.y) + Z * (d.z / squared.z)).norm();
	}
}

const GRANITE: [u32; 4] = [0x514257, 0x776a71, 0xa59589, 0xd3c4a8];
const SANDSTONE: [u32; 4] = [0x782d25, 0xb44426, 0xe36a32, 0xffa05d];

fn rocks(m: &mut Mesh, colors: [u32; 4]) {
	boulder(m, Vec3(0., 0., 0.24), Vec3(0.64, 0.58, 0.58), 0.48, colors);
	boulder(m, Vec3(0.46, 0.30, 0.11), Vec3(0.33, 0.29, 0.3), 2.67, colors);
	boulder(m, Vec3(-0.4, 0.40, 0.06), Vec3(0.22, 0.18, 0.17), 3.2, colors);
}

// Each band erodes at a different rate. Shear the shaft under the cap
// so the two sides of an arch can lean into one another.
fn pillar(m: &mut Mesh, base: Vec3f, height: f32, radius: f32, lean: f32) {
	let first = m.triangles.len();
	m.lathe(
		O,
		9,
		&[
			(-0.12, 1.10, 0xa63c26),
			(0.18, 0.84, 0xd9552e),
			(0.35, 0.79, 0xfe8541),
			(0.41, 0.67, 0x903128),
			(0.46, 0.73, 0xc6532f),
			(0.72, 0.54, 0xa83c26),
			(0.83, 0.69, 0xe9763c),
			(0.9, 0.72, 0x883331),
			(1., 1.03, 0xde7342),
			(1., 0., 0),
		],
	);
	for v in m.triangles[first..].iter_mut().flatten() {
		let p = v.pos;
		let r = radius * (1. + 0.11 * p.y - 0.15 * p.x * p.y);
		v.pos = base + Vec3(p.x * r + lean * p.z, p.y * r, p.z * height + 0.055 * p.x);
	}
}

fn arch(m: &mut Mesh) {
	pillar(m, Vec3(-1., 0.04, 0.), 1.8, 0.49, 0.23);
	pillar(m, Vec3(1., -0.02, 0.), 1.77, 0.44, -0.15);
	boulder(m, Z * 1.84, Vec3(1.46, 0.52, 0.35), -0.05, SANDSTONE);
	boulder(m, Vec3(-1.22, 0.25, 0.07), Vec3(0.32, 0.31, 0.38), 0.8, SANDSTONE);
	for i in 0..5 {
		leaf(m, Vec3(-0.73, 0., 2.04), radial(turn(i, 5)) * 0.5, 0.22, 0.11, 0.13, 0x77ba31);
	}
}

fn spire(m: &mut Mesh) {
	for (base, h, r) in [(Vec3(-0.22, -0.11, 0.), 1.86, 0.44), (Vec3(0.39, 0.24, 0.), 1., 0.30)] {
		pillar(m, base, h, r, 0.12);
		boulder(m, base + Vec3(0.12, 0., h), Vec3(1.32, 1., 0.68) * r, h, SANDSTONE);
	}
}

fn spikes(m: &mut Mesh) {
	boulder(m, O, Vec3(0.59, 0.53, 0.22), 0.4, GRANITE);
	for (i, tip) in [
		Vec3(-0.76, 0.11, 0.88),
		Vec3(0.14, -0.14, 1.52),
		Vec3(0.69, 0.18, 1.05),
		Vec3(-0.21, 0.51, 0.61),
		Vec3(0.24, 0.56, 0.41),
	]
	.into_iter()
	.enumerate()
	{
		let axis = tip.norm();
		let u = axis.cross(Y).norm() * (0.12 + 0.07 * tip.z);
		let v = axis.cross(u);
		let side = |j| {
			let (s, c) = (turn(j, 5) + i as f32).sin_cos();
			u * c + v * s
		};
		let (dark, light, glint) = if i % 2 == 0 { (0x382385, 0x913de3, 0xff9bf2) } else { (0x104a86, 0x00b8cb, 0xa5ffed) };
		let neck = tip - axis * (0.18 + 0.11 * tip.z);
		for j in 0..5 {
			let a = side(j);
			let b = side(j + 1);
			m.triangle([a * 0.52, b * 0.52, neck + b], dark);
			m.triangle([a * 0.52, neck + b, neck + a], if j % 2 == 0 { light } else { tint(light, 0.68) });
			m.light(0.42, |m| m.triangle([neck + a, neck + b, tip], if j % 2 == 0 { glint } else { light }));
		}
	}
}

fn fossil(m: &mut Mesh) {
	const IVORY: u32 = 0xffe6aa;
	let spine = |x: f32| Vec3(x, 0.46 * x * x - 0.08, 0.28 - 0.36 * x * x);
	// Trace the curved spine to the tail and sink the ends of the ribs
	// into the sand. The vertebrae protrude just above each pair.
	for i in 0..9 {
		let x = 0.4 - i as f32 * 0.14;
		m.rod(spine(x), spine(x - 0.14), 0.06 - i as f32 * 0.004, IVORY, 4);
		if !(1..=5).contains(&i) {
			continue;
		}
		let p = spine(x);
		m.bead(p, 0.078, 0.09, IVORY, 4);
		let size = 1. - 0.05 * (i as f32 - 3.).powi(2);
		for sign in [-1., 1.] {
			let shoulder = p + Vec3(-0.06, sign * 0.27, -0.06) * size;
			let end = p + Vec3(-0.13, sign * 0.36 * size, -0.33);
			m.rod(p, shoulder, 0.039, IVORY, 4);
			m.rod(shoulder, end, 0.038, 0xecc88d, 4);
		}
	}
	let knee = Vec3(-0.67, -0.36, 0.08);
	let ankle = Vec3(-0.37, -0.58, 0.03);
	m.rod(spine(-0.44), knee, 0.05, IVORY, 5);
	m.rod(knee, ankle, 0.043, IVORY, 5);
	m.bead(knee, 0.076, 0.077, 0xecc88d, 5);
	for toe in [-1., 0., 1.] {
		m.rod(ankle, ankle + Vec3(0.17, toe * 0.09, 0.), 0.027, IVORY, 4);
	}
	const BONE: [u32; 4] = [0x9c5e33, 0xdeb47c, 0xffdc98, IVORY];
	boulder(m, Vec3(0.5, 0., 0.17), Vec3(0.21, 0.26, 0.2), 0., BONE);
	boulder(m, Vec3(0.74, 0., 0.155), Vec3(0.24, 0.16, 0.12), 0., BONE);
	for sign in [-1., 1.] {
		m.bead(Vec3(0.54, 0.16 * sign, 0.31), 0.097, 0.064, 0x4c2633, 6);
		m.bead(Vec3(0.86, 0.07 * sign, 0.249), 0.041, 0.03, 0x663831, 5);
		for x in [0.66, 0.74, 0.82] {
			m.lathe(Vec3(x, sign * 0.135, 0.), 4, &[(0.015, 0., IVORY), (0.13, 0.04, 0)]);
		}
	}
}

fn fern(m: &mut Mesh) {
	for i in 0..8 {
		let dir = radial(turn(i, 8));
		let side = Z.cross(dir);
		let low = i % 2 == 0;
		let length = if low { 0.89 } else { 0.67 };
		let color = if low { 0x18954a } else { 0x7bc632 };
		let lift = if low { 1.32 } else { 1.75 };
		let stem = |t: f32| dir * (length * t) + Z * t * (lift - t);
		for j in 0..6 {
			let t = j as f32 / 6.;
			let a = stem(t);
			let b = stem(t + 1. / 6.);
			m.quad([a - side * 0.014, a + side * 0.014, b + side * 0.014, b - side * 0.014], 0xbacc31);
			for sign in [-1., 1.] {
				let tip = b + (side * sign + dir * 0.47 - Z * 0.28) * (0.29 - 0.14 * t);
				let fold = (a + b + tip) / 3. + Z * 0.045;
				m.triangle([a, fold, tip], color);
				m.triangle([fold, tip, b], tint(color, 1.22));
				m.triangle([a, fold, b], color);
			}
		}
	}
}

fn bloom(m: &mut Mesh) {
	for i in 0..7 {
		leaf(m, O, radial(turn(i, 7)) * 0.73, 0.19, 0.06, 0.2, if i % 2 == 0 { 0x208650 } else { 0x71b92f });
	}
	for (center, color) in
		[(Vec3(-0.21, -0.14, 0.94), 0xff2277), (Vec3(0.38, 0.1, 0.64), 0xff5934), (Vec3(-0.34, 0.3, 0.49), 0xea269f)]
	{
		m.rod(O, center, 0.042, 0x43943a, 5);
		for i in 0..6 {
			let ray = radial(turn(i, 6));
			let side = Z.cross(ray) * 0.13;
			let base = center + ray * 0.25;
			let tip = center + ray * 0.34 + Z * 0.1;
			let ridge = base + Z * 0.13;
			m.quad([ridge, center, base + side, tip], color);
			m.quad([ridge, tip, base - side, center], tint(color, 0.8));
		}
		m.light(0.32, |m| m.bead(center + Z * 0.08, 0.11, 0.11, 0xffc527, 7));
	}
}

pub(crate) fn summit(kind: &str) -> Mesh {
	let mut m = Mesh::default();
	match kind {
		"rock" => rocks(&mut m, SANDSTONE),
		"palm" => forest::single(&mut m),
		"bush" => build(&mut m, PropKind::Bush),
		"spikes" => spikes(&mut m),
		"arch" => arch(&mut m),
		"fossil" => fossil(&mut m),
		"fern" => fern(&mut m),
		"spire" => spire(&mut m),
		"bloom" => bloom(&mut m),
		_ => unreachable!("unknown model {kind}"),
	}
	m.ground_shadow(0.32);
	m
}

#[test]
fn summit_models_are_grounded() {
	for kind in ["rock", "palm", "bush", "spikes", "arch", "fossil", "fern", "spire", "bloom"] {
		let mesh = summit(kind);
		let vertices = mesh.triangles.iter().flatten();
		assert!(vertices.clone().any(|v| v.pos.z <= 0.), "{kind} floats");
		assert!(vertices.clone().any(|v| v.pos.z > 0.), "{kind} is buried");
		let radius = if matches!(kind, "palm" | "arch") { 1.7 } else { 1. };
		assert!(vertices.clone().all(|v| v.pos.xy().len() <= radius), "{kind} exceeds footprint");
		for face in &mesh.triangles {
			let [a, b, c] = face.map(|v| v.pos);
			assert!((b - a).cross(c - a).len_sqr() > 0., "{kind} has a degenerate triangle");
		}
	}
}

fn volcano(m: &mut Mesh) {
	const LAVA: u32 = 0xff5412;
	let edge = |i| {
		let a = turn(i, 15);
		let dir = radial(a);
		let jitter = (a * 4.).sin();
		let z = 2.03 + 0.17 * (a * 5.).cos() + jitter * 0.05;
		[
			dir * (1.52 + jitter * 0.16) - Z * 0.20,
			dir * (1.24 + jitter * 0.12) + Z * 0.43,
			dir * (0.86 + jitter * 0.11) + Z * (1.17 + 0.14 * jitter),
			dir * (0.66 + jitter * 0.057) + Z * z,
			dir * 0.51 + Z * (z + 0.015),
			dir * 0.46 + Z * 1.80,
		]
	};
	for i in 0..15 {
		let a = edge(i);
		let b = edge(i + 1);
		let colors = [0x4c3a53, 0x714251, 0x974953, 0xd64424, 0x7d2641];
		for j in 0..5 {
			let color = tint(colors[j], if i % 2 == 0 { 0.91 } else { 1.05 });
			m.quad([a[j], b[j], b[j + 1], a[j + 1]], color);
		}
		m.light(1., |m| {
			m.triangle([a[5], b[5], Z * 1.81], 0xffb616);
			if i % 3 == 0 {
				for j in 1..4 {
					let rim = |p: Vec3f, q: Vec3f, w: f32| p + (q - p) * w + radial(turn(i, 15)) * 0.023 + Z * 0.018;
					let left = |j| rim(a[j], b[j], 0.13);
					let right = |j| rim(a[j], b[j], if j == 1 { 0.2 } else { 0.78 });
					m.quad([left(j), right(j), right(j + 1), left(j + 1)], LAVA);
				}
			}
		});
	}
	m.light(1., |m| {
		for i in 0..7 {
			let p = radial(turn(i, 7)) * 0.31 + Z * (2.18 + (i * 3 % 7) as f32 * 0.093);
			m.bead(p, 0.054, 0.095, if i % 2 == 0 { LIGHT } else { LAVA }, 4);
		}
	});
	for i in 0..12 {
		let p = radial(turn(i, 12)) * 1.26;
		m.bead(p, 0.31, 0.26 + 0.096 * (i % 3) as f32, 0x694959, 5);
	}
}

pub(super) fn build(m: &mut Mesh, kind: PropKind) {
	match kind {
		PropKind::Tree => forest::single(m),
		PropKind::Rock => rocks(m, GRANITE),
		PropKind::Bush => {
			for i in 0..9 {
				leaf(
					m,
					O,
					radial(turn(i, 9)) * (0.63 - 0.13 * (i % 3) as f32),
					0.11,
					0.15 + 0.15 * (i % 3) as f32,
					0.15,
					[0x2d9450, 0x3fb139, 0x93d12c][i % 3],
				);
			}
			m.light(0.2, |m| m.bead(Z * 0.49, 0.11, 0.15, 0xff682f, 5));
		}
		PropKind::Lamp => {
			m.lathe(
				O,
				7,
				&[
					(-0.15, 0.22, 0x7e4935),
					(0.14, 0.22, GOLD),
					(0.22, 0.12, 0x954324),
					(0.68, 0.12, 0x462e43),
					(0.85, 0.24, GOLD),
					(0.91, 0.24, 0x512939),
					(0.91, 0., 0),
				],
			);
			m.light(0.97, |m| {
				m.lathe(O, 7, &[(0.88, 0.12, 0xff9011), (1.05, 0.19, GOLD), (1.42, 0., 0)]);
				m.bead(Z * 1.04 + Y * 0.079, 0.15, 0.22, LIGHT, 5);
			});
		}
		PropKind::Landmark => volcano(m),
		_ => unreachable!(),
	}
}
