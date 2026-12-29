//! Break the door along the painted braces, keeping the crown on one piece.
//! Bake the short flight once, shared by the color and sun passes.
use super::*;

pub(super) const FRAMES: usize = 8;

pub(super) fn split(frame: usize) -> Geometry {
	let mut g = Geometry::default();
	let [left, top, width, _] = Sprite::Gate.rect(2, 0, 0, false);
	let atlas = Vec2f(left as f32, top as f32);
	let mut rng = urandom::seeded(44);
	let t = (frame as f32 + 0.5) / FRAMES as f32;
	for row in [0., 38., 72., 94., 128.].windows(2) {
		for x in [-1., 0., 1.] {
			let z = 4. - (row[0] + row[1]) / 64.;
			let dir = Vec3f(x * 1.65 + rng.uniform(-0.74..0.74), rng.uniform(0.9..2.9), z * 0.62 + rng.uniform(0.2..1.6));
			let center = Vec3f(x, -0.6, z - 0.03) + dir * t - Vec3f::Z * (3.4 * t * t);
			let spin = Mat3f::rotation(Vec3f(1., x + 0.6, -x).norm(), Angle::deg(rng.uniform(-174.0..174.) * t));
			let size = 1. - t * t;
			let right = spin * Vec3f::X * (size * 0.5);
			let up = spin * Vec3f::Z * (size * (row[1] - row[0]) / 64.);
			let front = spin * Vec3f::Y * (size * 0.6);
			let u = 32. * (x + 1.);
			let uv = [Vec2f(u, row[0]), Vec2f(u + 32., row[0]), Vec2f(u + 32., row[1]), Vec2f(u, row[1])];
			let corners = [up - right, up + right, right - up, -up - right];
			let face = corners.map(|p| center + front + p);
			let back = corners.map(|p| center - front + p);
			let mut quad = |pos: [Vec3f; 4], coords: [Vec2f; 4], normal: Vec3f| {
				for i in [0, 1, 2, 0, 2, 3] {
					let p = atlas + coords[i];
					g.0.push(Vertex {
						pos: pos[i],
						normal,
						color: Vec3f(left as f32, (left + width) as f32, 0.),
						surface: Vec4f(Surface::Gate as u8 as f32, (1. - t).powi(5), p.x, p.y),
					});
				}
			};
			quad(face, uv, front.norm());
			quad(back, uv, -front.norm());
			for (i, n) in [up, right, -up, -right].into_iter().enumerate() {
				let j = (i + 1) % 4;
				let edge = uv[i].lerp(uv[j], 0.5).lerp(uv[0].lerp(uv[2], 0.5), 0.05);
				quad([face[i], face[j], back[j], back[i]], [edge; 4], n.norm());
			}
		}
	}
	g
}
