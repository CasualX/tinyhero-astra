//! Art direction for the five supplied tilesets. IDs here refer to logical
//! tiles, before the tileset's image translation and animation tables.
use crate::models::{
	self,
	PropKind::{self, *},
};
use cvmath::Vec3f;
use thcore::Level;

mod candy;
pub(crate) mod circus;
mod fairy;
pub(crate) mod gallery;
mod jurassic;
pub(crate) use candy::Caramel;
pub(crate) use fairy::RAMPART;
pub(crate) use jurassic::{SAND, SOIL};

pub(crate) const PLAZA_WATERLINE: f32 = -0.16;
pub(crate) const CHOCOLATE_WATERLINE: f32 = -0.21;

#[derive(Clone, Copy)]
pub struct Tile<'a> {
	pub level: &'a Level,
	pub id: u16,
	pub bits: u16,
	pub x: usize,
	pub y: usize,
}

/// The texture on a wall's face can differ from its cap. Both are logical
/// tile IDs, so animated graphics retain the source tileset's timing.
#[derive(Clone, Copy)]
pub struct Style {
	pub height: f32,
	pub top: u16,
	pub side: u16,
	pub detail: Option<(PropKind, f32)>,
	pub bevel: f32,
}

impl<'a> Tile<'a> {
	pub fn new(level: &'a Level, x: usize, y: usize) -> Self {
		let map = &level.terrain;
		let id = map.tiles[y * map.width + x] & 0x7ff;
		Self { level, id, bits: map.attributes[id as usize].bits, x, y }
	}
	pub(crate) fn neighbor(self, dx: i32, dy: i32) -> Option<Self> {
		let x = (self.x as i32 + dx) as usize;
		let y = (self.y as i32 + dy) as usize;
		let map = &self.level.terrain;
		(x < map.width && y < map.height).then(|| Self::new(self.level, x, y))
	}
	/// Grass left visible on a mixed brush. Bits run clockwise from
	/// the northwest corner, in the same order as the cap vertices.
	pub(crate) fn grass_corners(self) -> u8 {
		const NW: u8 = 1;
		const NE: u8 = 2;
		const SE: u8 = 4;
		const SW: u8 = 8;
		match (self.level.world, self.id) {
			(1, 118) | (2, 68 | 126) => NW | NE | SW,
			(1, 119) | (2, 125 | 145) => NW | NE,
			(1, 120) | (2, 69 | 124) => NW | NE | SE,
			(1, 138 | 238) | (2, 106 | 107) => NW | SW,
			(1, 140) | (2, 103 | 104) => NE | SE,
			(1, 158) | (2, 86) => NW | SW | SE,
			(1, 159 | 259) | (2, 65) => SW | SE,
			(1, 160) | (2, 84) => NE | SW | SE,
			(1, 179) | (2, 64 | 83) => SE,
			(1, 180) | (2, 66 | 87) => SW,
			(1, 199) | (2, 123 | 144) => NE,
			(1, 200) | (2, 127 | 146) => NW,
			_ => 0,
		}
	}
	fn solid(self) -> bool {
		self.bits & 15 == 15
	}
	fn seed(self) -> u32 {
		let k = (self.x as u32).wrapping_mul(0x9e3779b9) ^ (self.y as u32).wrapping_mul(0x7f4a7c15);
		k ^ (k >> 16)
	}
	fn base(self) -> Style {
		let world = self.level.world;
		let height = match surface(world, self.id, self.bits) {
			Surface::Water | Surface::Tar => -0.14,
			Surface::Chocolate => CHOCOLATE_WATERLINE,
			_ if self.solid() => 1.15,
			_ => 0.,
		};
		Style { height, top: self.id, side: self.id, bevel: if height > 0. { 0.10 } else { 0. }, detail: None }
	}
	pub fn is_false_wall(self) -> bool {
		self.level.world == 1 && candy::false_wall(self).is_some()
	}
	pub fn style(self) -> Style {
		(THEMES[self.level.world].build)(self)
	}
	pub fn decorate(self, style: Style, mesh: &mut models::Mesh) {
		(THEMES[self.level.world].decorate)(self, style, mesh)
	}
}

pub struct Theme {
	pub name: &'static str,
	build: fn(Tile<'_>) -> Style,
	decorate: fn(Tile<'_>, Style, &mut models::Mesh),
}

pub const THEMES: [Theme; thcore::WORLD_COUNT] = [
	Theme { build: jurassic::build, decorate: jurassic::decorate, name: "PREHISTORIC PLAZA" },
	Theme { build: candy::build, decorate: candy::decorate, name: "CANDY CANE LANE" },
	Theme { build: fairy::build, decorate: fairy::decorate, name: "FAIRY TALE TRAIL" },
	Theme { build: circus::build, decorate: circus::decorate, name: "CLOWNING AROUND" },
	Theme { build: gallery::build, decorate: gallery::decorate, name: "GAMES GALLERY" },
];

/// Surface classes used by landscape.glsl. Most of the image is authored
/// detail. Only flat fills, water and ice receive procedural surface effects.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Surface {
	Art = 1,
	Water,
	Cliff,
	Bevel,
	Outskirts,
	Ground,
	Tar,
	Ice,
	Gate,
	Sandstone,
	Bank,
	Blend,
	TarSeep,
	Frosting,
	Cake,
	Chocolate,
	Cushion,
	Fascia,
	Letter,
	Card,
}

/// The two dry materials which can share a continuous border in each theme.
/// Use the finished top of a cell so scenery keeps the ground beneath it.
pub(crate) fn ground_pair(world: usize) -> Option<[u16; 2]> {
	match world {
		0 => Some([SOIL, SAND]),
		1 => Some([candy::GRASS, candy::CARAMEL]),
		2 => Some([fairy::GRASS, fairy::PATH]),
		_ => None,
	}
}

pub fn surface(world: usize, id: u16, bits: u16) -> Surface {
	match (world, id) {
		(3, circus::BUMPER) => Surface::Cushion,
		(1, candy::MINT | candy::BERRY) => Surface::Frosting,
		(0, 825 | 861..=866) => Surface::Tar,
		(0, 649) | (2, 447 | 487) => Surface::Water,
		(1, _) if bits & 0x80 != 0 => Surface::Chocolate,
		_ if bits & 0x80 != 0 => Surface::Water,
		// The slippery movement flag is also used by slime and pool floats.
		(1, candy::ICE) => Surface::Ice,
		_ if ground_pair(world).is_some_and(|pair| pair.contains(&id)) => Surface::Blend,
		(3, 1) | (4, 62 | 82) => Surface::Ground,
		_ => Surface::Art,
	}
}
