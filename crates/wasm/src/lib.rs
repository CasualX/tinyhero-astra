//! One WebGL canvas and game per WebAssembly instance. Browser input stays in CSS
//! coordinates until the shell knows this frame's backing store dimensions.
use cvmath::{Vec2f, Vec2i};
use shade::webgl::WebGLGraphics;
use std::cell::RefCell;
use thplay::{App, Assets, Checkpoint, Difficulty, Input, SaveChange};

#[link(wasm_import_module = "storage")]
unsafe extern "C" {
	fn save(ptr: *const u8, len: usize);
}

struct Host {
	app: App,
	graphics: WebGLGraphics,
}

thread_local! {
	static HOST: RefCell<Option<Host>> = const { RefCell::new(None) };
	static BUFFERS: RefCell<[Vec<u8>; 4]> = const { RefCell::new([const { Vec::new() }; 4]) };
	static SAVED: RefCell<Option<Checkpoint>> = const { RefCell::new(None) };
}

/// JS fills one staging buffer per file before calling start, which consumes them.
#[unsafe(no_mangle)]
pub extern "C" fn asset_buffer(index: usize, len: usize) -> *mut u8 {
	BUFFERS.with_borrow_mut(|buffers| {
		let bytes = &mut buffers[index];
		bytes.resize(len, 0);
		bytes.as_mut_ptr()
	})
}

#[unsafe(no_mangle)]
pub extern "C" fn load_save() -> bool {
	let saved = BUFFERS.with_borrow(|buffers| Checkpoint::decode(&buffers[3]));
	let valid = saved.is_some();
	SAVED.set(saved);
	valid
}

#[unsafe(no_mangle)]
pub extern "C" fn start(world: usize, area: usize, difficulty: i32, touch: bool, resume: bool) {
	shade::webgl::setup_panic_hook();
	let mut graphics = WebGLGraphics::new();
	let [atlas, tiles, maps, _] = BUFFERS.take();
	let assets = Assets { atlas: &atlas, tiles: &tiles, maps: &maps };
	let difficulty = match difficulty {
		-1 => Difficulty::Easy,
		1 => Difficulty::Hard,
		_ => Difficulty::Normal,
	};
	let mut app = match SAVED.take() {
		Some(saved) if resume => App::resume(&mut graphics, saved, assets, false),
		_ => App::new(&mut graphics, world, area, difficulty, assets),
	};
	app.touch_controls = touch;
	HOST.set(Some(Host { app, graphics }));
}

#[unsafe(no_mangle)]
pub extern "C" fn focus_lost() {
	HOST.with_borrow_mut(|host| {
		if let Some(host) = host {
			host.app.focus_lost();
		}
	});
}

#[unsafe(no_mangle)]
pub extern "C" fn paused() -> bool {
	HOST.with_borrow(|host| host.as_ref().is_some_and(|host| host.app.paused()))
}

#[unsafe(no_mangle)]
pub extern "C" fn map_visible() -> bool {
	HOST.with_borrow(|host| host.as_ref().is_some_and(|host| host.app.map_visible()))
}

#[unsafe(no_mangle)]
pub extern "C" fn gameplay_active() -> bool {
	HOST.with_borrow(|host| host.as_ref().is_some_and(|host| host.app.gameplay_active()))
}

#[unsafe(no_mangle)]
pub extern "C" fn tap_to_advance() -> bool {
	HOST.with_borrow(|host| host.as_ref().is_some_and(|host| host.app.tap_to_advance()))
}

#[unsafe(no_mangle)]
pub extern "C" fn proximity_gain(index: usize) -> f32 {
	HOST.with_borrow(|host| {
		host.as_ref().expect("call start before proximity_gain").app.proximity_gains().get(index).copied().unwrap_or(0.)
	})
}

#[unsafe(no_mangle)]
pub extern "C" fn music_track() -> usize {
	HOST.with_borrow(|host| host.as_ref().expect("call start before music_track").app.music_track())
}

#[unsafe(no_mangle)]
pub extern "C" fn frame(
	width: i32,
	height: i32,
	dt: f32,
	move_x: f32,
	move_y: f32,
	aim_x: f32,
	aim_y: f32,
	mouse_x: f32,
	mouse_y: f32,
	fire: bool,
	pause: bool,
	map: bool,
	restart: bool,
	switch: i8,
	aim_only: bool,
) -> u64 {
	let input = Input {
		movement: Vec2f(move_x, move_y),
		aim: Vec2f(aim_x, aim_y),
		aim_only,
		cursor: mouse_x.is_finite().then_some(Vec2f(mouse_x, mouse_y)),
		fire,
		pause,
		map,
		restart,
		switch,
	};
	HOST.with_borrow_mut(|host| {
		let Host { app, graphics } = host.as_mut().expect("call start before frame");
		let cues = app.frame(graphics, Vec2i(width, height), dt, input);
		if let Some(change) = app.take_save_change() {
			let data = match change {
				SaveChange::Write(data) => data,
				SaveChange::Clear => String::new(),
			};
			// SAFETY: JS copies the UTF-8 bytes synchronously before data is dropped.
			unsafe { save(data.as_ptr(), data.len()) };
		}
		cues
	})
}
