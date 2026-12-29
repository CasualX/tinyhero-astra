//! Static map geometry. A map tile is one world unit. The low eleven bits
//! reference a logical tile, with layer priority stored above them.

use cvmath::Vec2f;

#[derive(Clone, Copy, Debug, Default)]
pub struct TileAttr {
	pub image: u16,
	pub bits: u16,
	pub parm: i16,
	pub data: [u8; 2],
}

pub struct Terrain {
	pub floor: crate::Floor,
	pub scenery: crate::Scenery,
	pub width: usize,
	pub height: usize,
	pub tiles: Vec<u16>,
	pub attributes: Vec<TileAttr>,
	pub(crate) directions: Vec<u8>,
}

impl Terrain {
	/// Primary walk surface, including ramps and the tops of bridges.
	pub fn height(&self, p: Vec2f) -> f32 {
		self.floor.height_on(p, false)
	}

	fn index(&self, x: i32, y: i32) -> Option<usize> {
		if (x as usize) < self.width && (y as usize) < self.height { Some(y as usize * self.width + x as usize) } else { None }
	}

	fn cell(&self, x: i32, y: i32) -> TileAttr {
		match self.index(x, y) {
			Some(i) => self.attributes[usize::from(self.tiles[i] & 0x7ff)],
			None => TileAttr { bits: 0xf, ..TileAttr::default() },
		}
	}

	pub fn attr(&self, p: Vec2f) -> TileAttr {
		let mut attr = self.cell(p.x.floor() as i32, p.y.floor() as i32);
		if self.scenery.contours.contains(p) {
			attr.bits |= 15;
		}
		attr
	}

	pub fn bits_on(&self, p: Vec2f, underpass: bool) -> u16 {
		if underpass && self.floor.at(p).cover == crate::Cover::Span { 0 } else { self.bits(p) }
	}

	pub fn bits(&self, p: Vec2f) -> u16 {
		self.attr(p).bits
	}

	/// Authored path directions (1 is north, 3 east, 5 south, 7 west).
	pub fn alternate(&self, p: Vec2f) -> u8 {
		self.index(p.x.floor() as i32, p.y.floor() as i32).map_or(0, |i| self.directions[i])
	}

	pub(crate) fn track_direction(&self, p: Vec2f) -> Option<Vec2f> {
		match self.alternate(p) {
			1 => Some(-Vec2f::Y),
			3 => Some(Vec2f::X),
			5 => Some(Vec2f::Y),
			7 => Some(-Vec2f::X),
			_ => None,
		}
	}

	/// Sweep the actor's square footprint across tile boundaries one axis
	/// at a time. A blocked axis can still slide along the other. The
	/// footprint is half-open so a one-tile lane admits a one-tile actor.
	pub(crate) fn slide(&self, from: Vec2f, step: Vec2f, radius: f32) -> Vec2f {
		self.slide_on(from, step, radius, false)
	}

	pub(crate) fn slide_on(&self, from: Vec2f, step: Vec2f, radius: f32, lower: bool) -> Vec2f {
		let grid = self.slide_grid(from, step, radius, lower);
		if self.scenery.contours.is_empty() {
			return grid;
		}
		let p = self.scenery.contours.slide(from, grid - from, radius);
		// An oblique tangent may lead back into a tree or a stair wall.
		// At a pinch point keep the last free position.
		if p != grid && self.slide_grid(from, p - from, radius, lower).distance_sqr(p) > 1e-9 { from } else { p }
	}
	fn slide_grid(&self, from: Vec2f, step: Vec2f, radius: f32, lower: bool) -> Vec2f {
		let mut p = from;
		p.x = self.sweep(p.x, p.y, step.x, radius, true, lower);
		p.y = self.sweep(p.y, p.x, step.y, radius, false, lower);
		p
	}

	fn sweep(&self, start: f32, across: f32, delta: f32, r: f32, horizontal: bool, lower: bool) -> f32 {
		if delta == 0.0 {
			return start;
		}
		let extent = if horizontal { self.width } else { self.height } as f32;
		let end = (start + delta).clamp(r, extent - r);
		let positive = end > start;
		let face = match (horizontal, positive) {
			(true, true) => 4, // left edge of the destination tile
			(true, false) => 8,
			(false, true) => 1,
			(false, false) => 2,
		};
		let dir = if positive { 1 } else { -1 };
		let first = (across - r).floor() as i32;
		let last = ((across + r).ceil() as i32 - 1).max(first);
		let target = if positive { (end + r).ceil() as i32 - 1 } else { (end - r).floor() as i32 };
		let mut cell = start.floor() as i32;
		while (target - cell) * dir > 0 {
			cell += dir;
			for i in first..=last {
				let (x, y) = if horizontal { (cell, i) } else { (i, cell) };
				let pos = Vec2f(x as f32 + 0.5, y as f32 + 0.5);
				let patch = self.floor.at(pos);
				let previous = self.floor.at(pos - if horizontal { Vec2f::X } else { Vec2f::Y } * dir as f32);
				let tunnel = lower && (patch.cover == crate::Cover::Span || previous.cover == crate::Cover::Span);
				// Directional edges still apply on the original floor. Across a
				// span the underside has its own independent set of links.
				let blocked = if tunnel {
					!patch.connected(face, true)
				} else {
					self.cell(x, y).bits & u16::from(face) != 0
						|| (previous.walkable && patch.walkable && !patch.connected(face, false))
				};
				if blocked {
					// Some teleports arrive close to walls. Don't push actors
					// backwards if their footprint already overlaps an edge.
					return if positive { (cell as f32 - r).max(start) } else { (cell as f32 + 1.0 + r).min(start) };
				}
			}
		}
		end
	}
}
