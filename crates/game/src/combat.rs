use super::*;

fn countdown(value: &mut f32) {
	*value = (*value - DT).max(0.0);
}

impl Player {
	pub(super) fn protected(&self) -> bool {
		self.invulnerable > 0. || self.shield > 0.
	}

	pub(super) fn travel(&mut self, terrain: &Terrain, step: Vec2f) {
		let lower = self.underpass || terrain.height(self.pos) < STOREY * 0.5;
		let to = terrain.slide_on(self.pos, step, PLAYER_RADIUS, lower);
		self.underpass = terrain.floor.enters_underpass(self.pos, to, self.underpass);
		self.pos = to;
	}
}

impl Game {
	pub(super) fn control(&mut self, input: Controls) {
		let p = &mut self.player;
		p.flash = (p.flash - DT * 14.).max(0.);
		countdown(&mut p.power);
		countdown(&mut p.water_hurt);
		countdown(&mut p.shield);
		countdown(&mut p.frog);
		countdown(&mut p.cooldown);
		countdown(&mut p.invulnerable);
		let (dir, speed) = input.movement.norm_len();
		if input.aim.len_sqr() > 0.0 {
			p.aim = input.aim.norm();
		} else if speed > 0.0 {
			p.aim = dir;
		}

		// Short acceleration curve for analog and digital movement alike.
		let speed_limit = if p.power > 0. {
			11.0
		} else if p.frog > 0. {
			3.8
		} else {
			WALK_SPEED
		};
		let target = dir * (speed.min(1.0) * speed_limit);
		p.velocity = self.triggers.motion(self.level.footing(p.pos, p.underpass), p.pos, target, p.velocity);
		p.moving = p.velocity.len_sqr() > 0.04;
		if p.moving {
			p.travel(&self.level.terrain, p.velocity * DT);
		}
		if input.switch != 0 {
			let before = self.arsenal.current();
			self.arsenal.cycle(input.switch);
			if self.arsenal.current() != before {
				self.cues.emit(Cue::Win);
			}
		}
	}

	pub(super) fn kick_up_dust(&mut self, from: Vec2f) {
		let p = &self.player;
		if p.power <= 0. || p.liquid.is_some() || self.triggers.ship > 0. || self.triggers.teleported {
			return;
		}
		// Use distance actually covered after resolving walls and doors.
		// The trail follows the feet even when aiming in another direction.
		let step = p.pos - from;
		if !p.moving || step.len_sqr() <= (WALK_SPEED * DT).powi(2) || self.triggers.riding(p.pos) {
			return;
		}
		if self.dust.last().is_some_and(|last| last.pos.distance_sqr(p.pos) < 0.5 * 0.5) {
			return;
		}
		let forward = step.norm();
		let drift = forward.ccw() * (0.47 * (self.time * 53.).sin()) - forward * 0.14;
		self.dust.push(DustPuff { pos: p.pos, underpass: p.underpass, drift, progress: 0. });
	}

	pub(super) fn hurt(&mut self) {
		if self.player.protected() || self.player.hp == 0 {
			return;
		}
		self.player.hp = self.player.hp.saturating_sub(HP_UNIT);
		if self.player.hp > 0 {
			self.say(Speech::Ouch);
		}
		if self.player.liquid.is_some() {
			self.player.water_hurt = SWIM_HURT_TIME;
		}
		self.player.frog = 0.;
		self.triggers.ship = 0.;
		self.player.invulnerable = 1.35;
		self.burst_on(self.player.pos, 0xff484d, 14, self.player.underpass);
	}

	pub(super) fn collect(&mut self) {
		for i in (0..self.pickups.len()).rev() {
			let pickup = &self.pickups[i];
			if pickup.pos.distance(self.player.pos) > 0.85
				|| (self.player_height() - self.level.height(pickup.pos)).abs() > MAX_STEP
			{
				continue;
			}
			let color = match pickup.kind {
				PickupKind::Bunny => {
					self.cues.emit(Cue::Rescue);
					self.rescued += 1;
					0xffec6c
				}
				PickupKind::Heart | PickupKind::Food(_) => {
					let max_hp = self.max_hp();
					if self.player.hp >= max_hp {
						continue;
					}
					self.say(Speech::Food);
					let healing = if self.difficulty == Difficulty::Hard { HP_UNIT } else { 2 * HP_UNIT };
					self.player.hp = (self.player.hp + healing).min(max_hp);
					0xff527e
				}
				PickupKind::Weapon(weapon) => {
					self.arsenal.give(weapon);
					self.cues.emit(Cue::Arm);
					self.weapon_line();
					0xffca18
				}
				PickupKind::Jawbreaker(_) => {
					self.cues.emit(Cue::Coin);
					self.jawbreakers = (self.jawbreakers + 1).min(Bonus::MAX_CANDY);
					0xffe251
				}
				PickupKind::Misc(kind) => {
					if kind != 0 {
						self.cues.emit(Cue::Pickup);
					}
					match kind {
						0 => self.start_quake(),
						1 => self.freeze = FREEZE_DURATION,
						2 => self.player.shield = SHIELD_DURATION,
						3 => self.fire_ring(),
						4 => self.player.power = POWER_DURATION,
						5 => {
							self.extra_lives = self.extra_lives.saturating_add(1);
							self.say(Speech::FreeDude);
						}
						_ => {}
					}
					0x6fffff
				}
			};
			let item = self.pickups.swap_remove(i);
			self.burst(item.pos, color, 22);
		}
	}

	pub(super) fn burst(&mut self, pos: Vec2f, color: u32, count: usize) {
		self.burst_on(pos, color, count, false);
	}
	pub(super) fn burst_on(&mut self, pos: Vec2f, color: u32, count: usize, underpass: bool) {
		for _ in 0..count {
			let rng = &mut self.random;
			self.particles.push(Particle {
				underpass,
				pos,
				color,
				size: rng.uniform(0.04..0.14),
				z: 0.35,
				velocity: Vec2f(rng.uniform(-2.2..2.2), rng.uniform(-2.2..2.2)),
				rise: rng.uniform(0.8..4.2),
				life: rng.uniform(0.21..0.57),
			});
		}
	}

	pub(super) fn update_particles(&mut self) {
		self.particles.retain_mut(|p| {
			p.pos += p.velocity * DT;
			p.z += p.rise * DT;
			p.rise -= 12. * DT;
			p.life -= DT;
			p.size *= 0.98;
			p.life > 0. && p.z > 0.
		});
	}
}
