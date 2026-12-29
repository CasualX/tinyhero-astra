//! Shared session, presentation and platform-neutral controls.
use cvmath::*;
use shade::IGraphics;
pub use thcore::Difficulty;
use thcore::{AREAS_PER_WORLD, Arsenal, Controls, DT, Game, PickupKind, Status};

mod actors;
mod camera;
mod gpu;
mod hud;
mod landscape;
mod lighting;
mod models;
mod render;
mod save;
mod sprites;
mod themes;
mod tour;
mod ui;
use camera::Camera;
pub use save::{Checkpoint, SaveChange};
use tour::{Intro, Prompt, Scene};

#[derive(Clone, Copy, Default)]
pub struct Input {
	pub movement: Vec2f,
	pub aim: Vec2f,
	/// Turn without automatic stick fire. Explicit fire buttons still work.
	pub aim_only: bool,
	pub cursor: Option<Vec2f>,
	pub fire: bool,
	pub pause: bool,
	pub map: bool,
	pub restart: bool,
	pub switch: i8,
}

impl Input {
	fn stick_fires(&self) -> bool {
		!self.aim_only && self.aim.len_sqr() > 0.01
	}
}

pub struct Assets<'a> {
	pub atlas: &'a [u8],
	pub tiles: &'a [u8],
	pub maps: &'a [u8],
}

pub struct App {
	pub touch_controls: bool,
	session: Session,
	renderer: render::Renderer,
	still: Option<(View, Vec2i, bool)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
	Play,
	Paused,
	Map,
}

struct Session {
	game: Game,
	maps: Vec<u8>,
	banked: Option<Checkpoint>,
	save_changed: bool,
	intro: Option<Intro>,
	focus: Vec3f,
	elapsed: f32,
	view: View,
	previous: Input,
	pending: Controls,
	wheel: hud::WeaponWheel,
}

fn follow(game: &Game) -> Vec3f {
	let pos = game.player.pos;
	pos.vec3(game.player_height() + camera::FOCUS_HEIGHT)
}

impl Session {
	fn new(maps: &[u8], world: usize, area: usize, difficulty: Difficulty) -> Self {
		let game = Game::with_difficulty(maps, world, area, difficulty);
		Self {
			maps: maps.to_vec(),
			focus: follow(&game),
			intro: Some(Intro::map(&game)),
			game,
			banked: None,
			save_changed: false,
			view: View::Play,
			previous: Input::default(),
			elapsed: 0.,
			pending: Controls::default(),
			wheel: hud::WeaponWheel::default(),
		}
	}

	fn resume(maps: &[u8], saved: Checkpoint) -> Self {
		let mut session = Self::new(maps, saved.world, saved.area, saved.difficulty);
		saved.restore(&mut session.game);
		session.banked = Some(saved);
		session
	}

	fn take_save_change(&mut self) -> Option<SaveChange> {
		std::mem::take(&mut self.save_changed).then(|| match &self.banked {
			Some(saved) => SaveChange::Write(saved.encode()),
			None => SaveChange::Clear,
		})
	}

	fn gameplay_active(&self) -> bool {
		self.view == View::Play && self.intro.is_none() && self.game.status == Status::Playing
	}

	/// Five gameplay loops, five map cues, the aisle, then the victory fanfare.
	fn music_track(&self) -> usize {
		let world = self.game.level.world;
		match self.intro.map(|intro| intro.scene) {
			Some(Scene::Map) => thcore::WORLD_COUNT + world,
			Some(Scene::Aisle) => thcore::WORLD_COUNT * 2,
			None => match self.game.status {
				Status::Liftoff(_) | Status::Tally | Status::Won => thcore::WORLD_COUNT * 2 + 1,
				Status::Playing | Status::Dying(_) | Status::Dead => world,
			},
		}
	}

	fn focus_lost(&mut self) {
		if let Some(intro) = &mut self.intro
			&& intro.prompt == Prompt::Erase
		{
			intro.prompt = Prompt::Continue;
		}
		if !self.game.status.finished() && self.view == View::Play {
			self.view = View::Paused;
		}
		self.pending = Controls::default();
		self.previous = Input::default();
	}

	fn reload(&mut self, next: bool) {
		let level = &self.game.level;
		let mut index = level.world * AREAS_PER_WORLD + level.area;
		if next {
			index = if self.game.final_area() { 0 } else { index + 1 };
			self.banked = (index != 0).then(|| Checkpoint::next(&self.game, index / AREAS_PER_WORLD, index % AREAS_PER_WORLD));
			self.save_changed = true;
		}
		self.enter(index, next);
	}

	fn enter(&mut self, index: usize, next: bool) {
		self.game = Game::with_difficulty(&self.maps, index / AREAS_PER_WORLD, index % AREAS_PER_WORLD, self.game.difficulty());
		if let Some(saved) = &self.banked {
			saved.restore(&mut self.game);
		}
		self.intro = next.then(|| Intro::map(&self.game));
		self.focus = follow(&self.game);
		self.view = View::Play;
		self.pending = Controls::default();
		self.elapsed = 0.;
		self.wheel = hud::WeaponWheel::default();
	}

	fn advance(&mut self, dt: f32, size: Vec2i, input: Input) {
		let prev = std::mem::replace(&mut self.previous, input);
		let stick = input.aim.len_sqr() > 0.01;
		let fire = input.fire || input.stick_fires();
		let confirm = (input.fire && !prev.fire) || (input.stick_fires() && !prev.stick_fires());
		let restart = input.restart && !prev.restart;
		if let Some(intro) = &mut self.intro {
			match intro.prompt {
				Prompt::Erase => {
					if restart {
						self.banked = None;
						self.save_changed = true;
						self.enter(0, true);
					} else if confirm || (input.pause && !prev.pause) {
						intro.prompt = Prompt::Continue;
					}
					return;
				}
				Prompt::Continue if restart => {
					self.view = View::Play;
					intro.prompt = Prompt::Erase;
					return;
				}
				_ => {}
			}
		}
		if restart {
			self.reload(false);
			return;
		}
		if self.game.status.finished() {
			if confirm {
				self.reload(self.game.status == Status::Won);
			}
			return;
		}
		let next = if input.map && !prev.map {
			if self.view == View::Map { View::Paused } else { View::Map }
		} else if input.pause && !prev.pause {
			if self.view == View::Play { View::Paused } else { View::Play }
		} else if confirm {
			View::Play
		} else {
			self.view
		};
		if next != self.view {
			self.view = next;
			self.pending = Controls::default();
			return;
		}
		if self.view != View::Play {
			return;
		}

		if let Some(intro) = self.intro {
			self.intro = intro.advance(dt, confirm, self.game.level.area);
			return;
		}
		if self.game.status == Status::Tally && confirm {
			self.game.finish_bonus();
			return;
		}

		let cam = Camera::new(self.focus, size, &self.game.level.terrain);
		let aim = if stick {
			input.aim
		} else if let Some(mouse) = input.cursor {
			cam.target(&self.game.level.terrain, self.game.player.pos.vec3(self.game.player_height()), mouse).xy()
				- self.game.player.pos
		} else {
			Vec2f::ZERO
		};
		// Hold input pulses until a tick consumes them, including on 144+ Hz displays.
		if input.switch != 0 {
			self.pending.switch = input.switch;
		}
		self.pending.movement = input.movement;
		if !self.pending.fire || fire {
			self.pending.aim = aim;
		}
		self.pending.fire |= fire;
		self.elapsed += dt;
		let stepped = self.elapsed >= DT;
		while self.elapsed >= DT {
			self.elapsed -= DT;
			let previous = self.game.arsenal.current();
			self.game.tick(self.pending);
			if self.game.arsenal.current() != previous {
				self.wheel.show(self.game.time, self.pending.switch);
			}
			self.pending = Controls { movement: input.movement, aim, fire, ..Default::default() };
		}
		if stepped {
			self.pending = Controls::default();
		}
		let target = follow(&self.game);
		self.focus =
			if target.distance_sqr(self.focus) > 9. { target } else { self.focus.lerp(target, 1. - (-dt * 10.).exp()) };
	}
}

impl App {
	pub fn new(g: &mut dyn IGraphics, world: usize, area: usize, difficulty: Difficulty, assets: Assets<'_>) -> Self {
		let session = Session::new(assets.maps, world, area, difficulty);
		Self::with_session(g, session, assets)
	}

	pub fn resume(g: &mut dyn IGraphics, saved: Checkpoint, assets: Assets<'_>, show_prompt: bool) -> Self {
		let mut session = Session::resume(assets.maps, saved);
		if show_prompt {
			session.intro.as_mut().unwrap().prompt = Prompt::Continue;
		}
		Self::with_session(g, session, assets)
	}

	fn with_session(g: &mut dyn IGraphics, session: Session, assets: Assets<'_>) -> Self {
		let renderer = render::Renderer::new(g, &session.game, assets.atlas, assets.tiles);
		Self { touch_controls: false, session, renderer, still: None }
	}
	pub fn take_save_change(&mut self) -> Option<SaveChange> {
		self.session.take_save_change()
	}

	pub fn proximity_gains(&self) -> &[f32] {
		self.session.game.proximity_gains()
	}
	pub fn music_track(&self) -> usize {
		self.session.music_track()
	}

	pub fn skip_intro(&mut self) {
		self.session.intro = None;
		self.still = None;
	}

	pub fn paused(&self) -> bool {
		self.session.view != View::Play
	}
	pub fn map_visible(&self) -> bool {
		self.session.view == View::Map
	}
	pub fn gameplay_active(&self) -> bool {
		self.session.gameplay_active()
	}
	pub fn tap_to_advance(&self) -> bool {
		!self.paused() && (self.session.intro.is_some() || matches!(self.session.game.status, Status::Tally | Status::Won))
	}
	pub fn focus_lost(&mut self) {
		self.session.focus_lost();
	}

	pub fn frame(&mut self, g: &mut dyn IGraphics, size: Vec2i, dt: f32, input: Input) -> u64 {
		if size.x <= 0 || size.y <= 0 {
			return 0;
		}
		self.session.advance(dt.clamp(0., 0.1), size, input);
		let game = &self.session.game;
		// Keep polling controls, but reuse the composited image while time
		// is stopped. The aim pose can change when mouse capture is released.
		let stick = input.aim.len_sqr() > 0.01;
		let aiming = input.fire || stick || input.cursor.is_some();
		let still = (self.paused() || game.status.finished()).then_some((self.session.view, size, aiming));
		if still.is_some() && self.still == still {
			self.renderer.present(g);
			return 0;
		}
		self.still = still;
		if let Some(intro) = self.session.intro
			&& self.session.view != View::Map
		{
			self.renderer.intro(g, game, size, intro, self.paused());
			return 0;
		}
		// Shake the view only. Camera tracking and the mouse aim ray stay steady.
		let mut focus = self.session.focus;
		let remaining = game.quake_remaining();
		if remaining > 0. {
			let t = game.time;
			let kick = Vec3f((t * 79.).sin(), (t * 61.).cos(), (t * 93.).sin());
			focus += kick * (0.075 * (remaining * 5.).min(1.));
		}
		if game.status == Status::Playing {
			focus.y += game.stomp_kick();
		}
		let cam = Camera::new(focus, size, &game.level.terrain);
		let mut ui = if self.tap_to_advance() { ui::Ui::intermission(size) } else { ui::Ui::new(size) };
		let target = game
			.pickups
			.iter()
			.filter(|item| item.kind == PickupKind::Bunny)
			.min_by(|a, b| a.pos.distance_sqr(game.player.pos).total_cmp(&b.pos.distance_sqr(game.player.pos)))
			.and_then(|item| {
				ui.target(cam.project(follow(game)), cam.project(item.pos.vec3(game.level.height(item.pos) + 0.48)))
			});
		hud::draw(&mut ui, game, &cam, self.session.view, target, &self.session.wheel, self.touch_controls);
		if let Some(mouse) = input.cursor.filter(|_| !stick && self.gameplay_active()) {
			ui.cursor(mouse);
		}
		self.renderer.draw(g, game, &cam, &ui, aiming);
		self.session.game.take_cues()
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use thcore::WORLD_COUNT;
	const MAPS: &[u8] = include_bytes!("../../../assets/mike/maps.bin");
	const SIZE: Vec2i = Vec2i(1280, 720);

	fn playing(world: usize, area: usize, difficulty: Difficulty) -> Session {
		let mut session = Session::new(MAPS, world, area, difficulty);
		session.intro = None;
		session
	}

	#[test]
	fn camera_splits_the_offset_between_player_and_visible_ground() {
		let game = Game::new(MAPS, 0, 0);
		for size in [SIZE, Vec2i(800, 800), Vec2i(600, 800), Vec2i(390, 844)] {
			for z in [-thcore::STOREY, 0., thcore::STOREY] {
				let feet = Vec3f(80., 90., z);
				let cam = Camera::new(feet + Vec3f::Z * camera::FOCUS_HEIGHT, size, &game.level.terrain);
				// Walk the floor line through Pete's feet in clip space.
				// The viewport edges are where clip.y reaches +/-clip.w.
				let p = cam.transform * feet.vec4(1.);
				let step = cam.transform * Vec4f::Y;
				let above = (p.w - p.y) / (step.w - step.y);
				let below = -(p.w + p.y) / (step.w + step.y);
				// The floor midpoint and camera target should be equally
				// far from Pete on opposite sides.
				let offset = cam.center.y - feet.y;
				assert!(above > below && below > 0.);
				assert!(((above - below) * 0.5 - offset).abs() < 0.001, "{size:?} {above} vs {below}");
			}
		}
	}

	#[test]
	fn scenery_culling_keeps_boxes_that_straddle_the_view_edges() {
		let game = Game::new(MAPS, 4, 1);
		let focus = follow(&game);
		for size in [SIZE, Vec2i(390, 844), Vec2i(2560, 1080)] {
			let cam = Camera::new(focus, size, &game.level.terrain);
			let center = cam.center.vec3(focus.z);
			for edge in [Vec3f::X * cam.extent.x, camera::UP * cam.extent.y] {
				for direction in [-1., 1.] {
					let p = center + edge * direction;
					let outside = p + edge.norm() * direction * 2.;
					assert!(!cam.visible_bounds(Bounds3(outside, outside)));
					assert!(cam.visible_bounds(Bounds3(p.min(outside), p.max(outside))));
				}
			}
		}
	}

	#[test]
	fn nearer_tiles_appear_larger() {
		let game = Game::new(MAPS, 0, 0);
		let focus = follow(&game);
		let cam = Camera::new(focus, SIZE, &game.level.terrain);
		let center = cam.center.vec3(focus.z);
		let span = |p| cam.project(p + Vec3f::X).x - cam.project(p).x;
		assert!(span(center + Vec3f::Y * 4.) > 1.4 * span(center - Vec3f::Y * 4.));
		assert!(!cam.visible(cam.eye + camera::BACK, 0.));
	}

	#[test]
	fn cursor_picks_the_ramp_and_the_occupied_bridge_layer() {
		for (world, feet, target, under) in [
			(0, Vec2f(58.5, 110.6), Vec2f(59.3, 108.2), false),
			(1, Vec2f(98.5, 50.2), Vec2f(97.6, 48.8), false),
			(1, Vec2f(98.5, 31.), Vec2f(99.6, 30.2), true),
			(1, Vec2f(98.5, 31.), Vec2f(99.6, 30.2), false),
		] {
			let game = Game::new(MAPS, world, 1);
			let map = &game.level.terrain;
			let origin = feet.vec3(map.floor.height_on(feet, under));
			let point = target.vec3(map.floor.height_on(target, under) + 0.78);
			for size in [SIZE, Vec2i(390, 844)] {
				let camera = Camera::new(origin + Vec3f::Z * camera::FOCUS_HEIGHT, size, map);
				let hit = camera.target(map, origin, camera.project(point));
				assert!(hit.distance(point) < 0.001, "{hit:?} vs {point:?}");
			}
		}
	}

	#[test]
	fn aim_tracks_sloping_ground() {
		for world in 0..WORLD_COUNT {
			for area in 0..AREAS_PER_WORLD {
				let game = Game::new(MAPS, world, area);
				let eye = follow(&game);
				for size in [SIZE, Vec2i(390, 844)] {
					let cam = Camera::new(eye, size, &game.level.terrain);
					for x in [0.05, 0.5, 0.95] {
						for y in [0.05, 0.5, 0.95] {
							let cursor = cam.size * Vec2f(x, y);
							let p = cam.target(&game.level.terrain, game.player.pos.vec3(game.player_height()), cursor);
							let projected = cam.project(p);
							assert!(projected.distance(cursor) < 0.2, "{world}/{area} {projected:?} vs {cursor:?}");
						}
					}
					for item in &game.pickups {
						let p = item.pos;
						if !cam.visible(p.vec3(0.78), 0.) {
							continue;
						}
						let cursor = cam.project(p.vec3(game.level.height(p) + 0.78));
						let hit = cam.target(&game.level.terrain, game.player.pos.vec3(game.player_height()), cursor).xy();
						assert!(hit.distance(p) < 0.04, "world {world} {hit:?} vs {p:?}");
					}
				}
			}
		}
	}
	#[test]
	fn aim_only_turns_without_firing_and_preserves_a_queued_shot() {
		let mut session = playing(0, 0, Difficulty::Normal);
		let turn = Input { aim: -Vec2f::X, aim_only: true, movement: Vec2f::Y, ..Default::default() };
		session.advance(DT * 3., SIZE, turn);
		assert_eq!(session.game.player.aim, -Vec2f::X);
		assert!(session.game.player.moving);
		assert!(session.game.shots.is_empty());
		assert_eq!(session.game.take_cues() & 1, 0);

		// A quick excursion past the threshold should shoot in its own direction.
		session.advance(DT * 0.25, SIZE, Input { aim: Vec2f::X, ..Default::default() });
		session.advance(DT * 0.8, SIZE, turn);
		assert_eq!(session.game.player.aim, Vec2f::X);
		assert_eq!(session.game.take_cues() & 1, 1);
		for _ in 0..40 {
			session.advance(DT, SIZE, turn);
		}
		assert_eq!(session.game.player.aim, -Vec2f::X);
		assert_eq!(session.game.take_cues() & 1, 0);
		session.advance(DT, SIZE, Input { fire: true, ..turn });
		assert_eq!(session.game.take_cues() & 1, 1);
	}

	#[test]
	fn short_press_between_ticks_and_focus_loss() {
		let mut session = playing(0, 0, Difficulty::Normal);
		session.advance(DT * 0.25, SIZE, Input { fire: true, aim: -Vec2f::X, ..Default::default() });
		session.advance(DT * 0.8, SIZE, Input::default());
		assert_eq!(session.game.player.aim, -Vec2f::X);
		assert_eq!(session.game.take_cues() & 3, 1);
		assert_eq!(session.game.take_cues(), 0);
		session.focus_lost();
		let pos = session.game.player.pos;
		session.advance(0.1, SIZE, Input { movement: Vec2f::X, ..Default::default() });
		assert_eq!(session.game.player.pos, pos);
		session.advance(DT, SIZE, Input { pause: true, ..Default::default() });
		assert_eq!(session.view, View::Play);
	}
	#[test]
	fn weapon_wheel_tracks_switches_and_expires_after_the_last_turn() {
		let mut session = playing(0, 0, Difficulty::Normal);
		let visible = |s: &Session| s.wheel.draw(&mut ui::Ui::new(SIZE), &s.game, 52, false) > 0;
		let idle = Input::default();
		let next = Input { switch: 1, ..idle };
		session.advance(DT, SIZE, next);
		assert!(!visible(&session));

		session.game.arsenal.give(thcore::Weapon::Rock);
		session.game.arsenal.give(thcore::Weapon::Cake);
		let expected = session.game.arsenal.preview(1);
		session.advance(DT * 0.25, SIZE, next);
		assert!(!visible(&session));
		session.advance(DT, SIZE, idle);
		assert_eq!(session.game.arsenal.current(), expected.0);
		assert!(visible(&session));

		let wait_one_second = |s: &mut Session| {
			for _ in 0..10 {
				s.advance(0.1, SIZE, idle);
			}
		};
		wait_one_second(&mut session);
		session.advance(DT, SIZE, Input { switch: -1, ..idle });
		assert_eq!(session.game.arsenal.current(), thcore::Weapon::Cake);
		wait_one_second(&mut session);
		assert!(visible(&session));
		wait_one_second(&mut session);
		assert!(!visible(&session));
	}

	#[test]
	fn mouse_capture_follows_gameplay_through_both_intros_and_defeat() {
		let mut session = Session::new(MAPS, 0, 0, Difficulty::Normal);
		let fire = Input { fire: true, ..Default::default() };
		assert!(!session.gameplay_active());
		session.advance(DT, SIZE, fire);
		assert!(!session.gameplay_active());
		session.advance(DT, SIZE, Input::default());
		session.advance(DT, SIZE, fire);
		assert!(session.gameplay_active());
		session.game.status = Status::Dead;
		assert!(!session.gameplay_active());
		session.advance(DT, SIZE, Input::default());
		session.advance(DT, SIZE, fire);
		assert!(session.gameplay_active());
	}

	#[test]
	fn pause_and_map_are_distinct_and_both_stop_the_clock() {
		let mut session = playing(3, 2, Difficulty::Normal);
		let pause = Input { pause: true, ..Default::default() };
		let map = Input { map: true, ..Default::default() };
		let idle = Input::default();
		session.advance(DT * 0.25, SIZE, Input { fire: true, ..idle });
		session.advance(DT, SIZE, pause);
		assert_eq!(session.view, View::Paused);
		assert!(!session.gameplay_active());
		assert!(!session.pending.fire);
		session.advance(0.1, SIZE, pause);
		assert_eq!(session.view, View::Paused);
		session.advance(DT, SIZE, map);
		assert_eq!(session.view, View::Map);
		assert!(!session.gameplay_active());
		session.advance(0.1, SIZE, map);
		assert_eq!(session.view, View::Map);
		session.focus_lost();
		assert_eq!(session.view, View::Map);
		session.advance(DT, SIZE, idle);
		session.advance(DT, SIZE, map);
		assert_eq!(session.view, View::Paused);
		session.advance(0.1, SIZE, idle);
		assert!(!session.gameplay_active());
		session.advance(DT, SIZE, pause);
		assert_eq!(session.view, View::Play);
		assert!(session.gameplay_active());
		assert_eq!(session.game.time, 0.);
		session.advance(DT, SIZE, idle);
		assert_eq!(session.game.time, DT);
		session.advance(DT, SIZE, map);
		assert_eq!(session.view, View::Map);
		session.advance(DT, SIZE, pause);
		assert_eq!(session.view, View::Play);
		session.focus_lost();
		assert_eq!(session.view, View::Paused);
		session.advance(DT, SIZE, Input { fire: true, ..idle });
		assert_eq!(session.view, View::Play);
		assert_eq!(session.game.time, DT);
	}

	#[test]
	fn defeat_waits_for_a_fresh_retry_after_the_fall() {
		let mut session = playing(0, 0, Difficulty::Normal);
		let held = Input { fire: true, ..Default::default() };
		session.game.player.hp = 0;
		session.advance(DT, SIZE, held);
		let falling = session.game.status;
		assert!(matches!(falling, Status::Dying(_)));
		assert!(!session.gameplay_active());
		session.focus_lost();
		session.advance(0.1, SIZE, Input::default());
		assert_eq!(session.game.status, falling);
		session.advance(DT, SIZE, held);
		for _ in 0..25 {
			session.advance(0.1, SIZE, held);
		}
		assert_eq!(session.game.status, Status::Dead);
		session.advance(DT, SIZE, Input::default());
		session.advance(DT, SIZE, held);
		assert!(session.gameplay_active());
	}

	#[test]
	fn liftoff_pauses_and_results_require_a_fresh_confirm() {
		let mut session = playing(0, 0, Difficulty::Normal);
		assert_eq!(session.music_track(), 0);
		let fanfare = thcore::WORLD_COUNT * 2 + 1;
		let idle = Input::default();
		let fire = Input { fire: true, ..idle };
		let game = &mut session.game;
		game.player.hp = 2 * thcore::HP_UNIT;
		game.rescued = game.total - 1;
		game.pickups = vec![thcore::Pickup::placed(game.player.pos, PickupKind::Bunny)];
		session.advance(DT, SIZE, fire);
		let launch = session.game.status;
		assert!(matches!(launch, Status::Liftoff(_)));
		assert_eq!(session.music_track(), fanfare);
		assert!(!session.gameplay_active());
		session.focus_lost();
		session.advance(0.1, SIZE, idle);
		assert_eq!(session.game.status, launch);
		assert_eq!(session.music_track(), fanfare);
		session.advance(DT, SIZE, fire);
		for _ in 0..65 {
			session.advance(0.1, SIZE, fire);
			assert_eq!(session.music_track(), fanfare);
		}
		assert_eq!(session.game.status, Status::Won);
		assert!(!session.gameplay_active());
		let score = session.game.score;
		session.advance(DT, SIZE, idle);
		session.advance(DT, SIZE, fire);
		assert_eq!(session.game.level.area, 1);
		assert_eq!(session.music_track(), thcore::WORLD_COUNT);
		assert_eq!(session.game.score, score);
		assert_eq!(session.game.player.hp, 2 * thcore::HP_UNIT);
		assert_eq!(session.game.status, Status::Playing);
		assert!(!session.gameplay_active());
	}

	#[test]
	fn skipping_the_tally_banks_rewards_once_for_the_next_area_and_retries() {
		let mut session = playing(0, 0, Difficulty::Hard);
		let fire = Input { fire: true, ..Default::default() };
		session.game.status = Status::Tally;
		assert!(!session.gameplay_active());
		session.game.rescued = 5;
		session.game.player.hp = 3 * thcore::HP_UNIT;
		session.game.jawbreakers = 201;
		session.advance(DT, SIZE, fire);
		session.advance(DT, SIZE, fire);
		assert_eq!(session.game.status, Status::Won);
		assert_eq!(session.game.score, 8025);
		session.advance(DT, SIZE, Input::default());
		session.advance(DT, SIZE, fire);
		for _ in 0..2 {
			assert_eq!(session.game.level.area, 1);
			assert_eq!(session.game.player.hp, 3 * thcore::HP_UNIT);
			assert_eq!(session.game.max_hp(), 5 * thcore::HP_UNIT);
			assert_eq!(session.game.score, 8025);
			assert_eq!(session.game.jawbreakers, 0);
			assert_eq!(session.game.bonus.jawbreakers, 0);
			session.game.player.hp = 0;
			session.reload(false);
		}
	}

	#[test]
	fn health_and_difficulty_across_retries_advancement_and_campaign_wrap() {
		for (mode, worlds) in [(Difficulty::Easy, 3), (Difficulty::Normal, 5), (Difficulty::Hard, 5)] {
			let mut session = playing(0, 0, mode);
			for index in 0..worlds * AREAS_PER_WORLD {
				assert_eq!(session.game.level.world, index / AREAS_PER_WORLD);
				assert_eq!(session.game.level.area, index % AREAS_PER_WORLD);
				let entry_hp = if index == 0 { mode.max_hp() } else { thcore::HP_UNIT };
				assert_eq!(session.game.player.hp, entry_hp);
				session.game.player.hp = 0;
				session.reload(false);
				assert_eq!(session.game.player.hp, entry_hp);
				assert_eq!(session.game.difficulty(), mode);
				assert_eq!(session.game.final_area(), index + 1 == worlds * AREAS_PER_WORLD);
				session.game.player.hp = thcore::HP_UNIT;
				session.reload(true);
				assert_eq!(session.game.difficulty(), mode);
			}
			assert_eq!((session.game.level.world, session.game.level.area), (0, 0));
			assert_eq!(session.game.player.hp, mode.max_hp());
			assert!(matches!(session.take_save_change(), Some(SaveChange::Clear)));
		}
	}

	#[test]
	fn campaign_keeps_score_and_gear_until_wrap() {
		let mut session = playing(0, 0, Difficulty::Normal);
		let confirm = Input { fire: true, ..Default::default() };
		for index in 0..WORLD_COUNT * AREAS_PER_WORLD {
			let game = &mut session.game;
			assert_eq!((game.level.world, game.level.area), (index / 3, index % 3));
			game.score += 100;
			game.status = Status::Dead;
			session.advance(DT, SIZE, confirm);
			assert_eq!(session.game.score, index as u32 * 500);
			session.advance(DT, SIZE, Input::default());
			session.game.status = Status::Won;
			session.game.extra_hearts = 1;
			session.game.score += 500;
			session.game.arsenal.give(thcore::Weapon::from_id(7).unwrap());
			session.advance(DT, SIZE, confirm);
			session.advance(DT, SIZE, Input::default());
			if index < 14 {
				assert_eq!(session.game.arsenal.current().id(), 7);
				assert_eq!(session.game.arsenal.ammo(), Some(20 * (index as u16 + 1).min(3)));
			}
		}
		assert_eq!(session.game.level.world, 0);
		assert_eq!(session.game.arsenal.current().id(), 0);
		assert_eq!(session.game.arsenal.ammo(), None);
		assert_eq!(session.game.extra_hearts, 0);
		assert_eq!(session.game.score, 0);
	}

	#[test]
	fn tour_pauses_and_consumes_only_fresh_skip_presses() {
		let mut session = Session::new(MAPS, 1, 0, Difficulty::Normal);
		let idle = Input::default();
		let fire = Input { fire: true, ..idle };
		session.advance(0.1, SIZE, Input { movement: Vec2f::X, ..idle });
		assert_eq!(session.game.time, 0.);
		let map = session.intro.unwrap();
		assert_eq!(map.scene, Scene::Map);
		session.focus_lost();
		session.advance(0.1, SIZE, idle);
		assert_eq!(session.intro.unwrap().time, map.time);
		session.advance(DT, SIZE, fire);
		assert_eq!(session.intro.unwrap().scene, Scene::Map);
		session.advance(DT, SIZE, idle);
		session.advance(DT, SIZE, fire);
		session.advance(DT, SIZE, fire);
		assert_eq!(session.intro.unwrap().scene, Scene::Aisle);
		session.advance(DT, SIZE, idle);
		session.advance(DT, SIZE, Input { aim: Vec2f::Y, ..idle });
		assert!(session.intro.is_none());
		assert_eq!(session.game.time, 0.);
		assert_eq!(session.game.take_cues(), 0);
		session.advance(DT, SIZE, idle);
		assert_eq!(session.game.time, DT);
		assert_eq!(session.game.player.pos, session.game.level.spawn);
		assert_eq!(session.game.take_cues(), 0);
	}

	#[test]
	fn campaign_visits_the_map_every_area_and_the_aisle_once_per_world() {
		let mut session = Session::new(MAPS, 0, 0, Difficulty::Normal);
		for _ in 0..WORLD_COUNT * AREAS_PER_WORLD {
			let area = session.game.level.area;
			assert_eq!(session.intro.unwrap().scene, Scene::Map);
			let mut shop = false;
			for _ in 0..230 {
				let Some(current) = session.intro else {
					break;
				};
				shop |= current.scene == Scene::Aisle;
				session.advance(0.1, SIZE, Input::default());
			}
			assert_eq!(shop, area == 0);
			assert!(session.intro.is_none());
			assert_eq!(session.game.time, 0.);
			session.reload(false);
			assert!(session.intro.is_none());
			session.game.player.hp = thcore::HP_UNIT;
			session.game.status = Status::Won;
			session.advance(DT, SIZE, Input { fire: true, ..Default::default() });
			assert_eq!(session.intro.unwrap().scene, Scene::Map);
			session.advance(DT, SIZE, Input { fire: true, ..Default::default() });
			assert_eq!(session.intro.unwrap().scene, Scene::Map);
		}
		assert_eq!(session.game.player.hp, session.game.max_hp());
	}

	#[test]
	fn traveler_stays_clear_of_the_title_and_skip_prompt() {
		for world in 0..WORLD_COUNT {
			for area in 0..AREAS_PER_WORLD {
				let game = Game::new(MAPS, world, area);
				let mut intro = Intro::map(&game);
				for size in [SIZE, Vec2i(640, 360), Vec2i(390, 844), Vec2i(1024, 768), Vec2i(2560, 1080)] {
					let ui = ui::Ui::intermission(size);
					for i in 0..=100 {
						intro.time = intro.duration * i as f32 / 100.;
						let shot = tour::Shot::new(&game, intro, size);
						let feet = shot.project(ui.size, shot.path(shot.travel));
						let top = feet.y - shot.hero_height(ui.size) - 9.;
						assert!(
							top >= (ui.size.y / 30 + 27) as f32,
							"{world}-{area} {size:?} frame {i} top {top} vs {}",
							ui.size.y / 30 + 27
						);
						assert!(feet.y < (ui.size.y - 23) as f32, "{world}-{area} {size:?} frame {i} y {}", feet.y);
						assert!((13. ..ui.size.x as f32 - 13.).contains(&feet.x));
					}
				}
			}
		}
	}
}
