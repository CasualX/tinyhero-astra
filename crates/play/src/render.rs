use crate::{
	actors,
	camera::Camera,
	gpu::*,
	landscape::{Gates, Landscape},
	ui::Ui,
};
use cvmath::*;
use shade::*;
use thcore::*;

// Shared by the scene lighting, sprite halos and final bloom pass.
pub(super) const GLOW_STRENGTH: f32 = 0.25;

mod tour;

struct Targets {
	size: Vec2i,
	scene: Texture,
	depth: Texture,
	output: Texture,
	blur: [Texture; 4],
	reflection_depth: Option<Texture>,
}
impl Targets {
	fn new(g: &mut dyn IGraphics, size: Vec2i) -> Self {
		Self {
			size,
			scene: target(g, size, TextureFormat::RGBA8),
			depth: target(g, size, TextureFormat::Depth24),
			output: target(g, size, TextureFormat::SRGBA8),
			reflection_depth: None,
			blur: [2, 4, 8, 16].map(|n| target(g, Vec2i((size.x / n).max(1), (size.y / n).max(1)), TextureFormat::RGBA8)),
		}
	}
}
pub struct Renderer {
	scene: Program,
	prepass: Program,
	miniature: Program,
	mini_shadow: Program,
	backdrop: Program,
	set: Option<tour::Set>,
	actors: Program,
	instances: Program,
	models: actors::ModelBuffers,
	shadow: Program,
	reflect_props: Program,
	reflect_actors: Program,
	reflect_instances: Program,
	lens: Program,
	ui: Program,
	quad: d2::PostProcessQuad,
	atlas: Texture,
	tiles: Texture,
	map: Landscape,
	gates: Gates,
	targets: Option<Targets>,
}

impl Renderer {
	pub fn new(g: &mut dyn IGraphics, game: &Game, atlas: &[u8], tiles: &[u8]) -> Self {
		let mut sources = shade::shader_interface!(files{
			"miniature"=>include_str!("miniature.glsl"),
			"backdrop"=>include_str!("backdrop.glsl"),
			"scene"=>include_str!("landscape.glsl"),
			"pixelart.glsl"=>include_str!("pixelart.glsl"),
			"grain.glsl"=>include_str!("grain.glsl"),
			"lighting.glsl"=>include_str!("lighting.glsl"),
			"canopy.glsl"=>include_str!("canopy.glsl"),
			"stage_light.glsl"=>include_str!("stage_light.glsl"),
			"gallery_light.glsl"=>include_str!("gallery_light.glsl"),
			"gallery.glsl"=>include_str!("gallery.glsl"),
			"plaza_light.glsl"=>include_str!("plaza_light.glsl"),
			"candy_light.glsl"=>include_str!("candy_light.glsl"),
			"carnival_light.glsl"=>include_str!("carnival_light.glsl"),
			"ice.glsl"=>include_str!("ice.glsl"),
			"castle.glsl"=>include_str!("castle.glsl"),
			"circus.glsl"=>include_str!("circus.glsl"),
			"playing_card.glsl"=>include_str!("playing_card.glsl"),
			"sand.glsl"=>include_str!("sand.glsl"),
			"hydrant.glsl"=>include_str!("hydrant.glsl"),
			"actors"=>include_str!("actors.glsl"),
			"blast.glsl"=>include_str!("blast.glsl"),
			"shadow"=>include_str!("shadow.glsl"),
			"reflection"=>include_str!("reflection.glsl"),
			"lens"=>include_str!("lens.glsl"),
			"ui"=>include_str!("ui.glsl"),
		});
		let image = image::DecodedImage::load_memory_png(atlas).expect("Invalid sprite atlas").to_rgba();
		let gates = Gates::new(&image);
		let atlas = load_texture(g, image, crate::sprites::ATLAS_SIZE);
		let tiles = load_texture(g, image::DecodedImage::load_memory_png(tiles).expect("Invalid tile atlas").to_rgba(), 2048);
		let shadow = g.shader_compile(&mut sources, "shadow", &[]);
		let map = Landscape::bake(g, &game.level, &gates);
		Self {
			atlas,
			gates,
			tiles,
			map,
			shadow,
			targets: None,
			set: None,
			mini_shadow: g.shader_compile(&mut sources, "shadow", &[ShaderDefine { name: "MINI", value: None }]),
			miniature: g.shader_compile(&mut sources, "miniature", &[]),
			backdrop: g.shader_compile(&mut sources, "backdrop", &[]),
			reflect_props: g.shader_compile(&mut sources, "reflection", &[]),
			reflect_actors: g.shader_compile(&mut sources, "reflection", &[ShaderDefine { name: "ACTORS", value: None }]),
			reflect_instances: g.shader_compile(
				&mut sources,
				"reflection",
				&[ShaderDefine { name: "ACTORS", value: None }, ShaderDefine { name: "INSTANCED", value: None }],
			),
			prepass: g.shader_compile(&mut sources, "shadow", &[ShaderDefine { name: "PREPASS", value: None }]),
			scene: g.shader_compile(&mut sources, "scene", &[]),
			actors: g.shader_compile(&mut sources, "actors", &[]),
			instances: g.shader_compile(&mut sources, "actors", &[ShaderDefine { name: "INSTANCED", value: None }]),
			models: actors::ModelBuffers::default(),
			lens: g.shader_compile(&mut sources, "lens", &[]),
			ui: g.shader_compile(&mut sources, "ui", &[]),
			quad: d2::PostProcessQuad::create(g),
		}
	}
	fn targets(&mut self, g: &mut dyn IGraphics, size: Vec2i) {
		if self.targets.as_ref().is_none_or(|t| t.size != size) {
			self.targets = Some(Targets::new(g, size));
		}
	}
	pub fn draw(&mut self, g: &mut dyn IGraphics, game: &Game, cam: &Camera, ui: &Ui, firing: bool) {
		self.set = None;
		if self.map.world != game.level.world || self.map.area != game.level.area {
			self.map = Landscape::bake(g, &game.level, &self.gates);
		}
		self.map.prepare(g, cam, &*self.shadow, game);
		let size = Vec2i(cam.size.x as i32, cam.size.y as i32);
		self.targets(g, size);
		let targets = self.targets.as_mut().unwrap();
		let actors = actors::prepare(g, game, cam, &self.map, firing, &mut self.models);
		// The first half-size blur buffer is idle until the scene is complete.
		// Reuse it for the mirror, with its own depth test for overlapping props.
		let reflection = &*targets.blur[0];
		if let Some(plane) = self.map.reflection_plane(cam) {
			let info = reflection.info();
			let extent = Vec2i(info.width, info.height);
			let depth = targets.reflection_depth.get_or_insert_with(|| target(g, extent, TextureFormat::Depth24));
			let mut pass = g.begin(&BeginArgs {
				viewport: Bounds2::vec(extent),
				color: &[reflection],
				depth: Some(&**depth),
				..Default::default()
			});
			shade::clear!(pass,color:Vec4f::ZERO,depth:1.);
			let uniforms = UniformFn(|set| {
				set.value("u_transform", &cam.transform);
				set.value("u_plane", &plane);
				set.value("u_sun_slope", &self.map.lighting().slope);
				set.value("u_world", &(self.map.world as i32));
				set.value("u_tiles", &*self.tiles);
			});
			self.map.draw(&mut pass, cam, &*self.reflect_props, &uniforms, Some(plane));
			actors.reflect(
				&mut pass,
				&*self.reflect_actors,
				&*self.reflect_instances,
				&UniformFn(|set| {
					set.value("u_transform", &cam.transform);
					set.value("u_plane", &plane);
					set.value("u_atlas", &*self.atlas);
				}),
			);
			pass.end();
		}
		let viewport = Bounds2::vec(size);
		// Resolve opaque terrain depth first so hidden surfaces skip the
		// procedural materials, shadow filtering and world lighting.
		let mut pass = g.begin(&BeginArgs { viewport, depth: Some(&*targets.depth), ..Default::default() });
		shade::clear!(pass,depth:1.);
		self.map.draw(&mut pass, cam, &*self.prepass, &UniformFn(|set| set.value("u_transform", &cam.transform)), None);
		pass.end();
		let mut pass =
			g.begin(&BeginArgs { viewport, color: &[&*targets.scene], depth: Some(&*targets.depth), ..Default::default() });
		shade::clear!(pass,color:Vec4f(0.045,0.03,0.082,1.));
		let player = game.player.pos;
		let light = self.map.lighting();
		let flash = game.player.aim * 0.68;
		let uniforms = UniformFn(|set| {
			set.value("u_glow_strength", &GLOW_STRENGTH);
			set.value("u_sun_slope", &light.slope);
			set.value("u_softness", &light.softness);
			set.value("u_ambient", &light.ambient);
			set.value("u_direct", &light.direct);
			set.value("u_lamp", &light.lamp);
			set.value("u_mist", &light.mist);
			set.value("u_blast_light", &actors.blast_light);
			set.value("u_flash", &Vec3f(flash.x, flash.y, game.player.muzzle_flash()));
			set.value("u_transform", &cam.transform);
			set.value("u_eye", &cam.eye);
			set.value("u_distance", &cam.distance);
			set.value("u_shadow", &*self.map.shadow);
			set.value("u_time", &game.time);
			set.value("u_tiles", &*self.tiles);
			set.value("u_reflection", reflection);
			set.value("u_viewport", &cam.size);
			set.value("u_atlas", &*self.atlas);
			set.value("u_shadow_center", &self.map.shadow_center);
			set.value("u_velocity", &game.player.velocity());
			set.value("u_player", &player.vec3(game.player_height() + 0.75));
			set.value("u_world", &(self.map.world as i32));
		});
		self.map.draw(&mut pass, cam, &*self.scene, &uniforms, None);
		actors.draw(&mut pass, cam, &*self.actors, &*self.instances, &*self.atlas, &self.map);
		pass.end();
		self.finish(g, ui, Some((game, cam)));
	}

	fn finish(&self, g: &mut dyn IGraphics, ui: &Ui, play: Option<(&Game, &Camera)>) {
		let targets = self.targets.as_ref().unwrap();
		let size = targets.size;
		let viewport = Bounds2::vec(size);
		let lens = |pass: &mut RenderPass<'_>, source: &dyn Texture2D, stage: i32| {
			let texture = |i: usize| if stage < 0 { &*targets.blur[i] } else { &*targets.scene };
			self.quad.draw(
				pass,
				&*self.lens,
				BlendMode::Solid,
				&[&UniformFn(|set| {
					set.value("u_source", source);
					set.value("u_pass", &stage);
					set.value("u_soft", texture(0));
					set.value("u_glow", texture(2));
					set.value("u_halo", texture(3));
					if let Some((game, cam)) = play {
						let light = self.map.lighting();
						set.value("u_glow_strength", &(GLOW_STRENGTH * light.bloom));
						set.value("u_saturation", &light.saturation);
						set.value("u_damage", &((game.player.invulnerable - 1.) * 3.).clamp(0., 1.));
						set.value("u_world", &(self.map.world as i32));
						set.value("u_camera", &Vec4f(cam.center.x, cam.center.y, cam.extent.x, cam.extent.y));
						set.value("u_distance", &cam.distance);
						set.value("u_time", &game.time);
					} else {
						set.value("u_glow_strength", &GLOW_STRENGTH);
					}
					set.value("u_depth", &*targets.depth);
					set.value("u_clip", &Vec2f(crate::camera::NEAR, crate::camera::FAR));
				})],
			);
		};
		let mut source = &*targets.scene;
		for (i, dest) in targets.blur.iter().enumerate() {
			let info = dest.info();
			let mut pass = g.begin(&BeginArgs {
				viewport: Bounds2::vec(Vec2i(info.width, info.height)),
				color: &[&**dest],
				..Default::default()
			});
			lens(&mut pass, source, i as i32);
			pass.end();
			source = &**dest;
		}
		let mut pass = g.begin(&BeginArgs { viewport, color: &[&*targets.output], ..Default::default() });
		lens(&mut pass, &*targets.scene, if play.is_some() { -1 } else { -2 });
		ui.render(&mut pass, &*self.ui, size, &*self.atlas);
		pass.end();
		self.present(g);
	}

	pub fn present(&self, g: &mut dyn IGraphics) {
		let targets = self.targets.as_ref().unwrap();
		g.present(&*targets.output, Bounds2::vec(targets.size));
	}
}

fn load_texture(g: &mut dyn IGraphics, image: image::ImageRGBA, size: i32) -> Texture {
	assert_eq!((image.width, image.height), (size, size));
	g.texture2d(
		&Texture2DInfo {
			width: image.width,
			height: image.height,
			format: TextureFormat::RGBA8,
			props: TextureProps { filter_min: TextureFilter::Linear, filter_mag: TextureFilter::Linear, ..Default::default() },
		},
		dataview::bytes(image.data.as_slice()),
	)
}
