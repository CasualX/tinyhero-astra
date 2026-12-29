//! Games Gallery pool tables. The bed stays on the gameplay plane. Sweep
//! one rail section between the outside of the cabinet and the pocket jaws.
use super::*;
use models::Mesh;
use std::f32::consts::{FRAC_PI_2, PI};
use thcore::PoolTable;

pub(super) struct Table {
	bounds: PoolTable,
	height: f32,
}

pub(super) fn layout(level: &Level, styles: &mut [themes::Style]) -> Vec<Table> {
	let map = &level.terrain;
	let mut tables = Vec::new();
	for &bounds in &map.scenery.tables {
		let (x, y) = (bounds.lo.x as usize - 2, bounds.lo.y as usize - 2);
		let (right, bottom) = (bounds.hi.x as usize + 1, bounds.hi.y as usize + 1);
		let table = Table { bounds, height: map.floor.patch(x + 3, y + 3).center() };
		for row in y..=bottom {
			for col in x..=right {
				let t = themes::Tile::new(level, col, row);
				if matches!(t.id, 339 | 357) {
					continue; // return spot and portal
				}
				let s = &mut styles[row * map.width + col];
				// The perimeter masks the last section of the pink wall.
				// Finish the checkerboard at floor level under the rolled edge.
				let outside = col == x || col == right || row == y || row == bottom;
				s.top = if outside { themes::gallery::checker(t) } else { 444 };
				s.side = s.top;
				s.bevel = 0.;
				s.height = if outside { 0. } else { table.height } - map.floor.patch(col, row).center();
			}
		}
		tables.push(table);
	}
	tables
}

const X: Vec2f = Vec2f::X;
const Y: Vec2f = Vec2f::Y;
const END: f32 = 1.48;
const APRON: u32 = 0x19268e;
const LACQUER: u32 = 0x192ea7;
const CROWN: f32 = 1.09;

impl Table {
	pub(super) fn contains(&self, t: themes::Tile<'_>) -> bool {
		self.bounds.clearance(Vec2f(t.x as f32 + 0.5, t.y as f32 + 0.5)) >= -1.
	}

	// Cut a regular octagon in the bed. The circular leather lip overlaps
	// the entire cut, including the midpoint of each chord (radius 0.924).
	pub(super) fn bed(&self, g: &mut Geometry, mut cap: [Vec3f; 4], top: Vec3f, mut light: [f32; 4]) {
		let pockets = self.bounds.pockets();
		if let Some(i) = cap.iter().position(|p| pockets.contains(&p.xy())) {
			// Start at the far corner so both triangles end at the notch.
			cap.rotate_left((i + 2) % 4);
			light.rotate_left((i + 2) % 4);
			cap[2] = cap[2].lerp(cap[0], std::f32::consts::FRAC_1_SQRT_2);
		}
		let colors = cap.map(|p| Vec3f(top.x, top.y, self.bounds.clearance(p.xy())));
		g.tile_corners(cap, Surface::Art, colors, light);
	}

	pub(super) fn build(&self, g: &mut Geometry, x: usize, y: usize) {
		let owns = |p: Vec2f| (x..x + CHUNK).contains(&(p.x as usize)) && (y..y + CHUNK).contains(&(p.y as usize));
		let mut mesh = Mesh::default();
		let PoolTable { lo, hi } = self.bounds;
		let middle = (lo.x + hi.x) * 0.5;
		for (row, inward) in [(lo.y, Y), (hi.y, -Y)] {
			let mid = Vec2f(middle, row);
			if owns(mid) {
				pocket(&mut mesh, mid, X, inward, false);
			}
			for (col, along) in [(lo.x, X), (hi.x, -X)] {
				let p = Vec2f(col, row);
				if owns(p) {
					pocket(&mut mesh, p, along, inward, true);
				}
			}
		}
		// Split at the pearl sights so a long rail never disappears with
		// a distant chunk. Every piece has the same end section.
		let mut rail = |a: Vec2f, b: Vec2f, inward: Vec2f| {
			let axis = (b - a).norm();
			let start = a + axis * END;
			let end = b - axis * END;
			let n = ((end - start).len() / 3.).round().max(1.) as usize;
			for i in 0..n {
				let from = start.lerp(end, i as f32 / n as f32);
				let to = start.lerp(end, (i + 1) as f32 / n as f32);
				let center = (from + to) * 0.5;
				if owns(center) {
					strip(&mut mesh, section(from - inward * 2., from), section(to - inward * 2., to), false);
					sight(&mut mesh, center - inward * 1.22, axis, inward);
				}
			}
		};
		for (row, inward) in [(lo.y, Y), (hi.y, -Y)] {
			let mid = Vec2f(middle, row);
			rail(Vec2f(lo.x, row), mid, inward);
			rail(mid, Vec2f(hi.x, row), inward);
		}
		for (col, inward) in [(lo.x, X), (hi.x, -X)] {
			rail(Vec2f(col, lo.y), Vec2f(col, hi.y), inward);
		}
		if !mesh.triangles.is_empty() {
			g.place(&mesh, Vec3f::Z * self.height, 0., 1.);
		}
	}
}

// Cabinet foot, recessed apron, rolled lacquer edge, brass stringing,
// cushion top and undercut nose. The same profile turns into the pocket.
// Each row gives the fractional width, height above the bed, paint
// on a straight run, and paint where leather replaces the cushion.
const OUTER_TUBE: u32 = 0x31d8ff;
const CUSHION_TUBE: u32 = 0x1decdc;
const POCKET_TUBE: u32 = 0xff368b;
const PROFILE: &[(f32, f32, u32, u32)] = &[
	(0.06, -0.86, 0x0a0c36, 0x0a0c36),
	(0.06, -0.64, 0x202673, 0x202673),
	(0.024, -0.54, 0xa56424, 0xa56424),
	(0.024, -0.47, 0x161b70, 0x161b70),
	(0.034, -0.40, APRON, APRON),
	(0.034, 0.74, 0x0c104f, 0x0c104f),
	(0.026, 0.80, 0x101965, 0x101965),
	(0., 0.84, 0x2135ac, 0x2135ac),
	(0., 0.98, 0x334dc9, 0x334dc9),
	(0.023, 1.055, 0x516deb, 0x516deb),
	(0.060, CROWN, OUTER_TUBE, OUTER_TUBE),
	(0.115, CROWN, 0xffc33e, 0xffc33e),
	(0.149, CROWN, LACQUER, LACQUER),
	(0.637, CROWN, CUSHION_TUBE, POCKET_TUBE),
	(0.681, CROWN, 0x263eb9, 0xe59537),
	(0.723, 1.06, 0x101951, 0x864522),
	(0.744, 0.965, 0x083c32, 0x2a1320),
	(0.755, 0.875, 0x148b54, 0x663433),
	(0.93, 0.808, 0x21a963, 0xbc753f),
	(0.99, 0.723, 0x087443, 0x47202b),
	(1., 0.61, 0x045a37, 0x220f1c),
	(1., 0.45, 0x04462e, 0x160d17),
	(0.962, 0.35, 0x043325, 0x0d0915),
	(0.958, -0.035, 0, 0),
];

type Section = [Vec3f; PROFILE.len()];

fn section(outside: Vec2f, inside: Vec2f) -> Section {
	std::array::from_fn(|i| {
		let (s, z, ..) = PROFILE[i];
		outside.lerp(inside, s).vec3(z)
	})
}

fn strip(m: &mut Mesh, a: Section, b: Section, pocket: bool) {
	for (i, &(_, _, rail, lining)) in PROFILE[..PROFILE.len() - 1].iter().enumerate() {
		let paint = if pocket { lining } else { rail };
		let start = m.triangles.len();
		let strip = [a[i], b[i], b[i + 1], a[i + 1]];
		if matches!(paint, CUSHION_TUBE | POCKET_TUBE | OUTER_TUBE) {
			m.light(0.96, |m| m.quad(strip, paint));
		} else {
			m.quad(strip, paint);
		}
		if matches!(paint, APRON | LACQUER) {
			// Grain follows the length of the cabinet on all four sides.
			// Use a common longitudinal coordinate at each seam, including
			// the transition from a straight section to a rounded end.
			for v in m.triangles[start..].iter_mut().flatten() {
				let s = if v.pos == a[i] || v.pos == b[i] { PROFILE[i].0 } else { PROFILE[i + 1].0 };
				v.finish = models::Finish::Timber;
				v.uv = Vec2f(s * 2. + v.pos.z, (v.pos.x + v.pos.y) * 0.42);
			}
		}
	}
}

fn sight(m: &mut Mesh, p: Vec2f, u: Vec2f, v: Vec2f) {
	let diamond = |scale: f32, z: f32| [u * 0.15, v * 0.235, -u * 0.15, -v * 0.235].map(|d| (p + d * scale).vec3(z));
	m.quad(diamond(1.25, CROWN + 0.006), 0x090d44);
	let rim = diamond(1., CROWN + 0.014);
	m.lamp(p.vec3(CROWN + 0.045), 0x25ebff);
	m.light(0.76, |m| {
		for i in 0..4 {
			m.triangle([rim[i], rim[(i + 1) % 4], p.vec3(CROWN + 0.045)], [0xffedb2, 0xffffee, 0xc0e6ff, 0xfffcde][i]);
		}
	});
}

fn pocket(m: &mut Mesh, p: Vec2f, u: Vec2f, v: Vec2f, corner: bool) {
	// The outer wood follows a quarter round around each end. The inner
	// leather turns much further, flaring back out at both cushion jaws.
	let sweep = if corner { PI + FRAC_PI_2 } else { PI };
	let sample = |t: f32| {
		let a = 0.29 + t * (sweep - 0.58);
		let jaw = p + (u * a.cos() - v * a.sin()) * 1.055;
		let outside = if corner {
			let angle = (t * 2. - 0.5).clamp(0., 1.) * FRAC_PI_2;
			p - u * angle.sin() * 2. - v * angle.cos() * 2. + (u * (1. - 4. * t).max(0.) + v * (4. * t - 3.).max(0.)) * 1.28
		} else {
			p + u * ((1. - 2. * t) * 1.28) - v * 2.
		};
		section(outside, jaw)
	};
	let mut prev = section(p + u * END - v * 2., p + u * END);
	let n = if corner { 32 } else { 20 };
	for i in 0..=n {
		let next = sample(i as f32 / n as f32);
		strip(m, prev, next, true);
		prev = next;
	}
	let end = if corner { section(p + v * END - u * 2., p + v * END) } else { section(p - u * END - v * 2., p - u * END) };
	strip(m, prev, end, true);
	// A pair of flush brass fasteners on either side of the mouth.
	for t in [0.14, 0.86] {
		let rail = sample(t);
		let pin = rail[12].lerp(rail[13], 0.5);
		m.lathe(pin, 10, &[(0.008, 0., 0xffde79), (0.035, 0.074, 0xbd6f21), (0.006, 0.102, 0)]);
	}

	// Drop to black below the lip, with just the rolled leather lining
	// visible on the open side. Keep the entrance flush for the teleports.
	m.lathe(
		p.vec3(0.),
		32,
		&[
			(-0.32, 0., 0x03020b),
			(-0.24, 0.56, 0x090714),
			(-0.105, 0.80, 0x1e0f21),
			(0.048, 0.937, 0x653123),
			(0.068, 1.004, 0),
		],
	);
	m.light(0.88, |m| {
		m.lathe(p.vec3(0.), 32, &[(0.068, 1.004, POCKET_TUBE), (PoolTable::LIP_HEIGHT, PoolTable::LIP_RADIUS, 0)]);
	});
	m.lathe(p.vec3(0.), 32, &[(PoolTable::LIP_HEIGHT, PoolTable::LIP_RADIUS, 0x301320), (0.012, 1.13, 0)]);
}

#[test]
fn all_five_tables_have_six_open_wells_at_the_playing_height() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	for (area, count) in [1, 3, 1].into_iter().enumerate() {
		let level = Level::decode(maps, 4, area).unwrap();
		let library = Library::new(&level);
		assert_eq!(library.tables.len(), count);
		for table in &library.tables {
			let mut g = Geometry::default();
			let chunk = |coord: f32| coord as usize / CHUNK * CHUNK;
			for y in (chunk(table.bounds.lo.y - 2.)..=chunk(table.bounds.hi.y + 2.)).step_by(CHUNK) {
				for x in (chunk(table.bounds.lo.x - 2.)..=chunk(table.bounds.hi.x + 2.)).step_by(CHUNK) {
					g.chunk(&level, &library, x, y);
				}
			}
			let mut mouths = Vec::new();
			for y in [table.bounds.lo.y, table.bounds.hi.y] {
				for x in [table.bounds.lo.x, 0.5 * (table.bounds.lo.x + table.bounds.hi.x), table.bounds.hi.x] {
					let p = Vec2f(x, y);
					mouths.push(p);
					let mut bottom = 0;
					let mut edge = 0;
					for v in &g.0 {
						let r = v.pos.xy().distance(p);
						if v.surface.x == Surface::Art as u8 as f32 && v.color.y == 444. {
							assert!(r >= 0.999, "cloth across {p:?}");
							if r < 1.001 && v.pos.x.fract() != 0. {
								assert_eq!(v.pos.z, table.height);
								edge += 1;
							}
						}
						if r == 0. && v.pos.z < table.height && v.surface.x == 0. {
							bottom += 1;
						}
					}
					// Four quarter cutouts with two triangles each. The 32
					// spokes should be emitted once, even on a chunk seam.
					assert_eq!(edge, 8, "rim at {p:?}");
					assert_eq!(bottom, 32, "well at {p:?}");
				}
			}
			for object in &level.objects {
				if object.kind == 17 && object.params[0] == 0 && table.bounds.clearance(object.pos) >= -2. {
					assert!(mouths.iter().any(|p| p.distance(object.pos) < 1.13), "unmarked portal {:?}", object.pos);
				}
			}
		}
	}
}
