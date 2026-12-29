#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod audio;
mod input;
mod save;

use std::ffi::CString;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::time::Instant;

use cvmath::{Vec2f, Vec2i};
use glutin::config::ConfigTemplateBuilder;
use glutin::context::{ContextApi, ContextAttributesBuilder, PossiblyCurrentContext, Version};
use glutin::display::GetGlDisplay;
use glutin::prelude::*;
use glutin::surface::{Surface, SurfaceAttributesBuilder, SwapInterval, WindowSurface};
use glutin_winit::{DisplayBuilder, GlWindow};
use raw_window_handle::HasWindowHandle;
use shade::gl::{GlGraphics, capi as gl};
use thcore::Difficulty;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{DeviceEvent, DeviceId, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Fullscreen, Window, WindowId};

// Keep the GL context and window alive until Shade has released all its resources.
struct Desktop {
	app: thplay::App,
	save_path: Option<PathBuf>,
	g: GlGraphics,
	context: PossiblyCurrentContext,
	surface: Surface<WindowSurface>,
	window: Window,
	controls: input::Controls,
	pads: Option<gilrs::Gilrs>,
	audio: Option<audio::Audio>,
	last: Instant,
	focused: bool,
	gameplay_active: bool,
	relative_mouse: bool,
}

impl Desktop {
	fn new(events: &ActiveEventLoop, host: &Host) -> Self {
		let capture = host.capture.is_some();
		let attrs = Window::default_attributes()
			.with_title("Tiny Hero")
			.with_inner_size(PhysicalSize::new(1280, 720))
			.with_visible(!capture);
		let builder = DisplayBuilder::new().with_window_attributes(Some(attrs));
		#[cfg(target_os = "linux")]
		let builder = builder.with_preference(glutin_winit::ApiPreference::PreferEgl);
		let (window, config) = builder
			.build(events, ConfigTemplateBuilder::new().with_alpha_size(8), |mut configs| {
				configs.find(|c| c.srgb_capable() && c.num_samples() == 0).expect("Need a single-sample sRGB window")
			})
			.expect("Could not create an OpenGL window");
		let window = window.unwrap();
		let display = config.display();
		let attrs = ContextAttributesBuilder::new()
			.with_context_api(ContextApi::OpenGl(Some(Version::new(3, 3))))
			.build(Some(window.window_handle().unwrap().as_raw()));
		let target = window.build_surface_attributes(SurfaceAttributesBuilder::new().with_srgb(Some(true))).unwrap();
		// SAFETY: the native handle belongs to window, kept alive by Desktop.
		let context = unsafe { display.create_context(&config, &attrs).expect("OpenGL 3.3 required") };
		let surface = unsafe { display.create_window_surface(&config, &target).unwrap() };
		let context = context.make_current(&surface).unwrap();
		if let Err(err) = surface.set_swap_interval(&context, SwapInterval::Wait(NonZeroU32::MIN)) {
			eprintln!("Could not enable vsync: {err}");
		}
		gl::load_with(|s| display.get_proc_address(&CString::new(s).unwrap()));
		let mut g = GlGraphics::new();
		let assets = asset_directory();
		let read = |file: &str| {
			let path = assets.join(file);
			std::fs::read(&path).unwrap_or_else(|e| panic!("Could not read {}: {e}", path.display()))
		};
		let data = thplay::Assets { atlas: &read("atlas.png"), tiles: &read("tiles.png"), maps: &read("maps.bin") };
		let app = match host.save_path.as_deref().and_then(save::load) {
			Some(saved) => thplay::App::resume(&mut g, saved, data, true),
			None => thplay::App::new(&mut g, host.world, host.area, host.difficulty, data),
		};
		let audio = if capture { None } else { audio::Audio::open(&assets) };
		let pads =
			if capture { None } else { gilrs::Gilrs::new().map_err(|err| eprintln!("Gamepad input unavailable: {err}")).ok() };
		Self {
			app,
			save_path: host.save_path.clone(),
			g,
			context,
			surface,
			focused: window.has_focus(),
			window,
			controls: input::Controls::default(),
			pads,
			audio,
			last: Instant::now(),
			gameplay_active: false,
			relative_mouse: false,
		}
	}

	fn capture_mouse(&mut self, active: bool) {
		if self.gameplay_active == active {
			return;
		}
		self.gameplay_active = active;
		self.window.set_cursor_visible(!active);
		// Prefer normal absolute motion. macOS only supports locking in place.
		self.relative_mouse = active
			&& self.window.set_cursor_grab(CursorGrabMode::Confined).is_err()
			&& self.window.set_cursor_grab(CursorGrabMode::Locked).is_ok();
		if !active {
			let _ = self.window.set_cursor_grab(CursorGrabMode::None);
		}
	}

	fn redraw(&mut self) {
		let size = self.window.inner_size();
		if size.width == 0 || size.height == 0 {
			self.capture_mouse(false);
			return;
		}
		let now = Instant::now();
		let dt = (now - self.last).as_secs_f32();
		self.last = now;
		let input = if self.focused { self.controls.sample(self.pads.as_mut()) } else { thplay::Input::default() };
		let cues = self.app.frame(&mut self.g, Vec2i(size.width as i32, size.height as i32), dt, input);
		if let Some(path) = &self.save_path
			&& let Some(change) = self.app.take_save_change()
			&& let Err(e) = save::update(path, change)
		{
			eprintln!("Could not update {}: {e}", path.display());
			self.window.set_title("Tiny Hero - Could not update save");
		}
		self.capture_mouse(self.focused && self.app.gameplay_active());
		if let Some(audio) = &mut self.audio {
			audio.play(cues, self.app.music_track(), self.app.paused() || !self.focused, self.app.proximity_gains());
		}
		self.window.pre_present_notify();
		self.surface.swap_buffers(&self.context).unwrap();
		if self.focused {
			self.window.request_redraw();
		}
	}

	// A fixed simulation delta and an invisible window keep screenshots reproducible.
	fn capture(&mut self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
		let PhysicalSize { width, height } = self.window.inner_size();
		self.app.skip_intro();
		let size = Vec2i(width as i32, height as i32);
		for _ in 0..6 {
			self.app.frame(&mut self.g, size, 1.0 / 60.0, thplay::Input::default());
		}
		let mut pixels = vec![[0u8; 4]; width as usize * height as usize];
		// SAFETY: GL is current, the default RGBA8 pack stride is width * 4.
		unsafe {
			gl::BindFramebuffer(gl::READ_FRAMEBUFFER, 0);
			gl::ReadPixels(0, 0, size.x, size.y, gl::RGBA, gl::UNSIGNED_BYTE, pixels.as_mut_ptr().cast());
		}
		// GL starts in the bottom-left. Drop the compositor's alpha channel.
		let rgb: Vec<_> = pixels.chunks_exact(width as usize).rev().flatten().flat_map(|&[r, g, b, _]| [r, g, b]).collect();
		let mut encoder = png::Encoder::new(std::fs::File::create(path)?, width, height);
		encoder.set_color(png::ColorType::Rgb);
		encoder.write_header()?.write_image_data(&rgb)?;
		Ok(())
	}
}

fn asset_directory() -> PathBuf {
	let exe = std::env::current_exe().unwrap();
	let roots = [Path::new("."), exe.parent().unwrap(), Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))];
	for root in roots {
		let assets = root.join("assets/mike");
		if assets.join("atlas.png").is_file() {
			return assets;
		}
	}
	panic!("Missing assets/mike/atlas.png. Place the assets folder next to the executable or in the working directory.");
}

struct Host {
	world: usize,
	area: usize,
	difficulty: Difficulty,
	capture: Option<PathBuf>,
	save_path: Option<PathBuf>,
	desktop: Option<Desktop>,
}

impl ApplicationHandler for Host {
	fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
		if let Some(d) = &mut self.desktop
			&& d.relative_mouse
			&& let DeviceEvent::MouseMotion { delta: (x, y) } = event
		{
			let size = d.window.inner_size();
			let delta = Vec2f(x as f32, y as f32) * d.window.scale_factor() as f32;
			d.controls.relative_motion(delta, Vec2f(size.width as f32, size.height as f32));
		}
	}

	fn resumed(&mut self, events: &ActiveEventLoop) {
		if self.desktop.is_some() {
			return;
		}
		let mut desktop = Desktop::new(events, self);
		if let Some(path) = &self.capture {
			desktop.capture(path).unwrap_or_else(|e| panic!("Could not save {}: {e}", path.display()));
			events.exit();
		} else {
			desktop.window.request_redraw();
			self.desktop = Some(desktop);
		}
	}

	fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
		let Some(d) = &mut self.desktop else { return };
		match event {
			WindowEvent::CloseRequested => events.exit(),
			WindowEvent::RedrawRequested => d.redraw(),
			WindowEvent::Resized(_) => {
				d.window.resize_surface(&d.surface, &d.context);
				d.window.request_redraw();
			}
			// Some systems report an initial unfocused state before the window opens.
			WindowEvent::Focused(focused) if focused != d.focused => {
				d.focused = focused;
				d.last = Instant::now();
				if !focused {
					d.capture_mouse(false);
					d.controls = input::Controls::default();
					d.app.focus_lost();
					if let Some(audio) = &mut d.audio {
						audio.set_paused(true);
					}
				} else if let Some(pads) = &mut d.pads {
					// Discard queued button presses from while the game was inactive.
					while pads.next_event().is_some() {}
				}
				d.window.request_redraw();
			}
			WindowEvent::KeyboardInput { event, .. } if d.focused && !event.repeat => {
				let PhysicalKey::Code(key) = event.physical_key else { return };
				if event.state.is_pressed() {
					match key {
						KeyCode::F11 => {
							let mode =
								d.window.fullscreen().is_none().then(|| Fullscreen::Borderless(d.window.current_monitor()));
							d.window.set_fullscreen(mode);
						}
						KeyCode::KeyM => {
							if let Some(audio) = &mut d.audio {
								audio.toggle_mute();
							}
						}
						_ => {}
					}
				}
				d.controls.key(key, event.state.is_pressed());
			}
			WindowEvent::CursorMoved { position, .. } if !d.relative_mouse => {
				d.controls.cursor(Some(Vec2f(position.x as f32, position.y as f32)));
			}
			WindowEvent::CursorLeft { .. } if !d.relative_mouse => d.controls.cursor(None),
			WindowEvent::MouseInput { state, button, .. } if d.focused => d.controls.mouse(button, state.is_pressed()),
			WindowEvent::MouseWheel { delta, .. } if d.focused => d.controls.wheel(delta),
			_ => {}
		}
	}
}

fn main() -> Result<(), winit::error::EventLoopError> {
	use clap::{Command, arg, parser::ValueSource, value_parser};
	let args = Command::new("tinyhero")
		.arg(
			arg!(-d --difficulty <MODE> "Set campaign difficulty")
				.default_value("normal")
				.value_parser(["easy", "normal", "hard"]),
		)
		.arg(
			arg!(--world <NUMBER> "Start in the specified world (numbered from 1)")
				.default_value("1")
				.value_parser(value_parser!(u8).range(1..=thcore::WORLD_COUNT as i64)),
		)
		.arg(
			arg!(--area <NUMBER> "Start in area 1, 2 or 3 of the selected world")
				.default_value("1")
				.value_parser(value_parser!(u8).range(1..=3)),
		)
		.arg(arg!(--capture <PNG> "Save one frame and exit").value_parser(value_parser!(PathBuf)))
		.get_matches();
	let world = usize::from(*args.get_one::<u8>("world").unwrap()) - 1;
	let area = usize::from(*args.get_one::<u8>("area").unwrap()) - 1;
	let difficulty = match args.get_one::<String>("difficulty").unwrap().as_str() {
		"easy" => Difficulty::Easy,
		"normal" => Difficulty::Normal,
		"hard" => Difficulty::Hard,
		_ => unreachable!(),
	};
	let capture = args.get_one::<PathBuf>("capture").cloned();
	// Level overrides and automated captures are independent of the campaign.
	let direct = ["world", "area"].iter().any(|arg| args.value_source(arg) == Some(ValueSource::CommandLine));
	let save_path = if capture.is_some() || direct { None } else { save::path() };
	EventLoop::new()?.run_app(&mut Host { world, area, difficulty, capture, save_path, desktop: None })
}
