//! Interactive map objects and floor effects. Coordinates are in tiles, with
//! doors using their authored sprite origins and teleports using their centers.
use super::*;
use liquid::{DEATH, WATER};

#[cfg(test)]
mod tests;
mod track;
pub use track::RaceCar;

const WIND: u16 = 1 << 8;
const STAIRS: u16 = 1 << 10;

pub(super) enum Hazard {
	None,
	Hit,
	Fatal,
}

impl TileAttr {
	pub const HURT: u16 = 1 << 5;
	/// Walkable ground that halves movement speed, including tar seepage and caramel.
	pub const FRICTION: u16 = 1 << 11;
	/// Low-traction surfaces, including ice and circus slime.
	pub const SLIPPERY: u16 = 1 << 12;

	/// Velocity imparted by the floor, in tiles per second.
	pub fn wind(self) -> Vec2f {
		if self.bits & WIND == 0 {
			return Vec2f::ZERO;
		}
		direction(self.parm as u8) * (self.data[0] as f32 * 0.5)
	}
}

struct Door {
	min: Vec2f,
	max: Vec2f,
}

impl Door {
	fn intersects(&self, p: Vec2f, r: f32) -> bool {
		p.x + r > self.min.x && p.y + r > self.min.y && p.x - r < self.max.x && p.y - r < self.max.y
	}
}

impl MapObject {
	/// The five sets of door artwork have different origins relative to
	/// the passage. Edges here are in source pixels before conversion.
	fn door(&self) -> Option<Door> {
		let mut origin = self.pos;
		let (left, top, right, bottom) = match self.kind {
			// Each clown marker lies in the left tile of a three-tile gap.
			// Center the original 72-pixel blocker and the model together.
			20 => {
				origin.x = origin.x.floor() + 1.5;
				(-36., -34., 36., 6.)
			}
			22 => (15., -42., 130., 9.),
			31 => (-3., -36., 93., 3.),
			44 => (-6., -42., 84., 10.),
			52 => (-40., -68., 44., 5.),
			_ => return None,
		};
		Some(Door { min: origin + Vec2f(left, top) / 32., max: origin + Vec2f(right, bottom) / 32. })
	}

	/// Shared anchor for the door model, opening animation and map marker.
	pub fn door_center(&self) -> Option<Vec2f> {
		let d = self.door()?;
		// Unlike the upright doors, the truck pivots at the center of
		// its footprint, halfway between the two rows of wheels.
		if self.kind == 52 {
			return Some((d.min + d.max) * 0.5);
		}
		// The three-tile castle gate starts at the jamb. Its collision
		// rectangle is slightly narrower and offset to the left.
		let x = if self.kind == 44 { self.pos.x.round() + 1.5 } else { (d.min.x + d.max.x) * 0.5 };
		Some(Vec2f(x, self.pos.y))
	}

	pub fn door_width(&self) -> Option<f32> {
		let d = self.door()?;
		Some(d.max.x - d.min.x)
	}
}

/// A planted charge stays with its door, even if the player leaves.
/// The original clip holds six fuse poses and two blast poses for 4/32 s each.
pub struct DoorBomb {
	pub pos: Vec2f,
	pub color: u8,
	ticks: u16,
}

impl DoorBomb {
	const DETONATION: u16 = 3 * TICKS_PER_SECOND / 4;
	const CLEAR: u16 = TICKS_PER_SECOND;
	/// Includes the smoke tail after the collision and door mesh clear.
	pub const BLAST_DURATION: f32 = 1.25;

	/// Seconds relative to detonation. Negative while the fuse is burning.
	pub fn blast_age(&self) -> f32 {
		(f32::from(self.ticks) - f32::from(Self::DETONATION)) * DT
	}

	pub fn blocking(&self) -> bool {
		self.ticks < Self::CLEAR
	}
}

struct Teleport {
	center: Vec2f,
	half: Vec2f,
	destination: Vec2f,
}

/// A departing saucer is scenery. The player can move and fire immediately.
pub struct ShipDeparture {
	pub pos: Vec2f,
	pub heading: Vec2f,
	pub age: f32,
}

impl ShipDeparture {
	pub const DURATION: f32 = 0.47;
}

pub struct Triggers {
	/// Remaining visible objects, including the current position of each moving hazard.
	pub items: Vec<MapObject>,
	pub bombs: Vec<DoorBomb>,
	pub keys: u8,
	pub ship: f32,
	pub ship_heading: Vec2f,
	pub departure: Option<ShipDeparture>,
	pub teleported: bool,
	// Several courses have two or three locks of the same color. Do not lose
	// a key when the player explores a second branch before using the first.
	inventory: [u8; 6],
	teleports: Vec<Teleport>,
	cars: Vec<RaceCar>,
}

impl Triggers {
	pub const SHIP_DURATION: f32 = 15.;
	pub const SHIP_WARNING: f32 = 3.;
	pub const SHIP_GRACE: f32 = 0.12;

	pub fn new(level: &Level) -> Self {
		let mut items = Vec::new();
		let mut teleports = Vec::new();
		let mut cars = Vec::new();
		for &object in &level.objects {
			match object.kind {
				17 if object.params[0] == 0 => {
					let [_, id, w, h] = object.params;
					let dest = level.objects.iter().find(|p| p.kind == 17 && p.params[..2] == [1, id]);
					if let Some(dest) = dest {
						let mut half = if w == 0 && h == 0 { Vec2f::dup(0.46) } else { Vec2f(w as f32, h as f32) / 32. };
						// Some Games Gallery portals are painted on the front
						// of walls. Expose the trigger just beyond that face.
						if level.terrain.bits(object.pos) & 15 == 15 {
							half.y = half.y.max(1.1 - object.pos.y.fract());
						}
						teleports.push(Teleport { center: object.pos, half, destination: dest.pos });
					}
				}
				18 => {
					cars.push(RaceCar::new(object, &level.terrain));
					items.push(object);
				}
				_ => {}
			}
		}
		// Cars occupy a stable prefix; other objects can disappear in any order.
		items.extend(level.objects.iter().copied().filter(|o| matches!(o.kind, 19..=23 | 31 | 44 | 49 | 52 | 55)));
		Self {
			items,
			teleports,
			cars,
			bombs: Vec::new(),
			inventory: [0; 6],
			keys: 0,
			ship: 0.,
			ship_heading: Vec2f::X,
			departure: None,
			teleported: false,
		}
	}

	pub fn riding(&self, pos: Vec2f) -> bool {
		self.items.iter().any(|o| o.kind == 21 && aboard(pos, o.pos))
	}

	pub(super) fn footing(&self, level: &Level, pos: Vec2f, lower: bool) -> u16 {
		if self.ship > 0. || self.riding(pos) { 0 } else { level.footing(pos, lower) }
	}

	pub fn blocked(&self, p: Vec2f, radius: f32) -> bool {
		self.items.iter().filter_map(MapObject::door).any(|door| door.intersects(p, radius))
	}

	#[cfg(test)]
	pub(super) fn can_unlock(&self, pos: Vec2f, radius: f32) -> bool {
		self.items
			.iter()
			.any(|o| o.door().is_some_and(|door| door.intersects(pos, radius)) && self.keys & (1 << o.params[0]) != 0)
	}

	pub fn teleport_destination(&self, p: Vec2f) -> Option<Vec2f> {
		self.teleports.iter().find_map(|portal| {
			let delta = p - portal.center;
			(delta.x.abs() < portal.half.x + PLAYER_RADIUS && delta.y.abs() < portal.half.y + PLAYER_RADIUS)
				.then_some(portal.destination)
		})
	}

	/// Actor velocity excludes external forces. Moving platforms and wind
	/// carry the player independently, so stepping off leaves no residual drift.
	pub(super) fn motion(&self, bits: u16, pos: Vec2f, mut target: Vec2f, velocity: Vec2f) -> Vec2f {
		let mut response = 24.;

		if self.ship > 0. {
			target *= 11. / target.len().max(7.5);
		} else if !self.riding(pos) {
			if bits & STAIRS != 0 {
				target.y *= 0.5;
			}
			if bits & (TileAttr::FRICTION | WATER) != 0 {
				target *= 0.5;
			}
			if bits & TileAttr::SLIPPERY != 0 {
				response *= 0.2;
				target *= 2.;
			}
		}
		velocity.lerp(target, DT * response)
	}

	fn carry(&mut self, level: &Level, pos: Vec2f) -> (Vec2f, bool) {
		let mut carry = None;
		for pad in self.items.iter_mut().filter(|o| o.kind == 21) {
			let dir = level.terrain.alternate(pad.pos);
			if matches!(dir, 1 | 3 | 5 | 7) {
				pad.params[1] = dir;
			}
			let delta = match pad.params[1] {
				1 => -Vec2f::Y,
				3 => Vec2f::X,
				5 => Vec2f::Y,
				7 => -Vec2f::X,
				_ => Vec2f::ZERO,
			} * (DT * pad.params[0] as f32);
			if aboard(pos, pad.pos) {
				carry = Some(delta);
			}
			pad.pos += delta;
		}
		if let Some(delta) = carry {
			return (delta, true);
		}
		(level.shore_attr(pos).wind() * DT, false)
	}

	// Only ordinary doors clear on contact. Leave the castle door in
	// items until the blast clears so shots and movement agree.
	fn unlock(&mut self, item: MapObject) -> bool {
		if item.kind != 44 {
			return self.take_key(item.params[0]);
		}
		let pos = item.door_center().unwrap();
		let color = item.params[0];
		if !self.bombs.iter().any(|b| b.pos == pos) && self.take_key(color) {
			self.bombs.push(DoorBomb { pos, color, ticks: 0 });
		}
		false
	}

	fn advance_bombs(&mut self, cues: &mut Cues) {
		self.bombs.retain_mut(|bomb| {
			bomb.ticks += 1;
			if bomb.ticks == DoorBomb::DETONATION {
				cues.emit(Cue::DoorBlast);
			}
			if bomb.ticks == DoorBomb::CLEAR {
				self.items.retain(|item| item.door_center() != Some(bomb.pos));
			}
			// Give the smoke and splinters time to settle.
			bomb.blast_age() < DoorBomb::BLAST_DURATION
		});
	}

	fn take_key(&mut self, color: u8) -> bool {
		let Some(n) = self.inventory.get_mut(color as usize) else {
			return false;
		};
		if *n == 0 {
			return false;
		}
		*n -= 1;
		if *n == 0 {
			self.keys &= !(1 << color);
		}
		true
	}
}

fn aboard(p: Vec2f, platform: Vec2f) -> bool {
	let d = p - platform;
	d.x.abs() < 1.25 && d.y.abs() < 1.25
}

// Source directions run clockwise from north. Diagonals apply full force
// on each axis, as do the diagonal exits on the race tracks.
fn direction(d: u8) -> Vec2f {
	match d {
		0 => -Vec2f::Y,
		1 => Vec2f(1., -1.),
		2 => Vec2f::X,
		3 => Vec2f(1., 1.),
		4 => Vec2f::Y,
		5 => Vec2f(-1., 1.),
		6 => -Vec2f::X,
		7 => Vec2f(-1., -1.),
		_ => Vec2f::ZERO,
	}
}

impl Game {
	fn advance_ship(&mut self) {
		let t = &mut self.triggers;
		if let Some(exit) = &mut t.departure {
			exit.age += DT;
			if exit.age >= ShipDeparture::DURATION {
				t.departure = None;
			}
		}
		if t.ship <= 0. {
			return;
		}
		// Slew the engines toward the aim stick even on a full reversal.
		let h = t.ship_heading;
		let aim = self.player.aim;
		let angle = (h.x * aim.y - h.y * aim.x).atan2(h.dot(aim));
		let (s, c) = angle.clamp(-14. * DT, 14. * DT).sin_cos();
		t.ship_heading = (h * c + Vec2f(-h.y, h.x) * s).norm();
		t.ship = (t.ship - DT).max(0.);
		if t.ship == 0. {
			t.departure = Some(ShipDeparture { pos: self.player.pos, heading: t.ship_heading, age: 0. });
			self.cues.emit(Cue::ExitShip);
		}
	}

	pub(super) fn update_triggers(&mut self, old_pos: Vec2f) -> Hazard {
		self.triggers.teleported = false;
		self.triggers.advance_bombs(&mut self.cues);
		self.advance_ship();
		let (carry, _) = self.triggers.carry(&self.level, old_pos);
		if carry != Vec2f::ZERO {
			self.player.travel(&self.level.terrain, carry);
		}
		let mut hurt = self.triggers.advance_cars(&self.level.terrain, self.player.pos, &mut self.cues);
		for i in (self.triggers.cars.len()..self.triggers.items.len()).rev() {
			let item = self.triggers.items[i];
			let pos = self.player.pos;
			let color = item.params[0];
			if let Some(door) = item.door() {
				if !door.intersects(pos, PLAYER_RADIUS) {
					continue;
				}
				if !self.triggers.unlock(item) {
					// Keep the component parallel to the door for wall sliding.
					self.player.pos = if !door.intersects(Vec2f(pos.x, old_pos.y), PLAYER_RADIUS) {
						Vec2f(pos.x, old_pos.y)
					} else if !door.intersects(Vec2f(old_pos.x, pos.y), PLAYER_RADIUS) {
						Vec2f(old_pos.x, pos.y)
					} else {
						old_pos
					};
					continue;
				}
				self.burst(pos, 0xffb255, 18);
			} else {
				match item.kind {
					19 if pos.distance_sqr(item.pos) < 0.85 * 0.85 && color < 6 => {
						self.triggers.inventory[color as usize] += 1;
						self.triggers.keys |= 1 << color;
						self.burst(item.pos, 0xffdb52, 12);
					}
					23 if pos.distance_sqr(item.pos) < (PLAYER_RADIUS + 0.3125).powi(2) => {
						hurt = true;
						self.burst(item.pos, 0xff6666, 8);
						self.triggers.items.swap_remove(i);
						continue;
					}
					49 if self.triggers.ship == 0. && pos.distance_sqr(item.pos) < 1.0 => {
						self.triggers.ship = Triggers::SHIP_DURATION;
						self.triggers.ship_heading = self.player.aim;
						self.burst(item.pos, 0x7affff, 16);
					}
					_ => continue,
				}
			}
			self.triggers.items.swap_remove(i);
			self.cues.emit(match item.kind {
				19 => Cue::Key,
				20 => Cue::ClownDoor,
				52 => Cue::TruckDoor,
				31 => Cue::Crumble,
				_ => Cue::Pickup,
			});
		}
		if self.triggers.ship > 0. {
			self.player.liquid = None;
			self.player.invulnerable = self.player.invulnerable.max(Triggers::SHIP_GRACE);
			return Hazard::None;
		}
		if let Some(destination) = self.triggers.teleport_destination(self.player.pos) {
			self.burst(self.player.pos, 0xa680ff, 15);
			self.player.liquid = Liquid::from_bits(self.triggers.footing(&self.level, destination, false));
			self.player.water_hurt = 0.;
			self.player.pos = destination;
			self.player.underpass = false;
			self.player.velocity = Vec2f::ZERO;
			self.player.shield = self.player.shield.max(2.);
			self.triggers.teleported = true;
			self.cues.emit(Cue::Pickup);
			self.burst(destination, 0x7bffff, 20);
			return Hazard::None;
		}
		let bits = self.triggers.footing(&self.level, self.player.pos, self.player.underpass);
		self.contact(bits, old_pos);
		if bits & DEATH != 0 && self.player.invulnerable <= 0. {
			Hazard::Fatal
		} else if hurt || bits & TileAttr::HURT != 0 {
			Hazard::Hit
		} else {
			Hazard::None
		}
	}
}
