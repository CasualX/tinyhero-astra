//! Poseable Plaza actors. Local +X is the turtle's forward direction.
use super::*;

fn ease(t: f32) -> f32 {
	let t = t.clamp(0., 1.);
	t * t * (3. - 2. * t)
}

fn vertex(pos: Vec3f, normal: Vec3f, color: u32) -> Vertex {
	Vertex { normal, ..Vertex::new(pos, color) }
}

// Build rigid parts around their own origin before posing them. The paint
// coordinates stay attached when the part bobs or slides.
fn part(m: &mut Mesh, offset: Vec3f, build: impl FnOnce(&mut Mesh)) {
	let first = m.triangles.len();
	build(m);
	for v in m.triangles[first..].iter_mut().flatten() {
		v.pos += offset;
	}
}

// The six leaves meet in a rounded bud. During windup their upper halves
// peel apart, then the tips snap down as the pod leaves the throat.
pub(crate) fn plant(m: &mut Mesh, charge: f32, attack: f32) {
	let opening = if attack > 0. { ease(attack * 2.8) } else { ease(charge) };
	let kick = (PI * (1. - attack) * 4.).clamp(0., PI).sin();
	let lift = charge.max(ease((attack - 0.86) / 0.14));
	// Red sepals curve up around the closed bud. Keep a dark lower
	// tier underneath the green leaves as they spread apart.
	for i in 0..8 {
		let ray = radial(turn(i, 8));
		let base = Z * 0.14 + ray * 0.23;
		let middle = ray * 0.9 + Z * 0.21;
		let tip = if i % 2 == 0 { 0.54 } else { 0.72 };
		let end = ray * 1.36 + Z * tip;
		let drop = (ray * 0.12 - Z * 0.36) * opening;
		for sign in [-1., 1.] {
			let edge = Z.cross(ray) * sign;
			let a = middle + edge * 0.36 - Z * 0.13;
			let b = middle.lerp(end, 0.51) + edge * 0.23 - Z * 0.14;
			m.triangle([base, a, middle], 0x8c0926);
			let petal = |p, color, weight: f32| Vertex { pos: p + drop * weight, ..Vertex::new(p, color) };
			let red = if sign > 0. { 0xf32625 } else { 0xd60923 };
			m.triangles.push([petal(middle, 0xde0d1f, 0.), petal(a, 0xde0d1f, 0.), petal(b, 0xde0d1f, 0.51)]);
			m.triangles.push([petal(middle, red, 0.), petal(b, red, 0.51), petal(end, red, 1.)]);
		}
	}
	m.lathe(O, 12, &[(0.04, 0.36, 0x332139), (0.34, 0.59, 0x114426), (0.57, 0.36, 0x381323), (0.44, 0., 0)]);
	m.contact(O, 1.96 + opening * 0.31, 0.77);
	let core = 1. - opening;
	if core > 0.1 {
		oval(m, Z * (0.43 + 0.38 * core), Vec3(0.65, 0.65, 0.64) * core, 0x08321c, 12);
	}
	// Fold each leaf along its central vein. The position of its middle
	// ridge and its width both change as the bud opens.
	for i in 0..6 {
		let dir = radial(turn(i, 6) + PI * 0.5);
		let side = Z.cross(dir);
		let green = if i % 2 == 0 { 0x29c91c } else { 0x0bab23 };
		let spread = opening * (1. + 0.06 * kick);
		let profile = [
			// Closed radius, height, half-width, then the open pose.
			(0.24, 0.11, 0.13, 0.23, 0.11, 0.12),
			(0.67, 0.45, 0.31, 0.58, 0.57, 0.27),
			(0.81, 0.93, 0.38, 0.96, 0.87, 0.38),
			(0.59, 1.36, 0.27, 1.39, 0.72, 0.27),
			(0.02, 1.56, 0., 1.78, 0.29, 0.),
		];
		let ridge = profile.map(|(r, z, w, ro, zo, wo)| {
			let p = dir * (r + (ro - r) * spread) + Z * (z + (zo - z) * spread + 0.11 * lift * z - 0.14 * kick * z);
			(p, w + (wo - w) * opening)
		});
		for sign in [-1., 1.] {
			let points = ridge.map(|(p, w)| {
				let rim = p + (side * sign - dir * 0.37 - Z * 0.34) * w;
				[p, p.lerp(rim, 0.23) + Z * (w * 0.055), rim]
			});
			for (row, pair) in points.windows(2).enumerate() {
				let [a, _, c] = pair[0];
				let [d, _, _] = pair[1];
				let factor = [0.43, 0.81, 0.97, 1.02][row] + sign * 0.06;
				let center = tint(green, factor * 1.14);
				let edge = tint(green, factor * (0.45 + 0.26 * opening));
				let normal = (c - a).cross(d - a).norm() * sign;
				// Use the closed profile for both poses so veins bend with the leaf.
				let strip = |[a, b, c]: [Vec3f; 3], index: usize| {
					let w = profile[index].2 * sign;
					let v = |p, y, color| Vertex {
						finish: Finish::Leaf,
						uv: Vec2f(index as f32 * 0.46, y),
						..vertex(p, normal, color)
					};
					[v(a, 0., center), v(b, w * 0.23, center), v(c, w, edge)]
				};
				let [a, b, c] = strip(pair[0], row);
				let [d, e, f] = strip(pair[1], row + 1);
				m.triangles.extend([[a, b, d], [b, c, e]]);
				if row != 3 {
					m.triangles.extend([[d, b, e], [c, f, e]]);
				}
			}
		}
	}
	// Hand off to the airborne pod sprite on the exact launch tick.
	if charge > 0. {
		let bud = Z * (0.21 + 0.62 * charge);
		part(m, bud, |m| m.lathe(O, 9, &[(-0.2, 0.12, 0xd35809), (0., 0.29, 0xffac07), (0.14, 0.19, 0xffec52), (0.26, 0., 0)]));
	}
}

fn oval(m: &mut Mesh, center: Vec3f, radius: Vec3f, color: u32, n: usize) {
	ellipsoid(m, center, radius, color, n, Finish::Skin);
}

// A dark amber dome fills the channels between the raised golden plates.
fn shell(m: &mut Mesh) {
	m.lathe(
		O,
		16,
		&[
			(-0.33, 0., 0xa4421c),
			(-0.25, 0.73, 0xa4421c),
			(-0.02, 0.88, 0xb45613),
			(0.28, 0.64, 0xb45613),
			(0.52, 0.35, 0xb45613),
			(0.59, 0., 0),
		],
	);
	let half = Vec3(0.96, 0.89, 1.);
	let p = |angle, r: f32| radial(angle) * half * r + Z * (0.62 * (1. - r * r));
	let rim = |a, r, h| radial(a) * half * r + Z * h;
	for i in 0..24 {
		let a = turn(i, 24);
		let b = turn(i + 1, 24);
		for (lo, hi, r, s, color) in
			[(-0.28, -0.13, 0.78, 0.97, 0xa74415), (-0.13, -0.07, 0.97, 1.04, 0xff9621), (-0.07, 0., 1.04, 1., 0xffde33)]
		{
			m.quad([rim(a, r, lo), rim(b, r, lo), rim(b, s, hi), rim(a, s, hi)], color);
		}
	}
	for (layer, (inside, outside, count)) in [(0., 0.42, 6), (0.42, 0.74, 9), (0.74, 1., 12)].into_iter().enumerate() {
		for i in 0..count {
			let a = turn(i, count) + layer as f32 * 0.22;
			let b = a + TAU / count as f32;
			let mid = (a + b) * 0.5;
			let top = p(mid, (inside + outside) * 0.5) + Z * 0.076;
			let boundary = [p(a, inside), p(a, outside), p(mid, outside), p(b, outside), p(b, inside), p(mid, inside)];
			for j in 0..if layer == 0 { 4 } else { 6 } {
				let u = boundary[j];
				let v = boundary[(j + 1) % 6];
				let edge = |x: Vec3f| x.lerp(top, 0.10) + Z * 0.041;
				m.quad([u, v, edge(v), edge(u)], 0xd77909);
				let gold = if i % 3 == 0 { 0xffcd14 } else { 0xffdf21 };
				let plate =
					|pos: Vec3f, color| Vertex { finish: Finish::Shell, uv: (pos - top).xy(), ..Vertex::new(pos, color) };
				let seam = tint(gold, 0.83);
				m.triangles.push([plate(edge(u), seam), plate(edge(v), seam), plate(top, 0xffef54)]);
			}
		}
	}
	for x in [-0.56f32, -0.17, 0.22] {
		let base = Vec3(x, 0., 0.67 - 0.7 * x * x);
		m.lathe(base, 7, &[(-0.04, 0.13, 0x9a1717), (0.045, 0.13, 0xfa2316), (0.30, 0., 0)]);
	}
}

pub(crate) fn turtle(m: &mut Mesh, distance: f32) {
	let phase = distance * TAU / 1.42;
	let bob = 0.042 * (phase * 2.).cos();
	let body = Z * (0.50 + bob);
	m.contact(O, 1.68, 0.75);
	let tail = body - X * 0.65 - Z * 0.13;
	m.rod(tail, tail - X * 0.47 + Y * (phase.sin() * 0.13) + Z * 0.07, 0.092, 0x24ad39, 6);
	for side in [-1., 1.] {
		for end in [-1., 1.] {
			let beat = side * end;
			let sweep = phase.sin() * beat;
			let lift = (phase.cos() * beat).max(0.);
			let foot = Vec3(end * 0.55 + sweep * 0.205, side * (0.81 + 0.07 * lift), 0.15 + 0.14 * lift);
			m.rod(body + Vec3(end * 0.37, side * 0.52, -0.18), foot, 0.15, 0x9e1125, 6);
			m.contact(foot, 0.56 + 0.09 * lift, 0.62 - 0.4 * lift);
			part(m, foot, |m| {
				oval(m, O, Vec3(0.247, 0.36, 0.15), 0xee2323, 8);
				for dx in [-0.10, 0., 0.10] {
					m.bead(Vec3(dx, side * 0.2, 0.112), 0.032, 0.031, 0x721429, 4);
				}
			});
		}
	}
	part(m, body + Y * (0.038 * phase.sin()), shell);
	let head = body + Vec3(1.05 + 0.045 * phase.sin(), 0.054 * phase.sin(), 0.15 + 0.035 * (phase * 2.).sin());
	m.contact(head, 0.92, 0.47);
	part(m, head, turtle_head);
}

fn turtle_head(m: &mut Mesh) {
	oval(m, O, Vec3(0.53, 0.45, 0.47), 0x1aba32, 12);
	oval(m, X * 0.32 - Z * 0.12, Vec3(0.32, 0.36, 0.22), 0x38c837, 10);
	for s in [-1., 1.] {
		let eye = Vec3(0.22, 0.36 * s, 0.17);
		oval(m, eye, Vec3(0.114, 0.093, 0.14), 0xfffada, 8);
		let pupil = eye + Vec3(0.052, 0.052 * s, 0.04);
		m.bead(pupil, 0.078, 0.091, 0x14112f, 7);
		m.bead(pupil + Vec3(0.029, 0.034 * s, 0.055), 0.026, 0.031, 0xffffff, 5);
		m.bead(Vec3(0.52, 0.104 * s, 0.038), 0.034, 0.032, 0x133626, 5);
	}
	m.lathe(Vec3(0.20, 0., 0.40), 7, &[(0., 0.092, 0xd21123), (0.21, 0., 0)]);
	let cap = Vec3(-0.21, 0., 0.39);
	m.lathe(
		cap,
		12,
		&[
			(-0.03, 0.23, 0x68759a),
			(0.06, 0.30, 0xf5f3ed),
			(0.12, 0.29, 0xa4adbd),
			(0.12, 0.20, 0xd5dfe6),
			(0.22, 0.16, 0xffffff),
			(0.25, 0., 0),
		],
	);
}

#[test]
fn animated_meshes_have_valid_faces_throughout_their_cycles() {
	let mut m = Mesh::default();
	for frame in 0..=48 {
		let t = frame as f32 / 48.;
		m.clear();
		turtle(&mut m, t * 1.42);
		plant(&mut m, t, 0.);
		plant(&mut m, 0., t);
		for face in &m.triangles {
			let [a, b, c] = face.map(|v| v.pos);
			assert!((b - a).cross(c - a).len_sqr() > 0., "degenerate triangle at frame {frame}");
			for v in face {
				assert!(v.uv.len_sqr().is_finite() && v.finish == face[0].finish);
				assert!(v.pos.len_sqr().is_finite() && v.pos.z >= 0.);
				assert!(v.normal == O || (v.normal.len_sqr() - 1.).abs() < 0.001);
			}
		}
	}
}

#[test]
fn leaf_and_shell_patterns_follow_their_poses() {
	let mut m = Mesh::default();
	let coords =
		|mesh: &Mesh, finish| mesh.triangles.iter().flatten().filter(|v| v.finish == finish).map(|v| v.uv).collect::<Vec<_>>();
	plant(&mut m, 0., 0.);
	let closed = coords(&m, Finish::Leaf);
	m.clear();
	plant(&mut m, 0., 0.6);
	assert!(!closed.is_empty());
	assert_eq!(closed, coords(&m, Finish::Leaf));
	m.clear();
	turtle(&mut m, 0.);
	let rest = coords(&m, Finish::Shell);
	m.clear();
	turtle(&mut m, 0.37);
	assert!(!rest.is_empty());
	assert_eq!(rest, coords(&m, Finish::Shell));
}
