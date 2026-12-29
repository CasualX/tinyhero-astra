//! Games Gallery bumper walls. The crown and ribs run around the same
//! perimeter, with a round silver post at each exposed outside corner.
use super::*;
use themes::gallery::RAIL_HEIGHT;

const Z: Vec3f = Vec3f::Z;
const RADIUS: f32 = 0.245;
const NORMAL: [Vec3f; 4] = [Vec3f(0., -1., 0.), Vec3f::X, Vec3f::Y, Vec3f(-1., 0., 0.)];

// The painting used extra non-solid rows for the face of the wall.
// Cover the disconnected slits within the perimeter, but leave every
// strip connected to another kind of floor open to walk behind a rail.
pub(super) fn seal(level: &Level, styles: &mut [themes::Style]) {
	let map = &level.terrain;
	let mut visited = vec![false; map.tiles.len()];
	let mut strip = Vec::new();
	for i in 0..map.tiles.len() {
		if visited[i] || !matches!(map.tiles[i] & 0x7ff, 62 | 125) {
			continue;
		}
		strip.clear();
		strip.push(i);
		visited[i] = true;
		let mut closed = true;
		let mut j = 0;
		while j < strip.len() {
			let cell = strip[j];
			let tile = themes::Tile::new(level, cell % map.width, cell / map.width);
			for (x, y) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
				let Some(n) = tile.neighbor(x, y) else { continue };
				if n.bits & 15 == 15 || map.scenery.rail_cut(n.y * map.width + n.x).is_some() {
					continue;
				}
				if !matches!(n.id, 62 | 125) {
					closed = false;
					continue;
				}
				let k = n.y * map.width + n.x;
				if !visited[k] {
					visited[k] = true;
					strip.push(k);
				}
			}
			j += 1;
		}
		if closed {
			for &cell in &strip {
				styles[cell].top = 82;
				styles[cell].side = 145;
			}
		}
	}
}

impl blocks::Block<'_> {
	// Compute one shared crown point for all faces incident at a grid vertex.
	// Two clipped cells make a straight diagonal. At a single endpoint the
	// 45-degree miter lands on the adjoining straight rail's inset line.
	fn rail_inset(&self, p: Vec3f) -> Vec3f {
		let map = &self.tile.level.terrain;
		let mut inward = Vec3f::ZERO;
		let mut cuts = 0;
		let mut diagonal = Vec3f::ZERO;
		for (corner, (dx, dy)) in [(0, 0), (-1, 0), (-1, -1), (0, -1)].into_iter().enumerate() {
			let x = (p.x as i32 + dx) as usize;
			let y = (p.y as i32 + dy) as usize;
			if x >= map.width || y >= map.height {
				continue;
			}
			let index = y * map.width + x;
			if self.library.styles[index].side != 145 {
				continue;
			}
			if let Some(cut) = map.scenery.rail_cut(index) {
				if corner == cut {
					continue;
				}
				if (corner + 2) % 4 != cut {
					cuts += 1;
					diagonal = -(NORMAL[cut] + NORMAL[(cut + 3) % 4]);
				}
			}
			inward += Vec3f((2 * dx + 1) as f32, (2 * dy + 1) as f32, 0.);
		}
		match cuts {
			2 => diagonal * (RADIUS * std::f32::consts::FRAC_1_SQRT_2),
			1 => {
				let axis = if inward.x.abs() > inward.y.abs() { Vec3f::X } else { Vec3f::Y };
				let bevel = std::f32::consts::SQRT_2 - 1.;
				diagonal * (axis * (1. - bevel) + Vec3f::dup(bevel)) * RADIUS
			}
			_ => inward * (RADIUS / inward.x.abs().max(inward.y.abs()).max(1.)),
		}
	}

	pub(super) fn rail(&self, g: &mut Geometry, mut cap: [Vec3f; 4], depths: [[f32; 2]; 4]) {
		let map = &self.tile.level.terrain;
		let index = self.tile.y * map.width + self.tile.x;
		let extra = RAIL_HEIGHT - self.library.styles[index].height;
		if let Some(cut) = map.scenery.rail_cut(index) {
			let a = (cut + 3) % 4;
			let b = (cut + 1) % 4;
			let inner = (cut + 2) % 4;
			let floor = cap;
			let rim = floor.map(|p| p + Z * RAIL_HEIGHT);
			let top = rim.map(|p| p + self.rail_inset(p));
			for (id, points) in [(self.tile.id, [floor[a], floor[cut], floor[b]]), (82, [top[a], top[b], top[inner]])] {
				for pos in points {
					let uv = pos - floor[0];
					let surface = Vec4f(Surface::Art as u8 as f32, 0., uv.x, uv.y);
					g.0.push(Vertex { pos, normal: Z, color: self.texture(id), surface });
				}
			}
			let out = (NORMAL[a] + NORMAL[cut]).norm();
			let section = |i: usize| Section { top: top[i], rim: rim[i], out };
			sweep(g, section(a), section(b), RAIL_HEIGHT, true);
			return;
		}
		let exposed = std::array::from_fn::<_, 4, _>(|i| self.neighbor(i).is_none_or(|(_, s)| s.side != 145));
		let round = |i: usize| exposed[i] && exposed[(i + 3) % 4];
		for p in &mut cap {
			p.z += extra;
		}
		// Silver supports on isolated ends and corner posts.
		let fluted = matches!(self.tile.id, 144 | 146 | 162 | 181);
		let corner_radius = if fluted { 0.39 } else { RADIUS };
		let edge = cap;
		for i in 0..4 {
			if round(i) {
				cap[i] -= (NORMAL[i] + NORMAL[(i + 3) % 4]) * corner_radius;
			} else {
				cap[i] += self.rail_inset(edge[i]);
			}
		}
		g.tile(cap, Surface::Art, self.texture(82), [0.; 4]);

		for i in 0..4 {
			if !exposed[i] {
				continue;
			}
			let j = (i + 1) % 4;
			let section = |k: usize, n: Vec3f| Section {
				top: cap[k],
				rim: if round(k) { cap[k] + n * corner_radius } else { edge[k] },
				out: n,
			};
			// Even against a toy with a high center, follow the same
			// profile down to the floor where the adjoining rim curves away.
			let depth = RAIL_HEIGHT.max(depths[i][0].max(depths[i][1]) + extra);
			let left = section(i, NORMAL[i]);
			sweep(g, left, section(j, NORMAL[i]), depth, fluted || round(i) && round(j));
			if round(i) {
				let prev = NORMAL[(i + 3) % 4];
				let center = cap[i] + (prev + NORMAL[i]) * (corner_radius * 0.29) + Z * 0.027;
				g.2.push(models::Lamp { center, color: 0xff47ab });
				let mut a = section(i, prev);
				for step in 1..=4 {
					let b = section(i, prev.lerp(NORMAL[i], step as f32 * 0.25).norm());
					sweep(g, a, b, depth, true);
					// Fill the small wedge of floor behind the curved foot.
					for p in [edge[i], a.rim, b.rim] {
						g.0.push(paint(p - Z * depth, Z, 0x211944, 0.));
					}
					a = b;
				}
			}
		}
	}
}

#[derive(Clone, Copy)]
struct Section {
	top: Vec3f,
	rim: Vec3f,
	out: Vec3f,
}

fn paint(pos: Vec3f, normal: Vec3f, color: u32, gloss: f32) -> Vertex {
	let surface = Vec4f(0., gloss, pos.x + pos.z * 0.47, pos.y - pos.z * 0.77);
	Vertex { pos, normal, color: rgb(color), surface }
}

fn sweep(g: &mut Geometry, left: Section, right: Section, depth: f32, post: bool) {
	// Distances run from the pink crown to the floor. The body
	// recesses below the lip to give the colored inlay a real shadow.
	let height = RAIL_HEIGHT;
	let row = |r: f32, drop: f32, rise: f32, color, glow| {
		[left, right].map(|s| {
			let p = s.top.lerp(s.rim, r) - Z * drop;
			let normal = s.out.lerp(Z, rise).norm();
			paint(p, normal, color, glow)
		})
	};
	// The silver end post shares the inlay profile so the faces
	// join right up to the rounded turn, including under the cap.
	let metal = |blue, silver| if post { silver } else { blue };
	let crown = [
		row(0., 0., 1., 0xff5dce, 0.15),
		row(0.23, -0.024, 1., 0xff68c9, 0.62),
		row(0.55, -0.014, 0.69, 0xff629a, 0.82),
		row(0.90, 0.054, 0.36, 0xff42b9, 0.18),
		row(1., 0.13, 0., 0xf92bab, 0.18),
	];
	let base = [
		row(1., 0.32 * height, 0., 0xd61b84, 0.15),
		row(0.93, 0.36 * height, 0., 0x92105d, 0.12),
		row(0.66, 0.38 * height, 0., metal(0x361257, 0x4c446a), 0.12),
		row(0.66, 0.426 * height, 0., metal(0x6420b9, 0x9898b4), 0.2),
		row(0.76, 0.44 * height, 0.5, metal(0xffca54, 0xedeaff), 0.88),
		row(0.76, 0.50 * height, 0., metal(0xff7822, 0xbfbad9), 0.77),
		row(0.66, 0.51 * height, 0., metal(0x411070, 0x575070), 0.18),
		row(0.66, 0.56 * height, 0., metal(0x8c27ff, 0xc3c2db), 0.23),
		row(0.74, 0.81 * height, 0., metal(0x2d3ff2, 0xa2abc1), 0.24),
		row(0.74, 0.95 * height, 0., metal(0x1f1b83, 0x5b547e), 0.14),
		row(0.99, 0.97 * height, 0.53, 0x28ceff, 0.85),
		row(1., height, 0., 0x211647, 0.14),
	];
	for pair in crown.windows(2).chain(base.windows(2)) {
		let [a, b] = pair[0];
		let [c, d] = pair[1];
		if a.pos != b.pos {
			g.0.extend([a, b, d]);
		}
		g.0.extend([a, d, c]);
	}
	apron(g, crown[crown.len() - 1], base[0]);
	if depth > height {
		let [a, b] = base[base.len() - 1];
		let [c, d] = row(1., depth, 0., 0x111033, 0.08);
		g.0.extend([a, b, d, a, d, c]);
	}
}

// The segmented apron is two panels per tile. The flanks of each
// recessed joint catch light differently as the rail turns.
fn apron(g: &mut Geometry, [a, b]: [Vertex; 2], [c, d]: [Vertex; 2]) {
	let length = b.pos.distance(a.pos);
	let panels = (length * 2.).round();
	let along = (b.pos - a.pos).norm();
	let edge = |u: f32, offset: f32, shade: f32, turn: f32| {
		[(a, b), (c, d)].map(|(from, to)| {
			let pos = from.pos.lerp(to.pos, u) - from.normal * offset;
			let normal = (from.normal + along * turn).norm();
			let mut v = paint(pos, normal, 0, from.surface.y);
			v.color = from.color * shade;
			v
		})
	};
	let mut p = a;
	let mut q = c;
	for i in 0..panels as usize {
		let u = (i as f32 + 0.5) / panels;
		let [l, m] = edge(u - 0.023 / length, 0., 0.94, 0.12);
		let [x, y] = edge(u, 0.025, 0.53, 0.);
		let [r, s] = edge(u + 0.025 / length, 0., 1.31, -0.5);
		g.0.extend([p, l, m, p, m, q]);
		g.0.extend([l, x, y, l, y, m, x, r, s, x, s, y]);
		// Close both ends of the groove against the continuous rim.
		g.0.extend([l, r, x, m, y, s]);
		p = r;
		q = s;
	}
	g.0.extend([p, b, d, p, d, q]);
}

impl Geometry {
	pub(super) fn gallery_displays(&mut self, level: &Level, x0: usize, y0: usize) {
		use models::gallery::arcade;
		let owns = |p: Vec2f| (x0..x0 + CHUNK).contains(&(p.x as usize)) && (y0..y0 + CHUNK).contains(&(p.y as usize));
		if let Some(arcade) = level.terrain.scenery.arcade
			&& owns(arcade.center)
		{
			let mut mesh = models::Mesh::default();
			arcade::cabinet(&mut mesh);
			self.place(&mesh, arcade.center.vec3(0.), 0., 1.);
		}
		let mut display = |x, y, angle, build: fn(&mut models::Mesh)| {
			let p = Vec2f(x, y);
			if owns(p) {
				let mut mesh = models::Mesh::default();
				build(&mut mesh);
				self.place(&mesh, p.vec3(RAIL_HEIGHT), angle, 1.);
			}
		};
		match level.area {
			0 => {
				display(60.2, 81.7, 0.33, |m| arcade::die(m, true));
				display(58.6, 83.5, -0.23, |m| arcade::die(m, false));
			}
			1 => {
				display(9.4, 98.8, 0., |m| arcade::chips(m, 6, 0x1944be));
				display(11.45, 100.25, 0., |m| arcade::chips(m, 3, 0xe71936));
				display(9.2, 101., 0., |m| arcade::chips(m, 1, 0x00916b));
			}
			2 => display(98.4, 48.2, -0.32, arcade::pit_stop),
			_ => {}
		}
	}
}

#[test]
fn the_rail_covers_enclosed_slits_but_leaves_connected_floor_open() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 4, area).unwrap();
		let library = Library::new(&level);
		let w = level.terrain.width;
		let mut filled = 0;
		for (i, style) in library.styles.iter().enumerate() {
			if style.side != 145 || style.height != 0. || level.terrain.scenery.rail_cut(i).is_some() {
				continue;
			}
			let tile = themes::Tile::new(&level, i % w, i / w);
			assert!(matches!(tile.id, 62 | 125));
			for (x, y) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
				if let Some(n) = tile.neighbor(x, y) {
					assert!(n.bits & 15 == 15 || library.styles[n.y * w + n.x].side == 145);
				}
			}
			filled += 1;
		}
		assert!(filled > 0);
	}
}

#[test]
fn corner_post_and_wall_share_a_profile_down_to_the_floor() {
	let mut g = Geometry::default();
	let section = |x: f32, y: f32, normal: Vec3f| {
		let top = Vec3f(x, y, RAIL_HEIGHT);
		Section { top, rim: top + normal * RADIUS, out: normal }
	};
	let end = section(1., 0., Vec3f::Y);
	sweep(&mut g, section(0., 0., Vec3f::Y), end, RAIL_HEIGHT, false);
	let along = g.0.len();
	sweep(&mut g, end, section(1., 0., (Vec3f::X + Vec3f::Y).norm()), RAIL_HEIGHT, true);
	let seam = |vs: &[Vertex]| {
		let mut points: Vec<_> = vs.iter().map(|v| v.pos).filter(|p| p.x == 1.).collect();
		points.sort_by(|a, b| a.z.total_cmp(&b.z));
		points.dedup();
		points
	};
	let wall = seam(&g.0[..along]);
	assert_eq!(wall[0].z, 0.);
	assert_eq!(wall, seam(&g.0[along..]));
}

#[test]
fn clipped_caps_join_their_neighbors_on_both_inner_edges() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 4, area).unwrap();
		let library = Library::new(&level);
		let map = &level.terrain;
		let mut g = Geometry::default();
		let mut edges = std::collections::BTreeSet::new();
		let mut joins = Vec::new();
		// Match actual roof edges, including any that cross a chunk seam.
		for (i, s) in library.styles.iter().enumerate() {
			if s.side != 145 {
				continue;
			}
			let tile = themes::Tile::new(&level, i % map.width, i / map.width);
			let p = Vec2f(tile.x as f32, tile.y as f32);
			let corners = [p, p + Vec2f::X, p + Vec2f::dup(1.), p + Vec2f::Y];
			g.0.clear();
			blocks::Block { tile, library: &library, corners, light: [0.; 4] }.build(&mut g, *s, Surface::Art);
			for face in g.0.as_chunks::<3>().0 {
				if face[0].surface.x != Surface::Art as u8 as f32 || face[0].color.y != 82. {
					continue;
				}
				let [a, b, c] = face.map(|v| v.pos);
				assert!((b - a).cross(c - a).z > 0., "inverted roof in 5-{} at {p:?}", area + 1);
				let [a, b, c] = face.map(|v| [v.pos.x.to_bits(), v.pos.y.to_bits(), v.pos.z.to_bits()]);
				for key in [(a, b), (b, c), (c, a)] {
					edges.insert(key);
				}
				if map.scenery.rail_cut(i).is_some() {
					joins.push((p, (c, b), (a, c)));
				}
			}
		}
		assert!(!joins.is_empty());
		for (p, a, b) in joins {
			assert!(edges.contains(&a) && edges.contains(&b), "open seam in 5-{} at {p:?}", area + 1);
		}
	}
}
