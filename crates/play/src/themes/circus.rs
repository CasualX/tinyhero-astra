//! Clowning Around. Tents and galleries retain their canopies over the
//! walkable floor behind the curved wooden fronts.
use super::*;
use models::circus::furniture;
use thcore::{Cover, STOREY, TileAttr};

const CARPET: u16 = 1;
const CHECKS: u16 = 447;
const GRATE: u16 = 474;
const X: Vec3f = Vec3f::X;
const Y: Vec3f = Vec3f::Y;
const Z: Vec3f = Vec3f::Z;
const RED: u32 = 0xf32351;
const NAVY: u32 = 0x262658;
const GOLD: u32 = 0xffac28;
const IVORY: u32 = 0xffefbb;
const BLUE: u32 = 0x2347ca;

fn slime(t: Tile<'_>) -> bool {
	// The perimeter artwork continues onto dry carpet.
	t.bits & TileAttr::SLIPPERY != 0
		|| matches!(t.id, 613..=615 | 632..=633 | 635..=636 | 652 | 656 | 672..=673 | 675..=676 | 693..=695)
}

/// Two 3x3 masks share the ground vertex's spare channel. The low bits
/// mark damaging pools, the next nine the surrounding spill artwork.
/// The last flag keeps standalone splashes visible on slippery carpet.
pub(crate) fn slime_mask(t: Tile<'_>) -> u32 {
	let splash = t.bits & (TileAttr::SLIPPERY | TileAttr::HURT) == TileAttr::SLIPPERY;
	let mut mask = u32::from(splash) << 18;
	for dy in -1..=1 {
		for dx in -1..=1 {
			let Some(n) = t.neighbor(dx, dy).filter(|&n| slime(n)) else { continue };
			let bit = 1 << (4 + 3 * dy + dx);
			mask |= if n.bits & TileAttr::HURT != 0 { bit } else { bit << 9 };
		}
	}
	mask
}

fn rail(id: u16) -> bool {
	// Blue rails on carpet and striped rails on checkerboard.
	matches!(id, 601..=606 | 610 | 621..=626 | 630 | 641..=645 | 650 | 661..=666 | 670)
		|| matches!(id, 681..=686 | 701..=706 | 721..=726 | 741..=746 | 765 | 821..=823 | 841..=843 | 861 | 881)
}

// Width of the shoulder between the rail and the foot of the wall.
// A gallery face sweeps all the way to the playable boundary.
pub(crate) const INSET: f32 = 0.97;
pub(crate) const LIP: f32 = 0.105;
pub(crate) const LINTEL: f32 = 0.38;
pub(crate) const STAGE: u16 = 382;
pub(crate) const ROOF: u16 = 767;

pub(crate) const SOCKET_RISE: f32 = 0.076;
pub(super) const BUMPER: u16 = 395;

// The divider beside the lamp row stands on the upper gallery. It
// shares the booths' height and orange panels but has a tiled crown.
pub(crate) fn gallery_divider(t: Tile<'_>) -> bool {
	matches!((t.level.area, t.x, t.y.checked_sub(thcore::CIRCUS_PROJECTION)), (1, 66..=72, Some(95..=97)))
}

// Footprints of the covered booths, galleries and connecting bridges.
// Some of their walls use exactly the same artwork as uncovered stages.
// The floor describes the open passages, including the two skylights.
fn roof_support(t: Tile<'_>) -> bool {
	let Some(row) = t.y.checked_sub(thcore::CIRCUS_PROJECTION) else { return false };
	let p = (t.x, row);
	match t.level.area {
		0 => matches!(
			p,
			(19..=29, 15..=19) | (42..=65, 2..=8) | (42..=55, 9..=11) | (42..=46, 12..=27) | (47, 21) | (47..=53, 22..=24)
		),
		1 => matches!(
			p,
			(116..=128, 36..=41)
				| (116..=119, 42..=47)
				| (101..=111, 74..=79)
				| (73..=80, 77..=81)
				| (128..=141, 97..=99)
				| (128..=154, 100..=101)
				| (121..=154, 102..=105)
				| (121..=150, 106)
				| (131..=150, 107..=108)
				| (154, 108)
				| (131..=154, 109..=111)
				| (131..=144, 112..=115)
				| (132..=135, 116..=122)
				| (119..=127, 110..=115)
				| (119..=126, 116..=118)
				| (132..=143, 123..=124)
				| (119..=143, 125..=128)
				| (119..=135, 129..=131)
				| (139..=143, 132)
				| (139..=152, 133..=134)
				| (134..=152, 135..=136)
				| (119..=152, 137..=141)
				| (120..=122, 142..=146)
				| (136..=152, 142)
				| (136..=147, 143..=150)
				| (117..=135, 147..=150)
				| (117..=154, 151..=154)
		),
		2 => matches!(p, (64..=74, 168..=172) | (62..=74, 181..=185)),
		_ => false,
	}
}

fn covered(t: Tile<'_>) -> bool {
	if t.solid() { roof_support(t) } else { t.level.terrain.floor.patch(t.x, t.y).cover == Cover::Tunnel }
}

fn wall(t: Tile<'_>) -> Option<(u16, f32)> {
	if roof_support(t) || gallery_divider(t) {
		return Some((ROOF, 2. * STOREY));
	}
	match t.id {
		// The sockets belong to the gallery even at an outside corner
		// where the closest open floor is down on the conveyor.
		id if bulb(id) => Some((STAGE, STOREY)),
		// Walls behind the paired rabbits continue right to the doorway.
		63 | 83 | 103 | 123 | 181 | 201 | 221 | 241 => Some((STAGE, STOREY)),
		69
		| 74
		| 89
		| 93..=94
		| 109
		| 114
		| 165..=169
		| 250..=252
		| 307..=373
		| 381..=393
		| 401..=413
		| 417
		| 427..=430
		| 461..=465
		| 481..=485
		| 501..=505
		| 521..=525
		| 541..=545
		| 688..=691
		| 708..=712
		| 728..=732
		| 752
		| 772
		| 788..=792
		| 805..=806
		| 808..=812
		| 825..=826
		| 828..=832
		| 845..=846
		| 848..=851 => Some((STAGE, STOREY)),
		394..=397 | 414 | 416 | 434..=437 => Some((BUMPER, 0.68)),
		_ => None,
	}
}

// The front artwork runs in sets of three columns. Their alignment
// changes at staircases and doors, even along a single straight wall.
// Return the column within the panel and its wood / inlay palette.
pub(crate) fn panel(t: Tile<'_>) -> Option<(u16, u16)> {
	let id = t.id;
	Some(match id {
		362..=364 | 382..=384 | 402..=404 => (id % 20 - 2, 0),
		367..=369 | 387..=389 | 407..=409 => (id % 20 - 7, 1),
		307..=309 | 327..=329 | 347..=349 => (id % 20 - 7, 2),
		310..=312 | 330..=332 | 350..=352 => (id % 20 - 10, 3),
		313..=315 | 333..=335 | 353..=355 => (id % 20 - 13, 4),
		502..=504 | 522..=524 | 542..=544 => (id % 20 - 2, 5),
		166..=168 => (id - 166, 5),
		// Exposed brick over a blue stage insert or a split orange one.
		462..=464 | 482..=484 => (id % 20 - 2, 7),
		250..=252 => (id - 250, 8),
		// A low barrier plugs into the middle of an existing insert.
		417 => (1, if t.neighbor(-1, 0).is_some_and(|n| n.id == 407) { 1 } else { 0 }),
		_ => return None,
	})
}

pub(crate) fn bulb(id: u16) -> bool {
	bulb_color(id).is_some()
}

fn bulb_color(id: u16) -> Option<u32> {
	Some(match id {
		172 => BLUE,
		190 | 194 => GOLD,
		211 => RED,
		233 => 0x37cc85,
		_ => return None,
	})
}

// Lamp socket, side seam axis, vinyl color.
pub(crate) fn fabric(t: Tile<'_>) -> Vec3f {
	let lamp = if bulb(t.id) { 1. } else { 0. };
	Vec3f(lamp, if matches!(t.id, 414 | 416) { 1. } else { 0. }, 2. + ((t.x + t.y) % 4) as f32)
}

pub(super) fn build(t: Tile<'_>) -> Style {
	let mut s = t.base();
	let id = t.id;
	let floor = t.level.terrain.floor.patch(t.x, t.y);
	if floor.south > floor.north {
		s.top = CHECKS;
	} else if floor.is_ramp() {
		// Recess the sloped foundation just below the backs of the treads.
		s.height = -0.20;
		s.top = CARPET;
	} else if floor.cover == Cover::Tunnel || id == 794 {
		s.top = if floor.north > 0. { CHECKS } else { CARPET };
	} else if slime(t) {
		s.top = CARPET;
	} else if rail(id) {
		s.height = 0.;
		s.top = if floor.center() == STOREY { CHECKS } else { CARPET };
	} else if t.solid()
		&& let Some((top, height)) = wall(t)
	{
		s.top = top;
		s.height = height - floor.center();
		s.bevel = match top {
			BUMPER => 0.11,
			STAGE => INSET,
			_ => 0.,
		};
	} else {
		match id {
			// Only replace the drawing. The hook's cell still deals damage
			// and doesn't inherit the surrounding conveyor's motion.
			844 | 847 => s.top = GRATE,
			// The old outer belt tiles include the rail above them.
			// Their wind is unchanged beneath the swept wall.
			459..=460 | 479..=480 | 550..=556 | 570..=576 | 593..=595 => s.top = GRATE,
			864..=867 => s.top = CARPET,
			// Remove painted shadows. The actual barrier casts a shadow instead.
			301..=306 if floor.center() == STOREY => s.top = CHECKS,
			301..=306 | 326 | 346 | 366 | 386 | 406 | 421..=426 | 438..=440 | 582 => s.top = CARPET,
			358..=360 | 441..=446 | 466 | 486 | 506 | 526 | 546 | 561..=566 | 581 | 748..=752 | 768..=771 | 792 => {
				s.top = CHECKS
			}
			// The carnival booths and props now have their own geometry.
			29 | 77 | 97 | 117 | 137..=138 | 157..=158 | 761..=764 | 781..=785 | 801..=804 => {
				s.top = CHECKS;
				s.height = 0.;
			}
			3..=7
			| 9
			| 23..=27
			| 30..=163
			| 181..=183
			| 201..=203
			| 221..=222
			| 241..=243
			| 262..=263
			| 607..=609
			| 627..=629
			| 647..=648
			| 667..=668 => {
				s.top = CARPET;
				s.height = 0.;
			}
			_ => {}
		}
	}
	s
}

pub(super) fn decorate(t: Tile<'_>, style: Style, m: &mut models::Mesh) {
	let floor = t.level.terrain.floor.patch(t.x, t.y);
	if floor.is_ramp() {
		if t.id == 379 {
			models::circus::stairs(m);
		}
	} else if floor.cover == Cover::Tunnel {
		if t.neighbor(0, 1).is_some_and(|n| !covered(n)) {
			marquee(t, m);
		}
	} else if matches!(style.top, ROOF | STAGE | BUMPER) {
		if let Some(color) = bulb_color(t.id) {
			let base = Z * (style.height + if style.top == BUMPER { SOCKET_RISE } else { 0. });
			m.lathe(
				base,
				12,
				&[(-0.04, 0.414, NAVY), (0.09, 0.414, GOLD), (0.14, 0.38, IVORY), (0.16, 0.31, NAVY), (0.16, 0., 0)],
			);
			m.lamp(base + Z * 0.18, color);
			m.light(0.36, |m| m.bead(base + Z * 0.18, 0.29, 0.22, color, 10));
			m.bead(base + Vec3f(-0.084, -0.07, 0.35), 0.062, 0.03, IVORY, 6);
		}
	} else if rail(t.id) && t.solid() {
		pennants(t, m);
		if t.id == 650 {
			// A second drawing mounts the clown on the pennant fence.
			furniture::clown_post(m);
		}
	} else {
		match t.id {
			844 | 847 | 866 | 867 => {
				let out = if matches!(t.id, 844 | 866) { -X } else { X };
				let narrow = t.neighbor(-2 * out.x as i32, 0).is_some_and(|n| n.level.terrain.floor.patch(n.x, n.y).is_ramp());
				models::circus::hook(m, out, narrow);
			}
			111 => models::circus::arch(m),
			122 | 242 => models::circus::rabbit(m, if t.id == 242 { 1. } else { -1. }),
			9 | 29 => furniture::spotted_ball(m),
			24 => furniture::sofa(m),
			26 => furniture::chair(m),
			44 => furniture::table(m),
			135 | 137 => furniture::column(m),
			648 => furniture::clown_post(m),
			781..=784 => furniture::post(m, t.id >= 783, matches!(t.id, 782 | 784)),
			_ => {}
		}
	}
}

// Scalloped valance over the opening.
fn marquee(t: Tile<'_>, m: &mut models::Mesh) {
	// Hang from the inset lintel, just below the curved planks.
	let rim = Z * (STOREY - LINTEL) + Y * (0.5 - INSET + 0.25);
	let fabric = if t.x % 2 == 0 { RED } else { 0xff875c };
	let mut prev = rim - X * 0.5;
	for i in 1..=6 {
		let x = i as f32 / 6. - 0.5;
		let next = rim + X * x - Z * (0.30 * (1. - 4. * x * x));
		let a = prev - Z * 0.06;
		let b = next - Z * 0.06;
		m.quad([a, b, next + Z * (rim.z - next.z), prev + Z * (rim.z - prev.z)], fabric);
		m.quad([a, b, b + Z * 0.045 + Y * 0.01, a + Z * 0.045 + Y * 0.01], IVORY);
		prev = next;
	}
}

fn pennants(t: Tile<'_>, m: &mut models::Mesh) {
	let post = Z * 1.12;
	m.lathe(
		Vec3f::ZERO,
		6,
		&[
			(-0.06, 0.145, NAVY),
			(0.09, 0.145, GOLD),
			(0.16, 0.066, BLUE),
			(0.94, 0.062, GOLD),
			(1.01, 0.086, NAVY),
			(1.10, 0.077, 0),
		],
	);
	m.light(0.36, |m| m.bead(post, 0.112, 0.119, GOLD, 6));
	for (dx, dy, d) in [(1, 0, X), (0, 1, Y)] {
		if t.neighbor(dx, dy).is_none_or(|n| !rail(n.id) || !n.solid()) {
			continue;
		}
		let a = post - Z * 0.10;
		let b = a + d;
		let center = a + d * 0.5 - Z * 0.085;
		m.rod(a, center, 0.033, GOLD, 4);
		m.rod(center, b, 0.033, GOLD, 4);
		// Fold the cloth out from the cord so the flags remain visible
		// even on runs pointing directly towards the camera.
		let out = Z.cross(d);
		let tip = center - Z * 0.57 + out * 0.29 - d * 0.06;
		let fold = center.lerp(tip, 0.48) + out * 0.09;
		let (cloth, trim) = if (t.x + t.y).is_multiple_of(2) { (RED, IVORY) } else { (IVORY, RED) };
		let left = a.lerp(center, 0.18);
		let right = b.lerp(center, 0.18);
		for (p, q) in [(left, center), (center, right)] {
			m.triangle([p, q, fold], cloth);
		}
		for (p, q) in [(left, fold), (fold, right)] {
			let (u, v) = (p.lerp(tip, 0.68), q.lerp(tip, 0.68));
			m.quad([p, q, v, u], cloth);
			m.triangle([u, v, tip], trim);
		}
	}
}

#[test]
fn gallery_pennants_have_checkerboard_and_a_backing_wall() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	let level = Level::decode(maps, 3, 1).unwrap();
	let map = &level.terrain;
	for i in 0..map.tiles.len() {
		let t = Tile::new(&level, i % map.width, i / map.width);
		if !rail(t.id) || map.floor.patch(t.x, t.y).center() != STOREY {
			continue;
		}
		assert_eq!(build(t).top, CHECKS);
		if t.solid() {
			let north = t.neighbor(0, -1).unwrap();
			let height = map.floor.patch(north.x, north.y).center() + build(north).height;
			assert!(height >= STOREY, "{} {}", t.x, t.y);
		}
	}
}

#[test]
fn clown_arch_preserves_both_walkable_lanes() {
	use cvmath::Vec2f;
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	for (area, x, y) in [(0, 87, 73), (1, 129, 84), (2, 100, 134)] {
		let level = Level::decode(maps, 3, area).unwrap();
		let tile = Tile::new(&level, x, y);
		assert_eq!(tile.id, 111);
		let mut m = models::Mesh::default();
		decorate(tile, build(tile), &mut m);
		assert!(!m.triangles.is_empty());
		for tri in &m.triangles {
			let [a, b, c] = tri.map(|v| v.pos);
			assert!((b - a).cross(c - a).len_sqr() > 1e-12);
			for v in tri {
				// Above the tongue and below the lintel, leave room for
				// the player's radius on either side of both lane centers.
				if (0.06..1.85).contains(&v.pos.z) {
					assert!((v.pos.x - 0.5).abs() >= 0.85, "{:?}", v.pos);
				}
			}
		}
		for lane in [0.5, 1.5] {
			let mut foot = Vec2f(x as f32 + lane, y as f32 + 2.5);
			for _ in 0..12 {
				let step = -Vec2f::Y * 0.25;
				let next = level.slide(foot, step, 0.35);
				assert_eq!(next, foot + step);
				foot = next;
			}
		}
	}
}

#[test]
fn canopy_covers_the_walls_and_doorway_but_leaves_the_skylight_open() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	let level = Level::decode(maps, 3, 0).unwrap();
	for y in 2..=18 {
		let xs = match y {
			2..=8 => 42..=65,
			9..=11 => 42..=55,
			12..=15 => 42..=46,
			_ => 43..=45,
		};
		for x in xs {
			let t = Tile::new(&level, x, y + 2);
			let p = level.terrain.floor.patch(x, y + 2);
			let skylight = (48..=49).contains(&x) && (6..=7).contains(&y);
			assert_eq!(build(t).top == ROOF || p.cover == Cover::Tunnel, !skylight, "{x}, {y}");
		}
	}
	// The three-wide entrance opens onto the checkerboard without a step.
	for x in 51..=53 {
		for y in 11..=14 {
			let p = level.terrain.floor.patch(x, y);
			assert!(p.walkable && p.center() == STOREY);
			assert_eq!(p.cover == Cover::Tunnel, y < 14);
		}
	}
}

#[test]
fn steps_and_roofs_follow_their_landings() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	let mut flights = 0;
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 3, area).unwrap();
		let map = &level.terrain;
		for i in 0..map.tiles.len() {
			let t = Tile::new(&level, i % map.width, i / map.width);
			let floor = map.floor.patch(t.x, t.y);
			if t.id == ROOF || roof_support(t) && t.solid() {
				let style = build(t);
				assert_eq!(style.top, ROOF);
				assert_eq!(floor.center() + style.height, 2. * STOREY);
			}
			if t.id == 766 {
				assert_eq!(floor.cover, Cover::Tunnel);
			}
			if floor.cover == Cover::Tunnel {
				assert!(floor.walkable && !floor.is_ramp());
				assert_eq!(floor.center(), STOREY);
				assert_eq!(build(t).top, CHECKS);
			}
			if !floor.is_ramp() {
				continue;
			}
			if t.id != 379 {
				continue;
			}
			flights += 1;
			let mut mesh = models::Mesh::default();
			decorate(t, build(t), &mut mesh);
			let mut heights = Vec::new();
			for face in &mesh.triangles {
				let [a, b, c] = face.map(|v| v.pos);
				assert!((b - a).cross(c - a).len_sqr() > 1e-12);
				// Sample the flat center of every maple tread on the incline.
				if a.x != 0. || a.z != b.z || b.z != c.z || (b - a).cross(c - a).z <= 0. || a.z >= 0.5 {
					continue;
				}
				let pos = cvmath::Vec2f(t.x as f32 + 0.5, t.y as f32 + 0.5 + (a.y + c.y) * 0.5);
				assert!((map.height(pos) - (floor.center() + a.z)).abs() < 0.045, "{a:?}, {b:?}, {c:?}");
				if !heights.contains(&a.z) {
					heights.push(a.z);
				}
			}
			assert_eq!(heights.len(), 5);
		}
	}
	assert_eq!(flights, 11);
}

#[test]
fn hooks_reach_from_the_corner_over_the_damaging_floor() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	let mut count = 0;
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 3, area).unwrap();
		let map = &level.terrain;
		for i in 0..map.tiles.len() {
			let t = Tile::new(&level, i % map.width, i / map.width);
			if t.bits & (TileAttr::HURT | TileAttr::SLIPPERY) != TileAttr::HURT {
				continue;
			}
			let style = build(t);
			assert_eq!(style.top, if matches!(t.id, 844 | 847) { GRATE } else { CARPET });
			assert_eq!(style.height, 0.);
			assert!(map.floor.patch(t.x, t.y).walkable);
			let wall =
				[-1, 1].into_iter().find(|&dx| t.neighbor(dx, 0).is_some_and(|n| n.solid() && build(n).top == STAGE)).unwrap();
			let mut mesh = models::Mesh::default();
			decorate(t, style, &mut mesh);
			let mut mounted = false;
			let mut tip = false;
			let mut nail = false;
			for v in mesh.triangles.iter().flatten() {
				let reach = 0.5 - wall as f32 * v.pos.x;
				assert!((-1.0..1.0).contains(&reach) && v.pos.y.abs() < 0.5 && v.pos.z > 0.);
				mounted |= reach < 0. && v.pos.z < 1.;
				tip |= reach > 0.64 && v.pos.z > 1.1 && v.pos.y < -0.3;
				nail |= reach < -0.3 && v.pos.z > 2.2;
			}
			assert!(mounted && tip && nail, "area {area}, hook at {}, {}", t.x, t.y);
			count += 1;
		}
	}
	assert_eq!(count, 11);
}

#[test]
fn slime_marks_slippery_pools_and_spills_without_marking_other_hazards() {
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 3, area).unwrap();
		let map = &level.terrain;
		let mut pools = 0;
		let mut splashes = 0;
		for i in 0..map.tiles.len() {
			let t = Tile::new(&level, i % map.width, i / map.width);
			let mask = slime_mask(t);
			let slippery = t.bits & TileAttr::SLIPPERY != 0;
			let hurts = t.bits & TileAttr::HURT != 0;
			assert_eq!(mask & 16 != 0, slippery && hurts);
			assert_eq!(mask & (1 << 18) != 0, slippery && !hurts);
			if slippery {
				let style = build(t);
				assert_eq!(style.top, CARPET);
				assert_eq!(style.height, 0.);
				if hurts {
					pools += 1;
				} else {
					splashes += 1;
				}
			}
		}
		assert!(pools > 0 && splashes > 0);
	}
}
