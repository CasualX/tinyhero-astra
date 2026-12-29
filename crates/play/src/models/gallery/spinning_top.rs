//! A striped tin top balanced on its point. Spin in the toy's local frame,
//! then tip the whole axis in world space so the lean never spins with it.
use super::*;
use std::sync::LazyLock;

const RED: u32 = 0xff172d;
const YELLOW: u32 = 0xffdc16;
const COBALT: u32 = 0x2839f4;

static TOP: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	// Steel point, green spindle and the stamped underside of the skirt.
	m.lathe(
		O,
		16,
		&[
			(0., 0., 0xe6ecff),
			(0.083, 0.045, 0x0e8a36),
			(0.39, 0.16, 0x0d592c),
			(0.42, 0.16, GOLD),
			(0.455, 0.201, 0x890d32),
			(0.59, 0.49, 0x402357),
			(0.64, 0.616, 0),
		],
	);
	// Rolled blue lip with a bright edge above the darker return.
	m.lathe(
		O,
		24,
		&[
			(0.619, 0.55, 0x131674),
			(0.635, 0.632, 0x0866f7),
			(0.675, 0.661, 0x29baff),
			(0.707, 0.645, 0x0080ff),
			(0.716, 0.583, 0x1030a1),
			(0.696, 0.565, 0),
		],
	);
	// The paint runs continuously over the shoulder and up the smaller
	// dome. Use separate normals at the crease between the two pressings.
	let profile = [
		(0.696, 0.581, 0.77),
		(0.778, 0.548, 0.57),
		(0.861, 0.463, 0.35),
		(0.907, 0.389, 0.18),
		(0.952, 0.383, 0.97),
		(1.042, 0.32, 0.62),
		(1.119, 0.208, 0.36),
		(1.159, 0.066, 0.12),
	];
	for i in 0..24 {
		let paint = [RED, YELLOW, RED, COBALT][(i / 2) % 4];
		for (j, pair) in profile.windows(2).enumerate() {
			let vertex = |side: usize, end: usize| {
				let (z, r, slope) = pair[end];
				let ray = radial(turn((i + side) % 24, 24));
				let slope = if j == 3 && end == 0 { 1. } else { slope };
				let normal = (ray * slope + Z * (1. - slope)).norm();
				let shade = if j + end == 3 {
					0.69
				} else if (i + side).is_multiple_of(2) {
					0.91
				} else {
					1.
				};
				Vertex { normal, finish: Finish::Candy, ..Vertex::new(ray * r + Z * z, tint(paint, shade)) }
			};
			let [a, b, c, d] = [vertex(0, 0), vertex(1, 0), vertex(1, 1), vertex(0, 1)];
			m.triangles.extend([[a, b, c], [a, c, d]]);
		}
	}
	// A brass collar and a mushroom-shaped green handle.
	m.lathe(
		O,
		12,
		&[
			(1.14, 0.102, 0x803618),
			(1.177, 0.105, GOLD),
			(1.198, 0.060, 0x0ca540),
			(1.308, 0.060, 0x086a37),
			(1.33, 0.091, 0x20dd36),
			(1.40, 0.087, 0x6fff43),
			(1.423, 0., 0),
		],
	);
	m
});

pub(crate) fn spinning_top(m: &mut Mesh, phase: f32, lean: Vec2f) {
	// The stem traces a small circle at one third of the shell speed.
	let wobble = radial(phase / 3.).xy() * 0.066;
	let axis = (lean * 0.087 + wobble).vec3(1.).norm();
	let (s, c) = phase.sin_cos();
	let x = Y.cross(axis).norm();
	let y = axis.cross(x);
	let u = x * c + y * s;
	let v = y * c - x * s;
	m.part(&TOP, O, 1., |p| u * p.x + v * p.y + axis * p.z);
	m.contact(O, 0.215, 0.97);
	m.contact(axis * 0.68, 0.91, 0.71);
}

#[test]
fn spinning_top_tips_toward_travel_without_lifting_its_point() {
	for direction in [Vec2f::X, -Vec2f::Y, -Vec2f::X, Vec2f::Y] {
		for phase in [0., 1.5, 3., 6., 10., 14., 18.] {
			let mut mesh = Mesh::default();
			spinning_top(&mut mesh, phase, direction * 5.);
			let positions = mesh.triangles.iter().flatten().map(|v| v.pos);
			assert!(positions.clone().any(|p| p == O));
			assert!(positions.clone().all(|p| p.z >= 0.));
			// The plunger cap is the furthest point from the pivot.
			let cap = positions.max_by(|a, b| a.len_sqr().total_cmp(&b.len_sqr())).unwrap();
			assert!(cap.xy().dot(direction) > 0.42);
		}
	}
}
