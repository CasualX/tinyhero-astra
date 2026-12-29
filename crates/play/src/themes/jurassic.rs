//! Prehistoric Plaza. The old playfield paints a whole tree over several
//! cells. Use only its root cells for the solid base and build upwards.
use super::*;
use models::{
	Mesh,
	jurassic::{boulder, forest},
};
use std::f32::consts::{PI, TAU};
use thcore::STOREY;

const HEDGE: u16 = 943;
const FLOWERING: u16 = 1136;
pub(crate) const SOIL: u16 = 985;
pub(crate) const SAND: u16 = 22;
const RIVER: u16 = 649;
const Z: Vec3f = Vec3f::Z;
const SANDSTONE: [u32; 4] = [0x752a24, 0xb94623, 0xe36a32, 0xff9a55];
const STEP: f32 = STOREY / 6.;

pub(super) fn build(t: Tile<'_>) -> Style {
	let mut s = t.base();
	// The source tilesheet is 20 columns wide. Replace complete painted
	// props, including their projected shadows, with the ground below.
	let replace = matches!(
		(t.id / 20, t.id % 20),
		(30..=35, 1..=7) | (36, 3..=7) | // dinosaur
		(48..=52, 16..=19) | // flower
		(51..=53, 7..=13) | (54..=58, 9..=13) // palms
	);
	match t.id {
		// Sandstone. Keep the original desert ground and use the four
		// different stone textures from the lower face of the escarpment.
		1..=299 | 1105..=1106 | 1125..=1126 | 1145..=1146 | 1165 if t.solid() => {
			s.side = 205 + (t.x % 4) as u16;
			s.top = SAND;
			s.height = STOREY;
			s.bevel = 0.16;
		}
		287 | 867 => {
			s.top = SOIL;
			s.detail = Some((Rock, 0.58));
		}
		12..=13 | 16..=17 | 26..=27 | 32..=33 | 36..=37 | 56..=57 | 76..=77 | 96..=97 => s.top = SOIL,
		136..=137 | 156..=157 | 176..=177 => {
			// Sink the support slab below the backs of the stair treads.
			s.height = -STEP * 0.5 - 0.02;
			s.top = SAND;
		}
		1166..=1167 => s.top = SAND,
		_ if replace || matches!(t.id, 301..=419 | 431..=599) => {
			s.top = SOIL;
			s.height = 0.;
			s.bevel = 0.;
		}
		// Replace the painted half-water tiles and tar scallops with
		// soil. The bank mesh follows the actual pool underneath.
		608..=609
		| 612..=613
		| 628..=633
		| 650..=653
		| 668..=673
		| 688..=693
		| 708..=709
		| 712..=713
		| 788..=789
		| 808..=809
		| 828..=829
		| 744..=747
		| 764..=766
		| 801..=803
		| 805
		| 821
		| 823..=824
		| 826
		| 841..=843
		| 845 => s.top = SOIL,
		RIVER | 748..=749 | 768..=769 => {
			s.top = RIVER;
			s.side = RIVER;
			s.height = PLAZA_WATERLINE;
		}
		825 | 861..=866 => {
			s.top = 825;
			s.height = PLAZA_WATERLINE;
		}
		// A hedge stands on soil. Its shape belongs to the modular
		// mesh, independent of the walk surface and adjacent tiles.
		HEDGE | FLOWERING => {
			s.top = SOIL;
			s.height = 0.;
			s.bevel = 0.;
		}
		_ => {}
	}
	s
}

pub(super) fn decorate(t: Tile<'_>, style: Style, m: &mut Mesh) {
	let seed = t.seed();
	for tunnel in &t.level.terrain.scenery.tunnels {
		if t.x + 1 == tunnel.x && t.y + 1 == tunnel.y + tunnel.rows {
			arch(m, tunnel.skull);
		}
	}
	match t.id {
		136 | 156 | 176 => stairs(m),
		_ if t.solid() && style.top == SAND => {
			// A broken rim of sunlit rock on exposed ledges.
			if seed.is_multiple_of(2)
				&& [(0, 1), (1, 0), (-1, 0), (0, -1)].into_iter().any(|(x, y)| t.neighbor(x, y).is_some_and(|n| !n.solid()))
			{
				let r = 0.22 + 0.03 * (seed % 11) as f32;
				let angle = (seed % 47) as f32 * TAU / 47.;
				let p = radial(angle) * 0.13 + Z * (style.height - 0.07);
				boulder(m, p, Vec3f(1., 0.84, 0.66) * r, angle, SANDSTONE);
				if seed.is_multiple_of(6) {
					boulder(m, p - radial(angle) * r, Vec3f(0.55, 0.4, 0.52) * r, angle + 1., SANDSTONE);
				}
			}
		}
		// The walkable forest corridors are two cells wide. Build the
		// canopy once per row from its west half, independent of roots.
		305 | 325 | 345 | 527 | 545 | 547 | 565 => forest::canopy(m, seed),
		535 if t.neighbor(0, 1).is_some_and(|s| s.id == 545) => forest::canopy(m, seed),
		585 => {
			let marked = t.neighbor(0, -2).is_some_and(|n| n.id == 547);
			forest::entrance(m, seed, marked);
		}
		431 => nest(m),
		_ if forest_cell(t) => {
			let open = [(0, -1), (1, 0), (0, 1), (-1, 0)].map(|(x, y)| !t.neighbor(x, y).is_some_and(forest_cell));
			// Stagger the larger crowns in the interior, retaining every edge.
			if open.contains(&true) || (t.x + t.y).is_multiple_of(2) {
				forest::grove(m, seed, open, matches!(t.id, 595 | 597));
			}
		}
		664 => dinosaur(m),
		748 => {
			// A crossing is a two-by-two tile with two diagonal stepping stones.
			const RIVER_ROCK: [u32; 4] = [0x34446a, 0x666981, 0x9c9eac, 0xbec0c8];
			let angle = (seed % 37) as f32 * TAU / 37.;
			// Low grey cobbles connect the two crowns across the ford.
			let cobble = [0x193454, 0x346080, 0x62839b, 0x839dac];
			for shift in [0.02, 0.98] {
				boulder(m, Vec3f(shift, shift, -0.089), Vec3f(0.54, 0.50, 0.107), angle + shift, cobble);
			}
			boulder(m, Vec3f(0.92, 0.08, -0.035), Vec3f(0.73, 0.62, 0.18), angle, RIVER_ROCK);
			boulder(m, Vec3f(0.08, 0.92, -0.03), Vec3f(0.62, 0.58, 0.15), angle + 1.7, RIVER_ROCK);
		}
		1017 => flower(m),
		1129 => forest::twins(m, seed),
		HEDGE | FLOWERING => {
			use models::hedge::Hedge;
			let hedge = if t.id == FLOWERING { Hedge::Flowering } else { Hedge::Green };
			let joined = [(0, -1), (1, 0), (0, 1), (-1, 0)].map(|(x, y)| t.neighbor(x, y).is_some_and(|n| n.id == t.id));
			hedge.build(m, joined, seed);
		}
		_ => {}
	}
}

fn radial(a: f32) -> Vec3f {
	let (s, c) = a.sin_cos();
	Vec3f(c, s, 0.)
}

fn nest(m: &mut Mesh) {
	let p = Vec3f(0.26, 0.11, 0.);
	// Layers of straw around an open center where the egg rests.
	for i in 0..15 {
		let ray = radial(i as f32 * TAU / 15.);
		let side = Z.cross(ray);
		let stem = p + ray * 0.52;
		let end = stem + side * 0.32;
		let start = stem - side * 0.31 + Z * 0.07;
		let peak = p + ray * 0.53 + Z * (0.14 + 0.027 * (i % 4) as f32);
		m.triangle([stem - ray * 0.21, peak, start], 0xb5682f);
		m.triangle([end, peak, stem - ray * 0.21], 0x9c5b2a);
		m.triangle([end, peak, stem + ray * 0.19], 0xeea533);
		m.triangle([stem + ray * 0.19, peak, start], 0xffcd6d);
		m.triangle([start, peak, end], 0xffdf8e);
	}
}

fn forest_cell(t: Tile<'_>) -> bool {
	t.solid() && matches!(t.id, 301..=419 | 443..=599)
}

// Low polygon fans spring from the hedge mesh, breaking the skyline.
fn rosette(m: &mut Mesh, p: Vec3f, seed: u32, r: f32) {
	let angle = (seed % 24) as f32 * TAU / 24.;
	for i in 0..6 {
		let axis = radial(angle + i as f32 * TAU / 6.);
		let r = r * (0.84 + 0.025 * ((seed >> (4 * i)) & 15) as f32);
		let side = axis.cross(Z) * (r * 0.31);
		let tip = p + (axis + Z * if i % 2 == 0 { 0.25 } else { -0.05 }) * r;
		let spine = p + (axis * 0.42 + Z * 0.58) * r;
		let a = spine + side - Z * (r * 0.18);
		let b = spine - side - Z * (r * 0.18);
		let color = [0x329e48, 0x4ab53c, 0x86bb32][((seed % 3) as usize + i) % 3];
		m.triangle([p, spine, a], 0x17804b);
		m.triangle([a, spine, tip], color);
		m.triangle([p, b, spine], 0x206a3d);
		m.triangle([spine, b, tip], 0x42a342);
	}
}

fn flower(m: &mut Mesh) {
	let p = Vec3f(0.5, 0.45, 0.);
	m.lathe(
		p,
		8,
		&[
			(-0.12, 0.76, 0xb25825),
			(0.31, 0.43, 0xf1ad35),
			(0.4, 0.52, 0xbd6126),
			(0.75, 0.32, 0xffbf4b),
			(1.2, 0.42, 0x964838),
		],
	);
	rosette(m, p + Z * 0.62, 1, 1.32);
	for i in 0..9 {
		let petal = p + radial(i as f32 * TAU / 9.) * 0.70;
		m.bead(petal + Z * 1.52, 0.44, 0.37, if i % 2 == 0 { 0xff3f7a } else { 0xd82476 }, 6);
	}
	m.bead(p + Z * 1.67, 0.43, 0.42, 0x6439bb, 8);
	m.light(0.5, |m| m.bead(p + Z * 1.93, 0.24, 0.22, 0x7fdaff, 7));
}

// Center each worn tread on the physical ramp to keep the feet
// within half a step of the mesh throughout the climb.
fn stairs(m: &mut Mesh) {
	let outline =
		[(-0.94, -0.25), (0.94, -0.25), (1., -0.18), (1., 0.18), (0.94, 0.25), (-0.94, 0.25), (-1., 0.18), (-1., -0.18)];
	for y in [-0.25, 0.25] {
		let center = Vec3f(0.5, y, -2. * STEP * y);
		let rim = outline.map(|(x, y)| {
			[center + Vec3f(x, y, -STEP - 0.01), center + Vec3f(x, y, -0.06), center + Vec3f(x * 0.95, y * 0.82, 0.)]
		});
		for i in 0..rim.len() {
			let a = rim[i];
			let b = rim[(i + 1) % rim.len()];
			m.quad([a[0], b[0], b[1], a[1]], 0xad4525);
			m.quad([a[1], b[1], b[2], a[2]], 0xe7783e);
			m.triangle([a[2], b[2], center], 0xffaf73);
		}
	}
}

fn arch(m: &mut Mesh, skull: bool) {
	let center = Vec3f(1.5, 0.47, 1.17);
	for sign in [-1., 1.] {
		let base = center + Vec3f(1.36 * sign, 0., -0.84);
		boulder(m, base, Vec3f(0.43, 0.39, 0.54), sign, SANDSTONE);
		boulder(m, base + Z * 0.53, Vec3f(0.38, 0.31, 0.39), sign * 2., SANDSTONE);
	}
	for i in 0..9 {
		let angle = i as f32 * PI / 8.;
		let p = center + Vec3f(1.29 * angle.cos(), 0., 1.21 * angle.sin());
		boulder(m, p, Vec3f(0.34, 0.33, 0.36), angle * 3., SANDSTONE);
	}
	if skull {
		// The alternate cave entrance bears a skull and crossed bones.
		const BONE: u32 = 0xffe6ab;
		let p = center + Vec3f(0., 0.32, 1.26);
		for sign in [-1., 1.] {
			let bone = Vec3f(0.42, 0., 0.31 * sign);
			m.rod(p - bone, p + bone, 0.055, BONE, 6);
			for end in [p - bone, p + bone] {
				m.bead(end, 0.09, 0.095, BONE, 6);
			}
			m.bead(p + Vec3f(sign * 0.10, 0.33, 0.06), 0.076, 0.089, 0x462335, 7);
		}
		m.bead(p + Vec3f(0., 0.13, 0.05), 0.24, 0.24, BONE, 9);
		m.block(p + Vec3f(0., 0.17, -0.10), Vec3f(0.25, 0.26, 0.22), BONE);
	}
}

// Large yellow toy on the last river islands. The origin is its saddle.
fn dinosaur(m: &mut Mesh) {
	let body = Vec3f(-0.64, 0.55, 0.96);
	let head = body + Vec3f(1.87, 2.24, 0.);
	const GOLD: u32 = 0xffbd19;
	const PINK: u32 = 0xee3569;
	m.contact(body, 2.45, 0.58);
	m.contact(head, 1.62, 0.42);
	m.bead(body, 1.49, 1.22, GOLD, 14);
	for sign in [-1., 1.] {
		for d in [-1., 1.] {
			let foot = body + Vec3f(sign * 1.16, d * 0.83, -0.36);
			m.contact(foot, 1.18, 0.72);
			m.bead(foot, 0.63, 0.75, GOLD, 8);
			m.bead(foot + Z * 0.61, 0.24, 0.22, PINK, 7);
		}
	}
	m.bead(body + Z * 1.04, 0.91, 0.34, PINK, 10);
	let tail = body - Vec3f(1.25, 0., 0.15);
	let tip = tail - Vec3f(1.65, -0.83, 0.64);
	for i in 0..8 {
		let ring = |k| {
			let (s, c) = (k as f32 * TAU / 8.).sin_cos();
			tail + Vec3f(0., 0.65 * s, 0.65 * c)
		};
		m.triangle([ring(i), ring(i + 1), tip], GOLD);
	}
	m.rod(body + Vec3f(0.7, 0., 0.22), head, 0.63, GOLD, 10);
	m.bead(head, 0.98, 0.84, GOLD, 11);
	m.bead(head + Vec3f(0., 0.58, -0.21), 0.78, 0.52, 0xffcf38, 10);
	for v in m.triangles.iter_mut().flatten() {
		v.finish = crate::models::Finish::Skin;
	}
	for s in [-1., 1.] {
		let eye = head + Vec3f(s * 0.56, 0.38, 0.51);
		m.bead(eye, 0.3, 0.32, 0xfff9cd, 8);
		m.bead(eye + Vec3f(0., 0.17, 0.13), 0.16, 0.18, 0x3c2140, 7);
		m.bead(head + Vec3f(s * 0.27, 1.1, 0.11), 0.09, 0.08, 0x813926, 6);
	}
	for i in 0..4 {
		m.bead(head + Vec3f(-0.3 * i as f32, -0.6 - 0.38 * i as f32, 0.69), 0.24, 0.34, PINK, 7);
	}
}

#[test]
fn sandstone_steps_match_the_ramp() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	for (area, x, y) in [(1, 106, 88), (1, 58, 108), (2, 71, 26)] {
		let level = Level::decode(maps, 0, area).unwrap();
		let mut heights = Vec::new();
		for row in y..y + 3 {
			let t = Tile::new(&level, x, row);
			let patch = level.terrain.floor.patch(x, row);
			let mut mesh = Mesh::default();
			t.decorate(t.style(), &mut mesh);
			for face in &mesh.triangles {
				let [a, b, c] = face.map(|v| v.pos);
				if a.z == b.z && a.z == c.z {
					for p in [a, b, c] {
						assert!((p.z - p.y * (patch.south - patch.north)).abs() <= STEP * 0.5);
					}
					heights.push(patch.center() + a.z);
				}
			}
		}
		heights.dedup();
		assert_eq!(heights.len(), 6);
		assert!(heights.windows(2).all(|pair| (pair[0] - pair[1] - STEP).abs() < 0.001));
	}
}

#[test]
fn forest_edges_and_paired_palms_follow_their_ground_footprints() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	let mut mesh = Mesh::default();
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 0, area).unwrap();
		for y in 0..level.terrain.height {
			for x in 0..level.terrain.width {
				let t = Tile::new(&level, x, y);
				let palm = t.id == 1129;
				if !palm && !forest_cell(t) {
					continue;
				}
				let style = t.style();
				assert_eq!((style.height, style.top), (0., SOIL));
				mesh.clear();
				decorate(t, style, &mut mesh);
				let mut vertices = mesh.triangles.iter().flatten();
				if palm {
					let right = t.neighbor(1, 0).unwrap();
					assert!(t.solid() && right.solid() && right.id == 1130);
					for center in [0., 1.] {
						assert!(vertices.clone().any(|v| v.pos.z < 0. && (v.pos.x - center).abs() < 0.5));
					}
				} else if [(0, -1), (1, 0), (0, 1), (-1, 0)]
					.into_iter()
					.any(|(dx, dy)| !t.neighbor(dx, dy).is_some_and(forest_cell))
				{
					assert!(vertices.clone().any(|v| v.pos.z < 0.));
					assert!(vertices.any(|v| v.pos.z > 2.));
				}
			}
		}
	}
}

#[test]
fn forest_passages_have_continuous_canopy_above_both_walkable_cells() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	let mut mesh = Mesh::default();
	// West cell, first covered row and last row of each forest passage.
	for (area, passages) in [
		(0, &[(95, 9, 15), (79, 44, 49), (143, 129, 136)][..]),
		(1, &[(16, 2, 7), (15, 12, 18), (76, 55, 62), (24, 90, 97), (78, 128, 134)][..]),
	] {
		let level = Level::decode(maps, 0, area).unwrap();
		for &(x, start, end) in passages {
			for y in start..=end {
				let t = Tile::new(&level, x, y);
				mesh.clear();
				t.decorate(t.style(), &mut mesh);
				for dx in 0..=1 {
					assert!(level.terrain.floor.patch(x + dx, y).walkable);
					// Project each overhead triangle onto the floor and check
					// that the center of the lane has cover.
					let p = cvmath::Vec2f(dx as f32, 0.);
					assert!(
						mesh.triangles.iter().any(|face| {
							let [a, b, c] = face.map(|v| v.pos.xy() - p);
							let sides = [a.cross(b), b.cross(c), c.cross(a)];
							face.iter().all(|v| v.pos.z > 2.)
								&& (sides.iter().all(|&s| s >= 0.) || sides.iter().all(|&s| s <= 0.))
						}),
						"missing canopy at {area}/{x}/{y}/{dx}"
					);
				}
			}
		}
	}
}
