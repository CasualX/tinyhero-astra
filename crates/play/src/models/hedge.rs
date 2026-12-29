//! One clipped hedge module. Four sockets in N, E, S, W order produce a
//! standalone shrub, end, elbow, straight run, T or four-way junction.
use super::*;

const DIRECTIONS: [Vec3f; 4] = [Vec3f(0., -1., 0.), X, Y, Vec3f(-1., 0., 0.)];
const DARK: u32 = 0x063522;
const GREENS: [u32; 5] = [0x27c731, 0x19b73e, 0x52d32b, 0x109c3e, 0x35cc25];

#[derive(Clone, Copy)]
pub(crate) enum Hedge {
	Green,
	Flowering,
}

impl Hedge {
	pub fn build(self, m: &mut Mesh, joined: [bool; 4], seed: u32) {
		let mut rng = urandom::seeded(seed as u64);
		if !joined.iter().all(|&edge| edge) {
			m.contact(O, 1.02, 0.48);
		}
		let (height, rows) = match self {
			Self::Green => (2.18, 5),
			Self::Flowering => (1.13, 3),
		};
		// Open ends extend to the seam. Round the corners where two
		// exposed faces meet. The joined edge has no interior wall.
		let corner = |i: usize, end: bool, inset: f32| {
			let j = if end { (i + 1) % 4 } else { (i + 3) % 4 };
			let half = 0.41 - inset;
			let (across, along) = match (joined[i], joined[j]) {
				(true, _) => (0.5, half),
				(false, true) => (half, 0.5),
				(false, false) => (half, 0.25 - inset * 0.45),
			};
			DIRECTIONS[i] * across + DIRECTIONS[j] * along
		};
		let crown = Z * (height - 0.045);
		for (i, normal) in DIRECTIONS.into_iter().enumerate() {
			let j = (i + 1) % 4;
			let a = corner(i, false, 0.);
			let b = corner(i, true, 0.);
			let top = |k, end| corner(k, end, 0.105) + Z * (height - 0.13);
			let u = top(i, false);
			let v = top(i, true);
			m.triangle([crown, u, v], 0x156632);

			let edge = |m: &mut Mesh, a: Vec3f, b: Vec3f, u: Vec3f, v: Vec3f| {
				let shoulder = Z * (height - 0.37);
				m.quad([a, b, b + shoulder, a + shoulder], DARK);
				m.quad([a + shoulder, b + shoulder, v, u], 0x10582a);
			};
			// The same diagonal fillet closes the inside and outside
			// corners. Joined ends always present an identical profile.
			if joined[i] == joined[j] {
				let w = top(j, false);
				edge(m, b, corner(j, false, 0.), v, w);
				m.triangle([crown, v, w], 0x156632);
			}
			if joined[i] {
				continue;
			}
			edge(m, a, b, u, v);
			// Stagger the broad leaves like scales, with short dark
			// ones at the foot and longer blades spilling over the lip.
			let side = Z.cross(normal);
			for row in 0..rows {
				let f = row as f32 / (rows - 1) as f32;
				let h = 0.57 + (height - 0.57) * f;
				let count = if row % 2 == 0 { 3 } else { 4 };
				for k in 0..count {
					let lane = (k as f32 - 0.5 * (count - 1) as f32) * 0.324;
					let shift = lane + rng.uniform(-0.058..0.058);
					let end = if shift < 0. { (i + 3) % 4 } else { j };
					let turn = if joined[end] { 0. } else { shift * 1.35 };
					let out = (normal + side * turn).norm();
					let root =
						normal * (0.36 + f * 0.05 - 0.17 * turn.abs()) + side * shift + Z * (h + rng.uniform(-0.048..0.048));
					let axis = out * 0.13 + side * rng.uniform(-0.22..0.22) - Z * (rng.uniform(0.45..0.6) + 0.15 * f);
					let green = *rng.choose(&GREENS).unwrap();
					blade(m, root, axis, out, rng.uniform(0.178..0.246), tint(green, 0.51 + 0.62 * f));
				}
			}
		}

		// Two offset sprays overlap the side leaves and bridge the seams.
		let start = rng.uniform(0.0..TAU);
		let crest = rng.uniform(-0.04..0.07);
		for i in 0..8 {
			let dir = radial(turn(i, 8) + start + rng.uniform(-0.18..0.18));
			let out = (Z + dir * 0.53).norm();
			let root = Z * (height + crest + rng.uniform(0.015..0.11)) + dir * 0.035;
			let axis = dir * rng.uniform(0.52..0.67) - Z * rng.uniform(0.13..0.31);
			blade(m, root, axis, out, 0.206, *rng.choose(&GREENS).unwrap());
		}
		let bud = Z * (height + crest + 0.145) + radial(start) * 0.12;
		for i in 0..4 {
			let dir = radial(turn(i, 4) - start);
			blade(m, bud, dir * 0.41 - Z * 0.105, Z, 0.154, *rng.choose(&GREENS).unwrap());
		}
		if matches!(self, Self::Flowering) && rng.chance(0.47) {
			blossom(m, bud + Z * 0.09, start);
		}
	}
}

// Taper the blade to a point and fold both halves over a lighter midrib.
// Darker tips keep overlapping leaves legible even in full sun.
fn blade(m: &mut Mesh, root: Vec3f, axis: Vec3f, out: Vec3f, width: f32, color: u32) {
	let side = axis.cross(out).norm() * width;
	let apex = root + axis;
	let shoulder = root + axis * 0.36 + out * 0.073;
	let waist = root + axis * 0.69 + out * 0.072;
	let ridge = root + axis * 0.39 + out * 0.175;
	let vein = root + axis * 0.74 + out * 0.134;
	let along = axis.norm();
	let across = side.norm();
	let mid = |p: Vec3f, shade| Vertex {
		normal: out,
		uv: Vec2f((p - root).dot(along), (p - root).dot(across)),
		finish: Finish::Leaf,
		..Vertex::new(p, tint(color, shade))
	};
	let stem = mid(root, 0.45);
	let tip = mid(apex, 0.32);
	for sign in [-1., 1.] {
		let n = (out + side * sign * 2.7).norm();
		let rim = |p, shade| Vertex { normal: n, ..mid(p, shade) };
		let a = rim(shoulder + side * sign, 0.49);
		let b = rim(waist + side * (sign * 0.69), 0.38);
		let fold = if sign > 0. { 0.88 } else { 1.24 };
		let c = mid(ridge, fold * 1.31);
		let d = mid(vein, fold * 1.13);
		m.triangles.extend([[stem, a, c], [a, b, c], [c, b, d], [b, tip, d]]);
	}
}

fn blossom(m: &mut Mesh, p: Vec3f, phase: f32) {
	for i in 0..6 {
		let r = radial(turn(i, 6) + phase);
		blade(m, p, r * 0.29 + Z * 0.03, Z, 0.133, if i % 2 == 0 { 0xff3658 } else { 0xe62648 });
	}
	m.bead(p + Z * 0.14, 0.095, 0.085, 0xffcb38, 6);
}

#[test]
fn modules_have_matching_seams_in_every_orientation() {
	for kind in [Hedge::Green, Hedge::Flowering] {
		// Compare the core profile at every open end, independent of
		// seed, compass direction or the module on the other side.
		let mut profile = None;
		for mask in 0..16 {
			let links = std::array::from_fn(|i| mask & (1 << i) != 0);
			let mut m = Mesh::default();
			kind.build(&mut m, links, mask);
			for face in &m.triangles {
				let [a, b, c] = face.map(|v| v.pos);
				assert!((b - a).cross(c - a).len_sqr() > 0.);
			}
			for (i, n) in DIRECTIONS.into_iter().enumerate() {
				let tangent = Z.cross(n);
				let mut end: Vec<_> = m
					.triangles
					.iter()
					.flatten()
					.filter(|v| v.normal == Vec3f::ZERO && v.pos.dot(n) == 0.5)
					.map(|v| (v.pos.z, v.pos.dot(tangent)))
					.collect();
				end.sort_by(|a, b| a.partial_cmp(b).unwrap());
				end.dedup();
				if links[i] {
					assert_eq!(end.len(), 6);
					assert_eq!(&end, profile.get_or_insert_with(|| end.clone()));
				} else {
					assert!(end.is_empty());
				}
			}
		}
	}
}
