//! Gate meshes share the existing collision anchors and shadow pass.
use super::*;
use crate::sprites::Sprite;
mod clown;
mod fairy;

// One depth per pose, in atlas order. The painted drop shadows are
// discarded so the real shadow follows the shrinking gate.
const DEPTHS: [&[f32]; thcore::WORLD_COUNT] =
	[&[0.67, 0.56, 0.46, 0.36, 0.21], &[1.25, 1.10, 0.96, 0.82, 0.72], &[1.2], &[], &[]];

// Candy shrinks off-center in the strip. Each pivot is the middle of
// the top edge of the icing, in pixels relative to the atlas cell.
const CANDY_PIVOTS: [(i32, i32); 5] = [(63, 0), (71, 15), (76, 31), (79, 48), (78, 71)];

pub struct Gates {
	worlds: [Vec<Geometry>; thcore::WORLD_COUNT],
}
impl Gates {
	pub fn new(atlas: &image::ImageRGBA) -> Self {
		let mut worlds: [Vec<Geometry>; thcore::WORLD_COUNT] =
			std::array::from_fn(|world| (0..DEPTHS[world].len()).map(|frame| shape(atlas, world, frame)).collect());
		worlds[2].extend((0..fairy::FRAMES).map(fairy::split));
		Self { worlds }
	}
	pub(super) fn place(&self, g: &mut dyn IGraphics, level: &Level) -> Vec<Door> {
		let mut vertices = Vec::new();
		level
			.objects
			.iter()
			.filter_map(|obj| {
				let pos = obj.door_center()?;
				let lip = [0.12, 0.18, 0.08, 0.1, 0.][level.world];
				let mut anchor = pos.vec3(level.height(pos)) + Vec3f::Y * lip;
				if matches!(level.world, 0 | 1) {
					anchor.x = pos.x.round();
				}
				// Stand clear of the stones around the cave mouth.
				if level.world == 0 && level.terrain.floor.at(pos - Vec2f::Y).cover == thcore::Cover::Tunnel {
					anchor.y += 0.48;
				}
				let mesh = if matches!(level.world, 3 | 4) {
					DoorMesh::Animated { anchor, batch: animated(g, level.world, anchor, 0) }
				} else {
					DoorMesh::Frames(
						self.worlds[level.world]
							.iter()
							.map(|model| {
								vertices.clear();
								vertices.extend(model.0.iter().map(|v| Vertex { pos: anchor + v.pos, ..*v }));
								Batch::new(g, &vertices, BufferUsage::Static)
							})
							.collect(),
					)
				};
				Some(Door { pos, mesh, pose: Pose::default() })
			})
			.collect()
	}
}

const TRUCK_TICKS: usize = 26;

fn animated(g: &mut dyn IGraphics, world: usize, anchor: Vec3f, tick: usize) -> Option<Batch> {
	let vertices = match world {
		3 => clown::vertices(anchor, tick)?,
		4 if tick < TRUCK_TICKS => {
			let mut geometry = Geometry::default();
			let truck = models::gallery::truck(tick as f32 / TRUCK_TICKS as f32);
			geometry.place(&truck, anchor, 0., 1.);
			geometry.0
		}
		_ => return None,
	};
	let usage = if tick == 0 { BufferUsage::Static } else { BufferUsage::Stream };
	Some(Batch::new(g, &vertices, usage))
}

enum DoorMesh {
	Frames(Vec<Batch>),
	Animated { anchor: Vec3f, batch: Option<Batch> },
}

pub(super) struct Door {
	pub pos: Vec2f,
	mesh: DoorMesh,
	pose: Pose,
}

#[derive(Default)]
struct Pose {
	opened: Option<f32>,
	frame: usize,
}

impl Pose {
	// Static gates have only frame zero. Advancing past it hides the gate.
	fn update(&mut self, closed: bool, time: f32, world: usize) -> bool {
		let old = self.frame;
		if closed {
			*self = Self::default();
		} else {
			let age = time - *self.opened.get_or_insert(time);
			// Source clips run at 32 Hz. Plaza starts on the first collapse
			// pose, while Candy holds the closed pose for two more ticks.
			let ticks = (age * 32.) as usize;
			self.frame = match world {
				0 => (1 + ticks / 5).min(DEPTHS[world].len() - 1),
				1 => (ticks / 2).min(DEPTHS[world].len() - 1),
				3 => ticks.min(clown::TICKS),
				4 => ticks.min(TRUCK_TICKS),
				_ => 1,
			};
		}
		self.frame != old
	}
}

impl Door {
	pub fn update(&mut self, g: &mut dyn IGraphics, game: &thcore::Game) -> bool {
		let closed = game.triggers.items.iter().any(|o| o.door_center() == Some(self.pos));
		if let DoorMesh::Frames(frames) = &self.mesh
			&& game.level.world == 2
		{
			let old = self.pose.frame;
			self.pose.frame = if !closed {
				frames.len()
			} else if let Some(bomb) = game.triggers.bombs.iter().find(|b| b.pos == self.pos && b.blast_age() >= 0.) {
				1 + (bomb.blast_age() * 32.) as usize
			} else {
				0
			};
			return old != self.pose.frame;
		}
		let changed = self.pose.update(closed, game.time, game.level.world);
		if changed && let DoorMesh::Animated { anchor, batch } = &mut self.mesh {
			*batch = animated(g, game.level.world, *anchor, self.pose.frame);
		}
		changed
	}
	pub fn mesh(&self) -> Option<&Batch> {
		match &self.mesh {
			DoorMesh::Frames(frames) => frames.get(self.pose.frame),
			DoorMesh::Animated { batch, .. } => batch.as_ref(),
		}
	}
}

fn shape(atlas: &image::ImageRGBA, world: usize, frame: usize) -> Geometry {
	let [left, top, _, _] = Sprite::Gate.rect(world, 0, frame, false).map(|p| p as i32);
	let (width, height, mid) = match world {
		0 => (129, 102, 61),
		1 => (127, 97, CANDY_PIVOTS[frame].0),
		2 => (96, 128, 48),
		_ => unreachable!("only the first three gates use the atlas"),
	};
	let depth = DEPTHS[world][frame];
	let front_y = if world == 1 { (depth - DEPTHS[world][0]) * 0.5 } else { 0. };
	let occupied = |x: i32, y: i32| {
		if !(0..width).contains(&x) || !(0..height).contains(&y) {
			return false;
		}
		let [r, g, b, a] = atlas.data[((y + top) * atlas.width + left + x) as usize];
		a > 127 && (world > 1 || (r | g | b) != 0)
	};
	let pos = |x: i32, y: i32| {
		let x = (x - mid) as f32 / 32.;
		match world {
			0 => {
				// Lean the painted face back slightly so it reads from above.
				let z = (94 - y) as f32 / 32.;
				Vec3f(x, -0.17 * z, z - 0.03)
			}
			1 => {
				// The first 22 rows of each Candy pose depict the top of
				// the icing. Fold them back over the chocolate face so the
				// final pose sits nearly flush with the ground.
				let top = CANDY_PIVOTS[frame].1;
				let icing = (top + 22 - y).clamp(0, 22) as f32 / 22.;
				let z = ((height - y) as f32 - 19. * icing) / 32.;
				Vec3f(x, front_y - depth * 0.94 * icing, z - 0.03)
			}
			_ => Vec3f(x, 0., (height - y) as f32 / 32. - 0.03),
		}
	};
	let uv = |x: i32, y: i32| Vec2f((left + x) as f32, (top + y) as f32);
	let back = |p: Vec3f| Vec3f(p.x, front_y - depth, p.z);
	let mut geo = Geometry::default();
	let mut face = |p: [Vec3f; 4], coords: [Vec2f; 4], normal: Vec3f| {
		for i in [0, 1, 2, 0, 2, 3] {
			// Give the exposed sides the same stone finish as the cliffs.
			let rim = world == 0 && normal.y == 0.;
			geo.0.push(Vertex {
				pos: p[i],
				normal,
				// Textured faces use the color channels for the atlas frame limits.
				color: if rim { rgb(0xffa05a) } else { Vec3f(left as f32, (left + width) as f32, 0.) },
				surface: if rim {
					Vec4f(Surface::Sandstone as u8 as f32, 0., 0., 0.)
				} else {
					Vec4f(Surface::Gate as u8 as f32, 0., coords[i].x, coords[i].y)
				},
			});
		}
	};
	for y in 0..height {
		let mut x = 0;
		while x < width {
			if !occupied(x, y) {
				x += 1;
				continue;
			}
			let a = x;
			while occupied(x, y) {
				x += 1;
			}
			let b = x;
			let front = [pos(a, y), pos(b, y), pos(b, y + 1), pos(a, y + 1)];
			let image = [uv(a, y), uv(b, y), uv(b, y + 1), uv(a, y + 1)];
			let front_normal = Vec3f::X.cross(front[3] - front[0]).norm();
			face(front, image, front_normal);
			face(front.map(back), image, -Vec3f::Y);
			for (edge, sample, normal) in [(a, a, -Vec3f::X), (b, b - 1, Vec3f::X)] {
				let p = pos(edge, y);
				let q = pos(edge, y + 1);
				face([p, q, back(q), back(p)], [uv(sample, y) + Vec2f::dup(0.5); 4], normal);
			}
			// Only bridge exposed horizontal steps between scanlines.
			for (neighbor, edge, n) in [(y - 1, y, Vec3f::Z), (y + 1, y + 1, -Vec3f::Z)] {
				let mut i = a;
				while i < b {
					if occupied(i, neighbor) {
						i += 1;
						continue;
					}
					let start = i;
					while i < b && !occupied(i, neighbor) {
						i += 1;
					}
					let p = pos(start, edge);
					let q = pos(i, edge);
					let u = uv(start, y) + Vec2f::Y * 0.5;
					let v = uv(i, y) + Vec2f::Y * 0.5;
					face([p, q, back(q), back(p)], [u, v, v, u], n);
				}
			}
		}
	}
	geo
}

#[test]
fn collapse_stops_on_rubble_and_resets_on_retry() {
	let mut pose = Pose::default();
	assert!(!pose.update(true, 1., 0));
	for frame in 1..DEPTHS[0].len() {
		let t = 2. + (frame - 1) as f32 * (5. / 32.);
		assert!(pose.update(false, t, 0));
		assert_eq!(pose.frame, frame);
		assert!(!pose.update(false, t, 0));
	}
	assert!(!pose.update(false, 50., 0));
	assert!(pose.update(true, 0., 0));
	assert_eq!(pose.frame, 0);
}

#[test]
fn candy_door_holds_each_pose_for_two_ticks_and_stays_open() {
	let mut pose = Pose::default();
	for (tick, frame) in [0, 0, 1, 1, 2, 2, 3, 3, 4, 4].into_iter().enumerate() {
		let changed = pose.update(false, 3. + tick as f32 / 32., 1);
		assert_eq!(changed, tick > 0 && tick % 2 == 0);
		assert_eq!(pose.frame, frame);
	}
	assert!(!pose.update(false, 60., 1));
	assert_eq!(pose.frame, 4);
	assert!(pose.update(true, 0., 1));
	assert_eq!(pose.frame, 0);
}

#[test]
fn truck_drives_clear_then_resets_on_retry() {
	let mut pose = Pose::default();
	let mut previous = f32::NEG_INFINITY;
	for tick in 0..TRUCK_TICKS {
		let time = 2. + tick as f32 / 32.;
		assert_eq!(pose.update(false, time, 4), tick > 0);
		assert_eq!(pose.frame, tick);
		assert!(!pose.update(false, time, 4));
		let truck = models::gallery::truck(tick as f32 / TRUCK_TICKS as f32);
		let mut lo = Vec3f::dup(f32::INFINITY);
		let mut hi = -lo;
		for tri in truck.triangles {
			let [a, b, c] = tri.map(|v| v.pos);
			assert!((b - a).cross(c - a).len_sqr() > 0.);
			for p in [a, b, c] {
				assert!(p.len_sqr().is_finite());
				lo = lo.min(p);
				hi = hi.max(p);
			}
		}
		assert!(lo.z.abs() < 0.02);
		if tick == 0 {
			assert!(lo.x < -1.31 && hi.x > 1.31 && lo.y < -1.1 && hi.y > 1.1);
		}
		if tick > 2 {
			assert!(lo.x > previous);
		}
		previous = lo.x;
		if tick == TRUCK_TICKS - 1 {
			assert!(lo.x > 3. && hi.z < 0.05);
		}
	}
	assert!(pose.update(false, 3., 4));
	assert_eq!(pose.frame, TRUCK_TICKS);
	assert!(!pose.update(false, 50., 4));
	assert!(pose.update(true, 0., 4));
	assert_eq!(pose.frame, 0);
}

#[test]
fn extruded_gates_have_solid_faces_and_textured_edges() {
	let atlas = image::DecodedImage::load_memory_png(include_bytes!("../../../../assets/mike/atlas.png")).unwrap().to_rgba();
	let gates = Gates::new(&atlas);
	for world in [0, 1] {
		let mut height = f32::INFINITY;
		for gate in &gates.worlds[world] {
			let top = gate.0.iter().map(|v| v.pos.z).fold(0., f32::max);
			assert!(top < height && top > 0.);
			height = top;
		}
	}
	// The last Candy pose must fit between the walls of the two-tile passage.
	let icing = &gates.worlds[1][4];
	assert!(icing.0.iter().all(|v| v.pos.x.abs() < 1. && v.pos.z < 0.2));
	// Intact gates are axis aligned. The fragments rotate on all three axes.
	for (world, frames) in gates.worlds.iter().enumerate() {
		for gate in &frames[..DEPTHS[world].len()] {
			for axis in [Vec3f::X, Vec3f::Y, Vec3f::Z] {
				assert!(gate.0.iter().any(|v| v.normal.dot(axis) > 0.98));
				assert!(gate.0.iter().any(|v| v.normal.dot(axis) < -0.98));
			}
		}
	}
	for gate in gates.worlds.iter().flatten() {
		let (triangles, remainder) = gate.0.as_chunks::<3>();
		assert!(remainder.is_empty());
		for tri in triangles {
			let a = tri[1].pos - tri[0].pos;
			let b = tri[2].pos - tri[0].pos;
			assert!(a.cross(b).dot(tri[0].normal).abs() > 0.);
			for v in tri {
				assert!((0.0..atlas.width as f32).contains(&v.surface.z));
				assert!((0.0..atlas.height as f32).contains(&v.surface.w));
			}
		}
	}
}
