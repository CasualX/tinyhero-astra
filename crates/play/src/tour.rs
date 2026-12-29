//! Between areas the simulation stays at tick zero. The map and shop window
//! each run for the duration of their own one-shot cue, even without audio.
use crate::models::tour::{CENTERS, station};
use cvmath::*;
use std::f32::consts::PI;
use thcore::{AREAS_PER_WORLD, Game, WORLD_COUNT};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Scene {
	Map,
	Aisle,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Prompt {
	None,
	Continue,
	Erase,
}

#[derive(Clone, Copy)]
pub(super) struct Intro {
	pub prompt: Prompt,
	pub scene: Scene,
	pub time: f32,
	pub duration: f32,
}

impl Intro {
	pub fn map(game: &Game) -> Self {
		const LENGTH: [f32; WORLD_COUNT] = [10.946, 8.823, 9.825, 9.764, 10.134];
		Self { prompt: Prompt::None, scene: Scene::Map, time: 0., duration: LENGTH[game.level.world] }
	}

	pub fn advance(mut self, dt: f32, skip: bool, area: usize) -> Option<Self> {
		self.time += dt;
		if !skip && self.time < self.duration {
			return Some(self);
		}
		(self.scene == Scene::Map && area == 0).then_some(Self {
			prompt: Prompt::None,
			scene: Scene::Aisle,
			time: 0.,
			duration: 11.274,
		})
	}
}

fn ease(a: f32, b: f32, t: f32) -> f32 {
	let x = ((t - a) / (b - a)).clamp(0., 1.);
	x * x * (3. - 2. * x)
}

pub(super) struct Shot {
	pub eye: Vec3f,
	pub transform: Mat4f,
	pub focus: f32,
	spread: f32,
	pub travel: f32,
	pub fade: f32,
	pub dest: usize,
}

impl Shot {
	pub fn new(game: &Game, intro: Intro, size: Vec2i) -> Self {
		let world = game.level.world;
		let dest = world * AREAS_PER_WORLD + game.level.area;
		let t = intro.time / intro.duration;
		let aspect = size.x as f32 / size.y as f32;
		let focus = ease(0.30, 0.85, t);
		let spread = ((aspect - 1.1) * 0.63).clamp(0., 0.55);
		let travel = ease(0.15, 0.56, t);
		let fade = (1. - ease(0., 0.38, intro.time)).max(ease(0.4, 0., intro.duration - intro.time));
		let (eye, target, slope) = match intro.scene {
			Scene::Map => {
				let target = Vec3f(0., 0.66, 0.61).lerp(CENTERS[world] + Vec3f(0., 0.3, 1.15), focus);
				let yaw = (0.046 + 0.114 * focus) * (t * 5.2 - 0.7).sin();
				let pitch = 0.797 - 0.21 * focus;
				let back = Vec3f(yaw.sin() * pitch.cos(), yaw.cos() * pitch.cos(), pitch.sin());
				let wide = 10.34f32.max((11.3 + 4.75 * spread) / aspect);
				let near = 4.13f32.max(5.15 / aspect);
				let extent = wide + (near - wide) * focus;
				(target + back * extent * 4.2, target, 1. / 4.2)
			}
			Scene::Aisle => {
				let dolly = ease(0., 1., t);
				let eye = Vec3f(0.68 * (t * 4.4 - 0.84).sin(), 14.6 - 4.65 * dolly, 1.28 + 2.32 * dolly);
				let target = Vec3f(0., 0., 2.97);
				let slope = (0.405 + 0.018 * dolly).max(0.59 / aspect);
				(eye, target, slope)
			}
		};
		let view = Transform3f::look_at(eye, target, Vec3f::Z, Hand::LH);
		let projection = Mat4f::perspective(Angle::atan(slope) * 2., aspect, 0.15, 220., (Hand::LH, Clip::NO));
		Self { eye, spread, transform: projection * view, focus, travel, fade, dest }
	}

	pub fn project(&self, size: Vec2i, p: Vec3f) -> Vec2f {
		let clip = self.transform * p.vec4(1.);
		(Vec2f(clip.x, -clip.y) / clip.w + Vec2f::dup(1.)) * size.cast::<f32>() * 0.5
	}

	// Pull the neighboring plinths apart as we approach. The near
	// islands would otherwise hide the front edge of the castle.
	pub fn offset(&self, world: usize) -> Vec3f {
		let gap = CENTERS[world] - CENTERS[self.dest / AREAS_PER_WORLD];
		let open = self.focus * self.focus;
		Vec3f::X * CENTERS[world].x * self.spread * (1. - self.focus) + gap * (open * 0.9)
	}
	pub fn hero_height(&self, size: Vec2i) -> f32 {
		(size.y.min(size.x) as f32 * 0.104).clamp(25., 34.) * (1. + 0.53 * self.focus)
	}

	pub fn path(&self, t: f32) -> Vec3f {
		let prev = self.dest.saturating_sub(1);
		let a = station(prev) + self.offset(prev / AREAS_PER_WORLD);
		let b = station(self.dest) + self.offset(self.dest / AREAS_PER_WORLD);
		let h = if self.dest == 0 {
			0.
		} else if self.dest.is_multiple_of(AREAS_PER_WORLD) {
			// A lower arc along the back row keeps Pete below the area title.
			if CENTERS[prev / AREAS_PER_WORLD].y < 0. { 1.35 } else { 3.3 }
		} else {
			0.65
		};
		a.lerp(b, t) + Vec3f::Z * (0.14 + h * (PI * t).sin())
	}
}
