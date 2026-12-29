//! Games Gallery alphabet blocks. The overhead art is two rows of two
//! tiles, with a third row for the front. Only part of that painting is
//! solid, and at turns the next block can borrow part of the front row.
use super::*;
use thcore::Terrain;
use themes::gallery::is_letter;

pub(super) struct Block {
	pub x: usize,
	pub y: usize,
	width: usize,
	depth: usize,
	// Logical IDs at the top left of each complete printed face.
	top: u16,
	front: u16,
}

pub(super) fn layout(map: &Terrain) -> Vec<Block> {
	let w = map.width;
	let mut cells: Vec<_> = map.tiles.iter().map(|t| t & 0x7ff).map(|id| if is_letter(id) { id } else { 0 }).collect();
	let mut blocks = Vec::new();
	let pair = |cells: &[u16], i: usize| i + 1 < cells.len() && i % w + 1 < w && cells[i] != 0 && cells[i + 1] != 0;

	// First locate the lower halves of the lid letters. These pairs
	// survive even on staggered runs. Then fill the short end pieces
	// and inside corners that have no lid of their own.
	for lids in [true, false] {
		for i in 0..cells.len() {
			let id = cells[i];
			if id == 0 {
				continue;
			}
			let width = if pair(&cells, i) { 2 } else { 1 };
			if lids && (!(262..=276).contains(&id) || !id.is_multiple_of(2) || width != 2) {
				continue;
			}
			let back = lids && i >= w && pair(&cells, i - w);
			let next = cells.get(i + w).copied().unwrap_or(0);
			let forward = width == 2 && pair(&cells, i + w) && (!back || next >= 282 && cells[i + w + 1] >= 282);
			let start = if back { i - w } else { i };
			let depth = 1 + usize::from(back) + usize::from(forward);

			// Each row of the tileset has twenty entries. Select the clean
			// artwork for the A and S variants with a baked checker shadow.
			let top = match id & !1 {
				250 | 270 | 290 => 252,
				n @ 262..=276 => n - 20,
				n @ 282..=296 => n - 40,
				n => n,
			};
			let front = match next & !1 {
				290 => 292,
				n @ 282..=296 => n,
				_ => top + 40,
			};
			for row in 0..depth {
				let j = start + row * w;
				cells[j..j + width].fill(0);
			}
			blocks.push(Block { x: i % w, y: start / w, width, depth, top, front });
		}
	}
	blocks
}

const X: Vec3f = Vec3f::X;
const Y: Vec3f = Vec3f::Y;
const Z: Vec3f = Vec3f::Z;

impl Block {
	// Northwest corners of selected full-size blocks. Keep short runs clear
	// behind the rescues and step the skyline up at the ends of long walls.
	// Each extra cube has a lid print, a front print and a slight twist.
	#[rustfmt::skip]
	fn stack(&self, area: usize) -> &'static [(u16, u16, f32)] {
		match (area, self.x, self.y) {
			// ABC on the first long wall, WOW above the wide lane in 5-2.
			(0, 39, 51) | (1, 50, 39) | (2, 28, 68) => &[(252, 294, 0.08)],
			(0, 41, 51) | (1, 107, 21) | (2, 81, 49) => &[(244, 282, -0.035)],
			(0, 43, 51) | (1, 91, 28) | (2, 89, 83) => &[(254, 284, -0.11)],
			(1, 94 | 98, 77) | (2, 17, 8) | (2, 83, 113) => &[(248, 296, 0.055)],
			(1, 96, 77) => &[(282, 292, -0.09)],

			// STACK reads across the south faces along the 5-3 racetrack.
			(2, 73, 83) => &[(256, 292, -0.075)],
			(2, 75, 83) => &[(254, 242, 0.04)],
			(2, 77, 83) => &[(246, 252, 0.01)],
			(2, 79, 83) => &[(244, 254, -0.05)],
			(2, 81, 83) => &[(248, 286, 0.1)],

			// Stepped towers and occasional pairs at corners.
			(0, 55, 43) | (1, 23, 40) | (1, 86, 69) | (2, 20, 61) | (2, 61, 83) | (2, 94, 104) => {
				&[(242, 286, -0.09), (252, 294, 0.15)]
			}
			(0, 55, 45) | (1, 23, 42) | (1, 88, 69) | (2, 20, 63) | (2, 59, 83) | (2, 94, 106) => &[(248, 282, 0.04)],
			(0, 27, 24) | (0, 55, 67) | (1, 58, 39) | (1, 111, 25) | (1, 19, 85)
			| (2, 10, 52) | (2, 38, 68) | (2, 69, 88) | (2, 98, 97) | (2, 73, 113) => &[(256, 292, 0.12)],
			(0, 74, 13) | (0, 102, 41) | (0, 55, 51) | (1, 39, 13) | (1, 48, 31) | (1, 61, 90) | (1, 11, 85)
			| (2, 6, 13) | (2, 27, 48) | (2, 41, 59) | (2, 81, 55) | (2, 67, 109) | (2, 99, 83) => &[(246, 294, -0.08)],
			(0, 30, 67) | (1, 98, 13) | (1, 50, 47) | (1, 84, 77) | (2, 44, 81) | (2, 91, 88) | (2, 67, 94) => {
				&[(254, 284, 0.08), (244, 282, -0.18)]
			}
			_ => &[],
		}
	}

	pub(super) fn build(&self, g: &mut Geometry, level: &Level) {
		// Block lids painted over the pool table apron stop at the cabinet.
		let overhang = self.depth > 1
			&& self.y > 0
			&& matches!(level.terrain.tiles[(self.y - 1) * level.terrain.width + self.x] & 0x7ff, 489 | 490);
		let trim = usize::from(overhang);
		let size = Vec3f(self.width as f32, (self.depth - trim) as f32, 1.82);
		let foot = Vec2f(self.x as f32, (self.y + trim) as f32) + size.xy() * 0.5;
		let mut z = level.height(foot);
		let mut layer = |half: Vec3f, top, front, twist: f32| {
			let center = foot.vec3(z + half.z);
			let turn = Mat3f::rotation(Z, Angle::new(twist));
			for (u, v, id) in [(X, Y, top), (X, -Z, front), (-Y, -Z, top), (Y, -Z, top), (-X, -Z, front)] {
				let axis = u.cross(v);
				let normal = turn * axis;
				let p = center + normal * axis.dot(half).abs();
				let extent = Vec2f(u.dot(half).abs(), v.dot(half).abs());
				Face { p, u: turn * u, v: turn * v, normal, extent }.build(g, &level.terrain, id);
			}
			// Seat the next cube at the bottom of the recessed panel.
			z += half.z * 2. - 0.03;
		};
		layer(size * 0.5 - Vec3f(0.06, 0.06, 0.03), self.top, self.front, 0.);
		for (i, &(top, front, twist)) in self.stack(level.area).iter().enumerate() {
			// Smaller upper cubes stay within the footprint even when rotated.
			let r = 0.82 - 0.15 * i as f32;
			layer(Vec3f(r, r, r - 0.04), top, front, twist);
		}
	}
}

// Local axes run left to right and top to bottom on the printed face,
// including on south walls where the terrain edge runs right to left.
struct Face {
	p: Vec3f,
	u: Vec3f,
	v: Vec3f,
	normal: Vec3f,
	extent: Vec2f,
}

impl Face {
	fn build(&self, g: &mut Geometry, map: &Terrain, id: u16) {
		let paint = rgb(match id {
			242 | 296 => 0xff39c2,
			244 | 292 => 0xff2420,
			246 | 284 => 0xad31ff,
			248 | 294 => 0xffa51b,
			252 | 288 => 0x285eff,
			254 | 286 => 0x4acf27,
			256 | 282 => 0x20cafa,
			_ => unreachable!("unknown alphabet print {id}"),
		});
		let narrow = self.extent.x.min(self.extent.y);
		let inset = (narrow * 0.14).min(0.134);
		// The outside bevel meets the adjacent face on a shared edge.
		// Step down inside the painted rail to the recessed wood panel.
		let ring = |offset: f32, h: f32| {
			let x = self.u * (self.extent.x - offset);
			let y = self.v * (self.extent.y - offset);
			let c = self.p + self.normal * h;
			[c - x - y, c + x - y, c + x + y, c - x + y]
		};
		let mut outer = ring(0., 0.);
		for (offset, h, color) in [
			(inset * 0.37, 0.048, paint * 0.86),
			(inset * 0.73, 0.048, paint * 1.14),
			(inset, -0.003, paint * 0.65),
			(inset + 0.024, -0.03, Vec3f(0.81, 0.50, 0.28)),
		] {
			let inner = ring(offset, h);
			for i in 0..4 {
				let j = (i + 1) % 4;
				let corners = [outer[i], outer[j], inner[j], inner[i]];
				let normal = (outer[j] - outer[i]).cross(inner[i] - outer[i]).norm();
				for k in [0, 1, 2, 0, 2, 3] {
					let pos = corners[k];
					let surface = Vec4f(0., 0.15, pos.dot(self.u), pos.dot(self.v));
					g.0.push(Vertex { pos, normal, color, surface });
				}
			}
			outer = inner;
		}
		// Trim the painted frame, preserving the exact join at pixel 32.
		let rows = if id >= 282 { 1 } else { 2 };
		let point = |x: usize, y: usize| {
			outer[0] + (outer[1] - outer[0]) * (x as f32 / 2.) + (outer[3] - outer[0]) * (y as f32 / rows as f32)
		};
		for row in 0..rows {
			for col in 0..2 {
				let tile = id + col as u16 + 20 * row as u16;
				let color = Vec3f(map.attributes[tile as usize].image as f32, tile as f32, 0.);
				let margin = 5. / 32.;
				let (l, r) = if col == 0 { (margin, 1.) } else { (0., 1. - margin) };
				let (t, b) = if rows == 1 {
					(4. / 32., 1. - 4. / 32.)
				} else if row == 0 {
					(margin, 1.)
				} else {
					(0., 1. - margin)
				};
				let uv = [(0, 0, l, t), (1, 0, r, t), (1, 1, r, b), (0, 1, l, b)];
				for k in [0, 1, 2, 0, 2, 3] {
					let (x, y, u, v) = uv[k];
					g.0.push(Vertex {
						pos: point(col + x, row + y),
						normal: self.normal,
						color,
						surface: Vec4f(Surface::Letter as u8 as f32, 0., u, v),
					});
				}
			}
		}
	}
}

#[test]
fn gallery_blocks_cover_exactly_the_solid_letter_tiles() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 4, area).unwrap();
		let map = &level.terrain;
		let mut covered = vec![false; map.tiles.len()];
		for block in layout(map) {
			for y in block.y..block.y + block.depth {
				for x in block.x..block.x + block.width {
					let i = y * map.width + x;
					assert!(!covered[i], "overlapping blocks in {area} at {x},{y}");
					covered[i] = true;
				}
			}
			assert!(matches!(block.top, 242 | 244 | 246 | 248 | 252 | 254 | 256));
			assert!(matches!(block.front, 282 | 284 | 286 | 288 | 292 | 294 | 296));
		}
		for (i, &tile) in map.tiles.iter().enumerate() {
			let id = tile & 0x7ff;
			assert_eq!(covered[i], is_letter(id), "area {area}, cell {i}");
			if covered[i] {
				assert_eq!(map.attributes[id as usize].bits & 15, 15);
			}
		}
	}
}

#[test]
fn prints_join_across_a_chunk_boundary_and_read_left_to_right() {
	let level = Level::decode(include_bytes!("../../../../assets/mike/maps.bin"), 4, 0).unwrap();
	// The red B and purple J between the C and D in 5-1 straddle x=48.
	let library = Library::new(&level);
	let mut g = Geometry::default();
	for x in [32, 48] {
		g.chunk(&level, &library, x, 48);
	}
	let print: Vec<_> =
		g.0.iter()
			.filter(|v| {
				v.surface.x == Surface::Letter as u8 as f32 && (47.0..49.).contains(&v.pos.x) && (51.0..53.).contains(&v.pos.y)
			})
			.collect();
	for (normal, id) in [(Z, 244.), (Y, 284.)] {
		let faces: Vec<_> = print.as_chunks::<6>().0.iter().filter(|q| q[0].normal == normal).collect();
		assert_eq!(faces[0][0].color.y, id);
		assert_eq!(faces.len(), if normal == Z { 4 } else { 2 });
		for [left, right] in faces.as_chunks::<2>().0 {
			assert!(left[0].pos.x < right[0].pos.x);
			assert_eq!(left[1].pos, right[0].pos);
			assert_eq!(left[1].surface.z, 1.);
			assert_eq!(right[0].surface.z, 0.);
			assert_eq!(left[0].color.y + 1., right[0].color.y);
		}
		if normal == Z {
			assert_eq!(faces[0][5].pos, faces[2][0].pos);
			assert_eq!(faces[0][0].color.y + 20., faces[2][0].color.y);
		}
	}
}

#[test]
fn towers_keep_their_base_footprint() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 4, area).unwrap();
		let blocks = layout(&level.terrain);
		let mut towers = 0;
		for block in &blocks {
			let layers = block.stack(area).len();
			if layers == 0 {
				continue;
			}
			towers += 1;
			assert_eq!((block.width, block.depth), (2, 2));
			let mut geometry = Geometry::default();
			block.build(&mut geometry, &level);
			let center = Vec2f(block.x as f32 + 1., block.y as f32 + 1.);
			for v in &geometry.0 {
				let delta = v.pos.xy() - center;
				assert!(delta.x.abs() < 1. && delta.y.abs() < 1.);
			}
			let peak = geometry.0.iter().map(|v| v.pos.z).fold(0., f32::max);
			assert!(peak > level.height(center) + if layers == 1 { 3. } else { 4. });
		}
		assert!(towers > 0 && towers * 2 < blocks.len());
	}
}
