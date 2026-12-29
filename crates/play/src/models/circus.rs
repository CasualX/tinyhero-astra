use super::*;
mod arch;
mod car;
pub(crate) mod furniture;
mod gate;
mod hat;
mod jack;
mod rabbit;
mod stairs;
pub(crate) use arch::arch;
pub(crate) use car::clown_car;
pub(crate) use gate::clown;
pub(crate) use hat::magic_hat;
pub(crate) use jack::jack_in_the_box;
pub(crate) use rabbit::rabbit;
pub(crate) use stairs::stairs;

const RED: u32 = 0xed2847;
const ENAMEL: u32 = 0xfffcf4;
const IVORY: u32 = 0xfff0ce;
const NAVY: u32 = 0x28366b;
const BLUE: u32 = 0x237de3;
const AQUA: u32 = 0x3ce2c4;

fn oval(m: &mut Mesh, p: Vec3f, r: Vec3f, color: u32) {
	ellipsoid(m, p, r, color, if r.x > 0.3 { 12 } else { 8 }, Finish::Paint);
}

// Approximate the solid angle covered by the adjacent volumes at
// each vertex. The dot product excludes parts behind the surface.
fn bake_shading(m: &mut Mesh, first: usize, volumes: &[(Vec3f, f32)]) {
	for v in m.triangles[first..].iter_mut().flatten() {
		if v.normal == O {
			continue;
		}
		let mut visibility = 1.;
		for &(center, r) in volumes {
			let delta = center - v.pos;
			let d2 = delta.len_sqr().max(0.0001);
			let cosine = (v.normal.dot(delta) / d2.sqrt()).max(0.);
			visibility *= 1. - (r * r / d2).min(1.) * cosine;
		}
		// Pick out the exposed planes of the white enamel at game scale.
		let key = v.normal.dot(Vec3(-0.18, 0.86, 0.48)).max(0.);
		if v.color == ENAMEL {
			v.glow = v.glow.max(0.24 * visibility);
		}
		v.color = tint(v.color, (0.24 + 0.76 * visibility) * (0.40 + 1.05 * key));
	}
}

#[test]
fn vertex_shading_only_counts_occluders_in_front_of_the_surface() {
	let mut m = Mesh::default();
	let sample = Vertex { normal: Y, ..Vertex::new(O, ENAMEL) };
	m.triangles.push([sample, Vertex { pos: Y * 0.6, ..sample }, Vertex { pos: Y * 3.5, ..sample }]);
	bake_shading(&mut m, 0, &[(Y * 2., 1.25)]);
	let [far, near, behind] = m.triangles[0];
	assert!(near.color < far.color && far.color < behind.color);
	assert!(near.glow < far.glow && far.glow < behind.glow);
}

// Build in local space, then rotate around X and place at the pivot.
fn tilt(m: &mut Mesh, pivot: Vec3f, degrees: f32, build: impl FnOnce(&mut Mesh)) {
	let first = m.triangles.len();
	build(m);
	let (s, c) = degrees.to_radians().sin_cos();
	let rotate = |v: Vec3f| Vec3(v.x, c * v.y - s * v.z, s * v.y + c * v.z);
	for v in m.triangles[first..].iter_mut().flatten() {
		v.pos = pivot + rotate(v.pos);
		v.normal = rotate(v.normal);
	}
}

// Keep each ring perpendicular to the path, including where a bend
// turns towards the viewer. Width stays in the XZ plane.
fn sweep(m: &mut Mesh, path: &[(Vec3f, f32, f32)], color: u32) {
	const N: usize = 12;
	let ring = |i: usize| {
		let (p, width, depth) = path[i];
		let along = path[(i + 1).min(path.len() - 1)].0 - path[i.saturating_sub(1)].0;
		let side = along.cross(Y).norm();
		let front = side.cross(along).norm();
		let mut row = [Vertex::new(p, color); N];
		for (j, v) in row.iter_mut().enumerate() {
			let (s, c) = turn(j, N).sin_cos();
			let pos = p + side * (width * c) + front * (depth * s);
			*v = Vertex::new(pos, color);
			v.normal = (side * (depth * c) + front * (width * s)).norm();
		}
		row
	};
	let cap = |m: &mut Mesh, i: usize, row: &[Vertex; N]| {
		for j in 0..N {
			m.triangle([path[i].0, row[j].pos, row[(j + 1) % N].pos], color);
		}
	};
	let mut a = ring(0);
	cap(m, 0, &a);
	for i in 1..path.len() {
		let b = ring(i);
		for j in 0..N {
			let k = (j + 1) % N;
			m.triangles.push([a[j], b[j], b[k]]);
			m.triangles.push([a[j], b[k], a[k]]);
		}
		a = b;
	}
	cap(m, path.len() - 1, &a);
}

/// One forged nail, from the crown through the corner to the point.
/// The origin is the center of the damage tile. The rounded foot of
/// the adjacent wall is centered one tile inwards, at -out.
pub(crate) fn hook(m: &mut Mesh, out: Vec3f, narrow: bool) {
	const IRON: u32 = 0x201c30;
	let first = m.triangles.len();
	// The thin stair post curves back half as far. Follow its face
	// with the head while keeping the exit over the same damage tile.
	let lift = (out + Y) * if narrow { 0.195 } else { 0. };
	let ring = |x, y, z: f32, r| {
		let offset = lift * ((z - 1.2) / 0.9).clamp(0., 1.);
		(out * x + Y * y + Z * z + offset, r, r)
	};
	sweep(
		m,
		&[
			// A hammered head with a broad face and a rolled bevel.
			ring(-0.88, -0.075, 2.47, 0.045),
			ring(-0.87, -0.060, 2.425, 0.18),
			ring(-0.86, -0.040, 2.35, 0.245),
			ring(-0.85, -0.018, 2.22, 0.26),
			ring(-0.84, 0.005, 2.16, 0.232),
			ring(-0.835, 0.013, 2.14, 0.134),
			// Drive the shank into the wood, bend inside the wall,
			// then break out through the middle of the vinyl turn.
			ring(-0.83, 0.147, 1.73, 0.119),
			ring(-0.86, 0.14, 1.49, 0.12),
			ring(-0.92, 0.08, 1.25, 0.125),
			ring(-0.9, 0.1, 1.02, 0.132),
			ring(-0.80, 0.20, 0.82, 0.135),
			ring(-0.70, 0.30, 0.65, 0.14),
			ring(-0.57, 0.36, 0.54, 0.137),
			// Draw the far end back into a long upturned point.
			ring(-0.38, 0.355, 0.425, 0.139),
			ring(-0.18, 0.34, 0.34, 0.14),
			ring(0.005, 0.29, 0.305, 0.147),
			ring(0.16, 0.22, 0.32, 0.151),
			ring(0.285, 0.13, 0.39, 0.146),
			ring(0.355, 0.035, 0.495, 0.132),
			ring(0.375, -0.068, 0.64, 0.112),
			ring(0.353, -0.16, 0.795, 0.087),
			ring(0.30, -0.255, 0.935, 0.061),
			ring(0.225, -0.335, 1.055, 0.036),
			ring(0.155, -0.426, 1.195, 0.004),
		],
		IRON,
	);
	// Polished edge and violet reflected light on the underside.
	for v in m.triangles[first..].iter_mut().flatten() {
		let light = if v.pos.z > 2.08 {
			let head = out * -0.85 - Y * 0.018 + Z * 2.26 + lift;
			v.normal = ((v.pos - head) * Vec3(1., 1., 1.62)).norm();
			Vec3(-0.24, 0.33, 0.91)
		} else if v.pos.z > 1.25 {
			Vec3(-0.24, 0.84, 0.488)
		} else {
			-out * 0.25 + Y * 0.60 + Z * 0.76
		};
		let shine = v.normal.dot(light);
		v.color = if shine > 0.94 {
			0xfffefa
		} else if shine > 0.79 {
			0xcbd6e5
		} else if shine > 0.53 {
			0x818b9b
		} else if shine > 0.20 {
			0x36344b
		} else {
			IRON
		};
	}
	m.contact(-out * 0.22 + Y * 0.31, 0.42, 0.39);
	m.contact(out * 0.21 + Y * 0.17, 0.37, 0.42);
}

fn big_top(m: &mut Mesh) {
	use thcore::Tent;
	const PINK: u32 = 0xff009f;
	const CYAN: u32 = 0x00c9ed;
	const AMBER: u32 = 0xff9206;
	const PLUM: u32 = 0x76004a;

	let hem = Tent::hem();
	// Scalloped eaves follow the seams between canvas panels.
	for i in 0..Tent::PANELS {
		let a = hem[i].vec3(0.);
		let b = hem[(i + 1) % Tent::PANELS].vec3(0.);
		let left = a.norm();
		let right = b.norm();
		let center = (left + right).norm();
		let color = if i % 2 == 0 { PINK } else { CYAN };
		let waist = Z * 1.35;
		let shoulder = Z * 1.67;
		let peak = Z * 2.74;
		let eave = |d: Vec3f| d * 1.42 + waist;
		let fold = |d: Vec3f| d * 0.78 + shoulder;
		// Darken the recessed entrance between two open flaps.
		let (wall, light) = if matches!(i, 3 | 4) { (0x07031a, 0.) } else { (color, 0.23) };
		m.light(light, |m| {
			m.quad([a, b, right * 1.22 + waist, left * 1.22 + waist], wall);
		});
		m.quad([eave(left), eave(right), fold(right), fold(left)], color);
		m.triangle([fold(left), fold(right), peak], color);
		m.triangle([eave(left), eave(right), eave(center) - Z * 0.29], tint(color, 0.92));
		m.rod(eave(left), eave(right), 0.041, if (2..=5).contains(&i) { AMBER } else { PLUM }, 5);
	}
	for sign in [-1., 1.] {
		let a = Vec3(sign * 0.64, 1.15, 0.);
		let b = Vec3(sign * 0.55, 1.17, 1.36);
		let corner = Vec3(sign * 0.046, 1.32, 1.34);
		m.light(0.28, |m| {
			m.rod(a - Z * 0.14, b, 0.058, PINK, 6);
			m.triangle([a, b, corner], PINK);
			m.rod(a, corner, 0.037, CYAN, 6);
		});
	}
	// The orange medallion faces out over the entrance.
	m.light(0.41, |m| {
		tilt(m, Vec3(0., 1.37, 1.54), 45., |m| {
			oval(m, O, Vec3(0.33, 0.09, 0.24), GOLD);
			oval(m, Y * 0.05, Vec3(0.282, 0.076, 0.193), 0xc65300);
			oval(m, Y * 0.09, Vec3(0.25, 0.064, 0.163), AMBER);
		});
	});
	m.rod(Z * 2.65, Z * 3.48, 0.053, AMBER, 7);
	m.bead(Z * 3.46, 0.096, 0.10, GOLD, 6);
	let tip = Vec3(0.96, -0.32, 3.21);
	let seam = Vec3(0.42, -0.24, 3.19);
	m.light(0.24, |m| {
		m.quad([Z * 2.91, Z * 3.42, seam + Z * 0.24, seam - Z * 0.19], 0x08b816);
		m.triangle([seam + Z * 0.24, seam - Z * 0.19, tip], 0x17ed29);
	});
}

fn balloons(m: &mut Mesh) {
	m.lathe(O, 8, &[(-0.15, 0.35, NAVY), (0.16, 0.35, GOLD), (0.28, 0.23, RED), (0.31, 0., 0)]);
	for (p, color) in [
		(Vec3(-0.14, -0.29, 2.41), RED),
		(Vec3(-0.58, 0.06, 1.94), GOLD),
		(Vec3(0.47, -0.04, 2.03), AQUA),
		(Vec3(0.04, 0.22, 1.58), BLUE),
	] {
		m.rod(Z * 0.18, p - Z * 0.43, 0.018, IVORY, 4);
		m.lathe(
			p,
			8,
			&[
				(-0.58, 0.065, color),
				(-0.49, 0.03, color),
				(-0.14, 0.37, color),
				(0.15, 0.42, color),
				(0.39, 0.32, tint(color, 1.17)),
				(0.50, 0., 0),
			],
		);
		m.light(0.72, |m| m.bead(p + Vec3(-0.23, -0.12, 0.40), 0.082, 0.064, IVORY, 5));
	}
}

fn drum(m: &mut Mesh) {
	m.lathe(
		O,
		12,
		&[
			(-0.15, 0.63, NAVY),
			(0.14, 0.63, GOLD),
			(0.19, 0.60, RED),
			(0.72, 0.60, GOLD),
			(0.76, 0.65, BLUE),
			(0.87, 0.65, GOLD),
			(0.87, 0.56, IVORY),
			(0.87, 0., 0),
		],
	);
	for i in 0..12 {
		let pin = |j| radial(turn(j, 12)) * 0.638 + Z * if j % 2 == 0 { 0.15 } else { 0.79 };
		m.rod(pin(i), pin(i + 1), 0.032, IVORY, 5);
	}
	for sign in [-1., 1.] {
		let p = Vec3(0.37, sign * 0.27, 0.95);
		m.rod(Vec3(-0.37, -sign * 0.31, 0.93), p, 0.036, 0xe68c39, 5);
		m.bead(p, 0.085, 0.089, RED, 6);
	}
}

fn ball(m: &mut Mesh) {
	let center = Z * 0.23;
	for i in 0..8 {
		let a = radial(turn(i, 8));
		let b = radial(turn(i + 1, 8));
		let color = [RED, IVORY, BLUE, GOLD][i % 4];
		let point = |dir: Vec3f, j| {
			let (s, c) = (PI * j as f32 / 6.).sin_cos();
			center + (dir * s + Z * c) * 0.32
		};
		for j in 0..6 {
			if j != 0 {
				m.triangle([point(a, j), point(b, j), point(b, j + 1)], color);
			}
			if j != 5 {
				m.triangle([point(a, j), point(b, j + 1), point(a, j + 1)], color);
			}
		}
	}
	m.bead(Z * 0.547, 0.106, 0.028, IVORY, 6);
}

pub(super) fn build(m: &mut Mesh, kind: PropKind) {
	match kind {
		PropKind::Tree => balloons(m),
		PropKind::Rock => drum(m),
		PropKind::Landmark => big_top(m),
		PropKind::Bush => ball(m),
		PropKind::Lamp => {
			m.lathe(
				O,
				8,
				&[
					(-0.12, 0.24, NAVY),
					(0.15, 0.24, GOLD),
					(0.22, 0.12, RED),
					(0.38, 0.11, IVORY),
					(0.52, 0.11, RED),
					(0.66, 0.11, IVORY),
					(0.77, 0.11, BLUE),
					(0.88, 0.23, GOLD),
					(0.91, 0., 0),
				],
			);
			m.light(1., |m| m.bead(Z * 1.11, 0.22, 0.31, LIGHT, 8));
			m.light(0.58, |m| m.star(Z * 1.25 + Y * 0.165, 0.32, GOLD));
		}
		_ => unreachable!(),
	}
}

// A handful of folded paper streamers.
pub(super) fn confetti(m: &mut Mesh) {
	for (i, c) in [GOLD, RED, IVORY, BLUE, AQUA].into_iter().enumerate() {
		let dir = radial(turn(i, 5));
		let a = dir * 0.086;
		let b = dir * 0.19 + Z * 0.077;
		let coda = dir * 0.23 + Z * 0.032;
		let w = Z.cross(dir) * 0.032;
		m.quad([a - w - Z * 0.015, a + w - Z * 0.015, b + w, b - w], c);
		m.quad([b - w, b + w, coda + w, coda - w], tint(c, 0.91));
	}
}
