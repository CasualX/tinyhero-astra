use super::*;

impl Sprites {
	pub(super) fn sand_print(&mut self, terrain: &Terrain, print: &SandPrint) {
		// Bounds in tiles, along and across the direction of travel.
		let (shape, length, width) = match print.shape {
			Imprint::Boot => (0., 0.26, 0.18),
			Imprint::Robot => (1., 0.25, 0.23),
			Imprint::Paw => (2., 0.21, 0.21),
			Imprint::Coil => (3., 0.36, 0.36),
			Imprint::Point => (4., 0.15, 0.11),
			Imprint::Roller => (5., 0.18, 0.31),
		};
		let t = print.age / SandPrint::LIFETIME;
		let opacity = 1. - t * t * (3. - 2. * t);
		let dir = print.forward;
		let vertex = |x: f32, y: f32| {
			let p = print.pos + dir * x + Vec2f(-dir.y, dir.x) * y;
			Vertex {
				pos: p.vec3(terrain.height(p) + 0.012),
				uv: Vec2f(x, y),
				tint: Vec4f(shape, terrain.sand_depth(p), 0., opacity),
				kind: -6.,
				..Vertex::default()
			}
		};
		let a = vertex(-length, -width);
		let b = vertex(length, -width);
		let c = vertex(length, width);
		let d = vertex(-length, width);
		self.0.extend([a, b, c, a, c, d]);
	}
}
