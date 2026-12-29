//! Wind the solid clown into a tight spiral like the seven painted poses.
//! Only the moving gate needs a streamed mesh, shared with the sun pass.
use super::*;
use std::sync::LazyLock;

pub(super) const TICKS: usize = 23;

static MODEL: LazyLock<Geometry> = LazyLock::new(|| {
	let mut g = Geometry::default();
	g.place(&models::circus::clown(), Vec3f::ZERO, 0., 1.);
	g
});

fn twist(v: Vertex, progress: f32) -> Vertex {
	let center = Vec3f(0., -0.46, 2.24);
	let offset = v.pos - center;
	// Pull the torso in first. Hands and shoes lag behind, drawing out
	// long arcs before they follow the body into the same point.
	let axis = Vec3f(0., 0.6, 0.8);
	let radius = offset.cross(axis).len();
	let angle = progress * progress * (16. - 4.7 * radius);
	let spin = Mat3f::rotation(axis, Angle::new(angle));
	let size = (1. - progress).powf(1.48) * (1. + 0.38 * progress * radius);
	let pos = center + Vec3f::Z * (0.32 * progress) + spin * offset * size;
	Vertex { pos, normal: spin * v.normal, ..v }
}

pub(super) fn vertices(anchor: Vec3f, tick: usize) -> Option<Vec<Vertex>> {
	if tick >= TICKS {
		return None;
	}
	let progress = tick as f32 / TICKS as f32;
	let vertices: Vec<_> = MODEL
		.0
		.iter()
		.map(|&v| {
			let mut v = if tick == 0 { v } else { twist(v, progress) };
			v.pos += anchor;
			v
		})
		.collect();
	Some(vertices)
}

#[test]
fn clown_fills_the_passage_then_twists_out_of_view_and_resets() {
	let mut pose = Pose::default();
	assert!(!pose.update(true, 0., 3));
	let mut extent = f32::INFINITY;
	for tick in 0..TICKS {
		let time = 2. + tick as f32 / 32.;
		assert_eq!(pose.update(false, time, 3), tick > 0);
		assert_eq!(pose.frame, tick);
		assert!(!pose.update(false, time, 3));
		let t = tick as f32 / TICKS as f32;
		let mut lo = Vec3f::dup(f32::INFINITY);
		let mut hi = -lo;
		let mut radius = 0f32;
		for tri in MODEL.0.as_chunks::<3>().0 {
			let [a, b, c] = tri.map(|v| twist(v, t));
			assert!((b.pos - a.pos).cross(c.pos - a.pos).len_sqr() > 0.);
			for v in [a, b, c] {
				assert!((v.normal.len_sqr() - 1.).abs() < 0.001);
				lo = lo.min(v.pos);
				hi = hi.max(v.pos);
				radius = radius.max(v.pos.distance(Vec3f(0., -0.46, 2.24 + 0.32 * t)));
			}
		}
		if tick == 0 {
			assert!(lo.x < -2. && hi.x > 2. && lo.z.abs() < 0.05 && hi.z > 4.);
			assert!(hi.y - lo.y > 1.5);
		}
		assert!(radius < extent);
		extent = radius;
	}
	assert!(extent < 0.1);
	assert!(pose.update(false, 2. + TICKS as f32 / 32., 3));
	assert_eq!(pose.frame, TICKS);
	assert!(!pose.update(false, 10., 3));
	assert!(pose.update(true, 0., 3));
	assert_eq!(pose.frame, 0);
}
