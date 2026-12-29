//! Upright playing and trading card decks. The artwork extends up the
//! original map, but the whole stack sits on one row of solid cells.
//! Loose cards use the floor print in playing_card.glsl.
use super::*;

const X: Vec3f = Vec3f::X;
const Y: Vec3f = Vec3f::Y;
const Z: Vec3f = Vec3f::Z;
const PAPER: u32 = 0xfff4da;
const DEPTH: f32 = 0.46;

pub(super) struct Deck {
	first: u16,
	cols: usize,
	rows: usize,
}

impl Deck {
	// Anchor on the first solid cell. Every deck has an intact bottom row,
	// including the ones crossing a chunk boundary or abutting another deck.
	pub(super) fn at(id: u16) -> Option<Self> {
		match id {
			32 | 36 | 92 | 96 | 156 => Some(Self { first: id - 20, cols: 4, rows: 2 }),
			235 => Some(Self { first: 195, cols: 3, rows: 3 }),
			_ => None,
		}
	}

	pub(super) fn build(&self, g: &mut Geometry, tile: themes::Tile<'_>) {
		let foot = Vec2f(tile.x as f32 + 0.5 * self.cols as f32, tile.y as f32 + 0.5);
		let half = Vec2f(self.cols as f32 * 0.5 - 0.031, self.rows as f32 * 0.5 + 0.08);
		let center = foot.vec3(tile.level.height(foot) + half.y - 0.018);
		let mut mesh = models::Mesh::default();
		stock(&mut mesh, half);
		// The elastic bands converge on the printed stripes at the foot.
		let ties = match self.first {
			76 => Some([(64., 70.), (79., 74.)]),
			136 => Some([(47., 56.), (66., 59.)]),
			_ => None,
		};
		if let Some(ties) = ties {
			for (top, bottom) in ties {
				elastic(&mut mesh, half.y, (top - 64.) / 32., (bottom - 64.) / 32.);
			}
		}
		g.place(&mesh, center, 0., 1.);
		self.print(g, tile, center, half);
	}

	fn print(&self, g: &mut Geometry, tile: themes::Tile<'_>, center: Vec3f, half: Vec2f) {
		// One continuous print per face. Each row of the painting occupies a
		// contiguous run in the tile atlas, even when it wraps to the next
		// atlas line. The filter can cross tile boundaries in both directions.
		let mut rows = [0.; 3];
		for (row, image) in rows.iter_mut().take(self.rows).enumerate() {
			*image = tile.level.terrain.attributes[self.first as usize + row * 20].image as f32;
		}
		let extent = half - Vec2f::dup(0.068);
		for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 0.), (1., 1.), (0., 1.)] {
			let pos = center + Vec3f((2. * u - 1.) * extent.x, DEPTH + 0.006, (1. - 2. * v) * extent.y);
			let surface = Vec4f(Surface::Card as u8 as f32, self.first as f32, u, v);
			g.0.push(Vertex { pos, normal: Y, color: rows.into(), surface });
		}
	}
}

// A rounded rectangle swept through the deck. Shallow grooves model
// groups of sheets, with a bright lip on the first and last cards.
fn stock(m: &mut models::Mesh, half: Vec2f) {
	let ring = |depth: f32, inset: f32| -> [Vec3f; 16] {
		std::array::from_fn(|i| {
			let corner = i / 4;
			let sign = [Vec2f(1., 1.), Vec2f(-1., 1.), Vec2f(-1., -1.), Vec2f(1., -1.)][corner];
			let a = (corner as f32 + (i % 4) as f32 / 3.) * std::f32::consts::FRAC_PI_2;
			let r = 0.151;
			let p = sign * (half - Vec2f::dup(r)) + Vec2f(a.cos(), a.sin()) * (r - inset);
			Vec3f(p.x, depth, p.y)
		})
	};
	let mut prev = ring(-DEPTH, 0.021);
	let mut strip = |next: [Vec3f; 16], color| {
		for i in 0..16 {
			let j = (i + 1) % 16;
			m.quad([prev[i], prev[j], next[j], next[i]], color);
		}
		prev = next;
	};
	for i in 0..12 {
		let y = DEPTH * (i as f32 / 6. - 1.);
		let edge = [0xfff5df, 0xd6c9b9, 0xf2e5d2, 0xe9dbcc][i % 4];
		strip(ring(y + 0.018, 0.), 0x967964);
		strip(ring(y + 0.057, 0.), edge);
		strip(ring(y + DEPTH / 6., 0.021), PAPER);
	}
	for sign in [-1., 1.] {
		let face = ring(sign * DEPTH, 0.021);
		for i in 0..16 {
			m.triangle([face[i], face[(i + 1) % 16], Y * (sign * DEPTH)], PAPER);
		}
	}
}

fn elastic(m: &mut models::Mesh, height: f32, top: f32, bottom: f32) {
	// The narrower ends meet without overlapping where the bands pinch
	// together. Share the bevel at each bend so the edges stay closed.
	let section = |x, y, z, width, inward: Vec3f| {
		let p = Vec3f(x, y, z);
		let edge = X * width;
		let lip = edge + X * 0.019;
		[p - lip + inward, p - edge, p + edge, p + lip + inward]
	};
	let path = [
		section(bottom, -DEPTH - 0.026, -height, 0.026, Y * 0.028),
		section(bottom, -DEPTH - 0.026, height - 0.044, 0.026, Y * 0.028),
		section(bottom, -DEPTH + 0.044, height + 0.028, 0.026, -Z * 0.03),
		section(top, DEPTH - 0.044, height + 0.028, 0.085, -Z * 0.03),
		section(top, DEPTH + 0.026, height - 0.044, 0.085, -Y * 0.028),
		section(bottom, DEPTH + 0.026, -height, 0.026, -Y * 0.028),
	];
	for pair in path.windows(2) {
		let (a, b) = (pair[0], pair[1]);
		for (i, paint) in [0xff9892, 0xf04756, 0x991336].into_iter().enumerate() {
			m.quad([a[i], b[i], b[i + 1], a[i + 1]], paint);
		}
	}
}

#[test]
fn loose_sevens_form_continuous_prints_on_the_checkerboard() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	for (area, count) in [8, 3, 0].into_iter().enumerate() {
		let level = Level::decode(maps, 4, area).unwrap();
		let map = &level.terrain;
		let library = Library::new(&level);
		let mut cards = 0;
		for (i, &cell) in map.tiles.iter().enumerate() {
			if !matches!(cell & 0x7ff, 112 | 132) {
				continue;
			}
			cards += 1;
			for j in 0..12 {
				let k = i + (j / 4) * map.width + j % 4;
				let tile = themes::Tile::new(&level, k % map.width, k / map.width);
				assert_eq!(themes::gallery::seven_cell(tile.id), Some(j as u16));
				assert_eq!(library.styles[k].top, themes::gallery::checker(tile));
				assert_eq!(library.styles[k].height, 0.);
			}
		}
		assert_eq!(cards, count);
	}
}

#[test]
fn gallery_decks_cover_each_solid_card_cell_once_and_join_every_print() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 4, area).unwrap();
		let map = &level.terrain;
		let mut covered = vec![false; map.tiles.len()];
		let mut g = Geometry::default();
		for (i, &cell) in map.tiles.iter().enumerate() {
			let Some(deck) = Deck::at(cell & 0x7ff) else { continue };
			let tile = themes::Tile::new(&level, i % map.width, i / map.width);
			for dx in 0..deck.cols {
				assert!(!covered[i + dx]);
				covered[i + dx] = true;
			}
			g.0.clear();
			deck.build(&mut g, tile);
			let faces: Vec<_> =
				g.0.as_chunks::<6>().0.iter().filter(|q| q[0].surface.x == Surface::Card as u8 as f32).collect();
			assert_eq!(faces.len(), 1);
			let q = faces[0];
			assert_eq!(q[0].surface.y as u16, deck.first);
			assert!(q[0].pos.x < q[1].pos.x && q[0].pos.z > q[5].pos.z);
			for row in 0..deck.rows {
				for col in 0..deck.cols {
					let source = i + col - (deck.rows - 1 - row) * map.width;
					let id = map.tiles[source] & 0x7ff;
					assert_eq!(id, deck.first + (row * 20 + col) as u16);
					assert_eq!(q[0].color[row] as u16 + col as u16, map.attributes[id as usize].image);
				}
			}
		}
		for (i, &cell) in map.tiles.iter().enumerate() {
			assert_eq!(covered[i], matches!(cell & 0x7ff, 32..=39 | 92..=99 | 156..=159 | 235..=237));
		}
	}
}
