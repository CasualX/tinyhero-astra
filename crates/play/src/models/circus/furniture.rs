//! Clowning Around furniture and playroom obstacles. Each model starts
//! at the foot of the drawing, leaving the rows above it free to walk on.
use super::*;

const PINK: u32 = 0xff27af;
const PLUM: u32 = 0x9b126e;
const LIME: u32 = 0x31e737;
const COBALT: u32 = 0x2353d5;

// Padded seats and backs, with a round-over and a thin contrasting welt.
fn cushion(m: &mut Mesh, p: Vec3f, size: Vec3f, fabric: u32, trim: u32) {
	const N: usize = 16;
	let ring = |scale: f32, height: f32| {
		std::array::from_fn::<_, N, _>(|i| {
			let (s, c) = turn(i, N).sin_cos();
			let bulge = |v: f32| v.abs().sqrt().copysign(v) * scale;
			p + Vec3(bulge(c), bulge(s), height) * size
		})
	};
	let mut a = ring(0.78, -1.);
	for (radius, z, color) in [
		(0.98, -0.62, tint(fabric, 0.65)),
		(1., 0.18, tint(fabric, 0.82)),
		(1., 0.38, trim),
		(0.89, 0.84, fabric),
		(0.62, 1., tint(fabric, 1.07)),
	] {
		let b = ring(radius, z);
		for i in 0..N {
			let j = (i + 1) % N;
			m.quad([a[i], a[j], b[j], b[i]], color);
		}
		a = b;
	}
	for i in 0..N {
		m.triangle([a[i], a[(i + 1) % N], p + Z * (size.z * 1.05)], fabric);
	}
}

pub(crate) fn sofa(m: &mut Mesh) {
	cushion(m, Z * 0.31, Vec3(1.38, 0.55, 0.24), PLUM, GOLD);
	// The camelback curls up at either end. Recline the whole back
	// towards the wall so the buttons and piping face the camera.
	tilt(m, Vec3(0., -0.29, 0.68), 17., |m| {
		let curve = [
			(-1.33, 0.81, 0.07),
			(-1.25, 0.74, 0.34),
			(-1.07, 0.63, 0.56),
			(-0.86, 0.55, 0.59),
			(-0.49, 0.49, 0.56),
			(0., 0.46, 0.54),
			(0.49, 0.49, 0.56),
			(0.86, 0.55, 0.59),
			(1.07, 0.63, 0.56),
			(1.25, 0.74, 0.34),
			(1.33, 0.81, 0.07),
		];
		sweep(m, &curve.map(|(x, z, r)| (Vec3(x, 0., z), r, 0.22)), PINK);
		sweep(m, &curve.map(|(x, z, r)| (Vec3(x, 0.16, z + r * 0.70), 0.032, 0.032)), GOLD);
		for x in [-0.71_f32, 0., 0.71] {
			let button = Vec3(x, 0.21, 0.45 + x.abs() * 0.15);
			oval(m, button, Vec3(0.105, 0.039, 0.105), PLUM);
			oval(m, button + Y * 0.035, Vec3(0.044, 0.032, 0.044), GOLD);
		}
	});
	for sign in [-1., 1.] {
		let side = X * sign;
		let arm = side * 1.19;
		cushion(m, side * 0.51 + Vec3(0., 0.13, 0.63), Vec3(0.51, 0.49, 0.19), PINK, 0xff9f74);
		oval(m, arm + Z * 0.58, Vec3(0.24, 0.57, 0.49), PLUM);
		oval(m, arm + Z * 0.91, Vec3(0.31, 0.63, 0.29), GOLD);
		oval(m, arm + Vec3(0., 0.49, 0.88), Vec3(0.27, 0.21, 0.27), PINK);
		for y in [-0.32, 0.35] {
			oval(m, arm + Vec3(0., y, 0.14), Vec3(0.13, 0.13, 0.16), PINK);
		}
		m.contact(arm, 0.64, 0.77);
	}
	m.contact(O, 0.96, 0.76);
}

pub(crate) fn chair(m: &mut Mesh) {
	let start = m.triangles.len();
	cushion(m, Z * 0.24, Vec3(0.68, 0.53, 0.26), 0x21902f, LIME);
	cushion(m, Z * 0.55, Vec3(0.53, 0.53, 0.18), PINK, 0xff86d3);
	tilt(m, Vec3(0., -0.37, 1.), 20., |m| {
		oval(m, O, Vec3(0.61, 0.18, 0.68), LIME);
		for x in [-0.23, 0.23] {
			oval(m, Vec3(x, 0.13, -0.06), Vec3(0.105, 0.067, 0.36), PLUM);
		}
		oval(m, Vec3(0., 0.15, 0.36), Vec3(0.46, 0.22, 0.25), PINK);
	});
	for sign in [-1., 1.] {
		let arm = X * (0.58 * sign);
		oval(m, arm + Z * 0.61, Vec3(0.145, 0.48, 0.33), 0x21902f);
		oval(m, arm + Z * 0.8, Vec3(0.17, 0.6, 0.17), LIME);
		oval(m, arm + Vec3(0., 0.53, 0.8), Vec3(0.12, 0.09, 0.12), PLUM);
		tilt(m, arm + Vec3(0., -0.36, 0.98), 27., |m| {
			oval(m, O, Vec3(0.18, 0.21, 0.63), LIME);
			oval(m, Z * 0.43, Vec3(0.19, 0.21, 0.21), LIME);
		});
	}
	// The armchair straddles two squares and turns toward the table.
	let rotate = |p: Vec3f| Vec3(0.8 * p.x - 0.6 * p.y, 0.6 * p.x + 0.8 * p.y, p.z);
	for v in m.triangles[start..].iter_mut().flatten() {
		v.pos = X * 0.5 + rotate(v.pos);
		v.normal = rotate(v.normal);
	}
	m.contact(X * 0.5, 0.88, 0.8);
}

pub(crate) fn table(m: &mut Mesh) {
	for s in [-1., 1.] {
		let foot = X * (s * 0.78);
		m.contact(foot, 0.36, 0.74);
		for y in [-0.21, 0.21] {
			oval(m, foot + Vec3(0., y, 0.17), Vec3(0.105, 0.1, 0.18), PINK);
		}
	}
	cushion(m, Z * 0.38, Vec3(0.98, 0.37, 0.15), 0x16e0eb, BLUE);
	// A gold bud vase between the two seats.
	m.lathe(O, 10, &[(0.53, 0.08, GOLD), (0.65, 0.15, GOLD), (0.84, 0.05, GOLD), (0.91, 0.08, PLUM), (0.91, 0., 0)]);
	for sign in [-1., 1.] {
		let flower = Vec3(0.25 * sign, 0.08 * sign, 1.06 + 0.07 * sign);
		m.rod(Z * 0.86, flower, 0.018, LIME, 5);
		oval(m, flower, Vec3f::dup(0.115), RED);
		oval(m, flower + Vec3(0., 0.065, 0.058), Vec3f::dup(0.041), GOLD);
	}
}

// Swirled paint on a turned shaft. The stripes follow the changing radius.
fn spiral(m: &mut Mesh, profile: &[(f32, f32)], colors: &[u32]) {
	const N: usize = 12;
	let ring = |(z, r): (f32, f32), i| radial(turn(i, N) - z * 2.85) * r + Z * z;
	for pair in profile.windows(2) {
		for i in 0..N {
			let edge = |j| [ring(pair[0], j), ring(pair[1], j)];
			let [a, b] = edge(i);
			let [c, d] = edge(i + 1);
			m.quad([a, c, d, b], colors[i * colors.len() / N]);
		}
	}
}

pub(crate) fn column(m: &mut Mesh) {
	m.block(Z * 0.135, Vec3(0.92, 0.92, 0.27), 0xe9b920);
	m.block(Z * 0.29, Vec3(0.83, 0.83, 0.07), LIGHT);
	let bands = [PINK, COBALT, AQUA, LIME, GOLD, RED];
	let profile: [_; 21] = std::array::from_fn(|i| (0.32 + i as f32 * 0.15, [0.23, 0.31, 0.34, 0.31][i % 4]));
	spiral(m, &profile, &bands);
	oval(m, Z * 3.73, Vec3f::dup(0.48), PINK);
	oval(m, Vec3(-0.17, 0.31, 4.02), Vec3(0.093, 0.054, 0.072), 0xffacd5);
	m.contact(O, 0.73, 0.7);
}

pub(crate) fn post(m: &mut Mesh, green: bool, bent: bool) {
	let (paint, band) = if green { (LIME, PLUM) } else { (GOLD, COBALT) };
	m.lathe(O, 12, &[(0., 0.46, paint), (0.22, 0.46, paint), (0.33, 0.34, band), (0.41, 0.32, band), (0.44, 0., 0)]);
	if bent {
		// The bent version has two elbows and a small end cap.
		sweep(
			m,
			&[
				(Vec3(0., 0., 0.38), 0.21, 0.21),
				(Vec3(-0.09, 0., 0.68), 0.20, 0.20),
				(Vec3(-0.06, 0., 0.87), 0.20, 0.20),
				(Vec3(0.11, 0., 1.15), 0.21, 0.21),
				(Vec3(0.09, 0., 1.34), 0.21, 0.21),
				(Vec3(-0.04, 0., 1.46), 0.21, 0.21),
				(Vec3(-0.42, 0., 1.53), 0.21, 0.21),
			],
			paint,
		);
		m.rod(Vec3(0.04, 0., 1.04), Vec3(0.12, 0., 1.20), 0.29, band, 12);
		m.rod(Vec3(-0.19, 0., 1.49), Vec3(-0.36, 0., 1.52), 0.29, band, 12);
		oval(m, Vec3(-0.41, 0., 1.53), Vec3(0.11, 0.20, 0.20), paint);
	} else {
		m.lathe(
			O,
			12,
			&[
				(0.39, 0.21, paint),
				(0.69, 0.19, band),
				(0.76, 0.27, band),
				(0.87, 0.23, paint),
				(1.17, 0.16, band),
				(1.24, 0.27, band),
				(1.31, 0.24, band),
				(1.32, 0., 0),
			],
		);
		oval(m, Z * 1.56, Vec3f::dup(0.31), paint);
	}
	m.contact(O, 0.67, 0.72);
}

pub(crate) fn spotted_ball(m: &mut Mesh) {
	let p = Z * 0.44;
	oval(m, p, Vec3f::dup(0.47), RED);
	for i in 0..10 {
		let z: f32 = if i % 2 == 0 { 0.43 } else { -0.29 };
		let d = Z * z + radial(turn(i, 10)) * (1. - z * z).sqrt();
		m.rod(p + d * 0.39, p + d * 0.465, 0.102, GOLD, 8);
	}
	oval(m, p + Z * 0.45, Vec3(0.11, 0.11, 0.04), GOLD);
	m.contact(O, 0.61, 0.76);
}

pub(crate) fn clown_post(m: &mut Mesh) {
	spiral(m, &[(0., 0.34), (0.25, 0.35), (0.5, 0.30), (0.75, 0.25), (1., 0.27), (1.22, 0.34)], &[RED, GOLD, RED, GOLD]);
	for i in 0..9 {
		oval(m, Z * 1.25 + radial(turn(i, 9)) * 0.42, Vec3(0.19, 0.19, 0.17), COBALT);
	}
	tilt(m, Z * 1.84, 37., |m| {
		oval(m, O, Vec3(0.49, 0.46, 0.56), IVORY);
		for s in [-1., 1.] {
			for i in 0..4 {
				let a = (i as f32 - 1.5) * 0.69;
				oval(m, Vec3(a.cos() * s * 0.50, 0., a.sin() * 0.52), Vec3(0.205, 0.24, 0.22), RED);
			}
			let eye = Vec3(0.18 * s, 0.42, 0.13);
			oval(m, eye, Vec3(0.087, 0.073, 0.12), NAVY);
			oval(m, eye + Vec3(-0.022, 0.055, 0.048), Vec3f::dup(0.028), IVORY);
		}
		let smile: [_; 7] = std::array::from_fn(|i| {
			let x = (i as f32 - 3.) * 0.1;
			(Vec3(x, 0.39 - x * x * 0.67, -0.27 + x * x * 1.95), 0.038, 0.039)
		});
		sweep(m, &smile, NAVY);
		oval(m, Y * 0.49, Vec3f::dup(0.12), RED);
		let hat = Vec3(-0.14, 0., 0.41);
		let pom = Vec3(-0.72, 0., 1.03);
		for i in 0..10 {
			let edge = |j| hat + radial(turn(j, 10)) * 0.4;
			m.triangle([edge(i), edge(i + 1), pom], if i % 2 == 0 { GOLD } else { PINK });
		}
		oval(m, hat, Vec3(0.43, 0.43, 0.085), GOLD);
		oval(m, pom, Vec3f::dup(0.15), RED);
	});
	m.contact(O, 0.64, 0.79);
}

#[test]
fn props_stand_on_their_solid_cells_and_leave_the_floor_visible() {
	use crate::themes::Tile;
	let maps = include_bytes!("../../../../../assets/mike/maps.bin");
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = thcore::Level::decode(maps, 3, area).unwrap();
		let map = &level.terrain;
		let mut mesh = Mesh::default();
		for i in 0..map.tiles.len() {
			let t = Tile::new(&level, i % map.width, i / map.width);
			let ground = match t.id {
				9 | 24 | 26 | 44 | 135 | 648 | 650 => 1,
				29 | 137 | 781..=784 => 447,
				_ => continue,
			};
			let style = t.style();
			assert_eq!(style.top, ground);
			assert_eq!(style.height, 0.);
			assert!(!map.floor.patch(t.x, t.y).walkable);
			mesh.clear();
			t.decorate(style, &mut mesh);
			assert!(!mesh.contacts.is_empty());
			assert!(mesh.triangles.iter().flatten().any(|v| v.pos.z < 0.04));
			for face in &mesh.triangles {
				let [a, b, c] = face.map(|v| v.pos);
				assert!((b - a).cross(c - a).len_sqr() > 1e-12, "invalid prop {} at {}, {}", t.id, t.x, t.y);
			}
		}
	}
}
