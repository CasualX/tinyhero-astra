//! Extrude the Plaza's authored footprints independently of the floor grid.
use super::*;

const CAP: u32 = 0xffaa67;
const INSET: f32 = 0.16;
const STONE: Vec4f = Vec4f(Surface::Sandstone as u8 as f32, 0., 0., 0.);

fn edges(points: &[Vec2f]) -> impl Iterator<Item = (Vec2f, Vec2f)> + '_ {
	points.iter().copied().zip(points.iter().copied().cycle().skip(1))
}

// Bake the distance to the foot of the cliff on the ground lattice.
// Use the same values at shared corners across chunk boundaries.
pub(super) fn dust(map: &thcore::Terrain) -> Vec<f32> {
	let stride = map.width + 1;
	let mut field = vec![0.0f32; stride * (map.height + 1)];
	for mesa in map.scenery.mesas.iter().filter(|m| m.solid) {
		for (a, b) in edges(&mesa.outline) {
			let min = a.min(b) - Vec2f::dup(2.);
			let max = a.max(b) + Vec2f::dup(2.);
			for y in min.y as usize..=(max.y as usize).min(map.height) {
				for x in min.x as usize..=(max.x as usize).min(map.width) {
					let v = Vec2f(x as f32, y as f32) - a;
					let distance = (v - v.project_sat(b - a)).len();
					let sample = &mut field[y * stride + x];
					*sample = sample.max(1. - distance * 0.5);
				}
			}
		}
	}
	field
}

// The caps span entire plateaus. Store the much more detailed faces with
// the nearby floor chunks, so distant cliffs cost no vertex processing.
pub(super) struct Mesas {
	pub caps: Geometry,
	pub walls: Vec<Geometry>,
	stride: usize,
}

impl Mesas {
	pub fn bake(map: &thcore::Terrain) -> Self {
		let stride = map.width.div_ceil(CHUNK);
		let mut result = Self {
			caps: Geometry::default(),
			walls: (0..stride * map.height.div_ceil(CHUNK)).map(|_| Geometry::default()).collect(),
			stride,
		};
		let mut roofs: Vec<_> = map.scenery.tunnels.iter().map(Roof::new).collect();
		for mesa in &map.scenery.mesas {
			result.mesa(mesa, map, &mut roofs);
		}
		for roof in roofs {
			roof.build(&mut result.caps);
		}
		if !map.scenery.props.is_empty() {
			result.plant_edges(map);
		}
		result
	}

	fn chunk(&mut self, p: Vec2f) -> &mut Geometry {
		let x = (p.x as usize / CHUNK).min(self.stride - 1);
		let y = (p.y as usize / CHUNK).min(self.walls.len() / self.stride - 1);
		&mut self.walls[y * self.stride + x]
	}

	// Let ferns close to the rim trail over the nearest face. The anchor
	// stays on the hand-drawn edge when the plant or plateau is edited.
	fn plant_edges(&mut self, map: &thcore::Terrain) {
		let leaves = models::jurassic::trailers();
		for plant in &map.scenery.props {
			if plant.kind != "fern" || plant.pos.z <= 0. {
				continue;
			}
			let p = plant.pos.xy();
			let nearest = map
				.scenery
				.mesas
				.iter()
				.filter(|m| m.z == plant.pos.z)
				.flat_map(|m| edges(&m.outline))
				.map(|(a, b)| a + (p - a).project_sat(b - a))
				.min_by(|a, b| p.distance_sqr(*a).total_cmp(&p.distance_sqr(*b)));
			let Some(q) = nearest else { continue };
			let d = q - p;
			if d.len_sqr() < 0.72 * 0.72 && map.floor.at(q + d).cover != thcore::Cover::Tunnel {
				self.chunk(q).place(&leaves, q.vec3(plant.pos.z), (-d.x).atan2(d.y), plant.scale.clamp(0.93, 1.18));
			}
		}
	}

	fn mesa(&mut self, mesa: &thcore::Mesa, map: &thcore::Terrain, roofs: &mut [Roof]) {
		let path = &mesa.outline;
		let winding = edges(path).map(|(a, b)| (a - path[0]).cross(b - path[0])).sum::<f32>().signum();
		let outward = |v: Vec2f| Vec2f(v.y, -v.x).norm() * winding;
		let n = path.len();
		let mut offsets = Vec::with_capacity(n);
		for i in 0..n {
			let prev = path[i] - path[(i + n - 1) % n];
			let next = path[(i + 1) % n] - path[i];
			let bisector = (outward(prev) + outward(next)) * 0.5;
			let scale = (prev.len().min(next.len()) * 2.).min(1.);
			offsets.push(bisector * (scale / bisector.len_sqr().max(0.35)));
		}

		let cap: Vec<_> = path.iter().zip(&offsets).map(|(&p, &d)| p - d * INSET).collect();
		self.caps.cap(&cap, mesa.z);
		// The outward bisector points into the passage at a recessed
		// corner and into open air at the ends of the entrance arch.
		let covered = |p| mesa.solid && map.floor.at(p).cover == thcore::Cover::Tunnel;
		let recessed = |i: usize| covered(path[i] + offsets[i] * 0.35);
		for (i, (a, b)) in edges(path).enumerate() {
			let j = (i + 1) % n;
			let face = outward(b - a);
			if mesa.solid && a.x == b.x {
				for roof in &mut *roofs {
					roof.join(mesa, &cap, i, j);
				}
			}
			let mut rng = urandom::seeded(seed(a));
			let count = ((b - a).len() / 1.48).round().max(1.) as usize;
			let mut left = 0.;
			let (start, end) = (recessed(i), recessed(j));
			let mut last = section(a, offsets[i], if start { blocks::SOFFIT } else { mesa.z }, 0.);
			for k in 1..=count {
				let right = if k == count { 1. } else { (k as f32 + rng.uniform(-0.2..0.2)) / count as f32 };
				let center = a.lerp(b, (left + right) * 0.5);
				let wall = self.chunk(center);
				// Interior faces stop below the summit. A raised lip or a
				// stray rock here would trace the passage on the surface.
				let interior = start || end || covered(center + face * 0.35);
				let relief = rng.uniform(0.08..0.21);
				for t in [rng.uniform(0.15..0.36), rng.uniform(0.64..0.85), 1.] {
					let u = if t == 1. { right } else { left + (right - left) * t };
					let p = if u == 1. { b } else { a.lerp(b, u) };
					let offset = if u == 1. { offsets[j] } else { offsets[i].lerp(offsets[j], u) };
					let depth = if t == 1. { 0. } else { relief };
					let z = if end || (interior && u < 1.) { blocks::SOFFIT } else { mesa.z };
					let next = section(p, offset, z, depth);
					wall.panel(&last, &next, winding);
					last = next;
				}
				if (b - a).len() * (right - left) > 0.88 && !interior {
					wall.outcrop(center, face, mesa.z, mesa.solid);
				}
				left = right;
			}
		}
	}
}

// A cave joins the actual inset edges of two summits (or two edges
// of one concave summit). Each bank supplies its own height and lip.
// Keep the original footprint below for collision and the ceiling.
struct Roof {
	north: f32,
	south: f32,
	west: f32,
	corners: [Vec3f; 4],
	flare: [Option<Vec3f>; 2],
}

impl Roof {
	fn new(t: &thcore::Tunnel) -> Self {
		let north = t.y as f32;
		let south = (t.y + t.rows) as f32;
		let west = t.x as f32;
		let corners =
			[(west, north), (west + 2., north), (west + 2., south), (west, south)].map(|(x, y)| Vec3f(x, y, thcore::STOREY));
		Self { north, south, west, corners, flare: [None; 2] }
	}

	fn join(&mut self, mesa: &thcore::Mesa, cap: &[Vec2f], i: usize, j: usize) {
		let a = mesa.outline[i];
		let b = mesa.outline[j];
		let side = if a.x == self.west {
			0
		} else if a.x == self.west + 2. {
			1
		} else {
			return;
		};
		let (start, end, prev) = if a.y < b.y { (i, j, (i + cap.len() - 1) % cap.len()) } else { (j, i, (j + 1) % cap.len()) };
		let lo = mesa.outline[start].y;
		if mesa.outline[end].y != self.south || lo > self.north + 1. {
			return;
		}
		let first = cap[start].vec3(mesa.z);
		let last = cap[end].vec3(mesa.z);
		// At a flared exit the last tile turns out along a diagonal.
		// Follow it to the next shoulder on each bank.
		if lo > self.north {
			self.flare[side] = Some(cap[prev].vec3(mesa.z));
		}
		// The north bank can continue past a through passage.
		self.corners[side] =
			if lo < self.north { first.lerp(last, (self.north - first.y) / (last.y - first.y)) } else { first };
		self.corners[3 - side] = last;
	}

	fn build(&self, g: &mut Geometry) {
		let [a, b, c, d] = self.corners;
		Self::slab(g, self.corners);
		// At a blind end the rear edge is already part of the plateau.
		if let [Some(left), Some(right)] = self.flare {
			Self::slab(g, [left, right, b, a]);
			Self::lintel(g, left, right, -Vec3f::Y);
		} else if a.y >= self.north || b.y >= self.north {
			Self::lintel(g, a, b, -Vec3f::Y);
		}
		Self::lintel(g, c, d, Vec3f::Y);
	}

	fn slab(g: &mut Geometry, corners: [Vec3f; 4]) {
		let [a, b, c, d] = corners;
		// World-space sandstone and shared normals carry the same light
		// over a slight difference in height between neighboring plateaus.
		for pos in [a, b, c, a, c, d] {
			g.0.push(Vertex { pos, normal: Vec3f::Z, color: rgb(CAP), surface: STONE });
		}
		let low = corners.map(|p| p.xy().vec3(blocks::SOFFIT));
		g.tile([low[3], low[2], low[1], low[0]], Surface::Sandstone, rgb(0x752b28), [0.; 4]);
	}

	fn lintel(g: &mut Geometry, a: Vec3f, b: Vec3f, out: Vec3f) {
		let profile = |t, relief| {
			let p = a.lerp(b, t);
			let rim = p + out * (INSET + relief);
			[p, rim - Vec3f::Z * 0.08, rim.xy().vec3(blocks::SOFFIT), p.xy().vec3(blocks::SOFFIT)]
		};
		let mut prev = profile(0., 0.);
		for (t, depth) in [(0.23, 0.12), (0.52, 0.04), (0.76, 0.15), (1., 0.)] {
			let next = profile(t, depth);
			for (i, color) in [0xffbb75, 0xf0874b, 0x752b28].into_iter().enumerate() {
				g.tile([prev[i], prev[i + 1], next[i + 1], next[i]], Surface::Sandstone, rgb(color), [0.; 4]);
			}
			prev = next;
		}
	}
}

fn seed(p: Vec2f) -> u64 {
	(u64::from(p.x.to_bits()) << 32) | u64::from(p.y.to_bits())
}

// A vertical slice of a weathered block. Both adjoining panels reproduce
// the same joint at a corner. Keep the final row on the planar cap edge.
type Section = [Vertex; 10];
fn section(p: Vec2f, offset: Vec2f, z: f32, relief: f32) -> Section {
	let mut rng = urandom::seeded(seed(p));
	let dip = (p.x * 1.65 + p.y * 0.76).sin() * (p.y * 0.48 - p.x * 0.73).cos();
	let lower = z * (rng.uniform(0.29..0.46) + 0.085 * dip);
	let upper = z * (rng.uniform(0.62..0.78) + 0.07 * dip);
	let split = if relief == 0. { rng.uniform(0.01..0.09) } else { 0. };
	let brow = relief - split;
	let foot = rng.uniform(-0.05..0.07) + 0.54 * relief;
	let light = rng.uniform(0.93..1.07) - 2.45 * split;
	let row =
		|h, d, c, tint| Vertex { pos: (p + offset * d).vec3(h), color: rgb(c) * tint, surface: STONE, ..Vertex::default() };
	[
		row(-0.25, 0.12, 0x542131, 1.),
		row(0.07 * z, foot + 0.07, 0x923931, light),
		row(lower - 0.09, foot, 0xc35336, light),
		row(lower - 0.02, foot - 0.1, 0x792c2a, light),
		row(lower + 0.06, 0.8 * brow, 0xcf6038, light),
		row(upper - 0.06, 0.47 * brow - 0.04, 0xd66a40, light),
		row(upper + 0.04, brow, 0xaf482f, light),
		row(z - 0.17 + brow * 0.4, brow + 0.02, 0xf0874b, light),
		row(z + 0.42 * brow, brow - 0.066, 0xffbb75, light),
		row(z, -INSET, CAP, 1.),
	]
}

impl Geometry {
	fn panel(&mut self, a: &Section, b: &Section, winding: f32) {
		for i in 0..a.len() - 1 {
			let along = (b[i].pos - a[i].pos) + (b[i + 1].pos - a[i + 1].pos);
			let up = (a[i + 1].pos - a[i].pos) + (b[i + 1].pos - b[i].pos);
			let normal = along.cross(up).norm() * winding;
			for v in [a[i], b[i], b[i + 1], a[i], b[i + 1], a[i + 1]] {
				self.0.push(Vertex { normal, ..v });
			}
		}
	}

	// Pin both ends of a stair retaining wall to the neighboring blocks.
	// The interior slices use the same sandstone as the freeform cliffs.
	pub(super) fn retaining_wall(&mut self, edge: [Vec3f; 2], cap: [Vec3f; 2], height: f32) {
		let v = edge[1] - edge[0];
		let normal = Vec2f(v.y, -v.x).norm();
		let base = cap[0].z - height;
		let slice = |t: f32, r: f32| {
			let at = edge[0].lerp(edge[1], t);
			let mut rows = section(at.xy(), if r > 0. { normal } else { Vec2f::ZERO }, height, r);
			for row in &mut rows {
				row.pos.z += base;
			}
			if r == 0. {
				rows[8].pos = at;
			}
			rows[9].pos = cap[0].lerp(cap[1], t);
			rows
		};
		let mut last = slice(0., 0.);
		for t in [0.24, 0.7, 1.] {
			let next = slice(t, if t == 1. { 0. } else { 0.12 });
			self.panel(&last, &next, 1.);
			last = next;
		}
	}

	// Low, uneven stone fragments. The lower ring sinks into the face or
	// floor. Stretch the larger pieces along the bedding plane.
	fn fragment(&mut self, p: Vec3f, face: Vec2f, size: Vec3f, tint: f32) {
		let tangent = Vec2f(face.y, -face.x);
		let mut rng = urandom::seeded(seed(p.xy()));
		let phase = rng.uniform(0.0..1.);
		let ring = std::array::from_fn::<_, 7, _>(|i| {
			let (s, c) = (phase + i as f32 * std::f32::consts::TAU / 7.).sin_cos();
			let delta = (tangent * (c * size.x) + face * (s * size.y)) * rng.uniform(0.82..1.16);
			let dir = (tangent * (c * size.y) + face * (s * size.x)).norm();
			let rock = |w: f32, h: f32, n: f32, color| Vertex {
				pos: p + (delta * w).vec3(h * size.z),
				normal: dir.vec3(n).norm(),
				color: rgb(color) * tint,
				surface: STONE,
			};
			[
				rock(0.68, -0.89, -0.8, 0x752b28),
				rock(1., rng.uniform(-0.2..0.27), 0.17, 0xc35732),
				rock(rng.uniform(0.48..0.8), rng.uniform(0.58..0.86), 1.2, 0xee8f4e),
			]
		});
		let crown = Vertex { pos: p + Vec3f::Z * size.z, normal: Vec3f::Z, color: rgb(0xffaf65) * tint, surface: STONE };
		let base = Vertex { pos: p - Vec3f::Z * size.z, normal: -Vec3f::Z, color: rgb(0x752b28) * tint, surface: STONE };
		for i in 0..ring.len() {
			let [a, b, c] = ring[i];
			let [d, e, f] = ring[(i + 1) % ring.len()];
			self.0.extend([base, d, a, a, d, e, a, e, b, b, e, f, b, f, c, c, f, crown]);
		}
	}

	fn outcrop(&mut self, p: Vec2f, face: Vec2f, z: f32, solid: bool) {
		let tangent = Vec2f(face.y, -face.x);
		let mut rng = urandom::seeded(seed(p));
		if rng.chance(0.33) {
			let r = rng.uniform(0.24..0.55);
			let lip = (p - face * 0.095).vec3(z - 0.045);
			self.fragment(lip, face, Vec3f(1.05, 0.64, 0.51) * r, 1.);
			self.fragment(lip + tangent.vec3(0.) * (r * 0.93), face, Vec3f(0.48, 0.41, 0.34) * r, 1.04);
		}
		if !solid {
			return;
		}
		if rng.chance(0.4) {
			let size = rng.uniform(0.28..0.62);
			let stratum = p.vec3(z * rng.uniform(0.24..0.77));
			self.fragment(stratum, face, Vec3f(size, 0.33, size * rng.uniform(0.52..1.22)), 0.9);
		}
		if rng.chance(0.25) {
			let toe = (p + face * 0.17).vec3(0.04);
			let r = rng.uniform(0.19..0.38);
			self.fragment(toe, face, Vec3f(1.12, 0.86, 1.) * r, 0.91);
			for s in [-1., 1.] {
				let stone = toe + (tangent * (r * s) + face * rng.uniform(0.07..0.23)).vec3(-0.02);
				self.fragment(stone, face, Vec3f(1., 0.87, 0.8) * rng.uniform(0.1..0.18), 0.94);
			}
		}
	}

	// Between successive vertex rows the edge ordering is fixed. Each
	// inside span gives one trapezoid, including at a fork or a cave cut.
	fn cap(&mut self, path: &[Vec2f], z: f32) {
		let mut rows: Vec<_> = path.iter().map(|p| p.y).collect();
		rows.sort_by(f32::total_cmp);
		rows.dedup();
		let mut spans = Vec::new();
		for row in rows.windows(2) {
			let (lo, hi) = (row[0], row[1]);
			spans.clear();
			for (a, b) in edges(path) {
				if a.y.min(b.y) > lo || a.y.max(b.y) < hi {
					continue;
				}
				let x = |y| if y == b.y { b.x } else { a.x + (b.x - a.x) * ((y - a.y) / (b.y - a.y)) };
				spans.push((x(lo), x(hi)));
			}
			spans.sort_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)));
			for span in spans.as_chunks::<2>().0 {
				let [(a, d), (b, c)] = [span[0], span[1]];
				let corners = [Vec3f(a, lo, z), Vec3f(b, lo, z), Vec3f(c, hi, z), Vec3f(d, hi, z)];
				for (width, tri) in [(b - a, [0, 1, 2]), (c - d, [0, 2, 3])] {
					if width > 0. {
						self.0.extend(tri.map(|i| Vertex {
							pos: corners[i],
							normal: Vec3f::Z,
							color: rgb(CAP),
							surface: STONE,
						}));
					}
				}
			}
		}
	}
}

#[test]
fn retaining_wall_has_relief_between_fixed_joins() {
	let edge = [Vec3f(0., 0., 2.24), Vec3f(1., 0., 2.24)];
	let cap = [Vec3f(0., 0.16, 2.4), Vec3f(1., 0.16, 2.4)];
	let mut g = Geometry::default();
	g.retaining_wall(edge, cap, 2.4);
	for p in edge.into_iter().chain(cap) {
		assert!(g.0.iter().any(|v| v.pos.distance_sqr(p) < 1e-10));
	}
	for v in &g.0 {
		if v.pos.x == 0. || v.pos.x == 1. {
			assert!(v.pos.y == 0. || v.pos.y == 0.16);
		}
	}
	assert!(g.0.iter().any(|v| v.pos.y < -0.1 && v.pos.z > 0.5));
}

#[test]
fn concave_cap_leaves_the_entrance_open() {
	let path = [
		Vec2f(0., 0.),
		Vec2f(5., 0.),
		Vec2f(5., 4.),
		Vec2f(3., 4.),
		Vec2f(3., 1.),
		Vec2f(1., 1.),
		Vec2f(1., 3.),
		Vec2f(0., 4.),
	];
	let mut g = Geometry::default();
	g.cap(&path, 3.);
	let area: f32 =
		g.0.as_chunks::<3>()
			.0
			.iter()
			.map(|t| {
				let p = t[0].pos;
				(t[1].pos - p).cross(t[2].pos - p).z * 0.5
			})
			.sum();
	assert_eq!(area, 13.5);
}

#[cfg(test)]
fn summit_height(g: &Geometry, p: Vec2f) -> f32 {
	let mut z = 0f32;
	for tri in g.0.as_chunks::<3>().0 {
		if tri[0].color != rgb(CAP) {
			continue;
		}
		let [a, b, c] = tri.map(|v| v.pos);
		let n = (b - a).cross(c - a);
		if n.z > 0. && [(a, b), (b, c), (c, a)].iter().all(|(u, v)| (v.xy() - u.xy()).cross(p - u.xy()) >= -1e-6) {
			z = z.max(a.z - (p - a.xy()).dot(n.xy()) / n.z);
		}
	}
	z
}

#[test]
fn plaza_caves_have_unbroken_sandstone_above_the_passage() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	for area in 0..3 {
		let level = Level::decode(maps, 0, area).unwrap();
		let g = Mesas::bake(&level.terrain);
		for t in &level.terrain.scenery.tunnels {
			let origin = Vec2f(t.x as f32, t.y as f32);
			// Cross both inset seams and the full passage in every row.
			for row in 0..t.rows {
				let y = if row == 0 { 0.85 } else { row as f32 + 0.5 };
				let mut last = None;
				for x in -3..=19 {
					let p = origin + Vec2f(x as f32 / 8., y);
					let z = summit_height(&g.caps, p);
					assert!(z >= thcore::STOREY - 0.001, "missing roof at {p:?}");
					if let Some(prev) = last {
						assert!(f32::abs(prev - z) < 0.01, "step in summit at {p:?}");
					}
					last = Some(z);
				}
			}
			// A ridge poking through a perfectly good roof also gives it away.
			for v in g.walls.iter().flat_map(|chunk| &chunk.0) {
				let p = v.pos.xy() - origin;
				if (-0.2..2.2).contains(&p.x) && (1.25..t.rows as f32 - 0.5).contains(&p.y) {
					assert!(v.pos.z < thcore::STOREY, "exposed cave wall at {:?}", v.pos);
				}
			}
		}
	}
}

#[test]
fn plaza_summits_support_their_props() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	for area in 0..3 {
		let level = Level::decode(maps, 0, area).unwrap();
		let scene = &level.terrain.scenery;
		let g = Mesas::bake(&level.terrain);
		assert!(g.walls.iter().flat_map(|m| &m.0).all(|v| v.normal.len_sqr() > 0.99 && v.pos.len_sqr().is_finite()));
		for prop in &scene.props {
			let p = prop.pos.xy();
			let z = summit_height(&g.caps, p);
			assert_eq!(z, prop.pos.z, "area {} {} at {p:?}", area + 1, prop.kind);
		}
	}
}
