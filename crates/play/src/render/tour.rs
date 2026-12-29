//! Geometry and the sun depth pass are cached for the shot. The aisle
//! also has a half-resolution mirrored pass under the shop tiles.
use super::*;
use crate::{
	models::{Mesh, tour},
	tour::{Intro, Scene, Shot},
};

shade::TVertex! {
	#[derive(Clone, Copy, Default, dataview::Pod)]
	#[repr(C)]
	struct Vertex {
		#[attrib(name="a_pos")] pos:Vec3f,
		#[attrib(name="a_normal")] normal:Vec3f,
		#[attrib(name="a_paint")] paint:Vec4f,
		#[attrib(name="a_surface")] surface:Vec3f,
	}
}

pub(super) struct Set {
	key: (Scene, usize),
	parts: Vec<Batch>,
	shadow: Texture,
}

fn bake(g: &mut dyn IGraphics, m: Mesh, offset: Vec3f, gray: bool) -> Batch {
	let mut data = Vec::with_capacity(m.triangles.len() * 3);
	for tri in m.triangles {
		let [a, b, c] = tri.map(|v| v.pos);
		let n = (b - a).cross(c - a);
		if n.len_sqr() < 1e-16 {
			continue;
		}
		let n = n.norm();
		data.extend(tri.map(|v| {
			let mut color = rgb(v.color);
			if gray {
				color = Vec3f::dup(color.dot(Vec3f(0.3, 0.58, 0.12))) * Vec3f(0.75, 0.76, 0.92);
			}
			Vertex {
				pos: v.pos + offset,
				normal: if v.normal == Vec3f::ZERO { n } else { v.normal },
				paint: color.vec4(if gray { 0. } else { v.glow }),
				surface: v.uv.vec3(v.finish as u8 as f32),
			}
		}));
	}
	Batch::new(g, &data, BufferUsage::Static)
}

impl Set {
	fn new(g: &mut dyn IGraphics, key: (Scene, usize), difficulty: Difficulty, sun: &dyn ShaderProgram) -> Self {
		let world = key.1 / AREAS_PER_WORLD;
		let mut parts = match key.0 {
			Scene::Map => tour::CENTERS
				.iter()
				.enumerate()
				.map(|(i, &p)| bake(g, tour::island(i, key.1), p, i >= difficulty.world_count() && i != world))
				.collect(),
			Scene::Aisle => vec![bake(g, tour::aisle(world), Vec3f::ZERO, false)],
		};
		let size = Vec2i::dup(2048);
		let shadow = target(g, size, TextureFormat::Depth24);
		let mut pass = g.begin(&BeginArgs { viewport: Bounds2::vec(size), depth: Some(&*shadow), ..Default::default() });
		shade::clear!(pass,depth:1.);

		for part in &parts {
			part.draw(&mut pass, sun, &[], true, BlendMode::Solid);
		}
		pass.end();
		if key.0 == Scene::Aisle {
			parts.push(bake(g, tour::floor_toy(world), Vec3f::ZERO, false));
		}
		Self { key, parts, shadow }
	}
}

impl Renderer {
	pub fn intro(&mut self, g: &mut dyn IGraphics, game: &Game, size: Vec2i, intro: Intro, paused: bool) {
		let shot = Shot::new(game, intro, size);
		let key = (intro.scene, shot.dest);
		if self.set.as_ref().is_none_or(|s| s.key != key) {
			self.set = Some(Set::new(g, key, game.difficulty(), &*self.mini_shadow));
		}
		self.targets(g, size);
		let stage = self.set.as_ref().unwrap();
		let targets = self.targets.as_mut().unwrap();
		let viewport = Bounds2::vec(size);
		let display = size.cast::<f32>();
		let mirror = &*targets.blur[0];
		let shop = intro.scene == Scene::Aisle;
		let toy = tour::toy_pose(game.level.world, intro.time);
		let uniforms = UniformFn(|set| {
			set.value("u_transform", &shot.transform);
			set.value("u_eye", &shot.eye);
			set.value("u_time", &intro.time);
			set.value("u_size", &display);
			set.value("u_shadow", &*stage.shadow);
		});
		let draw = |pass: &mut RenderPass<'_>, reflect: bool| {
			for (i, part) in stage.parts.iter().enumerate() {
				let dim = if shop || i == game.level.world { 0. } else { shot.focus * 0.89 };
				part.draw(
					pass,
					&*self.miniature,
					&[
						&uniforms,
						&UniformFn(|set| {
							set.value("u_reflect", &(reflect as i32));
							set.value("u_dim", &dim);
							let (offset, angle) = match (intro.scene, i) {
								(Scene::Aisle, 0) => (Vec3f::ZERO, 0.),
								(Scene::Aisle, _) => toy,
								(Scene::Map, _) => (shot.offset(i), 0.),
							};
							let (sin, cos) = angle.sin_cos();
							set.value("u_rotation", &Vec2f(cos, sin));
							set.value("u_offset", &offset);
						}),
					],
					true,
					BlendMode::Solid,
				);
			}
		};
		if shop {
			let extent = Vec2i(mirror.info().width, mirror.info().height);
			let depth = targets.reflection_depth.get_or_insert_with(|| target(g, extent, TextureFormat::Depth24));
			let mut pass = g.begin(&BeginArgs {
				viewport: Bounds2::vec(extent),
				color: &[mirror],
				depth: Some(&**depth),
				..Default::default()
			});
			shade::clear!(pass,color:Vec4f(0.15,0.11,0.28,1.),depth:1.);
			draw(&mut pass, true);
			pass.end();
		}
		let mut pass =
			g.begin(&BeginArgs { viewport, color: &[&*targets.scene], depth: Some(&*targets.depth), ..Default::default() });
		shade::clear!(pass,color:Vec4f(0.,0.,0.,1.),depth:1.);
		self.quad.draw(
			&mut pass,
			&*self.backdrop,
			BlendMode::Solid,
			&[
				&uniforms,
				&UniformFn(|set| {
					set.value("u_shop", &(shop as i32));
					set.value("u_toy", &toy.0);
					set.value("u_reflection", mirror);
				}),
			],
		);
		draw(&mut pass, false);
		pass.end();
		let mut ui = Ui::intermission(size);
		crate::hud::tour(&mut ui, game, intro, &shot, paused);
		self.finish(g, &ui, None);
	}
}
