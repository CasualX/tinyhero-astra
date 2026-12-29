//! Polished resin with an ivory number disc on each pole. Keep the sphere
//! stationary in its own frame and roll the print underneath the lights.
use super::*;
use cvmath::Quatf;
use std::sync::LazyLock;

static BALL: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	const SIDES: usize = 20;
	const BANDS: usize = 12;
	let ring = |i: usize| {
		let ray = radial(turn(i, SIDES));
		std::array::from_fn::<_, { BANDS + 1 }, _>(|j| {
			let (r, z) = (PI * j as f32 / BANDS as f32).sin_cos();
			let n = match j {
				0 => Z,
				BANDS => -Z,
				_ => ray * r + Z * z,
			};
			Vertex { normal: n, finish: Finish::Billiard, ..Vertex::new(n, 0x0b0b16) }
		})
	};
	let mut a = ring(0);
	for i in 1..=SIDES {
		let b = ring(i % SIDES);
		for j in 0..BANDS {
			if j != 0 {
				m.triangles.push([a[j], b[j], a[j + 1]]);
			}
			if j + 1 != BANDS {
				m.triangles.push([b[j], b[j + 1], a[j + 1]]);
			}
		}
		a = b;
	}
	m
});

pub(crate) fn eight_ball(m: &mut Mesh, radius: f32, rotation: Quatf) {
	let local = rotation.conj();
	m.triangles.extend(
		BALL.triangles.iter().map(|tri| tri.map(|v| Vertex { pos: (v.pos + Z) * radius, uv: (local * v.normal).xy(), ..v })),
	);
	m.contact(O, radius * 1.14, 0.93);
	m.contact(Vec3f(0.33, 0.42, 0.) * radius, radius * 1.55, 0.67);
}
