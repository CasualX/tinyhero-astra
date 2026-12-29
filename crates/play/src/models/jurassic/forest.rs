//! Plaza vegetation. Model the isolated palms from a shared root and
//! build the rainforest in overlapping layers, from the ground up.
use super::*;

const EMERALD: [u32; 4] = [0x12b552, 0x31c53d, 0x0ead69, 0x62ce26];
const JADE: [u32; 4] = [0x11944e, 0x3bb925, 0x0c9d69, 0x73c728];

// A folded palm frond. The cuts stop short of the spine so each blade
// stays in one piece as the tip curls down. Lighten the sunward fold.
fn frond(m: &mut Mesh, p: Vec3f, span: Vec3f, arch: f32, width: f32, green: u32) {
	let axis = Z.cross(span).norm();
	let along = span.xy().norm().vec3(0.);
	let length = span.xy().len();
	let spine = |t: f32| p + span * t + Z * (4. * arch * t * (1. - t));
	for sign in [-1., 1.] {
		let first = m.triangles.len();
		let edge = |t, w: f32| spine(t) + (axis * sign - Z * 0.54) * (width * w);
		let a = edge(0.37, 1.);
		let b = edge(0.66, 0.99);
		let c = edge(0.86, 0.63);
		let green = tint(green, if sign > 0. { 1. } else { 0.84 });
		m.triangle([p, spine(0.27), a], green);
		m.quad([spine(0.27), spine(0.51), b, a], green);
		m.triangle([spine(0.51), edge(0.54, 0.28), b], green);
		m.quad([spine(0.51), spine(0.74), c, edge(0.59, 0.67)], green);
		m.triangle([spine(0.74), edge(0.75, 0.25), c], green);
		m.quad([spine(0.74), spine(1.), edge(0.93, 0.29), edge(0.79, 0.39)], green);
		// Blend the normals along the length but keep the crease across it.
		for v in m.triangles[first..].iter_mut().flatten() {
			let delta = v.pos - p;
			v.finish = Finish::Leaf;
			v.uv = Vec2f(delta.dot(along), delta.dot(axis));
			let t = v.uv.x / length;
			let slope = (span.z + 4. * arch * (1. - 2. * t)) / length;
			v.normal = (Z + axis * (sign * 0.54) - along * slope).norm();
			let rib = 1. - v.uv.y.abs() / width;
			v.color = tint(green, 0.49 + 0.61 * rib + 0.31 * (PI * t).sin() - 0.26 * t);
		}
	}
}

fn crown(m: &mut Mesh, p: Vec3f, scale: f32, angle: f32, palette: [u32; 4]) {
	for i in 0..9 {
		let d = radial(turn(i, 9) + angle);
		let r = 1.23 + 0.086 * (i % 3) as f32;
		let fall = 0.55 + 0.26 * (i % 2) as f32;
		frond(m, p, (d * r - Z * fall) * scale, 0.50 * scale, 0.31 * scale, palette[i % 4]);
	}
	for i in 0..6 {
		let d = radial(turn(i, 6) + angle + 0.37);
		let green = tint(palette[(i + 1) % 4], 1.17);
		frond(m, p, (d * (0.86 + 0.14 * (i % 2) as f32) + Z * 0.12) * scale, 0.42 * scale, 0.237 * scale, green);
	}
	for i in 0..4 {
		let d = radial(turn(i, 4) + angle);
		leaf(m, p + Z * (0.18 * scale), d * (0.49 * scale), 0.21 * scale, 0.47 * scale, scale * 0.12, 0xa2e82b);
	}
}

// Follow the bend of the trunk so the grain runs up its length.
fn bark(faces: &mut [[Vertex; 3]], spine: impl Fn(f32) -> Vec3f) {
	for v in faces.iter_mut().flatten() {
		let p = v.pos - spine(v.pos.z);
		v.finish = Finish::Bark;
		v.uv = Vec2f(p.x - 0.53 * p.y, v.pos.z);
	}
}

// Rings meet along a slanted seam. The first swells out into the roots.
fn palm(m: &mut Mesh, base: Vec3f, bend: Vec3f, scale: f32, angle: f32) {
	m.contact(base, 0.94 * scale, 0.56);
	let first = m.triangles.len();
	let trunk = |t: f32| base + bend * (1. - (1. - t).powi(2)) + Z * ((2.54 * t - 0.06) * scale);
	let rim = |i, j, flare| {
		let t = i as f32 / 9.;
		let a = turn(j, 8);
		let radius = 0.228 - 0.106 * t + if i == 0 { 0.107 } else { 0. };
		trunk(t) + (radial(a) * (radius + flare) + Z * (0.046 * (a + i as f32 * 1.44).sin())) * scale
	};
	for i in 0..9 {
		for j in 0..8 {
			let a = rim(i, j, 0.);
			let b = rim(i, j + 1, 0.);
			let c = rim(i + 1, j + 1, 0.);
			let d = rim(i + 1, j, 0.);
			let lip = |u, v| u * 0.15 + v * 0.85;
			let u = lip(a, rim(i + 1, j, 0.06));
			let v = lip(b, rim(i + 1, j + 1, 0.06));
			let bark = [0xffab45, 0xe58939, 0xffb354, 0xeb8d3b][j % 4];
			m.quad([a, b, v, u], bark);
			m.quad([u, v, c, d], 0xb95729);
		}
	}
	bark(&mut m.triangles[first..], |z| trunk(((z - base.z) / scale + 0.06) / 2.54));
	let top = trunk(1.);
	for i in 0..3 {
		let p = top + (radial(turn(i, 3) + angle) * 0.20 - Z * 0.16) * scale;
		m.bead(p, 0.145 * scale, 0.182 * scale, 0xff7518, 5);
	}
	crown(m, top, scale, angle, EMERALD);
}

pub(super) fn single(m: &mut Mesh) {
	palm(m, O, Vec3(0.26, -0.07, 0.), 1., 0.35);
}

pub(crate) fn twins(m: &mut Mesh, seed: u32) {
	let mut rng = urandom::seeded(seed as u64);
	let root = X * 0.5;
	let side = if rng.chance(0.5) { -1. } else { 1. };
	for s in [-1., 1.] {
		let size = rng.uniform(1.19..1.37) + 0.12 * s * side;
		let foot = root + X * (0.25 * s);
		let bend = Vec3(s * rng.uniform(0.56..0.81), rng.uniform(-0.3..0.16), 0.);
		palm(m, foot, bend, size, rng.uniform(0.0..TAU));
	}
	for i in 0..11 {
		let d = radial(turn(i, 11));
		let span = d * Vec3(1.24, 0.74, 0.);
		blade(m, root + span * 0.28, span * 0.76 + Z * rng.uniform(0.09..0.43), 0.22, 0.19, JADE[i % 4]);
	}
	m.ground_shadow(0.42);
}

// Short broad leaves used for the ground ferns, vines and canopy clusters.
fn blade(m: &mut Mesh, p: Vec3f, span: Vec3f, arch: f32, width: f32, green: u32) {
	let out = (Z + span.xy().vec3(0.) * (2. * arch - span.z)).norm();
	let side = Z.cross(span).norm() * width;
	let mid = p + span * 0.42 + Z * arch;
	let along = span.xy().norm().vec3(0.);
	let across = side.norm();
	let v = |pos: Vec3f, normal, factor| Vertex {
		normal,
		finish: Finish::Leaf,
		uv: Vec2f((pos - p).dot(along), (pos - p).dot(across)),
		..Vertex::new(pos, tint(green, factor))
	};
	let base = v(p, Z, 0.49);
	let tip = v(p + span, out, 0.57);
	for sign in [-1., 1.] {
		let n = (out + side * (sign * 2.4)).norm();
		let shoulder = v(mid + side * sign - Z * (width * 0.56), n, 0.63);
		let edge = v(mid + span * 0.28 + side * (sign * 0.68) - Z * (width * 0.68), n, 0.52);
		let ridge = v(mid, out, 1.42 + sign * 0.22);
		m.triangles.extend([[base, shoulder, ridge], [ridge, shoulder, edge], [ridge, edge, tip]]);
	}
}

// A shaded core behind the leaves gives depth between the trunks.
// Keep the buried side of each whorl simple even in the deepest groves.
fn thicket(m: &mut Mesh, p: Vec3f, r: f32, angle: f32, green: u32) {
	let top = p + Z * (0.25 * r);
	let ring = |i| p + (radial(angle + turn(i, 7)) * 0.76 - Z * 0.21) * r;
	let foot = p - Z * (r * 0.91);
	for i in 0..7 {
		let a = ring(i);
		let b = ring(i + 1);
		m.triangle([a, b, top], tint(green, 0.46));
		m.triangle([a, b, foot], 0x07362f);
	}
	for i in 0..9 {
		let d = radial(turn(i, 9) + angle);
		let drop = if i % 2 == 0 { 0.83 } else { 0.46 };
		let span = (d * (0.86 + 0.05 * (i % 4) as f32) - Z * drop) * r;
		blade(m, top, span, r * 0.27, r * 0.32, tint(green, 0.73 + 0.11 * (i % 4) as f32));
	}
	let count = if angle.sin() > 0. { 6 } else { 5 };
	for i in 0..count {
		let d = radial(turn(i, count) - angle);
		let span = (d * (0.56 + 0.11 * (i % 3) as f32) - Z * 0.12) * r;
		blade(m, top, span, 0.32 * r, 0.254 * r, tint(green, 1.12));
	}
}

// Fluted buttress roots taper into the trunk. Offset successive rings
// to bow the silhouette without tilting the roots off their footprint.
fn hardwood(m: &mut Mesh, root: Vec3f, top: Vec3f, angle: f32) {
	m.contact(root, 1.1, 0.66);
	let first = m.triangles.len();
	let ring = |i| {
		let d = radial(turn(i, 10) + angle);
		let ridge = i % 2 == 0;
		[
			root + d * if ridge { 0.61 } else { 0.27 } - Z * 0.06,
			root + d * if ridge { 0.34 } else { 0.19 } + Z * 0.48,
			root.lerp(top, 0.44) + d * 0.18 + X * 0.077,
			root.lerp(top, 0.8) + d * 0.16 - X * 0.08,
			top + d * 0.23,
		]
	};
	for i in 0..10 {
		let a = ring(i);
		let b = ring((i + 1) % 10);
		let bark = [0x873a1d, 0x9d542c, 0x61242a, 0xb35c2e, 0x713420][i % 5];
		for j in 0..4 {
			let col = tint(bark, [0.74, 1., 0.88, 0.62][j]);
			m.quad([a[j], b[j], b[j + 1], a[j + 1]], col);
		}
	}
	bark(&mut m.triangles[first..], |z| root.lerp(top, (z - root.z) / (top.z - root.z)));
}

// A hanging stem with alternating heart-shaped leaves.
fn vine(m: &mut Mesh, branch: Vec3f, len: f32, angle: f32) {
	let hook = branch + Vec3(0.31, 0.31, -0.09);
	let point = |t: f32| hook + Vec3(0.09 * (angle + t * 5.).sin(), 0.12 * (PI * t).sin(), -len * t);
	let w = X * 0.018;
	m.quad([branch - w, branch + w, point(0.) + w, point(0.) - w], 0x627729);
	for i in 0..8 {
		let p = point(i as f32 * 0.125);
		let q = point((i + 1) as f32 * 0.125);
		m.quad([p - w, p + w, q + w, q - w], 0x627729);
		let sign = if i % 2 == 0 { 1. } else { -1. };
		let tip = p + Vec3(0.18 * sign, 0.08, -0.31);
		let ridge = p + Vec3(0.108 * sign, 0.14, -0.11);
		m.quad([p, p + X * (0.21 * sign) - Z * 0.045, tip, ridge], 0x86c931);
		m.triangle([p, ridge, p - Z * 0.17], 0x249850);
		m.triangle([p - Z * 0.17, ridge, tip], 0x4ab926);
	}
}

fn understory(m: &mut Mesh, root: Vec3f, angle: f32, size: f32, flower: bool) {
	for i in 0..8 {
		let d = radial(turn(i, 8) + angle);
		let n = (i % 3) as f32;
		let span = d * (0.71 - 0.115 * n) + Z * (0.16 + 0.43 * n);
		blade(m, root, span * size, 0.27 * size, 0.2 * size, tint(JADE[i % 4], 1.32));
	}
	if flower {
		let stem = root + Z * 0.67;
		let end = stem + Z * (0.093 * 4.);
		m.quad([root, root + X * 0.04, end + X * 0.04, end], 0x489c33);
		for i in 0..5 {
			let p = stem + Z * (0.093 * i as f32);
			let d = radial(turn(i, 2) + angle * 0.17);
			blade(m, p, d * 0.27 + Z * 0.29, 0.064, 0.168, [0xff3823, 0xff8518, 0xffd728][i / 2]);
		}
	}
}

/// One cell of rainforest. Exposed sides get their own ground cover.
/// A recessed canopy behind the front rank lets the trunks stand out.
pub(crate) fn grove(m: &mut Mesh, seed: u32, open: [bool; 4], tree: bool) {
	let mut rng = urandom::seeded(seed as u64);
	let angle = rng.uniform(0.0..TAU);
	let front = open[2];
	let offset = radial(angle) * 0.18;
	let green = *rng.choose(&JADE).unwrap();
	if front {
		let root = offset + Y * rng.uniform(0.06..0.21);
		let tip = root + Z * rng.uniform(3.12..4.11) + radial(-angle) * 0.22;
		let shade = offset - Y * 0.53 + Z * rng.uniform(1.13..1.56);
		m.lathe(shade.xy().vec3(0.), 5, &[(-0.06, 0.18, 0x452331), (shade.z, 0.11, 0)]);
		thicket(m, shade, 1.08, angle, tint(green, 0.54));
		let top = if tree { tip } else { tip - Y * 0.29 - Z * 0.33 };
		if tree {
			hardwood(m, root, top, angle);
			crown(m, top, rng.uniform(0.86..1.04), angle, JADE);
		} else {
			hardwood(m, root - Y * 0.18, top, angle);
			thicket(m, top, 1.04, angle, green);
		}
		if rng.chance(0.49) {
			vine(m, top, rng.uniform(1.19..2.22), angle);
		}
	} else {
		let p = offset + Z * rng.uniform(2.44..3.31);
		// In the interior, wider crowns span two cells. The dark
		// stems are mostly seen through gaps between the outer trees.
		let r = if open.contains(&true) { rng.uniform(0.98..1.19) } else { rng.uniform(1.29..1.47) };
		thicket(m, p, r, angle, green);
		m.lathe(offset, 5, &[(-0.06, 0.235, 0x562530), (p.z, 0.12, 0)]);
		if open.contains(&true) {
			thicket(m, offset + Z * 1.07, 0.97, -angle, tint(green, 0.72));
		}
	}
	for (dir, exposed) in [-Y, X, Y, -X].into_iter().zip(open) {
		if !exposed {
			continue;
		}
		let base = dir * rng.uniform(0.24..0.52) + Z.cross(dir) * rng.uniform(-0.31..0.31);
		understory(m, base, angle, rng.uniform(0.63..1.18), rng.chance(0.2));
	}
	m.ground_shadow(0.5);
}

/// A two-cell span supported by the trees on either side of the path.
/// Shared eaves close the gaps between crowns without planting a trunk
/// in the walkway. The origin is the center of the western cell.
pub(crate) fn canopy(m: &mut Mesh, seed: u32) {
	let mut rng = urandom::seeded(seed as u64);
	let center = X * 0.5;
	for sign in [-1., 1.] {
		let beam = center + Z * 2.92;
		let eave = center + X * (sign * 1.36) + Z * 2.56;
		let edge = Y * 0.5;
		m.quad([beam - edge, beam + edge, eave + edge, eave - edge], 0x07362f);
		let top = center + Vec3(sign * rng.uniform(0.41..0.74), rng.uniform(-0.2..0.2), rng.uniform(3.23..3.68));
		thicket(m, top, rng.uniform(1.0..1.26), rng.uniform(0.0..TAU), *rng.choose(&JADE).unwrap());
	}
}

/// Overhanging boughs, with a pair of bones tied above caveman dens.
pub(crate) fn entrance(m: &mut Mesh, seed: u32, marked: bool) {
	canopy(m, seed);
	let center = X * 0.5;
	let fork = center + Vec3(0., 0.57, 2.94);
	for sign in [-1., 1.] {
		let limb = center + Vec3(1.31 * sign, 0.03, 1.84);
		let elbow = center + Vec3(0.91 * sign, 0.44, 2.66);
		m.rod(limb, elbow, 0.16, 0x683523, 7);
		m.rod(elbow, fork, 0.12, 0x844128, 7);
		vine(m, elbow - X * 0.31, 1.03 + 0.28 * sign, sign);
		for (i, &green) in JADE[..3].iter().enumerate() {
			let t = i as f32 * 0.33;
			let base = fork.lerp(elbow, t) + Z * 0.13;
			let span = Vec3(sign * (0.82 - 0.24 * t), 0.28, -0.22 - 0.36 * t);
			blade(m, base, span, 0.27, 0.22, green);
		}
	}
	if marked {
		let knot = fork + Vec3(0., 0.51, 0.29);
		m.rod(fork, knot, 0.088, 0x683523, 6);
		m.light(0.18, |m| crossbones(m, knot));
	}
}

fn crossbones(m: &mut Mesh, knot: Vec3f) {
	// Tilt the face of the lashing toward the clearing.
	let face = Vec3(0., 0.8, 0.6);
	let up = Vec3(0., -0.6, 0.8);
	let ivory = 0xffedc1;
	for sign in [-1., 1.] {
		let middle = knot + face * (0.067 * sign);
		let end = X * 0.398 + up * (0.328 * sign);
		m.rod(middle - end, middle + end, 0.076, ivory, 7);
		for tip in [middle - end, middle + end] {
			let side = up * 0.067 - X * (sign * 0.056);
			for p in [tip - side, tip + side] {
				m.bead(p, 0.103, 0.114, ivory, 6);
			}
		}
	}
	for i in -1..=1 {
		let p = knot + X * (i as f32 * 0.096);
		m.rod(p - X * 0.045, p + X * 0.045, 0.17, 0xc6531d, 9);
	}
}
