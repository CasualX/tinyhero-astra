//! A small sun depth map follows the camera in discrete, texel-aligned steps.
use crate::{
	camera::Camera,
	gpu::*,
	models::{self, PropKind},
	themes::{self, Surface},
};
use cvmath::*;
use shade::*;
use thcore::Level;
mod banks;
mod billiards;
mod blocks;
mod boards;
mod cards;
mod gates;
mod letters;
mod mesas;
mod occlusion;
mod rails;
mod rounded;
pub use gates::Gates;

const CHUNK: usize = 16;
const SUN_SIZE: i32 = 2048;

shade::TVertex! {
	#[derive(Clone,Copy,Default,dataview::Pod)]
	#[repr(C)]
	struct Vertex {
		#[attrib(name="a_pos")]
		pos:Vec3f,
		#[attrib(name="a_normal")]
		normal:Vec3f,
		// Model RGB, tile ID, ground masks, or river velocity and bank mask.
		#[attrib(name="a_color")]
		color:Vec3f,
		// x terrain material or negated model finish, y glow or river heat, zw local UV
		#[attrib(name="a_surface")]
		surface:Vec4f,
	}
}

struct Library {
	styles: Vec<themes::Style>,
	letters: Vec<letters::Block>,
	tables: Vec<billiards::Table>,
	props: [(PropKind, models::Mesh); 7],
	details: [models::Mesh; 4],
	// Lamp intensity at shared terrain corners, including chunk boundaries.
	lights: Vec<f32>,
	dust: Vec<f32>,
}
impl Library {
	fn new(level: &Level) -> Self {
		use PropKind::*;
		let world = level.world;
		let map = &level.terrain;
		let mut lights = vec![0.0f32; (map.width + 1) * (map.height + 1)];
		let mut styles = Vec::with_capacity(map.tiles.len());
		for i in 0..map.tiles.len() {
			let (x, y) = (i % map.width, i / map.width);
			let style = themes::Tile::new(level, x, y).style();
			styles.push(style);
			// Gallery bumper lights share the same baked falloff as lamps.
			let bumper = world == 4 && style.side == 145;
			if !bumper && !matches!(style.detail, Some((Lamp, _))) {
				continue;
			}
			let lamp = Vec2f(x as f32 + 0.5, y as f32 + 0.5);
			for row in y.saturating_sub(2)..=(y + 3).min(map.height) {
				for col in x.saturating_sub(2)..=(x + 3).min(map.width) {
					let d2 = lamp.distance_sqr(Vec2f(col as f32, row as f32));
					let strength = &mut lights[row * (map.width + 1) + col];
					*strength = strength.max((1. - d2 / 6.25).max(0.).powi(2));
				}
			}
		}
		if world == 4 {
			rails::seal(level, &mut styles);
		}
		Self {
			lights,
			tables: if world == 4 { billiards::layout(level, &mut styles) } else { Vec::new() },
			letters: if world == 4 { letters::layout(map) } else { Vec::new() },
			dust: if world == 0 { mesas::dust(map) } else { Vec::new() },
			styles,
			props: [Tree, Rock, Crate, Lamp, Bush, Landmark, Fence].map(|kind| (kind, models::prop(world, kind))),
			details: [0, 1, 2, 3].map(|i| models::flora(world, i)),
		}
	}
	fn prop(&self, kind: PropKind) -> &models::Mesh {
		&self.props.iter().find(|(k, _)| *k == kind).unwrap().1
	}
}

#[derive(Default)]
struct Geometry(Vec<Vertex>, Vec<models::Contact>, Vec<models::Lamp>);
impl Geometry {
	fn place(&mut self, model: &models::Mesh, at: Vec3f, angle: f32, scale: f32) {
		let (s, c) = angle.sin_cos();
		let transform = |p: Vec3f| at + Vec3f(c * p.x - s * p.y, s * p.x + c * p.y, p.z) * scale;
		self.2.extend(model.lanterns.iter().map(|l| models::Lamp { center: transform(l.center), color: l.color }));
		self.1.extend(model.contacts.iter().map(|v| models::Contact {
			center: transform(v.center),
			radius: v.radius * scale,
			opacity: v.opacity,
		}));
		let first = self.0.len();
		for tri in &model.triangles {
			let pos = tri.map(|v| transform(v.pos));
			let mut normal = (pos[1] - pos[0]).cross(pos[2] - pos[0]).norm();
			if normal.dot(crate::camera::BACK) < 0. {
				normal = -normal;
			}
			for (v, pos) in tri.iter().zip(pos) {
				let n = v.normal;
				let normal = if n == Vec3f::ZERO { normal } else { Vec3f(c * n.x - s * n.y, s * n.x + c * n.y, n.z) };
				let surface = Vec4f(-(v.finish as u8 as f32), v.glow, v.uv.x, v.uv.y);
				self.0.push(Vertex { pos, normal, color: rgb(v.color), surface });
			}
		}
		occlusion::bake(&mut self.0[first..]);
	}
	fn tile(&mut self, pos: [Vec3f; 4], material: Surface, color: Vec3f, light: [f32; 4]) {
		self.tile_corners(pos, material, [color; 4], light);
	}
	fn tile_corners(&mut self, pos: [Vec3f; 4], material: Surface, colors: [Vec3f; 4], light: [f32; 4]) {
		let normal = (pos[1] - pos[0]).cross(pos[3] - pos[0]).norm();
		let normal = if material == Surface::Bevel && normal.z < 0. && pos[0].z != pos[2].z { -normal } else { normal };
		let uv = [Vec2f::ZERO, Vec2f::X, Vec2f::dup(1.), Vec2f::Y];
		for i in [0, 1, 2, 0, 2, 3] {
			let surface = Vec4f(material as u8 as f32, light[i], uv[i].x, uv[i].y);
			self.0.push(Vertex { pos: pos[i], color: colors[i], normal, surface });
		}
	}

	/// Scenery outside the map belongs to the nearest perimeter chunk.
	/// Extend only exposed edges, never adding cells to the simulation.
	fn surround(&mut self, level: &Level, library: &Library, x: usize, y: usize) {
		let map = &level.terrain;
		let w = map.width;
		let h = map.height;
		let x1 = (x + CHUNK).min(w);
		let y1 = (y + CHUNK).min(h);
		let mut rng = urandom::seeded((x + y * w) as u64);
		let ground = [themes::SOIL as usize, 52, 61, 1, 62][level.world];
		let color = Vec3f(map.attributes[ground].image as f32, ground as f32, 0.);
		let mut edge = |a: Vec2f, b: Vec2f, outward: Vec2f, first: bool, last: bool| {
			let tangent = (b - a).norm();
			let extension = 42.;
			let start = a - tangent * if first { extension } else { 0. };
			let end = b + tangent * if last { extension } else { 0. };
			let far = outward * extension;
			// A lower shelf catches shadows and silhouettes at the edge.
			let mut plane = [start, end, end + far, start + far];
			if tangent.cross(outward) < 0. {
				plane.reverse();
			}
			self.tile(plane.map(|p| p.vec3(-1.6)), Surface::Outskirts, color, [0.; 4]);
			let count = ((b - a).len() / 4.).ceil() as usize;
			for i in 0..count {
				let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
				let pos = p + outward * rng.uniform(2.4..5.5);
				let kind = if rng.chance(0.52) { PropKind::Bush } else { PropKind::Tree };
				self.place(library.prop(kind), pos.vec3(-1.66), rng.uniform(-0.3..0.3), rng.uniform(1.05..1.7));
			}
		};
		let a = Vec2f(x as f32, y as f32);
		let b = Vec2f(x1 as f32, y1 as f32);
		if y == 0 {
			edge(a, Vec2f(b.x, a.y), -Vec2f::Y, x == 0, x1 == w);
		}
		if y1 == h {
			edge(Vec2f(a.x, b.y), b, Vec2f::Y, x == 0, x1 == w);
		}
		if x == 0 {
			edge(a, Vec2f(a.x, b.y), -Vec2f::X, false, false);
		}
		if x1 == w {
			edge(Vec2f(b.x, a.y), b, Vec2f::X, false, false);
		}
	}

	fn chunk(&mut self, level: &Level, library: &Library, x0: usize, y0: usize) -> Option<f32> {
		let mut reflection_plane = None;
		let map = &level.terrain;
		let mut rng = urandom::seeded((level.world * 1_000_000 + y0 * map.width + x0) as u64);
		// A block belongs to the chunk containing its northwest corner.
		for block in &library.letters {
			if (x0..x0 + CHUNK).contains(&block.x) && (y0..y0 + CHUNK).contains(&block.y) {
				block.build(self, level);
			}
		}
		for table in &library.tables {
			table.build(self, x0, y0);
		}
		let mut decoration = models::Mesh::default();
		if level.world == 4 {
			self.gallery_displays(level, x0, y0);
		}
		for y in y0..(y0 + CHUNK).min(map.height) {
			for x in x0..(x0 + CHUNK).min(map.width) {
				let t = themes::Tile::new(level, x, y);
				let style = library.styles[y * map.width + x];
				let height = style.height;
				let surface = themes::surface(level.world, style.top, map.attributes[style.top as usize].bits);
				if surface == Surface::Ice {
					reflection_plane = Some(map.floor.patch(x, y).center() + height);
				} else if level.world == 4 && matches!(style.top, 319 | 320 | 603..=851) {
					// The track artwork includes pieces of the checker floor.
					// Reflect about the tiles below the raised conductor.
					reflection_plane = Some(0.);
				}
				let p = Vec2f(x as f32, y as f32);
				let center = p + Vec2f::dup(0.5);
				let corners = [p, p + Vec2f::X, p + Vec2f::dup(1.), p + Vec2f::Y];
				let light = corners.map(|p| library.lights[p.y as usize * (map.width + 1) + p.x as usize]);
				blocks::Block { tile: t, library, corners, light }.build(self, style, surface);
				if level.world == 4
					&& let Some(deck) = cards::Deck::at(t.id)
				{
					deck.build(self, t);
				}

				decoration.clear();
				t.decorate(style, &mut decoration);
				if !decoration.triangles.is_empty() {
					self.place(&decoration, center.vec3(map.height(center)), 0., 1.);
				}
				if let Some((kind, scale)) = style.detail {
					self.place(
						library.prop(kind),
						center.vec3(map.height(center) + height - 0.04),
						rng.uniform(-0.2..0.2),
						scale,
					);
				} else if (surface == Surface::Ground
					|| surface == Surface::Blend && !(level.world == 1 && t.bits & thcore::TileAttr::FRICTION != 0))
					&& style.top == t.id
					&& height == 0.
					&& decoration.triangles.is_empty()
					&& rng.chance(0.026)
				{
					let pos = p + Vec2f(rng.uniform(0.12..0.88), rng.uniform(0.12..0.88));
					let k = *rng.choose(&[0, 0, 1, 2, 2, 3]).unwrap();
					self.place(
						&library.details[k],
						pos.vec3(map.height(pos)),
						rng.uniform(0.0..std::f32::consts::TAU),
						rng.uniform(0.53..1.15),
					);
				}
			}
		}
		reflection_plane
	}
}
struct Chunk {
	center: Vec2f,
	bounds: Bounds3f,
	reflection_plane: Option<f32>,
	mesh: Batch,
}
impl Chunk {
	fn in_view(&self, cam: &Camera, mirror: Option<f32>) -> bool {
		let mut bounds = self.bounds;
		if let Some(z) = mirror {
			// A tall prop can be off screen while its reflection is visible.
			bounds.mins.z = 2. * z - self.bounds.maxs.z;
			bounds.maxs.z = 2. * z - self.bounds.mins.z;
		}
		cam.visible_bounds(bounds)
	}
	fn visible(&self, center: Vec2f, extent: Vec2f) -> bool {
		let margin = CHUNK as f32 * 0.5 + 5.;
		let d = self.center - center;
		d.x.abs() < extent.x + margin && d.y.abs() < extent.y + margin
	}
}

pub fn shadow_center(cam: &Camera) -> Vec2f {
	let p = cam.center / 16.;
	Vec2f(p.x.round(), p.y.round()) * 16.
}

pub struct Landscape {
	pub world: usize,
	pub area: usize,
	pub buoys: Vec<Vec2f>,
	pub contacts: Vec<models::Contact>,
	pub lanterns: Vec<models::Lamp>,
	pub shadow: Texture,
	pub shadow_center: Vec2f,
	chunks: Vec<Chunk>,
	cliffs: Option<Batch>,
	doors: Vec<gates::Door>,
}
impl Landscape {
	pub fn lighting(&self) -> &'static crate::lighting::LightingProfile {
		&crate::lighting::LIGHTING[self.world]
	}

	pub fn bake(g: &mut dyn IGraphics, level: &Level, gates: &Gates) -> Self {
		let library = Library::new(level);
		let mut chunks = Vec::new();
		let mut contacts = Vec::new();
		let mut lanterns = Vec::new();
		let scenery = &level.terrain.scenery;
		let mesas = mesas::Mesas::bake(&level.terrain);
		let cliffs = (!mesas.caps.0.is_empty()).then(|| Batch::new(g, &mesas.caps.0, BufferUsage::Static));
		let mut walls = mesas.walls.into_iter();
		let mut models = std::collections::BTreeMap::new();
		for y in (0..level.terrain.height).step_by(CHUNK) {
			for x in (0..level.terrain.width).step_by(CHUNK) {
				let mut geometry = walls.next().unwrap();
				let reflection_plane = geometry.chunk(level, &library, x, y);
				geometry.surround(level, &library, x, y);
				let in_chunk = |p: Vec2f| (x..x + CHUNK).contains(&(p.x as usize)) && (y..y + CHUNK).contains(&(p.y as usize));
				for &(p, figure) in &scenery.ice_sculptures {
					if in_chunk(p) {
						geometry.place(&models::candy::sculpture(figure), p.vec3(level.height(p)), 0., 1.);
					}
				}
				for book in &scenery.books {
					let p = book.center;
					if in_chunk(p) {
						geometry.place(&models::fairy::storybook(book), p.vec3(level.height(p)), book.rotation, 1.);
					}
				}
				for gun in &scenery.cannons {
					let p = gun.center;
					if in_chunk(p) {
						geometry.place(&models::fairy::cannon::artillery(gun), p.vec3(level.height(p)), 0., 1.);
					}
				}
				for tent in &scenery.tents {
					let p = tent.center;
					if in_chunk(p) {
						geometry.place(library.prop(PropKind::Landmark), p.vec3(level.height(p)), 0., thcore::Tent::SCALE);
					}
				}
				for prop in &scenery.props {
					if in_chunk(prop.pos.xy()) {
						let model = models.entry(&prop.kind).or_insert_with(|| models::jurassic::summit(&prop.kind));
						geometry.place(model, prop.pos, prop.rotation, prop.scale);
					}
				}
				let center = Vec2f(x as f32, y as f32) + Vec2f::dup(CHUNK as f32 * 0.5);
				contacts.append(&mut geometry.1);
				lanterns.append(&mut geometry.2);
				// Include overhanging models and scenery extending past the map edge.
				let bounds = geometry.0.iter().map(|v| v.pos).collect();
				chunks.push(Chunk { center, bounds, reflection_plane, mesh: Batch::new(g, &geometry.0, BufferUsage::Static) });
			}
		}
		let shadow = target(g, Vec2i::dup(SUN_SIZE), TextureFormat::Depth24);
		Self {
			doors: gates.place(g, level),
			world: level.world,
			area: level.area,
			buoys: if level.world == 4 { themes::gallery::buoys(level) } else { Vec::new() },
			contacts,
			lanterns,
			chunks,
			cliffs,
			shadow,
			shadow_center: Vec2f::dup(f32::INFINITY),
		}
	}

	pub fn prepare(&mut self, g: &mut dyn IGraphics, cam: &Camera, shader: &dyn ShaderProgram, game: &thcore::Game) {
		let center = shadow_center(cam);
		let mut dirty = false;
		for door in &mut self.doors {
			dirty |= door.update(g, game);
		}
		if !dirty && self.shadow_center == center {
			return;
		}
		self.shadow_center = center;
		let mut pass = g.begin(&BeginArgs {
			viewport: Bounds2::vec(Vec2i::dup(SUN_SIZE)),
			depth: Some(&*self.shadow),
			..Default::default()
		});
		shade::clear!(pass,depth:1.);
		let uniforms = UniformFn(|set| {
			set.value("u_shadow_center", &center);
			set.value("u_sun_slope", &self.lighting().slope);
		});
		if let Some(batch) = &self.cliffs {
			batch.draw(&mut pass, shader, &[&uniforms], true, BlendMode::Solid);
		}
		for chunk in &self.chunks {
			if chunk.visible(center, Vec2f::dup(32.)) {
				chunk.mesh.draw(&mut pass, shader, &[&uniforms], true, BlendMode::Solid);
			}
		}
		for door in &self.doors {
			if let Some(mesh) = door.mesh()
				&& door.pos.distance_sqr(center) < 48. * 48.
			{
				mesh.draw(&mut pass, shader, &[&uniforms], true, BlendMode::Solid);
			}
		}
		pass.end();
	}

	pub fn reflection_plane(&self, cam: &Camera) -> Option<f32> {
		self.chunks.iter().find(|chunk| chunk.reflection_plane.is_some() && chunk.in_view(cam, None))?.reflection_plane
	}

	pub fn draw(
		&self,
		pass: &mut RenderPass<'_>,
		cam: &Camera,
		shader: &dyn ShaderProgram,
		uniforms: &dyn UniformVisitor,
		mirror: Option<f32>,
	) {
		for door in &self.doors {
			if let Some(mesh) = door.mesh()
				&& cam.visible(door.pos.vec3(1.), 4.)
			{
				mesh.draw(pass, shader, &[uniforms], true, BlendMode::Solid);
			}
		}
		if let Some(batch) = &self.cliffs {
			batch.draw(pass, shader, &[uniforms], true, BlendMode::Solid);
		}
		for chunk in &self.chunks {
			if chunk.in_view(cam, mirror) {
				chunk.mesh.draw(pass, shader, &[uniforms], true, BlendMode::Solid);
			}
		}
	}
}

#[test]
fn chunks_preserve_every_map_cell() {
	let maps = include_bytes!("../../../assets/mike/maps.bin");
	let mut geometry = Geometry::default();
	for world in 0..thcore::WORLD_COUNT {
		for area in 0..thcore::AREAS_PER_WORLD {
			let level = Level::decode(maps, world, area).unwrap();
			let library = Library::new(&level);
			let map = &level.terrain;
			for (i, style) in library.styles.iter().enumerate() {
				let tile = themes::Tile::new(&level, i % map.width, i / map.width);
				assert!(
					style.height <= 0.3 || tile.bits & 15 == 15 || tile.is_false_wall(),
					"raised wall on traversable tile {world}/{area} at {}, {}",
					tile.x,
					tile.y
				);
			}
			let mut plane = None;
			let mut lanterns = 0;
			let mut coverage = vec![0u8; map.tiles.len()];
			let mut extra = vec![0u8; map.tiles.len()];
			for y in (0..map.height).step_by(CHUNK) {
				for x in (0..map.width).step_by(CHUNK) {
					geometry.0.clear();
					geometry.1.clear();
					geometry.2.clear();
					let mirror = geometry.chunk(&level, &library, x, y);
					lanterns += geometry.2.len();
					assert!(geometry.2.iter().all(|l| l.center.len_sqr().is_finite() && l.color != 0));
					plane = plane.or(mirror);
					for face in geometry.0.as_chunks::<3>().0 {
						let v = face[0];
						assert!(
							v.normal.len_sqr().is_finite() && v.normal.len_sqr() > 0.95,
							"invalid normal {world}/{area} {:?}",
							v.pos
						);
						if v.surface.x <= 0. {
							assert!(face.iter().all(|p| p.surface.x == v.surface.x && p.surface.len_sqr().is_finite()));
							continue;
						}
						if v.surface.x == Surface::Letter as u8 as f32 || v.surface.x == Surface::Card as u8 as f32 {
							assert_eq!(world, 4);
							assert!(
								face.iter()
									.all(|p| p.surface.z >= 0. && p.surface.z <= 1. && p.surface.w >= 0. && p.surface.w <= 1.)
							);
							continue;
						}
						// All reflective tiles must share the renderer's mirror plane.
						if v.surface.x == Surface::Ice as u8 as f32 {
							assert_eq!(world, 1);
							assert_eq!(mirror, plane);
							assert!(face.iter().all(|p| Some(p.pos.z) == mirror), "off-plane ice {world}/{area} {:?}", v.pos);
						}
						if world == 4
							&& v.surface.x == Surface::Art as u8 as f32
							&& matches!(v.color.y as u16, 319 | 320 | 603..=851)
						{
							// The checker under an elevated letter block may sit
							// above the main floor. Only the ground reflects.
							assert_eq!(mirror, Some(0.));
							assert_eq!(mirror, plane);
						}
						match v.surface.x as u8 {
							3 | 4 | 10 | 11 | 15 | 18 => continue, // vertical faces and bevels
							_ => {}
						}
						// At an inside corner a rounded cap can extend into the
						// adjacent cell. Use the local UV to recover its center.
						let center = if v.surface.x == Surface::Cushion as u8 as f32
							|| world == 3 && matches!(v.color.y as u16, themes::circus::STAGE | themes::circus::ROOF)
						{
							v.pos + Vec3f(0.5 - v.surface.z, 0.5 - v.surface.w, 0.)
						} else {
							(face[0].pos + face[1].pos + face[2].pos) / 3.
						};
						let i = center.y as usize * map.width + center.x as usize;
						let patch = map.floor.at(center.xy());
						if (patch.cover == thcore::Cover::Tunnel && center.z > patch.center() + 1.)
							|| (patch.cover == thcore::Cover::Span && center.z < 1.)
						{
							extra[i] += 1;
							continue;
						}
						let id = if map.scenery.rail_cut(i).is_some() && v.pos.z > patch.center() {
							82 // The clipped cell has a checker triangle and a raised pink triangle.
						} else {
							library.styles[i].top
						};
						let slow = map.attributes[(map.tiles[i] & 0x7ff) as usize].bits & thcore::TileAttr::FRICTION != 0;
						let seep = v.surface.x == Surface::TarSeep as u8 as f32;
						assert_eq!(seep, world == 0 && slow);
						if v.surface.x == Surface::Cushion as u8 as f32 {
							assert!(themes::surface(world, id, 0) == Surface::Cushion);
							let tile = themes::Tile::new(&level, i % map.width, i / map.width);
							let fabric = themes::circus::fabric(tile);
							assert!(face.iter().all(|v| v.color == fabric));
						} else if v.surface.x == Surface::Chocolate as u8 as f32 {
							assert_eq!(world, 1);
							assert!(level.pool(i as i32 % map.width as i32, (i / map.width) as i32));
							assert!(face.iter().all(|v| v.pos.z == themes::CHOCOLATE_WATERLINE && v.color.xy().len() <= 7.5));
						} else if v.surface.x == Surface::Blend as u8 as f32 || seep {
							let [base, overlay] = themes::ground_pair(world).unwrap();
							assert!(id == base || id == overlay);
							assert_ne!(v.color.y as u16 & 16, 0);
							assert_eq!(v.color.x as u16 & 16 != 0, id == overlay);
						} else {
							assert_eq!(v.color.y as u16, id);
							assert_eq!(v.color.x as u16, map.attributes[id as usize].image);
						}
						coverage[i] += 1;
					}
				}
			}
			assert_eq!(lanterns > 0, matches!(world, 2..=4), "unexpected lantern coverage in {world}/{area}");
			for (i, count) in coverage.into_iter().enumerate() {
				// Each cushion has a skirt, five rounded bands and a top fan.
				let surface = themes::surface(world, library.styles[i].top, 0);
				let tile = themes::Tile::new(&level, i % map.width, i / map.width);
				let expected = if surface == Surface::Cushion {
					20 + 5 * 32 + 16
				} else if world == 1 && tile.bits & thcore::TileAttr::FRICTION != 0 && themes::Caramel::new(tile).tapered() {
					4 * 4 * 2
				} else {
					2
				};
				assert_eq!(count, expected, "missing or duplicated tile in {world}/{area} cell {i}");
			}
			for (i, count) in extra.into_iter().enumerate() {
				let patch = map.floor.patch(i % map.width, i / map.width);
				assert_eq!(
					count,
					match patch.cover {
						thcore::Cover::Open => 0,
						thcore::Cover::Tunnel if world == 0 => 0, // Part of the mesa mesh.
						_ => 2,
					},
					"wrong cover in {world}/{area} cell {i}"
				);
			}
		}
	}
}
