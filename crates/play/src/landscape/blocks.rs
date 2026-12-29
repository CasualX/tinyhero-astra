//! Assemble a cell from a floor, retaining faces, an optional rolled lip,
//! and a roof or suspended deck. Heights come from the collision mesh.
//! Shared corners are evaluated identically on either side of chunk seams.
use super::banks::Shore;
use super::*;
use thcore::{Cover, STOREY};
use themes::{SAND, circus};

const SIDES: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
pub(super) const SOFFIT: f32 = STOREY - 0.38;

pub(super) struct Block<'a> {
	pub tile: themes::Tile<'a>,
	pub library: &'a Library,
	pub corners: [Vec2f; 4],
	pub light: [f32; 4],
}

// A mixed brush can leave a patch of grass even between two painted
// cells. Translate its corners to the local cap, keeping only shared ones.
fn shared_corners(mask: u8, dx: i32, dy: i32) -> u8 {
	if mask == 0 {
		return 0;
	}
	const CORNERS: [(i32, i32); 4] = [(0, 0), (1, 0), (1, 1), (0, 1)];
	let mut shared = 0;
	for (i, (x, y)) in CORNERS.into_iter().enumerate() {
		if mask & (1 << i) != 0
			&& let Some(j) = CORNERS.iter().position(|&p| p == (x + dx, y + dy))
		{
			shared |= 1 << j;
		}
	}
	shared
}

impl Block<'_> {
	pub(super) fn texture(&self, id: u16) -> Vec3f {
		Vec3f(self.tile.level.terrain.attributes[id as usize].image as f32, id as f32, 0.)
	}
	pub(super) fn neighbor(&self, edge: usize) -> Option<(thcore::Patch, themes::Style)> {
		let (dx, dy) = SIDES[edge];
		let n = self.tile.neighbor(dx, dy)?;
		let map = &n.level.terrain;
		Some((map.floor.patch(n.x, n.y), self.library.styles[n.y * map.width + n.x]))
	}
	// Average the two incident cliff tangents at each turn of a sandstone
	// contour. The adjoining sand shares the displaced corner, so there is
	// no crack where the rounded cliff meets the path.
	fn corner(&self, p: Vec2f) -> Vec2f {
		let map = &self.tile.level.terrain;
		let mut bend = Vec2f::ZERO;
		let mut count = 0;
		for (dx, dy) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
			let (x, y) = ((p.x as i32 + dx) as usize, (p.y as i32 + dy) as usize);
			if x >= map.width || y >= map.height {
				return p;
			}
			let s = self.library.styles[y * map.width + x];
			if map.floor.patch(x, y).is_ramp() {
				return p;
			}
			if s.top == SAND && s.height > 1. {
				bend += Vec2f(dx as f32 + 0.5, dy as f32 + 0.5);
				count += 1;
			}
		}
		match count {
			1 => p + bend * 0.52,
			3 => p - bend * 0.52,
			_ => p,
		}
	}

	// The same 3x3 footprint is available on either side of a chunk
	// boundary. Only blend with dry ground at this elevation, never
	// with a river bed or the opposite side of a retaining wall.
	fn ground_blend(&self, z: f32) -> [Vec3f; 4] {
		let map = &self.tile.level.terrain;
		let pair = themes::ground_pair(self.tile.level.world).unwrap();
		let mut paint = 0u16;
		let mut ground = 0u16;
		let mut grass = 0u8;
		for dy in -1..=1 {
			for dx in -1..=1 {
				let Some(n) = self.tile.neighbor(dx, dy) else { continue };
				let style = self.library.styles[n.y * map.width + n.x];
				let height = map.floor.patch(n.x, n.y).center() + style.height;
				if (height - z).abs() > 0.01 || !pair.contains(&style.top) {
					continue;
				}
				let bit = 1 << (4 + 3 * dy + dx);
				ground |= bit;
				if style.top == pair[1] {
					paint |= bit;
					grass |= shared_corners(n.grass_corners(), dx, dy);
				}
			}
		}
		let field = Vec3f(paint as f32, ground as f32, grass as f32);
		if self.tile.level.world != 0 {
			return [field; 4];
		}
		self.corners.map(|p| {
			let dust = self.library.dust[p.y as usize * (map.width + 1) + p.x as usize];
			Vec3f(field.x, field.y, dust)
		})
	}

	pub fn build(&self, g: &mut Geometry, style: themes::Style, surface: Surface) {
		let t = self.tile;
		let patch = t.level.terrain.floor.patch(t.x, t.y);
		let plaza = t.level.world == 0;
		let shore = match (t.level.world, surface) {
			(0, Surface::Water) => Some(Shore::River),
			(0, Surface::Tar) => Some(Shore::Tar),
			(1, Surface::Chocolate) => Some(Shore::Chocolate),
			_ => None,
		};
		let pool = shore.is_some();
		let banks = if matches!(t.level.world, 0 | 1) { self.corners.map(|p| t.level.bank(p)) } else { [None; 4] };
		let xy = std::array::from_fn(|i| match banks[i] {
			Some(bank) if pool => bank.wet,
			Some(bank) => bank.dry,
			None if plaza => self.corner(self.corners[i]),
			None => self.corners[i],
		});
		let span = patch.cover == Cover::Span;
		if span {
			self.underpass(g, xy);
		}
		let rock = t.level.world == 0 && style.top == SAND && style.height > 1.;
		let z = patch.corners().map(|z| z + style.height);
		let mut cap = std::array::from_fn::<_, 4, _>(|i| xy[i].vec3(z[i]));
		let mut rim = cap;
		let mut top = self.texture(style.top);
		let side = self.texture(style.side);
		let mut shores = 0u8;
		let mut depths = [[0.; 2]; 4];
		let mut widths = [0.; 4];
		for i in 0..4 {
			let j = (i + 1) % 4;
			// A single sloped strip replaces the vertical cut at the
			// perimeter. Only the liquid cell emits that strip.
			if let (Some(a), Some(b)) = (banks[i], banks[j]) {
				let (dx, dy) = SIDES[i];
				if let Some(n) = t.neighbor(dx, dy)
					&& pool != t.level.pool(n.x as i32, n.y as i32)
				{
					if let Some(kind) = shore {
						shores |= 1 << i;
						g.bank(a, b, z[i], kind);
					}
					continue;
				}
			}
			let mut bottom = self.neighbor(i).map_or([-3.; 2], |(n, s)| {
				let h = n.corners().map(|z| z + s.height);
				[h[(i + 3) % 4], h[(i + 2) % 4]]
			});
			if patch.cover == Cover::Span {
				bottom = bottom.map(|z| z.max(SOFFIT));
			}
			let drop = [z[i] - bottom[0], z[j] - bottom[1]];
			depths[i] = drop;
			// The castle roof is flush with the coping. Keep its joints
			// square, while still building the inner wall of the passage.
			if !(t.level.world == 2 && self.neighbor(i).is_some_and(|(n, _)| n.cover == Cover::Tunnel)) {
				widths[i] = style.bevel.min(drop[0].min(drop[1]).max(0.) * 0.45);
			}
		}
		if t.level.world == 3 && matches!(style.top, circus::STAGE | circus::ROOF) {
			self.stage(g, cap, depths, style.top, surface);
			return;
		}
		if t.level.world == 4 && style.side == 145 {
			self.rail(g, cap, depths);
			return;
		}
		for i in 0..4 {
			if matches!(surface, Surface::Frosting | Surface::Cushion) && style.bevel > 0. {
				cap[i] += self.rim_inset(xy[i], z[i], style.bevel).vec3(0.);
				continue;
			}
			let prev = (i + 3) % 4;
			let next = (i + 1) % 4;
			rim[i].z -= widths[i].max(widths[prev]);
			let inset = (xy[prev] - xy[i]).norm() * widths[i] + (xy[next] - xy[i]).norm() * widths[prev];
			cap[i] += inset.vec3(0.);
		}
		if surface == Surface::Cushion {
			let fabric = circus::fabric(t);
			g.cushion(cap, fabric, self.light);
			g.rounded_sides(cap, rim, depths, widths, fabric, self.light, Surface::Fascia);
			return;
		}
		if pool {
			// Bits 0..3 name the wet edges, bits 4..7 the corners.
			// Include lone corners so the foam wraps around a bend.
			for (i, bank) in banks.iter().enumerate() {
				if bank.is_some() {
					shores |= 16 << i;
				}
			}
			top.z = f32::from(shores);
		} else if t.level.world == 3 && surface == Surface::Ground {
			top.z = circus::slime_mask(t) as f32;
		} else if t.level.world == 4
			&& let Some(cell) = themes::gallery::seven_cell(t.id)
		{
			// Zero leaves the checker bare. Composite the print directly
			// onto the floor so it shares the lighting and depth buffer.
			top.z = f32::from(cell + 1);
		} else if t.level.world == 4 && matches!(style.top, 319 | 320) {
			// Positive values select a card cell. Negative values encode sand corners.
			top.z = -f32::from(t.level.terrain.sand_mask(t.x, t.y));
		} else if surface == Surface::Ice || t.level.world == 2 && surface == Surface::Water {
			// Frost and moat shadows follow the perimeter across chunks.
			for (i, (dx, dy)) in SIDES.into_iter().chain([(-1, -1), (1, -1), (1, 1), (-1, 1)]).enumerate() {
				let neighbor = t.neighbor(dx, dy).map(|n| self.library.styles[n.y * t.level.terrain.width + n.x].top);
				if neighbor != Some(style.top) && (neighbor.is_some() || surface == Surface::Ice) {
					shores |= 1 << i;
				}
			}
			top.z = f32::from(shores);
		}
		if surface == Surface::Chocolate {
			// Share the flow at every grid vertex, so streaks turn with
			// the current without resetting at tile or chunk boundaries.
			let flow = self.corners.map(|p| {
				let mut field = Vec3f::ZERO;
				for offset in [Vec2f::ZERO, Vec2f::X, Vec2f::Y, Vec2f::dup(1.)] {
					let attr = t.level.terrain.attr(p + offset - Vec2f::dup(0.5));
					let heat = if attr.bits & thcore::TileAttr::HURT != 0 { 1. } else { 0. };
					field += attr.wind().vec3(heat);
				}
				field * 0.25
			});
			g.tile_corners(cap, surface, flow.map(|f| f.xy().vec3(top.z)), flow.map(|f| f.z));
		} else if t.level.world == 4
			&& matches!(style.top, 339 | 444)
			&& let Some(table) = self.library.tables.iter().find(|table| table.contains(t))
		{
			table.bed(g, cap, top, self.light);
		} else if surface == Surface::Blend {
			// The Plaza replaces painted shore tiles with soil. Keep their
			// original footing, including isolated spills away from a bank.
			let surface = if plaza && t.bits & thcore::TileAttr::FRICTION != 0 { Surface::TarSeep } else { surface };
			let field = self.ground_blend(patch.center() + style.height);
			if t.level.world == 1 && t.bits & thcore::TileAttr::FRICTION != 0 {
				g.caramel(cap, themes::Caramel::new(t), field[0], self.light);
			} else {
				g.tile_corners(cap, surface, field, self.light);
			}
		} else {
			g.tile(cap, surface, top, self.light);
		}
		if surface == Surface::Frosting || t.level.world == 1 && surface == Surface::Ice {
			g.rounded_sides(cap, rim, depths, widths, top, self.light, Surface::Cake);
		} else {
			for i in 0..4 {
				let j = (i + 1) % 4;
				let [a, b] = depths[i];
				if a.max(b) < 0.0001 {
					continue;
				}
				if rock && a > 1. && a == b && z[i] == z[j] {
					g.retaining_wall([rim[i], rim[j]], [cap[i], cap[j]], a);
					continue;
				}
				let lights = [self.light[i], self.light[j], self.light[j], self.light[i]];
				if widths[i] > 0. {
					if rock {
						// Quarter-round shoulder between the sunlit sand and rock.
						let middle = |k: usize| cap[k].lerp(rim[k], 0.7) + Vec3f::Z * ((cap[k].z - rim[k].z) * 0.41);
						g.tile([cap[i], cap[j], middle(j), middle(i)], Surface::Bevel, top, lights);
						g.tile([middle(i), middle(j), rim[j], rim[i]], Surface::Bevel, side, lights);
					} else {
						g.tile([cap[i], cap[j], rim[j], rim[i]], Surface::Bevel, top, lights);
					}
				}
				let lo = xy[i].vec3((z[i] - a).min(rim[i].z));
				let hi = xy[j].vec3((z[j] - b).min(rim[j].z));
				g.wall([rim[i], rim[j], hi, lo], side, lights);
			}
		}
		match patch.cover {
			Cover::Open => {}
			Cover::Span => {
				let mut ceiling = xy.map(|p| p.vec3(SOFFIT));
				ceiling.reverse();
				g.tile(ceiling, Surface::Bevel, self.texture(798), [0.; 4]);
			}
			Cover::Tunnel if t.level.world == 0 => {} // The sandstone summit spans the passage.
			Cover::Tunnel => self.roof(g, xy, patch.center()),
		}
	}

	fn underpass(&self, g: &mut Geometry, xy: [Vec2f; 4]) {
		let grass = self.texture(52);
		let cake = self.texture(798);
		g.tile(xy.map(|p| p.vec3(0.)), Surface::Ground, grass, self.light);

		let edge = |i| !self.neighbor(i).is_some_and(|(p, _)| p.cover == Cover::Span);
		let sign = |a, b| {
			if edge(a) {
				-1.
			} else if edge(b) {
				1.
			} else {
				0.
			}
		};
		let mut trim = models::Mesh::default();
		models::candy::passage(&mut trim, sign(3, 1), sign(0, 2), SOFFIT);
		g.place(&trim, xy[0].lerp(xy[2], 0.5).vec3(0.), 0., 1.);

		// Side abutments line the passage. Leave both mouths open.
		for i in [0, 2] {
			if !edge(i) {
				continue;
			}
			let (a, b) = (xy[(i + 1) % 4], xy[i]);
			g.wall([a.vec3(SOFFIT), b.vec3(SOFFIT), b.vec3(0.), a.vec3(0.)], cake, [0.; 4]);
		}
	}

	fn roof(&self, g: &mut Geometry, xy: [Vec2f; 4], base: f32) {
		if self.tile.level.world == 3 {
			let high = xy.map(|p| p.vec3(base + STOREY));
			let depths = std::array::from_fn(|i| {
				let covered = self.neighbor(i).is_some_and(|(p, s)| p.cover == Cover::Tunnel || s.top == circus::ROOF);
				if covered { [0.; 2] } else { [circus::LINTEL; 2] }
			});
			self.stage(g, high, depths, circus::ROOF, Surface::Art);
			return;
		}

		let lid = self.texture(750);
		let high = xy.map(|p| p.vec3(base + themes::RAMPART));
		let low = xy.map(|p| p.vec3(base + themes::RAMPART - (STOREY - SOFFIT)));
		g.tile(high, Surface::Art, lid, [0.; 4]);
		g.tile([low[3], low[2], low[1], low[0]], Surface::Bevel, lid, [0.; 4]);
		for i in 0..4 {
			if !self.neighbor(i).is_some_and(|(p, _)| p.cover == Cover::Tunnel) {
				let j = (i + 1) % 4;
				g.wall([high[i], high[j], low[j], low[i]], lid, [0.; 4]);
			}
		}
	}
}

impl Geometry {
	// Subdivide only the rounded banks. The blend shader needs the original
	// tile coordinates across the entire patch, including the small quads.
	fn caramel(&mut self, cap: [Vec3f; 4], pool: themes::Caramel, color: Vec3f, light: [f32; 4]) {
		if !pool.tapered() {
			let lift = Vec3f::Z * pool.depth(Vec2f::ZERO);
			self.tile(cap.map(|p| p + lift), Surface::Blend, color, light);
			return;
		}
		let grid: [[Vertex; 5]; 5] = std::array::from_fn(|j| {
			std::array::from_fn(|i| {
				let uv = Vec2f(i as f32, j as f32) * 0.25;
				let [a, b, c, d] = cap;
				let pos = a.lerp(b, uv.x).lerp(d.lerp(c, uv.x), uv.y) + Vec3f::Z * pool.depth(uv);
				let [a, b, c, d] = light;
				let glow = (a + (b - a) * uv.x) * (1. - uv.y) + (d + (c - d) * uv.x) * uv.y;
				let surface = Vec4f(Surface::Blend as u8 as f32, glow, uv.x, uv.y);
				Vertex { pos, normal: Vec3f::Z, color, surface }
			})
		});
		for rows in grid.windows(2) {
			for i in 0..4 {
				let (a, b, c, d) = (rows[0][i], rows[0][i + 1], rows[1][i + 1], rows[1][i]);
				self.0.extend([a, b, c, a, c, d]);
			}
		}
	}
}

impl Geometry {
	// At the toe of a ramp one end of the edge can meet the ground
	// exactly. Emit a single triangle in that case.
	fn wall(&mut self, points: [Vec3f; 4], side: Vec3f, light: [f32; 4]) {
		let [a, b, c, d] = points;
		let ab = b - a;
		let normal = ab.cross(Vec3f::Z).norm();
		let uv = [Vec2f::ZERO, Vec2f::X, Vec2f::dup(1.), Vec2f::Y];
		for (depth, indices) in [(b.z - c.z, [0, 1, 2]), (a.z - d.z, [0, 2, 3])] {
			if depth < 0.0001 {
				continue;
			}
			for i in indices {
				self.0.push(Vertex {
					pos: points[i],
					normal,
					color: side,
					surface: Vec4f(Surface::Cliff as u8 as f32, light[i], uv[i].x, uv[i].y),
				});
			}
		}
	}
}

#[test]
fn grass_cuts_reach_the_adjacent_cap() {
	// East neighbor's left edge and northwest neighbor's far corner.
	assert_eq!(shared_corners(0b1001, 1, 0), 0b0110);
	assert_eq!(shared_corners(0b0100, -1, -1), 0b0001);
	assert_eq!(shared_corners(0b0110, 1, 0), 0);
}

#[test]
fn ground_blend_spans_chunks_but_excludes_ledges_and_water() {
	let level = Level::decode(include_bytes!("../../../../assets/mike/maps.bin"), 0, 0).unwrap();
	let mut library = Library::new(&level);
	let map = &level.terrain;
	// Paint a north-south boundary across a chunk seam, a high ledge
	// at the north end, and a river at the south end.
	for y in 1..=3 {
		for x in CHUNK - 2..=CHUNK + 1 {
			let style = &mut library.styles[y * map.width + x];
			style.top = if x < CHUNK { themes::SOIL } else { SAND };
			style.height = -map.floor.patch(x, y).center();
		}
	}
	library.styles[map.width + CHUNK].height += STOREY;
	library.styles[3 * map.width + CHUNK].top = 649;
	let sample = |x| {
		let tile = themes::Tile::new(&level, x, 2);
		let p = Vec2f(x as f32, 2.);
		let corners = [p, p + Vec2f::X, p + Vec2f::dup(1.), p + Vec2f::Y];
		Block { tile, library: &library, corners, light: [0.; 4] }.ground_blend(0.)
	};
	let left = sample(CHUNK - 1);
	let right = sample(CHUNK);
	assert_eq!(left[0].x as u16, 0b000_100_000);
	assert_eq!(left[0].y as u16, 0b011_111_011);
	assert_eq!(right[0].x as u16, 0b100_110_100);
	assert_eq!(right[0].y as u16, 0b101_111_101);
	assert_eq!(left[1].z, right[0].z);
	assert_eq!(left[2].z, right[3].z);
}
