//! Pressure jets follow the live projectile train. The sheets of spray,
//! drops and wet marks are visual only and use no simulation randomness.
use super::*;
use std::f32::consts::TAU;

const STREAM: f32 = -3.;
const PUDDLE: f32 = -4.;

impl Sprites {
	pub(super) fn water_jet(&mut self, effects: &mut Self, level: &Level, jet: &WaterJet, time: f32) {
		let dir = jet.travel.x.signum();
		// In the map the projectile starts a little beyond the painted
		// spout. Ease from the model's actual opening into that lane.
		let nozzle = Vec2f((jet.origin.x - dir * 1.4).round() + dir * 1.05, jet.origin.y.round());
		let base = level.height(jet.origin);
		let center = |t: f32| {
			let lane = jet.origin + jet.travel * t + (nozzle - jet.origin) * (1. - t).powi(5);
			lane.vec3(base + WaterJet::height(t))
		};
		// Sample a swept tube. Surface flow is measured from the nozzle,
		// independent of which projectile owns this part of the curve.
		const SIDES: usize = 10;
		let ring = |t: f32| {
			let p = center(t);
			let up = Vec3f(-(2.33 - 6.92 * t) / jet.travel.x, 0., 1.).norm();
			let d = t * jet.travel.x.abs();
			let wave = d * 6.2 - time * 32. + nozzle.y;
			let radius = 0.132 + 0.043 * t + (0.009 + 0.022 * t) * wave.sin();
			std::array::from_fn::<_, SIDES, _>(|i| {
				let angle = i as f32 * TAU / SIDES as f32;
				let (sin, cos) = angle.sin_cos();
				let normal = up * cos + Vec3f::Y * sin;
				let r = radius * (1. + 0.085 * t * (3. * angle + wave * 1.7).sin());
				Vertex { pos: p + normal * r, normal, uv: Vec2f(d, t), kind: STREAM, ..Vertex::default() }
			})
		};
		let mut prev = ring(jet.start);
		for i in 1..=3 {
			let next = ring(jet.start + (jet.end - jet.start) * (i as f32 / 3.));
			for j in 0..SIDES {
				let k = (j + 1) % SIDES;
				self.0.extend([prev[j], prev[k], next[k], prev[j], next[k], next[j]]);
			}
			prev = next;
		}
		let t = (jet.start + jet.end) * 0.5;
		let foot = center(t).xy().vec3(base);
		effects.floor_wash(foot, Vec2f(0.82, 0.235), 0., rgb(0x062076).vec4(0.24));
		// A bead tears off and falls below the faster core.
		let phase = (time - t * WaterJet::LIFETIME) * 47. + nozzle.x;
		let offset = Vec3f(0., phase.cos() * 0.43 * t, 0.23 * phase.sin() * t - 0.42 * t * t);
		self.drop(center(t) + offset, 0.045 + 0.065 * t);
	}

	pub(super) fn water_impact(&mut self, effects: &mut Self, level: &Level, hit: &WaterImpact, time: f32) {
		if hit.jet.start < hit.jet.end {
			self.water_jet(effects, level, &hit.jet, time);
		}
		let direction = hit.jet.travel.x.signum();
		let z = WaterJet::height(hit.jet.end);
		let pool = level.pool(hit.pos.x as i32, hit.pos.y as i32);
		let floor = waterline(level, hit.pos);
		let landing = z < 0.15;
		let p = if landing { floor } else { hit.pos.vec3(level.height(hit.pos) + z) };
		let dry = (hit.dry - WaterJet::SPACING).max(0.);
		let flow = (1. - dry / 0.22).max(0.);
		let spread = (hit.age * 3.1).min(1.).sqrt();
		let fade = (1. - dry / (WaterImpact::DURATION - WaterJet::SPACING)).max(0.);
		let seed = hit.pos.x * 0.43 + hit.pos.y;
		if landing {
			let size = Vec2f(1.84, 1.27) * (0.29 + 0.71 * spread);
			let tint = Vec4f(hit.age, flow, if pool { 1. } else { 0. }, fade);
			for uv in [Vec2f(-1., -1.), Vec2f(1., -1.), Vec2f(1., 1.), Vec2f(-1., -1.), Vec2f(1., 1.), Vec2f(-1., 1.)] {
				let pos = floor + (size * uv * Vec2f(direction, 1.)).vec3(0.033);
				effects.0.push(Vertex { pos, uv, tint, kind: PUDDLE, ..Vertex::default() });
			}
		}
		if flow > 0. {
			// A low, ragged crown flares out along the direction of travel.
			let rim = |i: usize| {
				let a = i as f32 * TAU / 24.;
				let dir = Vec2f(a.cos(), a.sin());
				let crest = (a * 7. + time * 13. + seed).cos() * 0.35 + (a * 4. - time * 16.).cos() * 0.15 + 0.5;
				let h = (0.14 + 0.36 * crest * crest) * flow;
				let fan = dir + Vec2f(direction * if landing { 0.51 } else { -0.57 }, 0.);
				let vertex = |offset: Vec3f, color: u32| Vertex {
					pos: p + offset,
					tint: rgb(color).vec4(1.),
					kind: 2.,
					..Vertex::default()
				};
				[
					vertex((dir * 0.065).vec3(0.), 0x1787df),
					vertex((fan * 0.23 * flow).vec3(h * 0.7), 0x51d5ff),
					vertex((fan * (0.30 + 0.13 * crest) * flow).vec3(h), 0xefffff),
				]
			};
			let mut a = rim(0);
			for i in 1..=24 {
				let b = rim(i);
				for j in 0..2 {
					self.0.extend([a[j], b[j], b[j + 1], a[j], b[j + 1], a[j + 1]]);
				}
				a = b;
			}
		}
		// Independent little parabolas continue after the supply cuts off.
		for i in 0..16 {
			let a = i as f32 * 2.4 + seed;
			let lifetime = 0.23 + 0.033 * (i % 6) as f32;
			let t = (hit.age / lifetime + i as f32 * 0.618).fract();
			if t * lifetime > hit.age || dry > t * lifetime {
				continue;
			}
			let vel = Vec2f(a.cos() + direction * if landing { 0.58 } else { -0.72 }, a.sin());
			let z = (0.34 + 0.43 * (a * 3.8).cos().abs()) * 4. * t * (1. - t);
			let pos = p + (vel * (0.1 + 0.69 * t)).vec3(z);
			self.drop(pos, (0.083 + 0.066 * (a * 4.3).sin().abs()) * (1. - 0.45 * t));
		}
	}
}
