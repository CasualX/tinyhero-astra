//! Keep the saucer opaque and the pilot in the regular sprite pass.
//! The canopy alone blends over the cockpit once their depth is known.
use super::*;
use crate::{camera::UP, models::gallery::saucer};

pub(super) struct Ships<'a> {
	pub models: &'a mut Sprites,
	pub sprites: &'a mut Sprites,
	pub glass: &'a mut Sprites,
	pub effects: &'a mut Sprites,
	pub mesh: &'a mut Mesh,
	pub game: &'a Game,
}

impl Ships<'_> {
	pub fn pickup(&mut self, p: Vec3f) {
		let t = self.game.time;
		let a = 0.36 * (t * 1.35 + p.x).sin();
		let heading = Vec2f(-a.cos(), a.sin());
		self.draw(p, heading, Vec2f::ZERO, 1., 0.);
	}

	pub fn piloted(&mut self, p: Vec3f) {
		let t = &self.game.triggers;
		let power = (t.ship / Triggers::SHIP_WARNING).min(1.);
		let pilot = self.draw(p, t.ship_heading, self.game.player.velocity(), power, 0.);
		let mut rect = Sprite::Hero.rect(self.game.level.world, direction(t.ship_heading), 4, false);
		rect[3] = 37; // seated, from the waist up
		self.sprites.sprite(pilot - UP * 0.34, rect, 0.70, 0.);
	}

	pub fn depart(&mut self, p: Vec3f, exit: &ShipDeparture) {
		let u = exit.age / ShipDeparture::DURATION;
		self.draw(p, exit.heading, Vec2f::ZERO, 0., u);
		// Leave an expanding ring at the release point as Pete runs on.
		self.effects.spot(p + Vec3f::Z * (1. + 2. * u), Vec2f(1.7, 2.5 + 2. * u), 0x72ffff, 1.6 * (1. - u));
		self.effects.ripple(p, 0.66 + 1.35 * u, 0x88faff, 0.74 * (1. - u));
		for i in 0..12 {
			let a = i as f32 * std::f32::consts::TAU / 12.;
			let dir = Vec2f(a.cos(), a.sin());
			let dz = 0.24 + (1. + (i % 3) as f32) * u * (1. - u);
			let at = p + (dir * (0.62 + u)).vec3(dz);
			self.sprites.spark(at, 0.082 * (1. - u), if i % 2 == 0 { 0x71edff } else { 0xffed85 });
		}
	}

	fn draw(&mut self, foot: Vec3f, heading: Vec2f, velocity: Vec2f, power: f32, exit: f32) -> Vec3f {
		let t = self.game.time;
		let throttle = (velocity.len() / 11.).min(1.);
		let hover = 0.64 + 0.067 * (t * 4.4).sin();
		let scale = 1. - exit * (0.50 + 0.50 * exit);
		let center = foot + Vec3f(0., -exit * (1.2 + 1.5 * exit), hover + exit * (4.4 + 0.6 * exit));
		let tilt = velocity.norm();
		let (s, c) = (0.155 * throttle).sin_cos();
		// Pitch into the direction of travel independently of the aim stick.
		let bank = |p: Vec3f| {
			let along = p.xy().dot(tilt);
			(p.xy() + tilt * ((c - 1.) * along + s * p.z)).vec3(c * p.z - s * along)
		};
		let floor = &self.game.level.terrain.floor;
		self.effects.pool(floor, foot, Vec2f::dup(1.63), 0.84 * scale);
		self.effects.spot(center - Vec3f::Z * 0.33, Vec2f(3.2, 1.64) * scale, 0x55dfff, 0.77);
		self.mesh.clear();
		saucer::lights(self.mesh, t, power, throttle.max(exit));
		let draw = |layer: &mut Sprites, part: &Mesh| {
			let start = layer.0.len();
			layer.model(part, Vec3f::ZERO, heading, 0.);
			for v in &mut layer.0[start..] {
				v.pos = center + bank(v.pos) * scale;
				v.normal = bank(v.normal);
			}
		};
		draw(self.models, &saucer::BODY);
		draw(self.models, self.mesh);
		draw(self.glass, &saucer::CANOPY);
		center + bank(Vec3f::Z * 0.625)
	}
}
