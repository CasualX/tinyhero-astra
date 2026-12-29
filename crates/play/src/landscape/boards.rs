//! Sweep the circus wall profile along the exposed edges of a stage.
//! The cap also runs across the thin lintels above tunnel entrances.
use super::*;
use thcore::{Cover, STOREY};
use themes::circus;

const Z: Vec3f = Vec3f::Z;
const FOOT_RADIUS: f32 = 0.255;
const BLUE_BUTTON: u16 = 6;
const AMBER_BUTTON: u16 = 9;
const NAIL: u16 = 10;

// Two crushed spots on the same diagonal of the corner. Sink the
// plank under the shank and push the padding out around the exit.
fn pierced_corner(face: &mut [Vertex], dir: Vec3f, t: f32) {
	let x = t - 0.5;
	let center = (1. - x.abs() * 2.).max(0.);
	for v in face {
		v.color = Vec3f(x, NAIL as f32, 1.);
		let h = v.surface.z;
		let dent = (1. - (h - 0.74).abs() * 3.9).max(0.);
		let bulge = (1. - (h - 1.49).abs() * 2.45).max(0.);
		v.pos += dir * (center * (0.075 * bulge - 0.11 * dent));
	}
}

// One insert normally spans three tiles, and can cross a chunk boundary.
struct Panel {
	start: f32,
	width: f32,
	palette: u16,
}

impl blocks::Block<'_> {
	// Share a single shoulder between every face at this grid vertex.
	// A covered passage contributes to the roof, even over open floor.
	fn stage_inset(&self, corner: Vec2f, roof: bool) -> Vec2f {
		let map = &self.tile.level.terrain;
		let high = |p: Vec2f| {
			if p.x < 0. || p.y < 0. || p.x >= map.width as f32 || p.y >= map.height as f32 {
				return false;
			}
			let patch = map.floor.at(p);
			let style = self.library.styles[p.y as usize * map.width + p.x as usize];
			if roof {
				style.top == circus::ROOF || patch.cover == Cover::Tunnel
			} else {
				patch.center() + style.height >= STOREY
			}
		};
		let inward = if roof {
			let mut sum = Vec2f::ZERO;
			for d in [Vec2f(-1., -1.), Vec2f(1., -1.), Vec2f(-1., 1.), Vec2f(1., 1.)] {
				if high(corner + d * 0.5) {
					sum += d;
				}
			}
			sum / sum.x.abs().max(sum.y.abs()).max(1.)
		} else {
			self.rim_inset(corner, STOREY, circus::INSET) / circus::INSET
		};
		if inward == Vec2f::ZERO {
			return inward;
		}
		// Sweep a full tile wherever there is backing. Opposite faces
		// on a one-cell pier share the width and leave a slim cap.
		let tangent = Vec2f(-inward.y, inward.x) * 0.5;
		let behind = corner + inward * 1.5;
		let deep = if inward.x != 0. && inward.y != 0. {
			let inside = high(corner + tangent) && high(corner - tangent);
			let center = corner + inward * 0.5;
			let room = !inside || high(center + tangent * 2.) && high(center - tangent * 2.);
			if !room {
				// The opposite rail crosses this junction diagonally.
				// Limit the inside miter to the radius of the foot.
				return inward * FOOT_RADIUS;
			}
			high(behind) && high(behind - inward * Vec2f::X) && high(behind - inward * Vec2f::Y)
		} else {
			high(behind + tangent) && high(behind - tangent)
		};
		inward * if deep { circus::INSET } else { 0.48 }
	}

	pub(super) fn stage(&self, g: &mut Geometry, mut cap: [Vec3f; 4], depths: [[f32; 2]; 4], id: u16, surface: Surface) {
		let roof = id == circus::ROOF;
		let mut top = self.texture(id);
		// Keep the upper tier's outline and tile ID. The terrain mask
		// selects checkerboard on the freestanding divider.
		top.z = f32::from(roof && circus::gallery_divider(self.tile));
		for p in &mut cap {
			*p += self.stage_inset(p.xy(), roof).vec3(0.);
		}
		// A deeper shoulder can make a turn concave. Always split the
		// horizontal trim along the diagonal inside its outline.
		let [a, b, c, d] = cap;
		let indices =
			if (b - a).cross(c - a).z > 0. && (c - a).cross(d - a).z > 0. { [0, 1, 2, 0, 2, 3] } else { [0, 1, 3, 1, 2, 3] };
		// The checkerboard continues over the cap. Only the exposed
		// rail carries orange binding, in the wall profile below.
		for i in indices {
			let uv = cap[i].xy() - self.corners[0];
			let surface = Vec4f(surface as u8 as f32, self.light[i], uv.x, uv.y);
			g.0.push(Vertex { pos: cap[i], normal: Vec3f::Z, color: top, surface });
		}
		// The underside of a suspended bay ends at the same outline
		// as its top. A square ceiling would stick through the planks.
		if roof && self.tile.level.terrain.floor.patch(self.tile.x, self.tile.y).cover == Cover::Tunnel {
			for i in indices.into_iter().rev() {
				let pos = cap[i] - Z * circus::LINTEL;
				let uv = pos.xy() - self.corners[0];
				let surface = Vec4f(Surface::Bevel as u8 as f32, 0., uv.x, uv.y);
				g.0.push(Vertex { pos, normal: -Z, color: top, surface });
			}
		}
		for (i, mut depth) in depths.into_iter().enumerate() {
			// A stair tread hides only the side of the narrow nail post.
			// Its round front corner still has to meet the floor below.
			if matches!(self.tile.id, 845 | 846) && self.neighbor(i).is_some_and(|(p, _)| p.is_ramp()) {
				depth = [STOREY; 2];
			}
			if depth[0].max(depth[1]) > 0.0001 {
				self.board_wall(g, i, cap, depth, roof);
			}
		}
	}

	fn wall_neighbor(&self, d: Vec3f, roof: bool, include_lid: bool) -> bool {
		let Some(n) = self.tile.neighbor(d.x as i32, d.y as i32) else { return false };
		let map = &n.level.terrain;
		let top = self.library.styles[n.y * map.width + n.x].top;
		if roof {
			top == circus::ROOF || include_lid && map.floor.patch(n.x, n.y).cover == Cover::Tunnel
		} else {
			top == circus::STAGE
		}
	}

	fn wall_panel(&self, out: Vec3f, axis: Vec3f, roof: bool) -> Panel {
		// Move the end button off the flat front onto the rounded turn.
		if out == Vec3f::Y && matches!(self.tile.id, 845 | 846) {
			return Panel { start: -1., width: 0., palette: NAIL };
		}
		let source = |d: Vec3f| {
			if out != Vec3f::Y {
				return None;
			}
			self.tile.neighbor(d.x as i32, d.y as i32).and_then(circus::panel)
		};
		if let Some((column, palette)) = source(Vec3f::ZERO) {
			// Some straight runs omit the center tile. Compress both
			// halves equally so the seam still meets over the insert.
			let (start, width) = match column {
				0 if matches!(source(axis), Some((2, _))) => (0., 1.5),
				2 if matches!(source(-axis), Some((0, _))) => (1.5, 1.5),
				_ => (column as f32, 1.),
			};
			return Panel { start, width, palette };
		}
		// Side views give no spacing. Fit whole insets between returns,
		// with a round button on a single end post.
		let run = |step: Vec3f| {
			let mut length = 0.;
			loop {
				let d = step * (length + 1.);
				if !self.wall_neighbor(d, roof, false) || self.wall_neighbor(d + out, roof, false) || source(d).is_some() {
					return length;
				}
				length += 1.;
			}
		};
		let before = run(-axis);
		let length = 1. + before + run(axis);
		if length == 1. {
			// A lone post keeps its button in the middle. At the end of
			// a run, reserve the button for the arc and leave the front plain.
			let corner = out == Vec3f::Y && self.wall_neighbor(axis, roof, false) != self.wall_neighbor(-axis, roof, false);
			let palette = if roof { AMBER_BUTTON } else { BLUE_BUTTON };
			return Panel { start: 0., width: if corner { 0. } else { 3. }, palette };
		}
		let palette = if roof { 5 } else { 0 };
		let width = (length / 3.).round().max(1.) * 3. / length;
		Panel { start: before * width, width, palette }
	}

	fn board_wall(&self, g: &mut Geometry, i: usize, rim: [Vec3f; 4], depths: [f32; 2], roof: bool) {
		let j = (i + 1) % 4;
		let a = rim[i];
		let b = rim[j];
		let along = (self.corners[j] - self.corners[i]).vec3(0.);
		let out = along.cross(Z);
		let axis = if i % 2 == 0 { Vec3f::X } else { Vec3f::Y };
		let panel = self.wall_panel(out, axis, roof);
		let Panel { start, width, palette } = panel;
		// The rail continues across the lintel. Below it, the wood
		// turns into the opening and along the inside of the tunnel.
		let lid = self.tile.level.terrain.floor.patch(self.tile.x, self.tile.y).cover == Cover::Tunnel;
		let same = |d| self.wall_neighbor(d, roof, lid);
		let rail = !self.wall_neighbor(out, roof, true);
		// At an inside corner the two runs share a miter. On an outside
		// turn, sweep the profile around the corner just once.
		let join = |side: Vec3f| {
			if same(side) && same(side + out) { out - side } else { out }
		};
		let left = join(-along);
		let right = join(along);
		let turn = !same(-along);
		let end_turn = !same(along);
		// Each outside arc gets a full plank. The narrower straight
		// next to it gets one instead of two, even on a single post.
		let sign = along.dot(axis);
		let origin = self.corners[i].dot(axis.xy()) + if turn { sign * 0.5 } else { 0. };
		let boards = if turn || end_turn { 1. } else { 2. };
		// The horizontal sliver outside the rolled foot belongs to the
		// surrounding floor. Keep the soffit and clipped stair faces intact.
		let floor = self.neighbor(i).filter(|_| !lid && depths == [STOREY; 2]).map(|(_, style)| self.texture(style.top));

		let section = |u: f32, dir: Vec3f, arc: f32| {
			let p = a.lerp(b, u);
			let depth = depths[0].lerp(depths[1], u).max(0.);
			let lamp = self.light[i].lerp(self.light[j], u);
			let grid = self.corners[i].lerp(self.corners[j], u).vec3(p.z);
			let phase = u * boards - arc;
			let x = origin + sign * phase * 0.5;
			// At the joint the grain changes axis. Ease out its lateral
			// wobble so both pieces meet on a straight plank seam.
			let bend = f32::from(turn).lerp(f32::from(end_turn), u);
			let reach = (grid - p).dot(out).max(0.);
			let trim = (reach / circus::INSET).clamp(0.48, 1.);
			// A panel dips over its insert and rises again at either end.
			// The phase comes from the source column, not the chunk origin.
			let panel = start + width * if sign > 0. { u } else { 1. - u };
			let wave = if matches!(palette, BLUE_BUTTON | AMBER_BUTTON | NAIL) {
				0.
			} else {
				(panel * std::f32::consts::PI / 3.).sin().powi(2)
			};
			let seam = STOREY * (0.543 + 0.105 * wave);
			let mut bead = 1. - (phase.abs().fract() * 2. - 1.).abs();
			// Flatten the grooves where the missing boards reveal brick.
			if matches!(palette, 7 | 8) {
				bead *= ((panel - 1.5).abs() - 1.).max(0.) * 2.;
			}
			let vertex = |offset: f32, rise: f32, normal: Vec3f, v: f32| Vertex {
				pos: p + dir * offset + Z * rise,
				normal: normal.norm(),
				color: Vec3f(panel, palette as f32, bend),
				surface: Vec4f(Surface::Fascia as u8 as f32, lamp, v, x),
			};
			// A strip of orange binding on the deck, then a small bead.
			// The horizontal run below it belongs to the curved planks.
			let cap = [
				vertex(0., 0., Z, -1.),
				vertex(0.19 * trim, 0.004, Z, -0.82),
				vertex(0.193 * trim, 0.076, Z * 0.3 - dir, -0.70),
				vertex(0.224 * trim, circus::LIP, Z - dir * 0.24, -0.56),
				vertex(0.297 * trim, circus::LIP, Z + dir * 0.24, -0.44),
				vertex(0.335 * trim, 0.078, dir + Z * 0.45, -0.33),
				vertex(0.335 * trim, 0.020, dir - Z * 0.35, -0.20),
				vertex(0.285 * trim, -0.014, -Z, -0.10),
				vertex(0.21 * trim, 0., -Z, 0.),
			];
			// Cross-section from the lip out to the vinyl foot. The
			// shoulder turns back in where the planks meet the padding.
			let radius = FOOT_RADIUS.lerp(0.5, bend);
			let heel = grid + (p - grid) * (radius / reach.max(radius)) + dir * reach.min(radius);
			// Tuck just under the soffit. The opposite face
			// of a one-tile support curves almost all the way back here.
			let shoulder = if rail { p + dir * (0.21 * trim) } else { p - dir * 0.1 };
			let board = |v: f32, run: f32, flute: f32, slope: f32| {
				let drop = if v <= 1. { v * seam } else { seam + (v - 1.) * (STOREY - seam) };
				let mut vtx = vertex(0., -drop, dir + Z * slope, v);
				vtx.pos = shoulder.lerp(heel, run) + dir * bead * flute - Z * drop;
				vtx
			};
			let mut face = [
				board(0., 0., 0., 0.55),
				board(0.08, 0.09, 0.012, 0.23),
				board(0.21, 0.08, 0.029, -0.12),
				board(0.34, 0.105, 0.037, 0.32),
				board(0.46, 0.256, 0.049, 0.91),
				board(0.58, 0.555, 0.058, 1.13),
				board(0.70, 0.79, 0.064, 0.63),
				board(0.79, 0.855, 0.058, 0.02),
				board(0.91, 0.779, 0.045, -0.43),
				board(1., 0.67, 0., -0.75),
				board(1.05, 0.855, 0., 0.71),
				board(1.17, 0.974, 0., 0.23),
				board(1.49, 1.0, 0., 0.),
				board(1.82, 0.985, 0., -0.12),
				board(1.94, 0.932, 0., -0.55),
				board(2., 0.824, 0., -1.65),
			];
			let bottom = p.z - depth;
			for k in 1..face.len() {
				let mut end = face[k];
				if end.pos.z > bottom {
					continue;
				}
				let start = face[k - 1];
				let f = (start.pos.z - bottom) / (start.pos.z - end.pos.z);
				end.pos = start.pos.lerp(end.pos, f);
				end.surface.z = start.surface.z.lerp(end.surface.z, f);
				if (end.pos.xy() - grid.xy()).len_sqr() < 0.000025 {
					end.pos.x = grid.x;
					end.pos.y = grid.y;
				}
				face[k..].fill(end);
				break;
			}
			let foot = face.last_mut().unwrap();
			if bottom < foot.pos.z {
				foot.pos.z = bottom;
			}
			// Close the sliver from the rounded foot to the square floor,
			// including where a tread clips the wooden section halfway up.
			let fill = |pos: Vec3f| {
				if let Some(color) = floor {
					let uv = pos.xy() - self.corners[0];
					Vertex { pos, normal: Z, color, surface: Vec4f(Surface::Bevel as u8 as f32, lamp, uv.x, uv.y) }
				} else {
					Vertex { pos, normal: Z, ..*foot }
				}
			};
			let toe = [fill(foot.pos), fill((if lid { p } else { grid }) - Z * depth)];
			(cap, face, toe)
		};
		let (start_cap, mut face, mut toe) = section(0., left, 0.);
		if turn {
			// West and south edges own the mirrored outside turns.
			let pierced = matches!((self.tile.id, i), (845, 3) | (846, 2));
			// The west edge owns the left turn, but its button belongs to
			// the south-facing panel just like the one on the right.
			let button = match i {
				2 => Some(panel),
				3 => Some(self.wall_panel(Vec3f::Y, Vec3f::X, roof)),
				_ => None,
			}
			.filter(|panel| panel.width == 0. && panel.palette != NAIL);
			let slices = if pierced || button.is_some() { 12 } else { 6 };
			let corner = |t: f32| {
				let dir = (-along).lerp(out, t).norm();
				let (cap, mut face, toe) = section(0., dir, 1. - t);
				if pierced {
					pierced_corner(&mut face, dir, t);
				} else if let Some(panel) = &button {
					// Use the front ten of twelve segments. Leave some pink
					// visible behind the button when viewed from straight on.
					let from_front = if i == 2 { 1. - t } else { t };
					let bay = 3. * (from_front * 1.2).min(1.);
					for v in &mut face {
						v.color = Vec3f(bay, panel.palette as f32, 1.);
					}
				}
				(cap, face, toe)
			};
			let (mut side_cap, mut side, mut side_toe) = corner(0.);
			let wrap = rail && !self.wall_neighbor(-along, roof, true);
			for k in 1..=slices {
				let (next_cap, next, next_toe) = corner(k as f32 / slices as f32);
				if wrap {
					g.profile(&side_cap, &next_cap);
				}
				g.profile(&side, &next);
				g.profile(&side_toe, &next_toe);
				side_toe = next_toe;
				side = next;
				side_cap = next_cap;
			}
		}
		for k in 1..=4 {
			let u = k as f32 * 0.25;
			let (cap, next, next_toe) = section(u, left.lerp(right, u), 0.);
			if k == 4 && rail {
				g.profile(&start_cap, &cap);
			}
			g.profile(&face, &next);
			g.profile(&toe, &next_toe);
			face = next;
			toe = next_toe;
		}
	}
}

impl Geometry {
	fn profile(&mut self, a: &[Vertex], b: &[Vertex]) {
		for k in 1..a.len() {
			if a[k - 1].pos != b[k - 1].pos && b[k - 1].pos != b[k].pos {
				self.0.extend([a[k - 1], b[k - 1], b[k]]);
			}
			if a[k].pos != b[k].pos && a[k - 1].pos != a[k].pos {
				self.0.extend([a[k - 1], b[k], a[k]]);
			}
		}
	}
}

#[test]
fn gallery_divider_rises_above_the_checkerboard_on_both_sides() {
	let level = Level::decode(include_bytes!("../../../../assets/mike/maps.bin"), 3, 1).unwrap();
	let library = Library::new(&level);
	let map = &level.terrain;
	for x in 66..=72 {
		for y in 96..=100 {
			let patch = map.floor.patch(x, y);
			let style = library.styles[y * map.width + x];
			assert_eq!(patch.center(), STOREY);
			if y == 96 || y == 100 {
				assert!(patch.walkable);
				assert_eq!(style.top, 447);
				continue;
			}
			assert!(!patch.walkable);
			let tile = themes::Tile::new(&level, x, y);
			let p = Vec2f(x as f32, y as f32);
			let corners = [p, p + Vec2f::X, p + Vec2f::dup(1.), p + Vec2f::Y];
			let block = blocks::Block { tile, library: &library, corners, light: [0.; 4] };
			let mut g = Geometry::default();
			block.build(&mut g, style, Surface::Art);
			for v in &g.0[..6] {
				assert_eq!(v.pos.z, 2. * STOREY);
				assert_eq!(v.color.y, circus::ROOF as f32);
				assert_eq!(v.color.z, 1.);
			}
			if y == 97 || y == 99 {
				assert!(g.0.iter().any(|v| v.surface.z == 2. && v.pos.z == STOREY));
			}
		}
	}
}

#[test]
fn nail_crosses_both_punctures_on_each_post() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	let mut posts = 0;
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 3, area).unwrap();
		let library = Library::new(&level);
		let width = level.terrain.width;
		for (i, &id) in level.terrain.tiles.iter().enumerate() {
			let dx = match id & 2047 {
				845 => -1,
				846 => 1,
				_ => continue,
			};
			let tile = themes::Tile::new(&level, i % width, i / width);
			let p = Vec2f(tile.x as f32, tile.y as f32);
			let corners = [p, p + Vec2f::X, p + Vec2f::dup(1.), p + Vec2f::Y];
			let block = blocks::Block { tile, library: &library, corners, light: [0.; 4] };
			let mut g = Geometry::default();
			block.build(&mut g, library.styles[i], Surface::Art);
			let hazard = tile.neighbor(dx, 0).unwrap();
			let origin = (p + Vec2f::dup(0.5) + Vec2f::X * dx as f32).vec3(0.);
			let mut nail = models::Mesh::default();
			hazard.decorate(hazard.style(), &mut nail);
			for h in [0.70, 1.49] {
				let center = g.0.iter().find(|v| v.color == Vec3f(0., NAIL as f32, 1.) && v.surface.z == h).unwrap();
				let near = |v: &models::Vertex| (origin + v.pos - center.pos).len() < 0.18;
				assert!(nail.triangles.iter().flatten().any(near), "missed {h} on post {area} {p:?}");
			}
			posts += 1;
		}
	}
	assert_eq!(posts, 11);
}

#[test]
fn torn_panels_survive_projection_and_compress_at_the_booth() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	for (area, x, y, width, palette) in [
		(1, 125, 43, 3, 8),
		(1, 102, 81, 3, 8),
		(1, 109, 81, 2, 8),
		(1, 77, 83, 3, 8),
		(1, 83, 87, 3, 7),
		(1, 98, 87, 3, 7),
		(1, 68, 138, 3, 7),
		(2, 68, 138, 3, 7),
	] {
		let level = Level::decode(maps, 3, area).unwrap();
		let library = Library::new(&level);
		let roof = palette == 8;
		for col in 0..width {
			let tile = themes::Tile::new(&level, x + col, y);
			let style = library.styles[y * level.terrain.width + x + col];
			assert_eq!(style.top, if roof { circus::ROOF } else { circus::STAGE });
			let block = blocks::Block { tile, library: &library, corners: [Vec2f::ZERO; 4], light: [0.; 4] };
			let panel = block.wall_panel(Vec3f::Y, Vec3f::X, roof);
			assert_eq!(panel.palette, palette);
			assert_eq!(panel.width, 3. / width as f32);
			assert_eq!(panel.start, col as f32 * panel.width);
		}
	}
}

#[test]
fn end_buttons_wrap_around_the_foot_and_floor_fills_the_corner() {
	let level = Level::decode(include_bytes!("../../../../assets/mike/maps.bin"), 3, 2).unwrap();
	let library = Library::new(&level);
	// Both ends of the wall above the magic hat, then the upper booth.
	for (y, left, right, palette) in [(199, 61, 80, BLUE_BUTTON), (174, 64, 74, AMBER_BUTTON)] {
		for (x, dx) in [(left, -1.), (right, 1.)] {
			let tile = themes::Tile::new(&level, x, y);
			let p = Vec2f(x as f32, y as f32);
			let corners = [p, p + Vec2f::X, p + Vec2f::dup(1.), p + Vec2f::Y];
			let block = blocks::Block { tile, library: &library, corners, light: [0.; 4] };
			let mut g = Geometry::default();
			block.build(&mut g, library.styles[y * level.terrain.width + x], Surface::Art);
			let corner = if dx < 0. { corners[3] } else { corners[2] };
			let floors = [2, if dx < 0. { 3 } else { 1 }].map(|i| block.neighbor(i).unwrap().1.top);
			let mut button = false;
			let mut filled = false;
			for v in &g.0 {
				if v.surface.x == Surface::Fascia as u8 as f32 {
					assert_ne!(v.pos.xy(), corner);
					if v.surface.z == 1.49 && v.color.y == palette as f32 && (v.color.x - 1.5).abs() < 0.001 {
						assert!(v.normal.x * dx > 0.4 && v.normal.y > 0.7);
						button = true;
					}
				} else if v.surface.x == Surface::Bevel as u8 as f32 && v.pos.xy() == corner {
					assert!(floors.contains(&(v.color.y as u16)));
					filled = true;
				}
			}
			assert!(button && filled, "missing button or floor at {corner:?}");
		}
	}
}

#[test]
fn both_booth_corners_wrap_the_wood_grain() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	let level = Level::decode(maps, 3, 1).unwrap();
	let library = Library::new(&level);
	// Each edge owns the quarter turn at its start.
	for (x, side) in [(101, 3), (111, 2)] {
		let tile = themes::Tile::new(&level, x, 81);
		let p = Vec2f(x as f32, 81.);
		let corners = [p, p + Vec2f::X, p + Vec2f::dup(1.), p + Vec2f::Y];
		let block = blocks::Block { tile, library: &library, corners, light: [0.; 4] };
		let rim = corners.map(|p| (p + block.stage_inset(p, true)).vec3(2. * STOREY));
		let mut g = Geometry::default();
		block.board_wall(&mut g, side, rim, [STOREY; 2], true);
		let mut grain: Vec<_> =
			g.0.iter().filter(|v| v.surface.z == 0.58 && v.normal.x != 0. && v.normal.y != 0.).map(|v| v.surface.w).collect();
		grain.sort_by(f32::total_cmp);
		grain.dedup();
		assert!(grain.len() > 1, "collapsed UVs at column {x}");
	}
}

#[test]
fn lamp_corners_follow_both_straight_rails() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	// Outside corner of the loop, then inside corner of the switchback.
	for (area, x, y, sign) in [(0, 111, 10, 1.), (1, 54, 114, -1.)] {
		let level = Level::decode(maps, 3, area).unwrap();
		let library = Library::new(&level);
		let tile = themes::Tile::new(&level, x, y);
		let p = Vec2f(x as f32, y as f32);
		let corners = [p, p + Vec2f::X, p + Vec2f::dup(1.), p + Vec2f::Y];
		let block = blocks::Block { tile, library: &library, corners, light: [0.; 4] };
		let turn = block.stage_inset(p, false);
		assert_eq!(turn, Vec2f::dup(sign * circus::INSET));
		assert_eq!(turn.x, block.stage_inset(p + Vec2f::Y, false).x);
		assert_eq!(turn.y, block.stage_inset(p + Vec2f::X, false).y);
		for (i, &id) in level.terrain.tiles.iter().enumerate() {
			if circus::bulb(id & 2047) {
				assert_eq!(library.styles[i].top, circus::STAGE);
			}
		}
	}
}

#[test]
fn galleries_dividers_and_roofs_share_the_full_curve() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	// Both sides of the return belt divider, the pink canopy, and
	// the two gallery faces by the hat. The foot stays on the grid.
	for (area, x, y, side) in [(1, 103, 155, 0), (1, 103, 157, 2), (0, 60, 10, 2), (2, 61, 194, 3), (2, 66, 199, 2)] {
		let level = Level::decode(maps, 3, area).unwrap();
		let library = Library::new(&level);
		let tile = themes::Tile::new(&level, x, y);
		let p = Vec2f(x as f32, y as f32);
		let corners = [p, p + Vec2f::X, p + Vec2f::dup(1.), p + Vec2f::Y];
		let block = blocks::Block { tile, library: &library, corners, light: [0.; 4] };
		let roof = area == 0;
		let height = if roof { 2. * STOREY } else { STOREY };
		let rim = corners.map(|p| (p + block.stage_inset(p, roof)).vec3(height));
		let mut g = Geometry::default();
		block.board_wall(&mut g, side, rim, [STOREY; 2], roof);
		let normal = (corners[(side + 1) % 4] - corners[side]).vec3(0.).cross(Z);
		let inset = |v: &Vertex| (corners[side] - v.pos.xy()).dot(normal.xy());
		for v in &g.0 {
			if v.surface.z == 1.49 {
				assert!(inset(v).abs() < 0.001);
			}
			if v.surface.z < 0. {
				assert!(inset(v) > 0.60 && inset(v) <= 1.);
			}
		}
		assert!(g.0.iter().any(|v| v.surface.z == 1.49));
		assert!(g.0.iter().any(|v| v.surface.z < 0. && inset(v) > 0.95));
	}
}

#[test]
fn inserts_follow_the_artwork_and_the_rail_stays_level() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	// The hat in 4-3 faces two painted bays and a plugged-in bumper.
	// In 4-1 the mapper omitted the middle column of a plain bay.
	for (area, x, y, width, palette) in [(2, 65, 199, 3, 4), (2, 68, 199, 3, 3), (2, 71, 199, 3, 0), (0, 36, 22, 2, 0)] {
		let level = Level::decode(maps, 3, area).unwrap();
		let library = Library::new(&level);
		let mut last = None;
		let mut seam = Vec::new();
		let mut rail = Vec::new();
		for col in 0..width {
			let tile = themes::Tile::new(&level, x + col, y);
			let p = Vec2f(tile.x as f32, tile.y as f32);
			let corners = [p, p + Vec2f::X, p + Vec2f::dup(1.), p + Vec2f::Y];
			let block = blocks::Block { tile, library: &library, corners, light: [0.; 4] };
			let panel = block.wall_panel(Vec3f::Y, Vec3f::X, false);
			assert_eq!(panel.palette, palette);
			assert_eq!(panel.start, col as f32 * 3. / width as f32);
			let mut g = Geometry::default();
			let rim = corners.map(|p| p.vec3(STOREY) + block.stage_inset(p, false).vec3(0.));
			block.board_wall(&mut g, 2, rim, [STOREY; 2], false);
			let joint = |x: f32| {
				let mut points: Vec<_> = g.0.iter().filter(|v| v.pos.x == x).map(|v| v.pos).collect();
				points.sort_by(|a, b| a.z.total_cmp(&b.z).then(a.y.total_cmp(&b.y)));
				points.dedup();
				points
			};
			if let Some(prev) = last {
				assert_eq!(prev, joint(p.x));
			}
			last = Some(joint(p.x + 1.));
			for v in g.0 {
				if v.surface.z == 1. {
					seam.push(v.pos);
				} else if v.surface.z < 0. {
					rail.push(v.pos);
				}
			}
		}
		let edge = x as f32;
		let center = edge + width as f32 * 0.5;
		let at = |x| seam.iter().find(|p| p.x == x).unwrap().z;
		assert_eq!(at(edge), at(edge + width as f32));
		assert!(at(center) < at(edge) - 0.2);
		let crown = |x| rail.iter().filter(|p| p.x == x).map(|p| p.z).fold(0., f32::max);
		assert_eq!(crown(edge), STOREY + circus::LIP);
		assert_eq!(crown(edge), crown(edge + width as f32));
	}
}
