use crate::{
	camera::Camera,
	gpu::*,
	models::{
		Lamp, Mesh,
		candy::pastry::FLOATING_COOKIE,
		circus::{clown_car, jack_in_the_box, magic_hat},
		gallery::{battery, eight_ball, race_car, robot, slinky, spinning_top},
		jurassic::creatures,
	},
	sprites::Sprite,
	themes::Caramel,
};
use cvmath::*;
use shade::*;
use thcore::*;
mod bomb;
mod candy;
mod carnival;
mod gallery;
mod hydrant;
mod instances;
mod plaza;
mod sand;
mod ship;

shade::TVertex! {
	#[derive(Clone,Copy,Default,dataview::Pod)]
	#[repr(C)]
	struct Vertex {
		#[attrib(name="a_pos")]
		pos:Vec3f,
		#[attrib(name="a_uv")]
		uv:Vec2f,
		#[attrib(name="a_frame_x")]
		frame_x:[u16;2],
		#[attrib(name="a_tint")]
		tint:Vec4f,
		#[attrib(name="a_kind")]
		kind:f32,
		// For billboards, Y is the offset from the reflection pivot and Z is height above the surface.
		#[attrib(name="a_normal")]
		normal:Vec3f,
	}
}

// Seed each map patch independently so resizing or panning never reseeds
// a visible particle. Atmospheric effects never advance the gameplay RNG.
fn patches(cam: &Camera, size: f32) -> impl Iterator<Item = (Vec2f, urandom::Random<urandom::rng::Xoshiro256Rng>)> {
	let extent = cam.extent * 2. + Vec2f::dup(2.);
	let lo = (cam.center - extent) / size;
	let hi = (cam.center + extent) / size;
	(lo.y as usize..=hi.y as usize).flat_map(move |y| {
		(lo.x as usize..=hi.x as usize).map(move |x| {
			let seed = (y as u64) << 32 | x as u64;
			(Vec2f(x as f32, y as f32), urandom::seeded(seed))
		})
	})
}

#[derive(Default)]
struct Sprites(Vec<Vertex>);
impl Sprites {
	fn quad(&mut self, pos: Vec3f, size: Vec2f, uv: Vec2f, extent: Vec2f, tint: Vec4f, kind: f32) {
		let frame_x = [uv.x as u16, (uv.x + extent.x) as u16];
		let mut vertex = |x: f32, y: f32| {
			// Tilt the card to face the camera. Depth stays anchored to the feet.
			let offset = (0.5 - y) * size.y;
			let pos = pos + Vec3f::X * ((x - 0.5) * size.x) + crate::camera::UP * offset;
			let normal = crate::camera::UP * ((1. - y) * size.y);
			self.0.push(Vertex { pos, uv: uv + extent * Vec2f(x, y), frame_x, tint, kind, normal });
		};
		vertex(0., 0.);
		vertex(1., 0.);
		vertex(1., 1.);
		vertex(0., 0.);
		vertex(1., 1.);
		vertex(0., 1.);
	}
	fn model(&mut self, mesh: &Mesh, at: Vec3f, forward: Vec2f, flash: f32) {
		let rotate = |p: Vec3f| Vec3f(forward.x * p.x - forward.y * p.y, forward.y * p.x + forward.x * p.y, p.z);
		self.0.reserve(mesh.triangles.len() * 3);
		for face in &mesh.triangles {
			let [a, b, c] = face.map(|v| v.pos);
			let flat = rotate((b - a).cross(c - a).norm());
			for v in face {
				let normal = if v.normal == Vec3f::ZERO { flat } else { rotate(v.normal) };
				self.0.push(Vertex {
					pos: at + rotate(v.pos),
					normal,
					uv: v.uv,
					frame_x: [0; 2],
					tint: rgb(v.color).vec4(flash),
					kind: 4. + v.finish as u8 as f32,
				});
			}
		}
	}
	fn sprite(&mut self, p: Vec3f, rect: [u32; 4], height: f32, flash: f32) {
		let [x, y, w, h] = rect.map(|d| d as f32);
		let size = Vec2f(height * w / h, height);
		self.quad(p + crate::camera::UP * (height * 0.5), size, Vec2f(x, y), Vec2f(w, h), Vec4f(1., 1., 1., flash), 0.);
	}
	// The depth test hides submerged pixels. Keep the through-wall
	// silhouette from painting those same pixels back over the caramel.
	fn ground_sprite(&mut self, level: &Level, p: Vec3f, rect: [u32; 4], height: f32, flash: f32) {
		let start = self.0.len();
		self.sprite(p, rect, height, flash);
		if Caramel::contains(level, p.xy()) {
			// A tilted card can cross the taper, so allow for the deepest
			// part. The regular pass still clips against the exact mesh.
			let surface = level.height(p.xy()) + Caramel::DEPTH;
			for v in &mut self.0[start..] {
				v.normal.z = v.pos.z - surface;
			}
		}
	}
	fn poison_skull(&mut self, stem: Vec3f, world: usize, time: f32) {
		let skull = Sprite::PoisonSkull;
		let [x, y, w, h] = skull.rect(world, 0, 0, false).map(|d| d as f32);
		let height = skull.height(world);
		let phase = time * 2.4 + stem.x * 1.7 + stem.y;
		let lift = 0.13 + 0.09 * phase.sin();
		let alpha = 0.32 + 0.13 * phase.cos();
		// Bend the card in horizontal bands so the wave never samples
		// neighboring sprites, even at the tips of the crossbones.
		let rows: [_; 13] = std::array::from_fn(|i| {
			let v = i as f32 / 12.;
			let wave = 0.038 * (phase * 2. + v * 8.).sin();
			let center = stem + crate::camera::UP * (lift + height * (1. - v));
			[0., 1.].map(|u| Vertex {
				pos: center + Vec3f::X * (wave + (u - 0.5) * height * w / h),
				uv: Vec2f(x + u * w, y + v * h),
				frame_x: [x as u16, (x + w) as u16],
				tint: Vec4f(1., 1., 1., alpha),
				kind: -2.,
				..Vertex::default()
			})
		});
		for pair in rows.windows(2) {
			let [[a, b], [c, d]] = [pair[0], pair[1]];
			self.0.extend([a, b, d, a, d, c]);
		}
	}
	// Horizontal rings stay behind on the surface as the swimmer moves.
	fn ripple(&mut self, p: Vec3f, radius: f32, color: u32, alpha: f32) {
		self.ellipse(p + Vec3f::Z * 0.018, Vec2f::dup(radius), 0., rgb(color).vec4(alpha), 3.);
	}
	fn splashes(&mut self, effects: &mut Self, game: &Game) {
		let world = game.level.world;
		for drop in &game.splashes {
			let t = drop.age;
			let tar = drop.liquid == Liquid::Tar;
			let p = waterline(&game.level, drop.pos);
			let size = match drop.kind {
				SplashKind::Enter => 1.,
				SplashKind::Exit => 0.67,
				SplashKind::Wake => 0.54,
			};
			let (color, droplet) = match (drop.liquid, world) {
				(Liquid::Tar, _) => (0xde8649, 0x28162a),
				(Liquid::Water, 1) => (0xffd18c, 0x964325),
				_ => (0xcdffff, 0x68cfff),
			};
			effects.ripple(p, (0.31 + t * 1.63) * size, color, (1. - t / 0.85) * size);
			if drop.kind == SplashKind::Wake {
				continue;
			}
			if !tar && t < 15. / 32. {
				let s = Sprite::Splash;
				let size = if world == 1 { size * 0.81 } else { size };
				let start = self.0.len();
				let at = p + Vec3f::Y * (s.pivot_offset() * size / crate::camera::BACK.z);
				self.sprite(at, s.rect(world, 0, (t * 32. / 3.) as usize, false), s.height(world) * size, 0.);
				if world == 1 {
					for v in &mut self.0[start..] {
						v.tint = rgb(0xfba660).vec4(0.);
					}
				}
			}
			for i in 0..12 {
				let a = (i as f32) * 2.4;
				let h = t * (3.4 + 1.6 * (a * 7.).sin() - 8. * t);
				if h <= 0. {
					continue;
				}
				let offset = Vec2f(a.cos(), a.sin()) * (0.23 + t * (1.9 + a.cos()));
				let q = p + offset.vec3(h) * size;
				let r = if tar { 0.14 } else { 0.068 };
				self.spark(q, r * size, droplet);
				self.spark(q + crate::camera::UP * (r * 0.36 * size) + Vec3f::Y * 0.02, r * 0.56 * size, color);
			}
		}
	}
	fn spot(&mut self, p: Vec3f, size: Vec2f, color: u32, alpha: f32) {
		let tint = rgb(color).vec4(alpha * crate::render::GLOW_STRENGTH);
		self.quad(p, size, Vec2f::dup(-1.), Vec2f::dup(2.), tint, 1.);
	}
	fn twilight(&mut self, cam: &Camera, level: &Level, lanterns: &[Lamp], t: f32) {
		for &Lamp { center: p, color } in lanterns {
			if cam.visible(p, 1.5) {
				let flame = 0.94 + 0.06 * (t * 4.7 + p.x + p.y).sin();
				let center = p + crate::camera::BACK * 0.39;
				self.spot(center, Vec2f::dup(2.85), color, flame * 0.86);
				self.spot(center, Vec2f::dup(1.25), 0xffcf6a, flame);
			}
		}

		// Each patch of the garden owns one firefly. Its orbit and pulse
		// stay fixed to the scenery even as the viewport changes shape.
		const PATCH: f32 = 3.65;
		for (cell, mut rng) in patches(cam, PATCH) {
			let phase = rng.uniform(0.0..std::f32::consts::TAU);
			let a = phase + t * rng.uniform(0.38..0.85);
			let pulse = 0.5 + 0.5 * (phase + t * rng.uniform(1.2..2.2)).sin();
			let drift = Vec2f(0.42 * a.sin(), 0.32 * (1.7 * a).cos());
			let base = (cell + Vec2f(rng.uniform(0.14..0.86), rng.uniform(0.14..0.86))) * PATCH;
			let p = (base + drift).vec3(level.height(base) + 1.1 + 0.61 * (a * 1.32).sin());
			if !cam.visible(p, 0.6) {
				continue;
			}
			let tint = if rng.chance(0.68) { 0xffcf55 } else { 0x7affed };
			self.spot(p, Vec2f::dup(0.59), tint, 0.94 * pulse);
			let size = 0.032 + pulse * 0.043;
			self.quad(p, Vec2f::dup(size), Vec2f::ZERO, Vec2f::ZERO, rgb(0xfffbd1).vec4(pulse), 2.);
			let gleam = ((pulse - 0.94) / 0.06).max(0.);
			if gleam > 0. {
				self.spot(p, Vec2f(0.32, 0.054), 0xfff9d6, 2.8 * gleam);
				self.spot(p, Vec2f(0.054, 0.42), 0xfff9d6, 2.8 * gleam);
			}
		}
	}
	fn stomp(&mut self, world: usize, foot: Vec3f, t: f32) {
		let spread = t * (2. - t);
		if t < 0.6 {
			self.ripple(foot, 0.6 + 1.35 * spread, 0xffdf9a, 0.48 * (1. - t / 0.6));
		}
		// Irregular spacing and height without consuming gameplay randomness.
		for i in 0..10 {
			let angle = i as f32 * 2.4;
			let dir = Vec2f(angle.cos(), angle.sin());
			let reach = 0.85 + 0.09 * (i % 4) as f32;
			let dust = (dir * (0.54 + reach * spread)).vec3(0.13 + 0.28 * t);
			let age = t * (1. + 0.11 * (i % 4) as f32);
			if age < 1. {
				self.smoke(world, foot + dust, age);
			}
			let height = (1.1 + 0.45 * (i % 3) as f32) * t * (1. - t);
			let chip = (dir * (0.62 + 1.26 * reach * t)).vec3(0.06 + height);
			self.spark(foot + chip, 0.085 * (1. - t), if i % 2 == 0 { 0xc07d48 } else { 0xffda92 });
		}
	}
	fn smoke(&mut self, world: usize, center: Vec3f, age: f32) {
		let [x, y, w, h] = Sprite::Smoke.rect(world, 0, (age * 8.) as usize, false).map(|d| d as f32);
		let size = Vec2f(w, h) * (0.028 + 0.006 * age);
		let tint = rgb(0xffe6b2).vec4(0.77 * (1. - age * age));
		self.quad(center, size, Vec2f(x, y), Vec2f(w, h), tint, -2.);
	}
	fn rail_spark(&mut self, road: Vec3f, car: &RaceCar, index: usize) {
		if car.distance == 0. {
			return;
		}
		// A single pickup skims the slot under the rear bumper. Stagger the
		// flicker between lanes and keep the glint on the car's centerline.
		let phase = car.distance * 0.85 + index as f32 * 0.618;
		let age = phase.fract();
		let flash = (1. - age).powi(2) * (0.85 + 0.15 * (phase.floor() * 4.7).sin());
		let contact = road - (car.forward * 0.56).vec3(0.);
		let p = contact + (-car.forward * (0.055 + age * 0.17)).vec3(0.048 + age * (1. - age) * 0.18);
		self.floor_wash(contact, Vec2f::dup(0.32), 0., rgb(0xff9f14).vec4(0.13 + 0.34 * flash));
		self.spot(p, Vec2f::dup(0.48), 0xffb414, 0.52 + 1.45 * flash);
		let size = 0.045 + 0.066 * flash;
		for aspect in [Vec2f(2.4, 0.48), Vec2f(0.48, 2.9)] {
			self.quad(p, aspect * size, Vec2f::ZERO, Vec2f::ZERO, rgb(0xffd632).vec4(1. - age), 2.);
		}
		self.spark(p, size, 0xfff891);
	}
	fn discharge(&mut self, pos: Vec3f, impact: &BatteryImpact) {
		let age = impact.age;
		let forward = impact.heading;
		let across = Vec2f(-forward.y, forward.x);
		let center = pos + (forward * 0.21).vec3(0.45);
		let fade = 1. - age / 0.21;
		if fade > 0. {
			self.spot(center, Vec2f::dup(2.4), 0x66ceff, fade);
			// A flickering arc bridges the terminals as they separate.
			let phase = (age * 30.).floor();
			let mut prev = None;
			for i in 0..=10 {
				let x = (i as f32 - 5.) * 0.2;
				let jitter = (i as f32 * 2.7 + phase * 4.).sin() * (1. - x.abs()) * 0.27;
				let p =
					center + (across * x * (0.74 + age * 1.4) - forward * (0.1 + age * 2.6)).vec3(0.13 + age * 2.7 + jitter);
				if let Some(q) = prev {
					let half = crate::camera::UP * (0.048 * fade);
					for pos in [p - half, q - half, q + half, q + half, p + half, p - half] {
						self.0.push(Vertex { pos, tint: rgb(0x9effff).vec4(fade), kind: 2., ..Vertex::default() });
					}
				}
				prev = Some(p);
			}
		}
		// Short white-hot streaks fan away from the contact. Leave the
		// pieces visible for a moment after the last spark has died.
		for i in 0..15 {
			let t = age / (0.21 + 0.033 * (i % 5) as f32);
			if t >= 1. {
				continue;
			}
			let angle = i as f32 * 2.4;
			let dir = across * (1.55 * angle.cos()) - forward * (0.88 + 0.64 * angle.sin());
			let color = if i % 3 == 0 { 0xffc33a } else { 0x47caff };
			for j in 0..3 {
				let f = (t - j as f32 * 0.048).max(0.);
				let height = (1. + 2.6 * angle.sin().abs()) * f * (1. - f) - 0.36 * f;
				let p = center + (dir * f + across * (angle.cos() * 0.45)).vec3(height);
				self.spark(p, (0.11 - 0.022 * j as f32) * (1. - t), if j == 0 { 0xf0ffff } else { color });
			}
		}
	}
	fn contacts(&mut self, floor: &Floor, contacts: &[crate::models::Contact], pos: Vec3f, forward: Vec2f) {
		for shadow in contacts {
			let offset = forward * shadow.center.x + Vec2f(-forward.y, forward.x) * shadow.center.y;
			self.pool(floor, pos + offset.vec3(0.), Vec2f::dup(shadow.radius), shadow.opacity);
		}
	}
	fn shadow(&mut self, level: &Level, p: Vec3f, r: f32, lift: f32) {
		let depth = Caramel::at(level, p.xy());
		if depth > 0. {
			// Meet the tilted sprite at the surface. Airborne objects cast a
			// shadow but only crease the chocolate once they touch down.
			let wet = (depth - lift).max(0.);
			let contact = p + crate::camera::UP * (wet / crate::camera::UP.z) + Vec3f::Z * (depth - wet);
			self.floor_wash(contact, Vec2f(1.34, 0.80) * r, 0., rgb(0x58170c).vec4(0.90));
			if wet > 0. {
				let tint = rgb(0xffcc79).vec4(0.85 * wet / Caramel::DEPTH);
				self.ellipse(contact + Vec3f::Z * 0.025, Vec2f(0.88, 0.31) * r, 0., tint, 3.);
			}
		} else {
			self.pool(&level.terrain.floor, p, Vec2f(1.34, 0.86) * r, 0.79);
		}
	}
	fn pool(&mut self, floor: &Floor, p: Vec3f, size: Vec2f, opacity: f32) {
		let tile = floor.at(p.xy());
		self.floor_wash(p, size, tile.south - tile.north, rgb(0x211431).vec4(opacity));
	}
	fn floor_wash(&mut self, p: Vec3f, size: Vec2f, slope: f32, tint: Vec4f) {
		self.ellipse(p + Vec3f::Z * 0.06, size, slope, tint, 1.);
	}
	fn ellipse(&mut self, p: Vec3f, size: Vec2f, slope: f32, tint: Vec4f, kind: f32) {
		// A ground-aligned ellipse foreshortens with the floor.
		for uv in [Vec2f(-1., -1.), Vec2f(1., -1.), Vec2f(1., 1.), Vec2f(-1., -1.), Vec2f(1., 1.), Vec2f(-1., 1.)] {
			self.0.push(Vertex { pos: p + (uv * size).vec3(size.y * uv.y * slope), uv, tint, kind, ..Vertex::default() });
		}
	}
	fn drop(&mut self, p: Vec3f, size: f32) {
		self.quad(p, Vec2f(size, size * 1.25), Vec2f::dup(-1.), Vec2f::dup(2.), Vec4f::ZERO, -5.);
	}

	fn spark(&mut self, p: Vec3f, size: f32, color: u32) {
		self.quad(p, Vec2f::dup(size), Vec2f::ZERO, Vec2f::ZERO, rgb(color).vec4(1.), 2.);
	}
}
fn waterline(level: &Level, p: Vec2f) -> Vec3f {
	let height = match level.world {
		0 => crate::themes::PLAZA_WATERLINE,
		1 => crate::themes::CHOCOLATE_WATERLINE,
		_ => crate::themes::Tile::new(level, p.x as usize, p.y as usize).style().height,
	};
	p.vec3(level.height(p) + height + 0.026)
}

fn direction(v: Vec2f) -> usize {
	((v.y.atan2(v.x) / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as usize
}

fn muzzle_offset(facing: usize, pose: usize, height: f32) -> Vec3f {
	let (x, y) = crate::sprites::muzzle(facing, pose);
	(Vec3f::X * x + crate::camera::UP * y) * (height / crate::sprites::AIM_HEIGHT)
}

// The original bunny launches at 12 pixels per tick, then loses 1.25
// before each step. Evaluate the arc between the 32 Hz frames and hold
// the ears-up pose until the landing restarts the four-frame clip.
fn bunny_hop(time: f32) -> (f32, usize) {
	let tick = (time * 32.) % 19.;
	let height = tick * (12. - 0.625 * (tick + 1.)) / 32.;
	(height.max(0.), (tick as usize / 4).min(3))
}

fn draw_player(layer: &mut Sprites, effects: &mut Sprites, game: &Game, cam: &Camera, p: Vec3f, firing: bool) {
	let level = &game.level;
	let world = level.world;
	let player = &game.player;
	let t = game.time;
	let frame = (t * 10.) as usize;
	if matches!(game.status, Status::Tally | Status::Won) {
		return;
	}
	let death_frame = match game.status {
		Status::Dying(death) => Some(death.frame()),
		Status::Dead if player.liquid.is_none() => Some(Death::FRAMES - 1),
		_ => None,
	};
	if let Some(frame) = death_frame {
		// Pete falls toward the camera. Keep his boots on the same pixel while
		// bringing the lower edge of the card up to the floor along the view ray.
		let sprite = Sprite::Death;
		let bottom = p - crate::camera::UP * sprite.pivot_offset();
		let scale = (cam.eye.z - p.z) / (cam.eye.z - bottom.z);
		let anchor = cam.eye.lerp(bottom, scale);
		layer.sprite(anchor, sprite.rect(world, 0, frame, false), sprite.height(world) * scale, 0.);
		effects.shadow(level, p, 0.56, 0.);
		return;
	}
	if let Status::Liftoff(launch) = game.status {
		use crate::camera::{BACK, UP};
		let mut feet = p;
		let mut shadow = 1.;
		if let Some((progress, frame)) = launch.flight() {
			// Carry the boots and the entire flame past the upper frustum
			// plane, including in portrait and near the south map boundary.
			let flame = Sprite::Exhaust;
			let height = flame.height(world);
			let top = UP + BACK * (cam.extent.y / cam.distance);
			let rise = UP + BACK * 0.32;
			let travel = ((cam.eye - p).dot(top) + height + 0.4) / rise.dot(top);
			let lift = progress * travel;
			feet += rise * lift;
			shadow = 1. - progress;
			// Open up the plume as the boots clear the ground.
			let plume = lift.min(height);
			layer.sprite(feet - UP * plume, flame.rect(world, 0, frame, false), plume, 0.);
			effects.spot(feet - UP * (0.33 * plume), Vec2f::dup(1.7), 0xff932d, 0.80);
			let age = progress * 7.;
			if age < 1. {
				for side in [-1., 1.] {
					effects.smoke(world, p + Vec3f(side * (0.16 + 0.86 * age), 0., 0.14 + 0.23 * age), age);
				}
			}
		}
		effects.pool(&level.terrain.floor, p, Vec2f(0.75, 0.48) * (0.55 + 0.45 * shadow), 0.79 * shadow);
		layer.sprite(feet, Sprite::Liftoff.rect(world, 0, 0, false), Sprite::Liftoff.height(world), 0.);
		return;
	}
	if player.liquid.is_none() {
		effects.shadow(level, p, 0.56, 0.);
	}
	if player.power > 0. {
		effects.spot(p + Vec3f::Z * 0.7, Vec2f::dup(2.4), 0xffc33e, 0.65);
	}
	let intensity = player.muzzle_flash();
	let hero = if player.sinking > 0. {
		Sprite::WaterDeath
	} else if player.water_hurt > 0. {
		Sprite::WaterHurt
	} else if player.liquid.is_some() {
		Sprite::Swim
	} else if player.frog > 0. {
		Sprite::Frog
	} else if player.throwing() {
		Sprite::Throw
	} else {
		Sprite::Hero
	};
	let pose = match hero {
		Sprite::Hero | Sprite::Frog | Sprite::Throw if !player.moving => 4,
		Sprite::Hero => frame % 4,
		Sprite::Frog => frame % 2,
		Sprite::WaterHurt => ((SWIM_HURT_TIME - player.water_hurt) * 32. / 3.) as usize,
		Sprite::Throw => usize::from(intensity < 0.5),
		_ => frame,
	};
	let flash = if player.invulnerable > 0.
		&& (game.triggers.departure.is_none() || player.invulnerable > Triggers::SHIP_GRACE)
		&& (t * 16.) as i32 % 2 == 0
	{
		0.64
	} else {
		0.
	};
	let hero_start = layer.0.len();
	let facing = direction(player.aim);
	// A quick tap can end before the flash does. Keep the gun raised until it fades.
	let gun_flash = hero == Sprite::Hero && intensity > 0.;
	let mut rect = hero.rect(world, facing, pose, firing || gun_flash);
	let mut height = hero.height(world);
	if let Some(exit) = &game.triggers.departure {
		// Expand from the seated pose as the saucer clears the player.
		height *= 0.56 + 0.44 * (exit.age / Triggers::SHIP_GRACE).min(1.);
	}
	if let Some(liquid) = player.liquid {
		let bob = if player.moving { 0.041 * (1. + (t * 12.).sin()) } else { 0.019 * (1. + (t * 5.).sin()) };
		let mut water = waterline(level, player.pos);

		if player.sinking > 0. {
			let phase = player.sinking / SINK_TIME;
			water += player.velocity().norm().vec3(0.) * (0.57 * (phase * 5.).min(1.));
			effects.ripple(water, 0.65 + phase * 1.1, if liquid == Liquid::Tar { 0xf49251 } else { 0xcaffff }, 1. - phase);
			// Submerge successive pixel rows, keeping the original pixel scale.
			let fraction = (1. - player.sinking / SINK_TIME).min(0.45) / 0.45;
			let rows = (rect[3] as f32 * fraction).ceil();
			height *= rows / rect[3] as f32;
			rect[3] = rows as u32;
		}
		if rect[3] > 0 {
			let anchor = water + Vec3f::Y * (hero.pivot_offset() / crate::camera::BACK.z);
			layer.sprite(anchor + Vec3f::Z * bob, rect, height, 0.);
		}
		if liquid == Liquid::Tar {
			for v in &mut layer.0[hero_start..] {
				v.tint = Vec4f(0.58, 0.32, 0.21, 0.);
			}
		}
	} else {
		layer.ground_sprite(level, p, rect, height, flash);
	}
	if gun_flash {
		let muzzle = p + muzzle_offset(facing, pose, height);
		// Move along the view ray so depth testing hides the flash behind
		// Pete's back without moving it off the barrel in screen space.
		let depth = if facing >= 5 { -0.002 } else { 0.002 };
		effects.spot(muzzle, Vec2f::dup(1.34), 0xffbd3a, intensity * 0.76);
		layer.spark(muzzle.lerp(cam.eye, depth), 0.2 * intensity, 0xfffa93);
	}
	// Keep the feet clear of stair treads and raised candy without
	// changing their screen position.
	if level.terrain.floor.at(player.pos).is_ramp() || game.triggers.riding(player.pos) {
		for v in &mut layer.0[hero_start..] {
			v.pos = v.pos.lerp(cam.eye, 0.035);
		}
	}
	if player.shield > 0. && player.sinking == 0. {
		layer.sprite(p + Vec3f(0., 0.22, -0.04), Sprite::Shield.rect(world, 0, frame, false), Sprite::Shield.height(world), 0.);
	}
}

// Pose and upload once per frame. The rink and main view share the
// exact same atlas frames, positions and model vertices.
pub struct Actors<'a> {
	time: f32,
	pub(crate) blast_light: Vec4f,
	platforms: Option<Batch>,
	effects: Batch,
	glass: Option<Batch>,
	resting: [Option<instances::Instances<'a>>; 2],
	layers: [Option<Batch>; 3],
}

// Retain the large model buffers between frames. A busy room can need
// several megabytes of animated vertices even after visibility checks.
#[derive(Default)]
pub struct ModelBuffers {
	models: Sprites,
	mesh: Mesh,
	robots: instances::RestPose,
	springs: instances::RestPose,
}

pub fn prepare<'a>(
	g: &mut dyn IGraphics,
	game: &Game,
	cam: &Camera,
	map: &crate::landscape::Landscape,
	firing: bool,
	buffers: &'a mut ModelBuffers,
) -> Actors<'a> {
	let mut s = Sprites::default();
	let ModelBuffers { models, mesh, robots, springs } = buffers;
	models.0.clear();
	let mut glass = Sprites::default();
	let mut platforms = Sprites::default();
	let mut lower = Sprites::default();
	let mut effects = Sprites::default();
	let level = &game.level;
	let world = level.world;
	let t = game.time;
	let deck = 0.25 + 0.036 * (t * 3.2).sin();
	let ground = |p: Vec2f| {
		// The rider, the key and the bunny all follow the same deck.
		if world == 1 && game.triggers.riding(p) {
			return p.vec3(level.height(p) + deck);
		}
		// Both the key and bunny share their ring's bob with the rider.
		if let Some(&center) = map.buoys.iter().find(|&&c| (p - c).abs().vmax() < 1.) {
			return p.vec3(gallery::buoy_deck(level, center, t).z);
		}
		let map = &level.terrain;
		let step = if (0.0..map.width as f32).contains(&p.x) && (0.0..map.height as f32).contains(&p.y) {
			let tile = crate::themes::Tile::new(level, p.x as usize, p.y as usize);
			if tile.is_false_wall() { 0. } else { tile.style().height.clamp(0., 0.2) }
		} else {
			0.
		};
		p.vec3(level.height(p) + step)
	};
	let player = &game.player;
	let p = if player.underpass { player.pos.vec3(game.player_height()) } else { ground(player.pos) };
	let frame = (t * 10.) as usize;
	let visible = |v: Vec2f| cam.visible(v.vec3(level.height(v) + 1.), 4.);
	// The Gallery toys are costly to pose. Bound the extended robot claws,
	// contact shadows and the mirrored model on the polished floor.
	let toy_visible = |p: Vec3f, height: f32| {
		let center = p.xy().vec3(0.);
		let extent = Vec3f(1.7, 1.7, p.z.abs() + height);
		cam.visible_bounds(Bounds3(center - extent, center + extent))
	};
	let floor = &level.terrain.floor;
	for slosh in game.sloshes.iter().filter(|s| visible(s.pos)) {
		effects.slosh(level, slosh);
	}
	for print in game.sand_prints.iter().filter(|p| visible(p.pos)) {
		effects.sand_print(&level.terrain, print);
	}
	for shadow in &map.contacts {
		if cam.visible(shadow.center, shadow.radius) {
			effects.pool(floor, shadow.center, Vec2f::dup(shadow.radius), shadow.opacity);
		}
	}
	for &center in map.buoys.iter().filter(|&&c| visible(c)) {
		gallery::buoy(&mut platforms, &mut effects, mesh, level, center, t);
	}
	for item in game.pickups.iter().filter(|o| o.visible() && visible(o.pos)) {
		let pos = ground(item.pos);
		let (kind, color) = match item.kind {
			PickupKind::Bunny => (Sprite::Bunny, 0xffdb42),
			PickupKind::Heart => (Sprite::Heart, 0xff4764),
			PickupKind::Food(i) => (Sprite::Health(i), 0xff8174),
			PickupKind::Weapon(w) => (Sprite::Weapon(w.id()), 0xffaf23),
			PickupKind::Jawbreaker(_) => (Sprite::Coin, 0xffdf35),
			PickupKind::Misc(i) => (Sprite::Power(i), 0x6fffff),
		};
		let (height, frame) = match item.kind {
			PickupKind::Bunny => bunny_hop(t),
			PickupKind::Jawbreaker(candy) => {
				// The source clip returns to the round pose between squash frames.
				const CYCLE: [usize; 13] = [0, 1, 2, 3, 4, 0, 5, 6, 7, 8, 9, 10, 11];
				(candy.height, CYCLE[(candy.age * 16.) as usize % CYCLE.len()])
			}
			_ => (0.1 + 0.07 * (t * 4. + pos.x).sin(), frame),
		};
		// Several jawbreakers launch from the same point. Keep their
		// overlapping halos small enough to see the individual sprites.
		let (radius, glow) = if kind == Sprite::Coin { (0.23, 0.18) } else { (0.37, 0.62) };
		effects.shadow(level, pos, radius / (1. + 0.28 * height), height);
		let pos = pos + Vec3f::Z * height;
		effects.spot(pos + Vec3f::Z * 0.46, Vec2f::dup(1.95), color, glow);
		s.ground_sprite(level, pos, kind.rect(world, 0, frame, false), kind.height(world), 0.);
		if kind == Sprite::Bunny {
			for i in 0..3 {
				let a = t * 2. + i as f32 * 2.095;
				let q = pos + Vec3f(a.cos() * 0.57, 0.1, 0.85 + a.sin() * 0.51);
				let r = 0.042 + 0.027 * (a * 5.).sin();
				s.spark(q, r * 1.35, 0xffeff2);
				s.spark(q + Vec3f::Z * r, r, 0xffda28);
				s.spark(q - Vec3f::Z * r, r, 0xffda28);
			}
		}
	}
	for o in level.objects.iter().filter(|o| o.kind == 17 && o.params[0] == 0 && visible(o.pos)) {
		let pos = ground(o.pos) + Vec3f::Z * 0.28;
		effects.spot(pos, Vec2f(2.1, 1.3), 0x6bffff, 0.68);
		for i in 0..10 {
			let a = i as f32 * 2.39 + t;
			s.spark(pos + Vec3f(0.55 * a.sin(), 0.18 * a.cos(), (a * 0.7) % 1.3), 0.05, 0xeaffbf);
		}
	}
	for (index, (pos, car)) in game.triggers.race_cars().enumerate() {
		let road = ground(pos);
		if !toy_visible(road, 1.) {
			continue;
		}
		mesh.clear();
		race_car(mesh, car);
		models.model(mesh, road, car.forward, 0.);
		effects.contacts(floor, &mesh.contacts, road, car.forward);
		effects.rail_spark(road, car, index);
		let nose = road + (car.forward * 0.69).vec3(0.);
		effects.floor_wash(nose, Vec2f::dup(0.55), 0., rgb(0xbdeaff).vec4(0.17));
	}
	for o in game.triggers.items.iter().filter(|o| visible(o.pos)) {
		let id = o.params[0];
		let kind = match o.kind {
			19 => Sprite::Key(id),
			21 => {
				let (sin, cos) = (0.115 * (t * 2.2).sin()).sin_cos();
				platforms.model(&FLOATING_COOKIE, ground(o.pos), Vec2f(cos, sin), 0.);
				let water = waterline(level, o.pos);
				effects.pool(floor, water + Vec3f(0.13, 0.10, 0.), Vec2f::dup(1.99), 0.92);
				effects.ripple(water, 1.55 + 0.043 * (t * 3.2).cos(), 0xffc478, 0.24);
				continue;
			}
			23 => Sprite::Star,
			55 => Sprite::KeyColor(id),
			_ => continue,
		};
		let pos = ground(o.pos);
		let h = kind.height(world);
		let pos = match kind {
			Sprite::Key(_) => {
				effects.spot(pos + Vec3f::Z * 0.46, Vec2f::dup(2.), 0xffff88, 0.75);
				pos + Vec3f::Z * (0.14 + 0.1 * (t * 4.).sin())
			}
			_ => pos,
		};
		// Floor markings draw with platforms, below the gate blast and
		// other effects. They never need a through-wall silhouette.
		let target = if matches!(kind, Sprite::KeyColor(_)) { &mut platforms } else { &mut s };
		target.sprite(pos, kind.rect(world, o.params[1] as usize, frame, false), h, 0.);
	}
	for (i, e) in game.enemies.iter().enumerate() {
		if !e.visible() || !visible(e.pos) {
			continue;
		}
		let pos = ground(e.pos);
		if world == 4 {
			let height = if matches!(e.pose, EnemyPose::Robot(_)) { 3. } else { 2. };
			if !toy_visible(pos, height + e.z.abs()) {
				continue;
			}
		}

		let mut flash = 0.;
		if e.windup > 0. {
			flash = 0.4 + 0.25 * (t * 40.).sin();
			effects.spot(pos + Vec3f::Z * 0.2, Vec2f(2.4, 1.15), 0xff2a1d, 0.9);
		}
		if e.flash > 0. {
			flash = 0.88;
		}
		let cycle = if game.freeze > 0. {
			effects.spot(pos + Vec3f::Z * 0.65, Vec2f::dup(2.), 0x48dbff, 0.7);
			0
		} else {
			(t * 7.) as usize
		};
		let at = pos + Vec3f::Z * e.z;
		mesh.clear();
		let (forward, flash) = match e.pose {
			EnemyPose::HatBunny { distance, emerging } => {
				let kind = Sprite::Enemy(e.kind);
				let dir = if e.facing.x < 0. { 4 } else { 0 };
				let mut rect = kind.rect(world, dir, (distance * 8.) as usize, false);
				// Keep the cropped drawing inside the opening. Start the
				// stretch into the flight arc once the feet are visible.
				let reveal = (0.24 + 1.90 * emerging).min(1.);
				rect[3] = (rect[3] as f32 * reveal).round() as u32;
				let lift = ((emerging - 0.4) / 0.6).max(0.);
				let lift = lift * lift * (3. - 2. * lift);
				let height = kind.height(world) * reveal * (0.36 + 0.64 * lift);
				let brim = pos + Vec3f::Z * HAT_RIM - crate::camera::UP * 0.095;
				s.sprite(brim.lerp(at, lift), rect, height, flash);
				effects.shadow(level, pos, e.radius * 1.3, e.z);
				continue;
			}
			EnemyPose::Hat { charge } => {
				magic_hat(mesh, charge);
				(Vec2f::X, flash)
			}
			EnemyPose::Jack(jack) => {
				jack_in_the_box(mesh, jack.extension(), jack.elapsed());
				(Vec2f::X, flash)
			}
			EnemyPose::Sprite | EnemyPose::Frightened { .. } | EnemyPose::Dino { .. } => {
				effects.shadow(level, pos, e.radius.max(0.32) * 1.3, e.z);
				let (kind, frame) = match e.pose {
					// The scare clip holds each pose for three original 32 Hz ticks.
					EnemyPose::Frightened { elapsed } => (Sprite::FrightenedMuffet, (elapsed * 32. / 3.) as usize),
					EnemyPose::Dino { recovery } => {
						// Compress into takeoff, hold the raised arms in flight, then rebound.
						let frame = if e.z > 0. {
							3
						} else if recovery > 0.11 || (e.windup > 0. && e.windup < 0.10) {
							2
						} else if recovery > 0. || e.windup > 0. {
							1
						} else {
							0
						};
						(Sprite::Enemy(e.kind), frame)
					}
					_ => (Sprite::Enemy(e.kind), cycle + i),
				};
				if kind == Sprite::Enemy(46) {
					effects.poison_skull(at + crate::camera::UP * kind.height(world), world, t);
				}
				let start = s.0.len();
				s.ground_sprite(level, at, kind.rect(world, direction(e.facing), frame, false), kind.height(world), flash);
				if kind == Sprite::Enemy(59) {
					// The tilted card would put a departing clown's head inside
					// the cabin. Stand it over its feet along the same view rays.
					for v in &mut s.0[start..] {
						let ray = cam.eye - v.pos;
						// Limit the correction to the camera pitch at the near edge.
						let pitch = crate::camera::BACK.y / crate::camera::BACK.z;
						v.pos += ray * ((at.y - v.pos.y) / ray.y.max(ray.z * pitch));
					}
				}
				continue;
			}
			EnemyPose::Turtle { heading, distance } => {
				creatures::turtle(mesh, distance);
				(heading, flash)
			}
			EnemyPose::Robot(pose) if pose.march == 0. && pose.heading == Vec2f::Y && flash == 0. => {
				let contacts = robots.place(g, mesh, at, pose.heading, |m| robot(m, pose));
				effects.contacts(floor, contacts, pos, pose.heading);
				continue;
			}
			EnemyPose::Robot(pose) => {
				robot(mesh, pose);
				(pose.heading, flash)
			}
			EnemyPose::EightBall { rotation, .. } => {
				eight_ball(mesh, e.radius, rotation);
				(Vec2f::X, flash)
			}
			EnemyPose::SpinningTop { phase, lean } => {
				spinning_top(mesh, phase, lean);
				(Vec2f::X, flash)
			}
			EnemyPose::Battery { distance } => {
				battery(mesh, e.facing, distance, 0.);
				(e.facing, flash)
			}
			EnemyPose::Slinky { progress: 0. } if e.facing == Vec2f::X && flash == 0. => {
				let contacts = springs.place(g, mesh, at, e.facing, |m| slinky(m, 0.));
				effects.contacts(floor, contacts, pos, e.facing);
				continue;
			}
			EnemyPose::Slinky { progress } => {
				slinky(mesh, progress);
				(e.facing, flash)
			}
			EnemyPose::ClownCar { heading, distance, brake, door } => {
				clown_car(mesh, distance, brake, door);
				(heading, if e.flash > 0. { flash } else { flash * 0.24 })
			}
			EnemyPose::Plant { charge, attack } => {
				creatures::plant(mesh, charge, attack);
				(Vec2f::X, flash * 0.32)
			}
		};
		models.model(mesh, at, forward, flash);
		effects.contacts(floor, &mesh.contacts, pos, forward);
	}
	for impact in game.battery_impacts.iter().filter(|b| visible(b.pos)) {
		let pos = ground(impact.pos);
		mesh.clear();
		battery(mesh, impact.heading, impact.distance, impact.age);
		models.model(mesh, pos, impact.heading, (0.84 - 7. * impact.age).max(0.));
		effects.contacts(floor, &mesh.contacts, pos, impact.heading);
		effects.discharge(pos, impact);
	}
	let mut blast_light = Vec4f::ZERO;
	for bomb in game.triggers.bombs.iter().filter(|b| visible(b.pos)) {
		let light = s.door_bomb(&mut effects, ground(bomb.pos), bomb);
		if light.w > blast_light.w {
			blast_light = light;
		}
	}
	for blast in game.blasts.iter().filter(|b| visible(b.pos)) {
		let frame = blast.frame();
		let pos = ground(blast.pos);
		let anchor = pos - crate::camera::UP * crate::sprites::BLAST_BELOW_FEET;
		s.sprite(anchor, Sprite::Blast.rect(world, 0, frame, false), Sprite::Blast.height(world), 0.);
		let heat = [0.55, 0.85, 1., 0.86, 0.52, 0.17][frame];
		effects.spot(pos + Vec3f::Z * 0.44, Vec2f::dup(2.6), 0xff8124, heat);
	}
	s.splashes(&mut effects, game);
	for stomp in &game.stomps {
		effects.stomp(world, ground(stomp.pos), stomp.age / Stomp::DURATION);
	}
	// The speed shoes share the rocket smoke clip. Leave a warm, fading
	// imprint at each footfall, behind actors and out of the glow pass.
	for puff in &game.dust {
		let age = puff.progress;
		let foot = if puff.underpass { puff.pos.vec3(floor.height_on(puff.pos, true)) } else { ground(puff.pos) };
		let center = foot + (puff.drift * (0.2 + 0.8 * age)).vec3(0.16 + 0.33 * age);
		effects.smoke(world, center, age);
	}
	let mut ships = ship::Ships { models, sprites: &mut s, glass: &mut glass, effects: &mut effects, mesh, game };
	if world == 4 {
		for item in game.triggers.items.iter().filter(|o| o.kind == 49 && visible(o.pos)) {
			let pos = ground(item.pos);
			if toy_visible(pos, 2.) {
				ships.pickup(pos);
			}
		}
	}
	if let Some(exit) = &game.triggers.departure {
		ships.depart(ground(exit.pos), exit);
	}
	if game.triggers.ship > 0. {
		ships.piloted(p);
	} else {
		let layer = if player.underpass { &mut lower } else { &mut s };
		draw_player(layer, &mut effects, game, cam, p, firing);
	}
	for impact in game.water_impacts.iter().filter(|hit| visible(hit.pos)) {
		s.water_impact(&mut effects, level, impact, t);
	}
	for shot in &game.shots {
		if let Some(jet) = shot.water_jet() {
			if visible(shot.pos) {
				s.water_jet(&mut effects, level, &jet, t);
			}
			continue;
		}
		let mut pos = shot.pos.vec3(level.terrain.floor.height_on(shot.pos, shot.underpass) + shot.z);
		// Blend out the difference between the drawn barrel and the physical
		// launch point. The shot keeps its own trajectory as Pete moves or turns.
		if let Some((offset, age)) = shot.gun_launch()
			&& age < 0.09
		{
			let pose = if player.moving { ((t - age + DT) * 10.) as usize % 4 } else { 4 };
			let muzzle = muzzle_offset(direction(offset), pose, Sprite::Hero.height(world));
			pos += (muzzle - offset.vec3(shot.z)) * (1. - age / 0.09);
		}
		let (sprite, color) = match shot.weapon {
			Some(w) => (
				Sprite::Projectile(w.id()),
				match w {
					Weapon::PixieDust => 0xea83ff,
					Weapon::Toothpaste => 0x78edff,
					Weapon::Flamethrower | Weapon::RocketGun => 0xff6023,
					_ => 0xffc128,
				},
			),
			None => (Sprite::Hostile(shot.source), 0xff1839),
		};
		let h = sprite.height(world);
		// Flame streams and the fire ring stack several halos in one place.
		let alpha = if shot.weapon == Some(Weapon::Flamethrower) { 0.36 } else { 0.72 };
		effects.spot(pos, Vec2f::dup(h + 0.65), color, alpha);
		let layer = if shot.underpass { &mut lower } else { &mut s };
		layer.sprite(pos - crate::camera::UP * (h * 0.5), sprite.rect(world, direction(shot.velocity), frame, false), h, 0.);
	}
	for part in &game.particles {
		s.spark(part.pos.vec3(level.terrain.floor.height_on(part.pos, part.underpass) + part.z), part.size, part.color);
	}
	match world {
		0 => plaza::atmosphere(&mut effects, cam, level, t),
		1 => candy::atmosphere(&mut effects, cam, level, t),
		2 => effects.twilight(cam, level, &map.lanterns, t),
		3 => carnival::atmosphere(&mut effects, cam, level, &map.lanterns, t),
		_ => gallery::atmosphere(&mut effects, cam, level, &map.lanterns, t),
	}
	let platforms = (!platforms.0.is_empty()).then(|| Batch::new(g, &platforms.0, BufferUsage::Stream));
	let effects = Batch::new(g, &effects.0, BufferUsage::Stream);
	let layers =
		[&*models, &s, &lower].map(|layer| (!layer.0.is_empty()).then(|| Batch::new(g, &layer.0, BufferUsage::Stream)));
	let glass = (!glass.0.is_empty()).then(|| Batch::new(g, &glass.0, BufferUsage::Stream));
	let resting = [robots.upload(g), springs.upload(g)];
	Actors { time: t, blast_light, platforms, effects, layers, glass, resting }
}

#[test]
fn drifting_particles_follow_time_and_stay_anchored_on_resize() {
	let maps = include_bytes!("../../../assets/mike/maps.bin");
	for world in [0, 1, 3, 4] {
		let level = Level::decode(maps, world, 0).unwrap();
		let focus = level.spawn.vec3(level.height(level.spawn) + crate::camera::FOCUS_HEIGHT);
		let draw = |size, t| {
			let cam = Camera::new(focus, size, &level.terrain);
			let mut effects = Sprites::default();
			match world {
				0 => plaza::atmosphere(&mut effects, &cam, &level, t),
				1 => candy::atmosphere(&mut effects, &cam, &level, t),
				3 => carnival::atmosphere(&mut effects, &cam, &level, &[], t),
				_ => gallery::atmosphere(&mut effects, &cam, &level, &[], t),
			}
			effects.0.into_iter().map(|v| v.pos).collect::<Vec<_>>()
		};
		let wide = Vec2i(1280, 720);
		let points = draw(wide, 0.);
		let portrait = draw(Vec2i(720, 1280), 0.);
		assert!(points.iter().all(|p| p.len_sqr().is_finite()));
		assert!(points.iter().any(|p| portrait.contains(p)));
		assert_ne!(points, draw(wide, 1.));
	}
}

impl Actors<'_> {
	pub fn reflect(
		&self,
		pass: &mut RenderPass<'_>,
		shader: &dyn ShaderProgram,
		instanced: &dyn ShaderProgram,
		uniforms: &dyn UniformVisitor,
	) {
		// Shadows, halos and the occupants of underpasses never reflect.
		for copies in self.resting.iter().flatten() {
			copies.draw(pass, instanced, uniforms, false);
		}
		let [models, sprites, _] = &self.layers;
		for layer in [models, sprites].into_iter().flatten() {
			layer.draw(pass, shader, &[uniforms], true, BlendMode::Solid);
		}
	}

	pub fn draw(
		&self,
		pass: &mut RenderPass<'_>,
		cam: &Camera,
		shader: &dyn ShaderProgram,
		instanced: &dyn ShaderProgram,
		atlas: &dyn Texture2D,
		map: &crate::landscape::Landscape,
	) {
		let uniforms = |silhouette: i32| {
			UniformFn(move |set| {
				set.value("u_transform", &cam.transform);
				set.value("u_view", &crate::camera::BACK);
				set.value("u_eye", &cam.eye);
				let light = map.lighting();
				set.value("u_sun_slope", &light.slope);
				set.value("u_ambient", &light.ambient);
				set.value("u_direct", &light.direct);
				set.value("u_time", &self.time);
				set.value("u_blast_light", &self.blast_light);
				set.value("u_world", &(map.world as i32));
				set.value("u_silhouette", &silhouette);
				set.value("u_atlas", atlas);
				set.value("u_shadow", &*map.shadow);
				set.value("u_shadow_center", &map.shadow_center);
			})
		};
		// Platforms receive the shadows of their riders like other floors.
		if let Some(platforms) = &self.platforms {
			platforms.draw(pass, shader, &[&uniforms(0)], true, BlendMode::Solid);
		}
		self.effects.draw(pass, shader, &[&uniforms(0)], true, BlendMode::Alpha);
		// Paint atlas silhouettes behind the regular depth-tested sprites.
		// Reuse the same vertices so clipped poses and moving shots line up.
		// Under a bridge the lower silhouettes must also show through
		// actors on the deck, even when both occupy the same screen pixels.
		let [models, sprites, lower] = &self.layers;
		for silhouette in [true, false] {
			let mode = uniforms(i32::from(silhouette));
			for copies in self.resting.iter().flatten() {
				copies.draw(pass, instanced, &mode, silhouette);
			}
			if let Some(models) = models {
				models.draw(pass, shader, &[&mode], !silhouette, if silhouette { BlendMode::Alpha } else { BlendMode::Solid });
			}
		}
		for sprites in [sprites, lower].into_iter().flatten() {
			sprites.draw(pass, shader, &[&uniforms(1)], false, BlendMode::Alpha);
			sprites.draw(pass, shader, &[&uniforms(0)], true, BlendMode::Solid);
		}
		if let Some(glass) = &self.glass {
			glass.draw(pass, shader, &[&uniforms(0)], true, BlendMode::Alpha);
		}
	}
}

#[test]
fn mirrored_sprite_pivots_at_its_feet() {
	let mut sprites = Sprites::default();
	let foot = Vec3f(3., 4., STOREY);
	sprites.sprite(foot, [0, 0, 20, 40], 1.6, 0.);
	for v in sprites.0 {
		let pivot = v.pos - v.normal;
		assert!((pivot.y - foot.y).abs() < 0.0001);
		assert!((pivot.z - foot.z).abs() < 0.0001);
	}
}

#[test]
fn bunny_poses_restart_on_landing() {
	let hop = |tick: f32| bunny_hop(tick / 32.);
	assert_eq!(hop(0.), (0., 0));
	assert_eq!(hop(4.).1, 1);
	assert_eq!(hop(9.), (51.75 / 32., 2));
	assert_eq!(hop(18.).1, 3);
	assert_eq!(hop(19.), (0., 0));
}
