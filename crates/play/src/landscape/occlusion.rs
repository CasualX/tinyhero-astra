//! Bake a coarse estimate of overhead cover into static model colors. Each
//! model gets its own height field so chunk boundaries never affect shading.
use super::*;

pub(super) fn bake(vertices: &mut [Vertex]) {
	if vertices.len() < 36 {
		return;
	}
	const N: usize = 24;
	let mut lo = vertices[0].pos.xy();
	let mut hi = lo;
	for v in vertices.iter() {
		lo = lo.min(v.pos.xy());
		hi = hi.max(v.pos.xy());
	}
	let span = hi - lo;
	let pitch = (span.x.max(span.y) / (N - 3) as f32).max(0.21);
	let cell = |p: Vec3f| {
		let q = (p.xy() - lo) / pitch;
		(q.y as usize + 1) * N + q.x as usize + 1
	};
	let mut roof = [f32::NEG_INFINITY; N * N];
	for face in vertices.as_chunks::<3>().0 {
		let [a, b, c] = face.map(|v| v.pos);
		for p in [a, b, c, (a + b + c) / 3.] {
			let i = cell(p);
			roof[i] = roof[i].max(p.z);
		}
	}
	for v in vertices {
		let corner = cell(v.pos) - N - 1;
		let mut cover = 0.;
		for row in [corner, corner + N, corner + N * 2] {
			for &z in &roof[row..row + 3] {
				cover += ((z - v.pos.z - 0.085) / 0.55).clamp(0., 1.);
			}
		}
		// Keep a little more of the cool skylight in shaded creases.
		let shade = cover / 9. * (1. - v.surface.y.clamp(0., 1.));
		v.color *= Vec3f::dup(1.) - Vec3f(0.27, 0.26, 0.18) * shade;
	}
}

#[test]
fn overhead_cover_shades_the_base_but_spares_the_top_and_lights() {
	let mut mesh = models::Mesh::default();
	mesh.block(Vec3f::Z, Vec3f::dup(0.42), 0xffffff);
	mesh.light(1., |m| m.block(Vec3f::ZERO, Vec3f::dup(0.42), 0xffffff));
	let mut g = Geometry::default();
	g.place(&mesh, Vec3f::ZERO, 0., 1.);
	let white = Vec3f::dup(1.);
	let mut shaded = false;
	for v in g.0 {
		if v.pos.z > 1. || v.surface.y > 0. {
			assert_eq!(v.color, white);
		} else if v.color.x < 1. {
			assert!(v.color.z > v.color.x);
			shaded = true;
		}
	}
	assert!(shaded);
}
