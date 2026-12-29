//! Read a single area from the external THM1 pack. The five world sections
//! each contain an attribute table and three maps. Prehistoric Plaza adds
//! a PLZ1 scenery section after each area's objects. See tools/pack_plaza.py.

use super::terrain::{Terrain, TileAttr};
use super::{AREAS_PER_WORLD, WORLD_COUNT};
use cvmath::{Vec2f, Vec3f};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapObject {
	pub pos: Vec2f,
	pub kind: u8,
	pub params: [u8; 4],
}

#[derive(Default)]
pub struct Scenery {
	pub(crate) sand: Vec<u8>,
	pub tables: Vec<crate::PoolTable>,
	pub arcade: Option<crate::Arcade>,
	pub(crate) rail_cuts: Vec<Option<u8>>,
	pub ice_sculptures: Vec<(Vec2f, IceFigure)>,
	pub books: Vec<crate::Book>,
	pub cannons: Vec<crate::Cannon>,
	pub tents: Vec<crate::Tent>,
	pub mesas: Vec<Mesa>,
	pub props: Vec<Prop>,
	pub tunnels: Vec<Tunnel>,
	pub(crate) contours: crate::contours::Contours,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IceFigure {
	Bear,
	Penguin,
	Bunny,
}

impl IceFigure {
	pub const WIDTH: usize = 5;
}

pub struct Mesa {
	pub outline: Vec<Vec2f>,
	pub z: f32,
	/// Higher ledges share the collision footprint of the mesa beneath them.
	pub solid: bool,
}

pub struct Prop {
	pub kind: String,
	pub pos: Vec3f,
	pub scale: f32,
	pub rotation: f32,
}

#[derive(Clone, Copy)]
pub struct Tunnel {
	pub x: usize,
	pub y: usize,
	pub rows: usize,
	pub skull: bool,
}

pub struct Level {
	pub world: usize,
	pub area: usize,
	pub terrain: Terrain,
	pub spawn: Vec2f,
	pub objects: Vec<MapObject>,
}

impl Level {
	pub fn decode(maps: &[u8], world: usize, area: usize) -> Result<Self, &'static str> {
		if !maps.starts_with(b"THM1") || world >= WORLD_COUNT || area >= AREAS_PER_WORLD {
			return Err("invalid map pack or area");
		}
		let section = |index: usize| {
			let pos = 4 + 4 * index;
			let mut entry = maps.get(pos..).ok_or("truncated map directory")?;
			let begin = u32::from_be_bytes(read(&mut entry)?) as usize;
			let end = u32::from_be_bytes(read(&mut entry)?) as usize;
			maps.get(begin..end).ok_or("invalid map offsets")
		};
		let first = (AREAS_PER_WORLD + 1) * world;
		let mut table = section(first)?;
		let images = word(&mut table)?;
		if table.is_empty() || !table.len().is_multiple_of(8) || table.len() > 2048 * 8 {
			return Err("invalid tile table size");
		}
		let mut attributes = Vec::with_capacity(table.len() / 8);
		while !table.is_empty() {
			let image = word(&mut table)?;
			if image >= images {
				return Err("invalid tile image");
			}
			attributes.push(TileAttr {
				image,
				bits: word(&mut table)?,
				parm: word(&mut table)? as i16,
				data: read(&mut table)?,
			});
		}

		let mut data = section(first + area + 1)?;
		let width = usize::from(word(&mut data)?);
		let height = usize::from(word(&mut data)?);
		let count = usize::from(word(&mut data)?);
		let cells = width * height;
		let base_size = cells.checked_mul(3).and_then(|n| n.checked_add(count * 14));
		if width < 2 || height < 2 || base_size.is_none_or(|n| n > data.len()) {
			return Err("invalid map dimensions");
		}
		let mut tiles = Vec::with_capacity(cells);
		for _ in 0..cells {
			let tile = word(&mut data)?;
			if usize::from(tile & 0x7ff) >= attributes.len() {
				return Err("invalid logical tile");
			}
			tiles.push(tile);
		}
		let mut directions = data[..cells].to_vec();
		data = &data[cells..];
		let mut objects = Vec::with_capacity(count);
		for _ in 0..count {
			let x = i32::from_be_bytes(read(&mut data)?) as f32 / 32.0;
			let y = i32::from_be_bytes(read(&mut data)?) as f32 / 32.0;
			if !(0.0..width as f32).contains(&x) || !(0.0..height as f32).contains(&y) {
				return Err("object outside map");
			}
			let pos = Vec2f(x, y);
			let kind = u8::try_from(word(&mut data)?).map_err(|_| "invalid object type")?;
			let params = read(&mut data)?;
			objects.push(MapObject { pos, kind, params });
		}

		let scenery = match world {
			0 => Scenery::decode(&mut data, width, height)?,
			1 if area == 1 => Scenery::candy_sculptures(&mut tiles, width),
			2 => {
				let mut scenery = Scenery::fairy_books(&mut tiles, width);
				scenery.fairy_cannons(&mut tiles, width);
				scenery
			}
			3 => {
				crate::circus::stages(&mut tiles, &mut directions, &mut objects, width, area);
				Scenery::circus_tents(&mut tiles, width)
			}
			4 => {
				let mut scenery = Scenery::billiards(&tiles, width);
				scenery.sand_pits(&tiles, width);
				scenery.gallery_walls(&mut tiles, width, area);
				scenery
			}
			_ => Scenery::default(),
		};
		if !data.is_empty() {
			return Err("unexpected trailing map data");
		}
		let spawn = objects.iter().rfind(|o| o.kind == 29).ok_or("no player spawn")?.pos;
		let floor = crate::Floor::build(world, area, width, &tiles, &attributes, &scenery);
		let terrain = Terrain { width, height, tiles, attributes, directions, floor, scenery };
		Ok(Self { world, area, terrain, spawn, objects })
	}

	pub fn height(&self, p: Vec2f) -> f32 {
		self.terrain.height(p)
	}

	pub fn slide(&self, from: Vec2f, step: Vec2f, radius: f32) -> Vec2f {
		self.terrain.slide(from, step, radius)
	}
}

impl Scenery {
	// Three freestanding blocks in 2-2 use the same tiles as the elevated
	// rinks. Replace the enclosed pockets before flooding the walkable floor.
	fn candy_sculptures(tiles: &mut [u16], width: usize) -> Self {
		let mut scenery = Self::default();
		let size = IceFigure::WIDTH;
		for (x, y, figure) in [(9, 62, IceFigure::Bear), (24, 60, IceFigure::Penguin), (38, 57, IceFigure::Bunny)] {
			if x + size > width || y + size > tiles.len() / width || tiles[y * width + x] & 2047 != 961 {
				continue;
			}
			for row in y..y + size {
				let i = row * width + x;
				tiles[i..i + size].fill(52); // grass beneath the plinth
			}
			let corner = Vec2f(x as f32, y as f32);
			let dx = Vec2f::X * size as f32;
			let dy = Vec2f::Y * size as f32;
			scenery.contours.add(&[corner, corner + dx, corner + dx + dy, corner + dy]);
			scenery.ice_sculptures.push((corner + (dx + dy) * 0.5, figure));
		}
		scenery
	}

	fn decode(data: &mut &[u8], width: usize, height: usize) -> Result<Self, &'static str> {
		if read(data)? != *b"PLZ1" {
			return Err("missing Plaza scenery");
		}
		let mesas = word(data)?;
		let props = word(data)?;
		let tunnels = word(data)?;
		let mut scenery = Self::default();
		for _ in 0..mesas {
			let solid = flag(data)?;
			let z = scalar(data)?;
			let count = usize::from(word(data)?);
			if z <= 0. || count < 3 || count > data.len() / 8 {
				return Err("invalid mesa");
			}
			let mut outline = Vec::with_capacity(count);
			for _ in 0..count {
				let p = Vec2f(scalar(data)?, scalar(data)?);
				if !(0.0..=width as f32).contains(&p.x) || !(0.0..=height as f32).contains(&p.y) {
					return Err("mesa outside map");
				}
				outline.push(p);
			}
			let mut edges = outline.iter().zip(outline.iter().cycle().skip(1));
			let area = edges.clone().map(|(&a, &b)| (a - outline[0]).cross(b - outline[0])).sum::<f32>();
			if area == 0. || edges.any(|(a, b)| a == b) {
				return Err("degenerate mesa outline");
			}
			if solid {
				scenery.contours.add(&outline);
			}
			scenery.mesas.push(Mesa { outline, z, solid });
		}
		for _ in 0..props {
			let [len] = read(data)?;
			let (name, rest) = data.split_at_checked(len as usize).ok_or("truncated model name")?;
			*data = rest;
			let kind = std::str::from_utf8(name).map_err(|_| "invalid model name")?;
			if !matches!(kind, "rock" | "palm" | "bush" | "spikes" | "arch" | "fossil" | "fern" | "spire" | "bloom") {
				return Err("unknown Plaza model");
			}
			let pos = Vec3f(scalar(data)?, scalar(data)?, scalar(data)?);
			let scale = scalar(data)?;
			let rotation = scalar(data)?;
			if !(0.0..width as f32).contains(&pos.x) || !(0.0..height as f32).contains(&pos.y) || scale <= 0. {
				return Err("invalid prop placement");
			}
			scenery.props.push(Prop { kind: kind.to_owned(), pos, scale, rotation });
		}
		for _ in 0..tunnels {
			let x = usize::from(word(data)?);
			let y = usize::from(word(data)?);
			let rows = usize::from(word(data)?);
			let skull = flag(data)?;
			if rows == 0 || x + 2 > width || y + rows > height {
				return Err("invalid tunnel bounds");
			}
			scenery.tunnels.push(Tunnel { x, y, rows, skull });
		}
		Ok(scenery)
	}
}

fn read<const N: usize>(data: &mut &[u8]) -> Result<[u8; N], &'static str> {
	let (head, tail) = data.split_first_chunk().ok_or("truncated map data")?;
	*data = tail;
	Ok(*head)
}

fn word(data: &mut &[u8]) -> Result<u16, &'static str> {
	Ok(u16::from_be_bytes(read(data)?))
}

fn scalar(data: &mut &[u8]) -> Result<f32, &'static str> {
	let value = f32::from_be_bytes(read(data)?);
	value.is_finite().then_some(value).ok_or("non-finite scenery value")
}

fn flag(data: &mut &[u8]) -> Result<bool, &'static str> {
	match read(data)? {
		[0] => Ok(false),
		[1] => Ok(true),
		_ => Err("invalid scenery flag"),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const MAPS: &[u8] = include_bytes!("../../../assets/mike/maps.bin");

	#[test]
	fn entrance_sculptures_block_only_their_square_bases() {
		let level = Level::decode(MAPS, 1, 1).unwrap();
		let map = &level.terrain;
		assert_eq!(map.scenery.ice_sculptures.len(), 3);
		let r = crate::PLAYER_RADIUS;
		for &(p, _) in &map.scenery.ice_sculptures {
			for y in -2..=2 {
				for x in -2..=2 {
					let at = p + Vec2f(x as f32, y as f32);
					assert!(!map.floor.at(at).walkable);
					assert_eq!(map.bits(at) & 15, 15);
					assert_eq!(level.height(at), 0.);
				}
			}
			for dir in [Vec2f::X, -Vec2f::X, Vec2f::Y, -Vec2f::Y] {
				let edge = p + dir * (2.5 + r);
				let stop = level.slide(p + dir * 3.25, -dir * 2., r);
				assert!(stop.distance(edge) < 0.001);
				let along = dir.ccw() * 2.;
				assert!(level.slide(edge - along, along * 2., r).distance(edge + along) < 0.001);
			}
		}
	}

	#[test]
	fn campaign_map_records() {
		// Width, height, object count and rescue count from the source maps.
		let expected = [
			[(175, 200, 102, 5), (144, 167, 152, 5), (182, 181, 287, 6)],
			[(198, 161, 288, 5), (170, 178, 246, 6), (179, 188, 378, 7)],
			[(235, 232, 336, 9), (245, 182, 287, 7), (180, 275, 410, 7)],
			[(153, 124, 142, 6), (224, 169, 209, 6), (131, 235, 238, 8)],
			[(115, 100, 210, 7), (154, 108, 417, 6), (108, 128, 409, 10)],
		];
		for (world, areas) in expected.iter().enumerate() {
			for (area, &counts) in areas.iter().enumerate() {
				let level = Level::decode(MAPS, world, area).unwrap();
				let terrain = &level.terrain;
				let bunnies = level.objects.iter().filter(|o| o.kind == 3).count();
				assert_eq!((terrain.width, terrain.height, level.objects.len(), bunnies), counts);
				assert_eq!(terrain.bits(level.spawn) & 15, 0);
			}
		}
	}

	#[test]
	fn floor_paint_is_independent_of_cliff_collision() {
		let level = Level::decode(MAPS, 0, 0).unwrap();
		assert_eq!(level.spawn, Vec2f(84.59375, 25.40625));
		let t = level.terrain;
		assert_eq!(t.tiles[2 * t.width + 76], 985);
		assert_eq!(t.bits(Vec2f(76.5, 2.5)) & 15, 15);
		let t = Level::decode(MAPS, 1, 0).unwrap().terrain;
		assert_eq!(t.alternate(Vec2f(32.5, 5.5)), 3);
		assert_eq!(t.bits(Vec2f(-0.1, 10.)) & 15, 15);
	}

	#[test]
	fn reject_bad_map_directory() {
		assert!(Level::decode(MAPS, WORLD_COUNT, 0).is_err());
		assert!(Level::decode(MAPS, 0, 3).is_err());
		assert!(Level::decode(&MAPS[..23], 0, 0).is_err());
		assert!(Level::decode(&MAPS[..MAPS.len() - 1], WORLD_COUNT - 1, 2).is_err());
	}

	#[test]
	fn plaza_records_and_truncation() {
		// One triangular mesa, a prop and a two-column tunnel.
		let mut bytes = b"PLZ1\0\x01\0\x01\0\x01".to_vec();
		bytes.push(1);
		bytes.extend(2.4f32.to_be_bytes());
		bytes.extend(3u16.to_be_bytes());
		for v in [0f32, 0., 4., 0., 0., 4.] {
			bytes.extend(v.to_be_bytes());
		}
		bytes.extend(b"\x04fern");
		for v in [1f32, 1., 2.4, 1.5, -0.5] {
			bytes.extend(v.to_be_bytes());
		}
		bytes.extend(b"\0\x02\0\x02\0\x02\x01");
		for n in 0..bytes.len() {
			assert!(Scenery::decode(&mut &bytes[..n], 4, 4).is_err());
		}
		let scene = Scenery::decode(&mut bytes.as_slice(), 4, 4).unwrap();
		assert!(scene.contours.contains(Vec2f(1., 1.)));
		assert_eq!(scene.props[0].pos, Vec3f(1., 1., scene.mesas[0].z));
		assert_eq!(scene.props[0].rotation, -0.5);
		assert!(scene.tunnels[0].skull);
		bytes[10] = 0;
		let scene = Scenery::decode(&mut bytes.as_slice(), 4, 4).unwrap();
		assert!(!scene.contours.contains(Vec2f(1., 1.)));
		bytes[11..15].copy_from_slice(&f32::NAN.to_be_bytes());
		assert!(Scenery::decode(&mut bytes.as_slice(), 4, 4).is_err());
	}

	#[test]
	fn diagonal_at_the_basin_rescue_bend() {
		let level = Level::decode(MAPS, 0, 0).unwrap();
		// The long face runs from (93,86) to (102,95). Pushing east
		// should carry us south, preserving our distance to the wall.
		let mut p = Vec2f(95., 89.);
		let radius = 0.25;
		for i in 1..=4 {
			p = level.slide(p, Vec2f(2., 0.), radius);
			assert!((p.x + p.y - (184. + 2. * i as f32)).abs() < 0.0001);
			assert!((p.x - p.y - (7. - radius * 2f32.sqrt())).abs() < 0.0001);
			assert_eq!(level.terrain.bits(p) & 15, 0);
		}
	}

	#[test]
	fn plaza_landmarks_and_passages_are_clear() {
		for area in 0..3 {
			let level = Level::decode(MAPS, 0, area).unwrap();
			let t = &level.terrain;
			for o in level.objects {
				assert!(!t.scenery.contours.contains(o.pos), "area {area} {o:?}");
			}
			for tunnel in &t.scenery.tunnels {
				for x in tunnel.x..tunnel.x + 2 {
					for y in tunnel.y..tunnel.y + tunnel.rows {
						let p = t.floor.patch(x, y);
						assert!(p.walkable && p.cover == crate::Cover::Tunnel, "area {area} ({x},{y})");
					}
				}
			}
		}
	}

	#[test]
	fn swept_sides_and_wall_slide() {
		let mut terrain = Terrain {
			width: 5,
			floor: crate::Floor::default(),
			scenery: Scenery::default(),
			height: 5,
			tiles: vec![0; 25],
			directions: vec![0; 25],
			attributes: vec![TileAttr::default(), TileAttr { bits: 15, ..TileAttr::default() }],
		};
		terrain.tiles[12] = 1;
		let center = Vec2f(2.5, 2.5);
		for axis in [Vec2f::X, -Vec2f::X, Vec2f::Y, -Vec2f::Y] {
			let result = terrain.slide(center - axis * 2., axis * 4., 0.25);
			assert_eq!(result, center - axis * 0.75);
		}
		assert_eq!(terrain.slide(Vec2f(1.75, 2.25), Vec2f(1., 0.4), 0.25), Vec2f(1.75, 2.65));
		terrain.attributes[1].bits = 4;
		assert_eq!(terrain.slide(center + Vec2f::X, -Vec2f::X, 0.25), center);
		assert_eq!(terrain.slide(center - Vec2f::X, Vec2f::X, 0.25), center - Vec2f::X * 0.75);
	}
}
