//! Walkable surfaces in map coordinates, independent of scenery and textures.
//! Each patch is two triangles. Stairs climb north. A span has a second pair
//! of triangles at ground level with its own entrances and collision edges.
use crate::TileAttr;
use cvmath::Vec2f;
use std::collections::VecDeque;

pub const STOREY: f32 = 2.4;
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Cover {
	#[default]
	Open,
	Tunnel,
	Span,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Patch {
	pub north: f32,
	pub south: f32,
	pub cover: Cover,
	pub walkable: bool,
	// Connected edges use the source map's N,S,W,E bit order.
	links: u8,
	lower_links: u8,
}

impl Patch {
	pub fn is_ramp(self) -> bool {
		self.north != self.south
	}
	pub fn center(self) -> f32 {
		(self.north + self.south) * 0.5
	}
	pub fn corners(self) -> [f32; 4] {
		[self.north, self.north, self.south, self.south]
	}
	fn flat(&mut self, z: f32) {
		self.north = z;
		self.south = z;
	}
	fn edge(self, face: u8) -> f32 {
		match face {
			1 => self.north,
			2 => self.south,
			_ => self.center(),
		}
	}
	pub fn connected(self, face: u8, lower: bool) -> bool {
		(if lower { self.lower_links } else { self.links }) & face != 0
	}
}

#[derive(Default)]
pub struct Floor {
	width: usize,
	patches: Vec<Patch>,
}

impl Floor {
	pub fn patch(&self, x: usize, y: usize) -> Patch {
		self.patches[y * self.width + x]
	}
	pub fn at(&self, p: Vec2f) -> Patch {
		if p.x < 0. || p.y < 0. || p.x >= self.width as f32 || p.y >= (self.patches.len() / self.width) as f32 {
			return Patch::default();
		}
		self.patch(p.x as usize, p.y as usize)
	}
	pub fn height_on(&self, p: Vec2f, underpass: bool) -> f32 {
		let tile = self.at(p);
		if underpass && tile.cover == Cover::Span {
			return 0.;
		}
		tile.north + (tile.south - tile.north) * p.y.fract()
	}
	pub fn enters_underpass(&self, from: Vec2f, to: Vec2f, underpass: bool) -> bool {
		self.at(to).cover == Cover::Span && self.height_on(from, underpass) < STOREY * 0.5
	}
	pub(crate) fn build(
		world: usize,
		area: usize,
		width: usize,
		tiles: &[u16],
		attrs: &[TileAttr],
		scenery: &crate::Scenery,
	) -> Self {
		let mut floor = Self {
			width,
			patches: tiles
				.iter()
				.enumerate()
				.map(|(i, &raw)| {
					let center = Vec2f((i % width) as f32 + 0.5, (i / width) as f32 + 0.5);
					let bits = attrs[(raw & 2047) as usize].bits;
					Patch { walkable: bits & 15 != 15 && !scenery.contours.contains(center), ..Patch::default() }
				})
				.collect(),
		};
		let mut builder = Builder { world, area, width, tiles, patches: &mut floor.patches };
		builder.stairs();
		builder.landings();
		builder.foundations();
		builder.covers();
		for tunnel in &scenery.tunnels {
			for row in tunnel.y..tunnel.y + tunnel.rows {
				let start = row * width + tunnel.x;
				for patch in &mut builder.patches[start..start + 2] {
					patch.cover = Cover::Tunnel;
				}
			}
		}
		builder.connect();
		floor
	}
}

struct Builder<'a> {
	world: usize,
	area: usize,
	width: usize,
	tiles: &'a [u16],
	patches: &'a mut [Patch],
}

impl Builder<'_> {
	fn id(&self, i: usize) -> u16 {
		self.tiles[i] & 0x7ff
	}
	fn neighbors(&self, i: usize) -> [(usize, u8, u8); 4] {
		let w = self.width;
		[
			(i.wrapping_sub(w), 1, 2),
			(i + w, 2, 1),
			(if i.is_multiple_of(w) { usize::MAX } else { i - 1 }, 4, 8),
			(if (i + 1).is_multiple_of(w) { usize::MAX } else { i + 1 }, 8, 4),
		]
	}

	// Only complete runs join rooms. Some end caps have the same stair
	// attribute as a tread, including six single 1034s around the ice rink.
	fn stairs(&mut self) {
		let w = self.width;
		// Three open passages at the backs of the 4-2 galleries.
		// Use the exposed strip to climb south from the conveyor or
		// carpet. Keep both the entrances and the landings walkable.
		if (self.world, self.area) == (3, 1) && w > 81 && self.patches.len() >= 58 * w {
			for (xs, y) in [(49..52, 56), (70..71, 49), (81..82, 55)] {
				for x in xs {
					let i = y * w + x;
					self.patches[i].south = STOREY * 0.5;
					self.patches[i + w].north = STOREY * 0.5;
					self.patches[i + w].south = STOREY;
				}
			}
		}
		for i in w..self.tiles.len() {
			let tread = |k: usize| {
				self.patches[k].walkable
					&& matches!(
						(self.world, self.id(k)),
						(0, 136..=137 | 156..=157 | 176..=177)
							| (1, 1032..=1034 | 1052..=1054 | 1072..=1074 | 1092..=1094)
							| (2, 836..=838)
							| (3, 378..=380 | 418..=420)
					)
			};
			if !tread(i) || tread(i - w) {
				continue;
			}
			let n = (i..self.tiles.len()).step_by(w).take_while(|&j| tread(j)).count();
			if i + n * w >= self.tiles.len() {
				continue;
			}
			let (top, bottom) = match (self.world, n) {
				// The eastern stairs in Plaza 2 descend into a sunken pit.
				(0, 3) if self.area == 1 && i / w == 88 => (0., -STOREY),
				(0, 3) | (1, 4) | (3, 2) | (2, 7) => (STOREY, 0.),
				(2, 5) => (1.5, 0.),
				(2, 3) => (STOREY, 1.5),
				_ => continue,
			};
			let rise = |row: usize| if row == n { bottom } else { top + (bottom - top) * row as f32 / n as f32 };
			for row in 0..n {
				let p = &mut self.patches[i + w * row];
				p.north = rise(row);
				p.south = rise(row + 1);
			}
		}
	}

	// Flood the flat components between ramps. A single landing determines
	// the elevation of the entire room, including pickup and prop footprints.
	fn landings(&mut self) {
		let mut seen = vec![false; self.tiles.len()];
		let mut room = Vec::new();
		for start in 0..self.tiles.len() {
			if seen[start] || !self.patches[start].walkable || self.patches[start].is_ramp() {
				continue;
			}
			seen[start] = true;
			room.clear();
			room.push(start);
			let mut cursor = 0;
			let mut landing = None;
			let mut z = 0.;
			while cursor < room.len() {
				let i = room[cursor];
				cursor += 1;
				// Freestanding plateaus, disconnected galleries and pool
				// tables have no staircase. Identify them by their floors.
				match (self.world, self.id(i)) {
					(1, 963) if self.tiles[i] & 0x8000 == 0 => z = STOREY,
					(2, 670) => z = STOREY,
					(2, 663 | 664 | 683 | 684) => z = 1.5,
					// The free corners inside a pennant fence can be
					// surrounded by four solid posts and wall cells.
					(3, 322 | 324 | 447 | 681 | 686 | 766) => z = STOREY,
					(4, 444) => z = 0.78,
					_ => {}
				}
				for (j, face, opposite) in self.neighbors(i) {
					let Some(&p) = self.patches.get(j) else { continue };
					if seen[j] || !p.walkable {
						continue;
					}
					if p.is_ramp() {
						if face <= 2 {
							landing = Some(p.edge(opposite));
						}
					} else {
						seen[j] = true;
						room.push(j);
					}
				}
			}
			for &i in &room {
				self.patches[i].flat(landing.unwrap_or(z));
			}
		}
	}

	// Carry the nearest floor into solid footprints, so props and the
	// ends of walls sit on their supporting tier. Prefer the high side at ties.
	fn foundations(&mut self) {
		let mut pending = VecDeque::new();
		let mut done = vec![false; self.tiles.len()];
		for (i, p) in self.patches.iter().enumerate() {
			if p.walkable {
				done[i] = true;
				if p.center() > 0. { pending.push_front(i) } else { pending.push_back(i) }
			}
		}
		while let Some(i) = pending.pop_front() {
			let z = self.patches[i].center();
			for (j, _, _) in self.neighbors(i) {
				if j < done.len() && !done[j] {
					done[j] = true;
					self.patches[j].flat(z);
					pending.push_back(j);
				}
			}
		}
		for i in 0..self.tiles.len() {
			if self.patches[i].walkable {
				continue;
			}
			match (self.world, self.id(i)) {
				// The sandstone wall is itself the riser of a plateau.
				(0, 1..=299 | 1105..=1106 | 1125..=1126 | 1145..=1146 | 1165) => {
					let pit =
						self.area == 1 && (102..=111).contains(&(i % self.width)) && (88..=96).contains(&(i / self.width));
					let z = if pit || self.patches[i].center() < 0. { -STOREY } else { 0. };
					self.patches[i].flat(z);
				}
				(
					1,
					922
					| 924
					| 962
					| 964
					| 982
					| 984
					| 928
					| 961
					| 965
					| 981
					| 985
					| 998
					| 1001..=1005
					| 1031
					| 1035
					| 1042..=1045
					| 1083..=1084
					| 1088
					| 1090
					| 1103..=1104,
				) => self.patches[i].flat(STOREY),
				_ => {}
			}
		}
	}

	fn covers(&mut self) {
		for i in 0..self.tiles.len() {
			if !self.patches[i].walkable {
				continue;
			}
			// The carnival roofs span both the red field and the walkable
			// strips depicting its edges and doorways. Sprite priority varies
			// even inside a single tent, so it cannot determine coverage.
			if self.world == 3 && matches!(self.id(i), 749 | 750 | 766 | 769 | 770 | 809 | 810 | 829 | 830 | 849 | 850) {
				self.patches[i].cover = Cover::Tunnel;
			}
			// The transverse joint extends one cell past the right
			// edge of the three-wide gateway in each castle.
			if self.world == 2 && self.id(i) == 809 {
				self.patches[i].cover = Cover::Tunnel;
			}
			if self.world == 2 && self.id(i) == 1043 {
				for dy in -5..=4 {
					for dx in -1..=1 {
						let j = i as isize + dy * self.width as isize + dx;
						if let Some(p) = self.patches.get_mut(j as usize).filter(|p| p.walkable) {
							p.cover = Cover::Tunnel;
						}
					}
				}
			}
		}
		// Narrow links between the upper rinks. The supplied grid only
		// describes the ice deck. Add an east-west path under each span.
		if (self.world, self.area) == (1, 1) {
			for (x, y, rows) in [(95, 29, 4), (136, 29, 4), (121, 87, 3), (145, 87, 3)] {
				for dy in 0..rows {
					let start = (y + dy) * self.width + x;
					if let Some(row) = self.patches.get_mut(start..start + 7)
						&& row.iter().all(|p| p.north == STOREY)
					{
						for p in row {
							p.cover = Cover::Span;
						}
					}
				}
			}
		}
	}

	fn connect(&mut self) {
		for i in 0..self.tiles.len() {
			let a = self.patches[i];
			for (j, face, opposite) in self.neighbors(i) {
				let Some(&b) = self.patches.get(j) else {
					continue;
				};
				if a.walkable && b.walkable && (a.edge(face) - b.edge(opposite)).abs() < 0.001 {
					self.patches[i].links |= face;
				}
				let ground = |p: Patch| p.cover == Cover::Span || (p.walkable && p.north == 0. && p.south == 0.);
				if (a.cover == Cover::Span || b.cover == Cover::Span) && ground(a) && ground(b) {
					self.patches[i].lower_links |= face;
				}
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::{Controls, DT, Game, Level, PLAYER_RADIUS};

	const MAPS: &[u8] = include_bytes!("../../../assets/mike/maps.bin");

	#[test]
	fn original_stairs_join_their_landings() {
		let mut flights = [0; 5];
		let mut south_ramps = 0;
		for (world, count) in flights.iter_mut().enumerate() {
			for area in 0..3 {
				let map = Level::decode(MAPS, world, area).unwrap().terrain;
				let floor = &map.floor;
				for y in 1..map.height - 1 {
					for x in 1..map.width - 1 {
						let p = floor.patch(x, y);
						if !p.is_ramp() {
							continue;
						}
						assert!(p.connected(1, false) && p.connected(2, false), "broken flight {world}/{area} ({x},{y}) {p:?}");
						assert_eq!(p.north, floor.patch(x, y - 1).south);
						assert_eq!(p.south, floor.patch(x, y + 1).north);
						if p.south > p.north {
							assert_eq!((world, area), (3, 1));
							south_ramps += 1;
							continue;
						}
						if !floor.patch(x - 1, y).is_ramp() && !floor.patch(x, y - 1).is_ramp() {
							*count += 1;
						}
					}
				}
			}
		}
		assert_eq!(flights, [3, 8, 18, 11, 0]);
		assert_eq!(south_ramps, 10); // Three rear entrances, five lanes each two rows deep.
	}

	#[test]
	fn controls_climb_out_of_the_pit() {
		let mut game = Game::new(MAPS, 0, 1);
		game.enemies.clear();
		// Collect the matching key before climbing through the gate.
		game.player.pos = Vec2f(97.9375, 85.34375);
		game.tick(Controls { fire: true, ..Default::default() });
		game.player.pos = Vec2f(107., 92.);
		let mut previous = game.player_height();
		assert_eq!(previous, -STOREY);
		for _ in 0..150 {
			game.tick(Controls { movement: -Vec2f::Y, ..Default::default() });
			let z = game.player_height();
			assert!(z >= previous && z - previous <= 7.5 * DT);
			previous = z;
		}
		assert!(game.player.pos.y < 88., "{:?} {}", game.player.pos, previous);
		assert_eq!(previous, 0.);
		assert_eq!(game.level.height(Vec2f(59., 107.)), STOREY);
	}

	#[test]
	fn candy_bridges_have_two_independent_floors() {
		let mut game = Game::new(MAPS, 1, 1);
		game.enemies.clear();
		let map = &game.level.terrain;
		for (x, y) in [(95., 31.), (136., 31.), (121., 88.5), (145., 88.5)] {
			let center = Vec2f(x + 3.5, y);
			assert_eq!(map.height(center), STOREY);
			assert_eq!(map.floor.height_on(center, true), 0.);
			for dir in [-1., 1.] {
				let player = &mut game.player;
				player.pos = center - Vec2f::X * (dir * 4.);
				assert_eq!(map.height(player.pos), 0.);
				player.travel(map, Vec2f::X * (dir * 4.));
				assert_eq!(player.pos, center);
				assert!(player.underpass);
				// Neither perpendicular wall may transfer the player to the ice.
				let stop = map.slide_on(center, Vec2f::Y * (dir * 4.), PLAYER_RADIUS, true);
				assert_eq!(map.floor.at(stop).cover, Cover::Span);
				player.travel(map, Vec2f::X * (dir * 4.));
				assert_eq!(player.pos, center + Vec2f::X * (dir * 4.));
				assert!(!player.underpass);
				player.pos = center - Vec2f::Y * (dir * 2.);
				player.travel(map, Vec2f::Y * (dir * 4.));
				assert_eq!(player.pos, center + Vec2f::Y * (dir * 2.));
				assert!(!player.underpass);
				assert_eq!(map.height(player.pos), STOREY);
			}
		}
	}

	#[test]
	fn connected_tunnel_roofs_have_open_floors() {
		for (world, area, x, y) in [(0, 1, 44, 22), (0, 2, 98, 63), (2, 0, 117, 145), (3, 1, 146, 103)] {
			let map = Level::decode(MAPS, world, area).unwrap().terrain;
			let p = map.floor.patch(x, y);
			assert_eq!(p.cover, Cover::Tunnel);
			assert_eq!(map.floor.patch(x, y + 1).cover, Cover::Tunnel);
			assert!(p.walkable && p.connected(2, false));
		}
	}
}
