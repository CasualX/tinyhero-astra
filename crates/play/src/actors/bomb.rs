//! Decorative only. A castle charge breaks the gate without dealing
//! earthquake damage to the player or to the enemies behind it.
use super::*;
use crate::camera::{BACK, UP};

impl Sprites {
	pub(super) fn door_bomb(&mut self, effects: &mut Self, base: Vec3f, bomb: &DoorBomb) -> Vec4f {
		let t = bomb.blast_age();
		// Mount the key high enough to read over the player's head.
		let lock = base + Vec3f(0., 0.26, 2.32);
		if t < 0. {
			// Leave room for the top of the tilted sprite and its sparks.
			let mount = lock + BACK * 1.95;
			let heat = 1. + t / 0.75;
			let pulse = (t * (32. + t * 13.)).cos() * 0.5 + 0.5;
			let size = 0.93 + 0.10 * heat * pulse;
			let key = Sprite::Key(bomb.color);
			self.sprite(mount, key.rect(2, 0, 0, false), size, heat * pulse * 0.33);
			let wick = mount + UP * (size * 0.94);
			let remaining = (Vec3f::X * 0.22 + UP * 0.16) * (1. - heat);
			for i in 1..=5 {
				self.spark(wick + remaining * (i as f32 / 5.), 0.057, 0xf49b33);
			}
			let tip = wick + remaining + BACK * 0.01;
			effects.spot(tip, Vec2f::dup(1.3), 0xff7621, 0.85);
			self.spark(tip, 0.12, 0xffef89);
			for i in 0..6 {
				let age = (t * 6. + i as f32 / 6.).rem_euclid(1.);
				let dx = (i as f32 * 4.1 + t * 9.).sin();
				let p = tip + Vec3f::X * (dx * age * 0.37) + UP * (age * (0.5 - age * 0.36));
				self.spark(p, 0.067 * (1. - age), 0xffad29);
			}
			return Vec4f::ZERO;
		}

		effects.detonation(base, t)
	}

	fn detonation(&mut self, base: Vec3f, t: f32) -> Vec4f {
		let origin = base + Vec3f(0., 0.38, 1.58);
		let flash = if t < 0.25 { (-19. * t).exp() } else { 0. };
		let burn = (1. - t / 0.60).max(0.).powi(2);
		if t < 0.32 {
			self.floor_wash(base, Vec2f(4.4, 3.6), 0., rgb(0xff7719).vec4(0.49 * burn));
			self.ripple(base, 0.48 + 14. * t, 0xffdb94, 0.62 * (1. - t / 0.32).powi(2));
		}

		// x, lift, diameter, delay, heat and lifetime. The outer plumes split and
		// rise clear of the doorway while the compact central flash burns out.
		// Push the plume towards the viewer to clear the projecting arch.
		let center = origin + BACK * 3.35 - UP * 0.21;
		let plumes = [
			(-2.10, 0.75, 2.45, 0.02, 0.58, 1.18),
			(1.97, 1.18, 2.86, 0.04, 0.73, 1.08),
			(-0.74, 1.61, 3.18, 0.00, 0.82, 1.21),
			(2.23, -0.43, 2.17, 0.08, 0.68, 0.88),
			(-1.78, -0.59, 2.48, 0.06, 0.79, 0.93),
			(0.62, 1.13, 3.84, 0.03, 1.04, 0.89),
			(-1.10, 0.31, 3.41, 0.01, 1.11, 0.80),
			(1.22, -0.16, 3.26, 0.05, 0.97, 0.71),
			(0.00, -0.26, 3.26, 0.00, 1.28, 0.34),
		];
		for (i, (x, lift, size, delay, heat, life)) in plumes.into_iter().enumerate() {
			let age = t - delay;
			if !(0.0..life).contains(&age) {
				continue;
			}
			let expansion = 1. - (-12. * age).exp();
			let pos = center + Vec3f::X * (x * (expansion + 0.34 * age)) + UP * (lift * expansion + 1.76 * age);
			let diameter = size * (0.25 + expansion * 0.75 + 0.42 * age);
			let opacity = 1. - (age / life).powi(2) * (3. - 2. * age / life);
			let params = Vec4f(age, 8.3 * i as f32, heat - 2.64 * age, opacity);
			self.quad(pos, Vec2f::dup(diameter), Vec2f::dup(-1.), Vec2f::dup(2.), params, -7.);
		}
		if flash > 0. {
			self.quad(center, Vec2f::dup(5.8), Vec2f::dup(-1.), Vec2f::dup(2.), rgb(0xffecad).vec4(flash), 1.);
		}
		self.shrapnel(origin, base.z, t);
		// Pinpoints of ash caught in the updraft after the main burst.
		let mut rng = urandom::seeded(610);
		for _ in 0..32 {
			let age = t - rng.uniform(0.14..0.39);
			let life = rng.uniform(0.40..0.84);
			let dx = rng.uniform(-2.6..2.6);
			let drift = rng.uniform(1.7..3.9);
			let height = rng.uniform(-1.12..0.53);
			if !(0.0..life).contains(&age) {
				continue;
			}
			let p = center + Vec3f::X * (dx + 0.16 * (dx + age * 10.).sin()) + UP * (drift * age + height);
			let glow = (age / life * std::f32::consts::PI).sin();
			self.spot(p, Vec2f::dup(0.30), 0xff4308, 1.35 * glow);
			self.quad(p, Vec2f(0.05, 0.065), Vec2f::ZERO, Vec2f::ZERO, rgb(0xffb33e).vec4(glow), 2.);
		}
		origin.vec4(2.1 * flash + 1.16 * burn)
	}

	fn shrapnel(&mut self, origin: Vec3f, floor: f32, t: f32) {
		// Sample entire trajectories in a stable order even after some
		// fragments hit the floor. No particle state to rewind on pause.
		let mut rng = urandom::seeded(44);
		for i in 0..76 {
			let angle: f32 = rng.uniform(0.0..std::f32::consts::TAU);
			let speed = rng.uniform(7.0..23.0);
			let age = t - rng.uniform(0.0..0.085);
			let life = rng.uniform(0.38..0.91);
			let width = rng.uniform(0.020..0.045);
			if !(0.0..life).contains(&age) {
				continue;
			}
			let launch = (Vec3f::X * angle.cos() + UP * angle.sin()) * speed + BACK * 4. + Vec3f::Z * 2.;
			let drag = (-3. * age).exp();
			let head = origin + BACK * 1.65 + launch * ((1. - drag) / 3.) - Vec3f::Z * (9. * age * age);
			if head.z < floor {
				continue;
			}
			let velocity = launch * drag - Vec3f::Z * (18. * age);
			let alpha = 1. - (age / life).powi(2);
			let vertex = |pos, tint| Vertex { pos, tint, kind: 2., ..Vertex::default() };
			if i % 5 == 0 {
				// Small tumbling, charred splinters among the glowing streaks.
				let (s, c) = (angle + age * speed).sin_cos();
				let axis = (Vec3f::X * c + UP * s) * 0.14;
				let edge = (UP * c - Vec3f::X * s) * width * 1.6;
				let dark = rgb(0x261126).vec4(alpha);
				let hot = rgb(0xff6821).vec4(alpha);
				self.0.extend([
					vertex(head - axis, dark),
					vertex(head + edge, dark),
					vertex(head + axis, hot),
					vertex(head - axis, dark),
					vertex(head - edge, hot),
					vertex(head + axis, hot),
				]);
			} else {
				let edge = BACK.cross(velocity).norm() * width;
				let tip = rgb(0xffec91).vec4(alpha);
				self.0.extend([
					vertex(head - edge, tip),
					vertex(head + edge, tip),
					vertex(head - velocity * age.min(0.058), rgb(0xff4c07).vec4(0.)),
				]);
			}
		}
	}
}

#[test]
fn castle_blast_fades_before_the_charge_is_retired() {
	let mut effects = Sprites::default();
	let mut previous_light = f32::INFINITY;
	for tick in 0..=(DoorBomb::BLAST_DURATION / DT).round() as u16 {
		let age = tick as f32 * DT;
		effects.0.clear();
		let light = effects.detonation(Vec3f::ZERO, age);
		assert!(light.w >= 0. && light.w <= previous_light);
		previous_light = light.w;
		assert!(effects.0.iter().all(|v| v.pos.len_sqr().is_finite() && v.tint.len_sqr().is_finite()));
		if tick == 0 {
			assert!(light.w > 0.);
		}
		if (age - 0.75).abs() < DT * 0.5 {
			assert_eq!(light.w, 0.);
			assert!(!effects.0.is_empty());
		}
	}
	assert!(effects.0.is_empty());
}
