//! Inflatable pool ring with a gold repair wrap across the front.
use super::*;
use std::sync::LazyLock;

const TUBE_RADIUS: f32 = 0.321;

static BUOY: LazyLock<Mesh> = LazyLock::new(|| {
	let mut mesh = Mesh::default();
	const SIDES: usize = 40;
	const BANDS: usize = 12;
	let section = |i: usize, color: u32| {
		let dir = radial(turn(i, SIDES));
		let radius = TUBE_RADIUS + if (4..=6).contains(&i) { 0.018 } else { 0. };
		std::array::from_fn::<_, BANDS, _>(|j| {
			let (height, out) = turn(j, BANDS).sin_cos();
			let normal = dir * out + Z * height;
			let pos = dir * 0.704 + normal * radius;
			let shade = 0.77 + height * 0.23 + out.min(0.) * 0.28;
			Vertex { normal, finish: Finish::Candy, ..Vertex::new(pos, tint(color, shade)) }
		})
	};
	for i in 0..SIDES {
		let color = match i {
			4 | 5 => 0xffb120,
			3 | 6 => 0xab1830,
			_ => 0xf51936,
		};
		let a = section(i, color);
		let b = section((i + 1) % SIDES, color);
		for j in 0..BANDS {
			let k = (j + 1) % BANDS;
			mesh.triangles.extend([[a[j], b[j], b[k]], [a[j], b[k], a[k]]]);
		}
	}
	mesh
});

pub(crate) fn buoy(mesh: &mut Mesh, phase: f32) {
	// Pivot around the middle of the tube. Local zero is the rider's deck.
	let (s, c) = (0.058 * phase.cos()).sin_cos();
	mesh.part(&BUOY, -Z * TUBE_RADIUS, 1., |p| Vec3f(p.x * c - p.z * s, p.y, p.x * s + p.z * c));
}
