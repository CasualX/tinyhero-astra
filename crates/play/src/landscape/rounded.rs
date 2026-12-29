//! Shared rounded corners for frosted walls and circus upholstery.
use super::*;

impl blocks::Block<'_> {
	// Every top meeting at a junction shares one inset, even if a cell
	// diagonally opposite is the only one with a lower floor.
	pub(super) fn rim_inset(&self, p: Vec2f, height: f32, radius: f32) -> Vec2f {
		let map = &self.tile.level.terrain;
		let mut inward = Vec2f::ZERO;
		for (dx, dy) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
			let (x, y) = ((p.x as i32 + dx) as usize, (p.y as i32 + dy) as usize);
			if x >= map.width || y >= map.height {
				continue;
			}
			let patch = map.floor.patch(x, y);
			let z = if dy == -1 { patch.south } else { patch.north };
			let style = self.library.styles[y * map.width + x];
			let top = z + style.height;
			// A step or a taller neighbor has a different profile. Pin its join
			// to the grid so neither one pulls away from the riser.
			if top > height || top == height && style.bevel != radius {
				return Vec2f::ZERO;
			}
			if top == height {
				inward += Vec2f((2 * dx + 1) as f32, (2 * dy + 1) as f32);
			}
		}
		inward / inward.x.abs().max(inward.y.abs()).max(1.) * radius
	}
}

impl Geometry {
	// A strip swept along an edge starts on the cap and ends at the
	// floor. Its coordinates measure depth below the top in world units.
	pub(super) fn rounded_sides(
		&mut self,
		cap: [Vec3f; 4],
		edge: [Vec3f; 4],
		depths: [[f32; 2]; 4],
		widths: [f32; 4],
		color: Vec3f,
		light: [f32; 4],
		material: Surface,
	) {
		let up = Vec3f::Z;
		let normals = [-Vec3f::Y, Vec3f::X, Vec3f::Y, -Vec3f::X];
		let round = |i: usize| {
			let prev = (i + 3) % 4;
			widths[i] > 0.
				&& depths[i][0] > 0.4
				&& depths[i][0] == depths[prev][1]
				&& widths[i] == widths[prev]
				&& (edge[i] - cap[i]).len_sqr() > widths[i] * widths[i] * 1.5
		};
		for i in 0..4 {
			let [a, b] = depths[i].map(|d| d.max(0.));
			if a.max(b) < 0.0001 {
				continue;
			}
			let j = (i + 1) % 4;
			let radius = widths[i];
			let section = |k: usize, side: Vec3f, depth: f32| {
				let at =
					|pos, normal, d| Vertex { pos, color, normal, surface: Vec4f(material as u8 as f32, light[k], d, depth) };
				let rim = if round(k) { cap[k] + side * radius } else { edge[k] };
				let radius = if rim == cap[k] && material != Surface::Fascia { 0. } else { radius };
				let mid = cap[k].lerp(rim, std::f32::consts::FRAC_1_SQRT_2);
				let drop = radius * (1. - std::f32::consts::FRAC_1_SQRT_2);
				[
					at(cap[k], up, 0.),
					at(mid - up * drop, (up + side).norm(), drop),
					at(rim - up * radius, side, radius),
					at(rim - up * depth, side, depth),
				]
			};
			let left = section(i, normals[i], a);
			self.rounded_strip(left, section(j, normals[i], b));
			if round(i) {
				// Turn the exposed end through a quarter circle. Close the
				// small patch of ground between the arc and the grid corner.
				let prev = normals[(i + 3) % 4];
				let mut start = section(i, prev, a);
				let foot = Vertex { pos: edge[i] - up * a, normal: up, ..start[3] };
				for n in 1..=3 {
					let dir = prev.lerp(normals[i], n as f32 / 3.).norm();
					let end = section(i, dir, a);
					self.rounded_strip(start, end);
					self.0.extend([foot, start[3], end[3]]);
					start = end;
				}
			}
		}
	}

	// Four rounded corners with three segments per turn. The outside
	// skirt follows the shared rim, even at an inside corner of the run.
	pub(super) fn cushion(&mut self, cap: [Vec3f; 4], fabric: Vec3f, light: [f32; 4]) {
		let vertex = |uv: Vec2f, rise: f32, normal: Vec3f| {
			let [a, b, c, d] = cap;
			let pos = a.lerp(b, uv.x).lerp(d.lerp(c, uv.x), uv.y) + Vec3f::Z * rise;
			let [a, b, c, d] = light;
			let lamp = (a * (1. - uv.x) + b * uv.x) * (1. - uv.y) + (d * (1. - uv.x) + c * uv.x) * uv.y;
			Vertex { pos, normal, color: fabric, surface: Vec4f(Surface::Cushion as u8 as f32, lamp, uv.x, uv.y) }
		};
		let corners = [Vec2f::ZERO, Vec2f::X, Vec2f::dup(1.), Vec2f::Y];
		let rim = corners.map(|uv| vertex(uv, 0., Vec3f::Z));
		let middle = Vec2f::dup(0.5);
		let ring = |half: f32, radius: f32, rise: f32, slope: f32| -> [Vertex; 16] {
			std::array::from_fn(|i| {
				let corner = i / 4;
				let dir = (corners[corner] - middle) * 2.;
				let angle = (corner as f32 + 2. + (i % 4) as f32 / 3.) * std::f32::consts::FRAC_PI_2;
				let out = Vec2f(angle.cos(), angle.sin());
				let uv = middle + dir * (half - radius) + out * radius;
				vertex(uv, rise, (out * slope).vec3(1.).norm())
			})
		};
		let mut prev = ring(0.485, 0.135, 0.016, 1.3);
		for i in 0..4 {
			let j = (i + 1) % 4;
			self.0.extend([rim[i], rim[j], prev[4 * j]]);
		}
		for i in 0..16 {
			self.0.extend([rim[i / 4], prev[(i + 1) % 16], prev[i]]);
		}
		// Roll up over the welt, pinch into the seam, then swell back
		// out into the central pad. Lamp sockets need a level seat.
		let seat = themes::circus::SOCKET_RISE;
		let lift = if fabric.x > 0. { 0. } else { 0.063 };
		for next in [
			ring(0.45, 0.123, 0.067, 0.75),
			ring(0.41, 0.11, 0.081, 0.),
			ring(0.376, 0.10, 0.057, -0.65),
			ring(0.345, 0.09, seat, 0.54),
			ring(0.265, 0.08, seat + lift * 0.78, lift * 2.5),
		] {
			for i in 0..16 {
				let j = (i + 1) % 16;
				self.0.extend([prev[i], prev[j], next[j], prev[i], next[j], next[i]]);
			}
			prev = next;
		}
		let apex = vertex(middle, seat + lift, Vec3f::Z);
		for i in 0..16 {
			self.0.extend([prev[i], prev[(i + 1) % 16], apex]);
		}
	}

	// At an outer turn the two sections share their apex. At the toe
	// of a ramp the vertical wall can narrow to a single point.
	fn rounded_strip(&mut self, a: [Vertex; 4], b: [Vertex; 4]) {
		for i in 0..3 {
			if a[i].pos != b[i].pos && b[i].pos != b[i + 1].pos {
				self.0.extend([a[i], b[i], b[i + 1]]);
			}
			if a[i].pos != a[i + 1].pos {
				self.0.extend([a[i], b[i + 1], a[i + 1]]);
			}
		}
	}
}

#[test]
fn continuous_icing_at_ends_and_a_junction_across_chunks() {
	let level = Level::decode(include_bytes!("../../../../assets/mike/maps.bin"), 1, 0).unwrap();
	let mut library = Library::new(&level);
	let map = &level.terrain;
	let mut g = Geometry::default();
	let tiles = [(CHUNK - 1, CHUNK), (CHUNK, CHUNK), (CHUNK + 1, CHUNK), (CHUNK, CHUNK + 1)];
	// Isolate a T so every edge above the ground must have a matching
	// edge on another triangle, even on the inside corners.
	let style = themes::Tile::new(&level, 79, 121).style();
	for s in &mut library.styles {
		s.height = 0.;
	}
	for (x, y) in tiles {
		library.styles[y * map.width + x] = style;
	}
	for (x, y) in tiles {
		let tile = themes::Tile::new(&level, x, y);
		let p = Vec2f(x as f32, y as f32);
		let corners = [p, p + Vec2f::X, p + Vec2f::dup(1.), p + Vec2f::Y];
		blocks::Block { tile, library: &library, corners, light: [0.; 4] }.build(&mut g, style, Surface::Frosting);
	}
	let mut edges = std::collections::BTreeMap::new();
	let key = |p: Vec3f| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
	for tri in g.0.as_chunks::<3>().0 {
		for i in 0..3 {
			let (a, b) = (tri[i].pos, tri[(i + 1) % 3].pos);
			if a.z > 0. || b.z > 0. {
				let mut edge = [key(a), key(b)];
				edge.sort();
				*edges.entry(edge).or_insert(0) += 1;
			}
		}
	}
	assert!(!edges.is_empty() && edges.values().all(|&n| n == 2));
}

#[test]
fn cushion_covers_its_footprint_and_seats_the_lamp() {
	let mut g = Geometry::default();
	let cap = [Vec3f::ZERO, Vec3f::X, Vec3f(1., 1., 0.), Vec3f::Y];
	for lamp in [0., 1.] {
		g.0.clear();
		g.cushion(cap, Vec3f(lamp, 0., 2.), [0.; 4]);
		let mut area = 0.;
		for tri in g.0.as_chunks::<3>().0 {
			let [a, b, c] = tri.map(|v| v.pos);
			let twice_area = (b - a).cross(c - a).z;
			assert!(twice_area > 0.);
			area += twice_area * 0.5;
		}
		assert!((area - 1.).abs() < 1e-5);
		for v in &g.0 {
			if (v.pos.xy() - Vec2f::dup(0.5)).len() < 0.34 {
				if lamp > 0. {
					assert_eq!(v.pos.z, themes::circus::SOCKET_RISE);
				} else {
					assert!(v.pos.z > themes::circus::SOCKET_RISE);
				}
			}
		}
	}
}

#[test]
fn circus_caps_join_across_floor_levels_and_chunks() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 3, area).unwrap();
		let library = Library::new(&level);
		let map = &level.terrain;
		let mut g = Geometry::default();
		let mut joints = std::collections::BTreeMap::new();
		for (i, &style) in library.styles.iter().enumerate() {
			let surface = themes::surface(level.world, style.top, 0);
			if surface != Surface::Cushion && !matches!(style.top, themes::circus::STAGE | themes::circus::ROOF) {
				continue;
			}
			let (x, y) = (i % map.width, i / map.width);
			let tile = themes::Tile::new(&level, x, y);
			let patch = map.floor.patch(x, y);
			assert!(!patch.walkable, "{area} {x} {y} {}", tile.id);
			if style.top == themes::circus::STAGE {
				assert_eq!(patch.center() + style.height, thcore::STOREY);
			} else {
				assert!(style.height > 0.);
			}
			let p = Vec2f(x as f32, y as f32);
			let corners = [p, p + Vec2f::X, p + Vec2f::dup(1.), p + Vec2f::Y];
			g.0.clear();
			blocks::Block { tile, library: &library, corners, light: [0.; 4] }.build(&mut g, style, surface);
			if matches!(style.top, themes::circus::STAGE | themes::circus::ROOF) {
				for tri in g.0[..6].as_chunks::<3>().0 {
					let [a, b, c] = tri.map(|v| v.pos);
					assert!((b - a).cross(c - a).z > 0., "folded cap at {area} {x} {y} {a:?} {b:?} {c:?}");
				}
			}
			for (k, corner) in corners.iter().enumerate() {
				let index = if surface == Surface::Cushion {
					3 * k
				} else if g.0[2].pos == g.0[5].pos {
					[0, 1, 4, 5][k]
				} else {
					[0, 1, 2, 5][k]
				};
				let pos = g.0[index].pos;
				let key = (corner.x as usize, corner.y as usize, style.top);
				assert_eq!(pos, *joints.entry(key).or_insert(pos));
			}
			for tri in g.0.as_chunks::<3>().0 {
				let [a, b, c] = tri.map(|v| v.pos);
				assert!((b - a).cross(c - a).len_sqr() > 1e-12, "{area} {x} {y} {} {a:?} {b:?} {c:?}", tile.id);
			}
		}
		assert!(!joints.is_empty());
	}
}
