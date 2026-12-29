//! Reproject the Clowning Around galleries before building collision.
//! The art puts a wall face in three rows. Keep its bottom row fixed,
//! move the upper layer south over the other two, and build height in Z.
use crate::MapObject;

pub const PROJECTION: usize = 2;
const CARPET: u16 = 1;
const WALL: u16 = 342;
const CHECKS: u16 = 447;

pub(super) fn stages(tiles: &mut [u16], directions: &mut [u8], objects: &mut [MapObject], width: usize, area: usize) {
	let rows = PROJECTION * width;
	let id = |i: usize| tiles[i] & 2047;
	let mut upper = vec![false; tiles.len()];
	for i in 0..tiles.len().saturating_sub(rows) {
		let above = i.checked_sub(width).map(id).unwrap_or(0);
		upper[i] = match id(i) {
			// Checkerboard, stair landings and solid rails.
			321..=325 | 341..=345 | 358..=360 | 429..=430 | 447 => true,
			// Props, lamp sockets and pennants.
			29 | 77 | 97 | 117 | 137..=138 | 157..=158 | 172 | 190 | 194 | 211 | 233 => true,
			681..=686 | 701..=706 | 721..=726 | 741..=746 | 761..=765 | 781..=785 | 801..=804 => true,
			822..=823 | 842..=843 | 862 | 882 => true,
			// The carnival booths sit on the gallery, including their
			// doorways, connecting roofs, supports and painted shadows.
			165..=169 | 250..=252 | 271 | 372..=373 | 392..=393 | 412..=413 | 427..=428 => true,
			441..=446 | 461..=466 | 481..=486 | 501..=506 | 521..=526 | 541..=546 | 561..=566 | 581 => true,
			688..=691 | 708..=712 | 728..=732 | 748..=752 | 766..=772 | 788..=792 | 794 => true,
			808..=812 | 828..=832 | 848..=851 | 868..=871 => true,
			// The same floor decals also appear on carpet.
			467 | 527 => matches!(above, 323 | 324 | 447 | 564),
			// Reused front and fringe art inside the upper booths.
			_ => matches!((area, i % width, i / width), (0, 23..=25, 17..=18) | (1, 67..=71, 94)),
		};
		// A booth panel over an ordinary stage foot faces the carpet.
		if matches!(id(i), 402..=404) && i >= rows && matches!(id(i - rows), 462..=464) {
			upper[i - rows] = false;
			upper[i - width] = false;
		}
	}
	for object in objects {
		let i = object.pos.y as usize * width + object.pos.x as usize;
		// The entrance shrinks with its back wall. Move its performers
		// and rabbit together, leaving the player on the approach.
		let entrance = matches!((area, i % width, i / width), (0, 5..=40, 7..=11));
		if upper[i] || entrance {
			object.pos.y += PROJECTION as f32;
		}
		// The coupe on the narrow upper gallery needs clearance on
		// both sides. Start it on the southbound lane moved below.
		if area == 1 && object.kind == crate::enemies::CLOWN_CAR && i % width == 83 && i / width == 137 {
			object.pos.x += 1.;
		}
	}

	// Work backwards so each source cell is still intact. Fill behind
	// a shifted rear wall with carpet. At a turn the side wall continues
	// down from the preceding panel instead.
	for i in (0..tiles.len().saturating_sub(rows)).rev() {
		let tile = tiles[i] & 2047;
		let back = i.checked_sub(width).map(|j| tiles[j] & 2047).unwrap_or(0);
		if upper[i] {
			tiles[i + rows] = tiles[i];
			directions[i + rows] = directions[i];
			if i >= width && upper[i - width] {
				continue;
			}
			// The hanging ends of the pennants are over carpet.
			if matches!(tile, 681 | 686) {
				tiles[i + rows] = CARPET;
			}
		} else if matches!(tile, 378..=380) && i + 3 * width < tiles.len() {
			// The bottom step uses the painted shadow just beyond the foot.
			tiles[i + rows] = tile;
			tiles[i + 3 * width] = tile + 40;
		} else if matches!(tile, 462..=464) {
			// A torn stage panel shares its solid blue foot with intact
			// panels. Keep the distinctive top tile on the surviving row.
			tiles[i + rows] = (tiles[i + rows] & !2047) | tile;
		} else if !matches!(tile, 307..=315 | 361..=365 | 367..=371 | 805..=806) {
			continue;
		}
		let fill = match back {
			0 => CHECKS,
			390 | 391 | 410 | 411 => WALL,
			550..=556 | 570..=576 | 593..=595 => back,
			_ => CARPET,
		};
		for j in [i, i + width] {
			tiles[j] = fill;
			directions[j] = 0;
		}
	}

	shape_galleries(tiles, directions, width, area);

	// Reclaim the two rows under the second-storey canopy too.
	for i in (width..tiles.len().saturating_sub(width)).rev() {
		let id = tiles[i] & 2047;
		if matches!(id, 362..=364 | 367..=369 | 462..=464 | 502..=504)
			&& tiles[i + width] & 2047 == id + 20
			&& tiles[i - width] & 2047 == 766
		{
			tiles[i] = 766;
			tiles[i + width] = 766;
		}
	}
}

// Hand-shaped edges in projected coordinates. On inaccessible islands
// the painted rail and the space behind it belong to the wall. Extend
// the checkerboard there to keep the original widths of the crossings.
fn shape_galleries(tiles: &mut [u16], directions: &mut [u8], w: usize, area: usize) {
	if !matches!((area, w, tiles.len() / w), (0, 153, 124) | (1, 224, 169) | (2, 131, 235)) {
		return;
	}
	if area == 0 {
		// Lower the entrance wall with its painted panels and shadow,
		// leaving five clear rows between the wall and the booth.
		tiles.copy_within(6 * w + 4..=6 * w + 41, 8 * w + 4);
		tiles.copy_within(7 * w + 5..=7 * w + 40, 9 * w + 5);
		// Move the top of the car loop with the entrance. The two
		// vertical legs at x=10 and x=14 continue down to the player.
		for y in (8..=10).rev() {
			let lane = y * w + 10..=y * w + 27;
			directions.copy_within(lane.clone(), (y + PROJECTION) * w + 10);
			directions[lane].fill(0);
		}

		// Return the two runs of lamps to the north of the stepped
		// island, continuing the vertical sockets around each bend.
		for (y, left, right) in [(11, 111, 133), (16, 133, 142)] {
			for j in y..y + 2 {
				tiles.copy_within((j + 2) * w + left..=(j + 2) * w + right, j * w + left);
			}
		}
	} else if area == 1 {
		// Use the middle two columns of the four-wide gallery.
		for y in 133..=148 {
			let lane = &mut directions[y * w + 83..=y * w + 86];
			lane.copy_from_slice(&[0, if y == 148 { 3 } else { 5 }, if y == 133 { 7 } else { 1 }, 0]);
		}
	}

	let mut row = |y: usize, left: usize, right: usize, id: u16| {
		let span = y * w + left..=y * w + right;
		tiles[span.clone()].fill(id);
		directions[span].fill(0);
	};
	// Freestanding dividers have carpet or a belt on both sides.
	// Restore the two solid rows of planks behind their front panels.
	// Stop at the jambs, block chains and the foot of the stairs.
	let dividers: &[(usize, usize, usize)] = match area {
		0 => &[
			(31, 63, 67),
			(31, 71, 74),
			(34, 5, 12),
			(34, 18, 22), // sofa gate
			(41, 43, 48),
			(41, 52, 54),
			(57, 5, 11),
			(57, 15, 18),
			(73, 83, 84),
			(73, 91, 92),
		],
		1 => &[
			(18, 86, 87),
			(18, 91, 91),
			(18, 96, 98),
			(18, 102, 104),
			(18, 109, 109),
			(18, 113, 114),
			(26, 110, 116), // solid ledge beside the east gallery
			(53, 133, 137),
			(68, 90, 95),
			(69, 131, 132), // short return beside the bunny
			(70, 122, 124),
			(70, 128, 130),
			(84, 124, 126),
			(118, 78, 87),
			(157, 84, 113), // return belts
		],
		_ => &[(118, 78, 83), (134, 96, 97), (134, 104, 104), (145, 65, 78), (157, 56, 56), (185, 80, 84), (192, 80, 87)],
	};
	for &(front, left, right) in dividers {
		for y in front - PROJECTION..front {
			row(y, left, right, WALL);
		}
	}

	// The five-wide corridors pinch to three tiles for four rows.
	// Extend each side back from its surviving front panel. Keep the
	// existing rails solid even where a playable gallery abuts them.
	let recesses: &[(usize, usize)] = match area {
		0 => &[(66, 59)],
		1 => &[(197, 145)],
		_ => &[(67, 54), (90, 110), (80, 129)],
	};
	for &(center, north) in recesses {
		for x in [center - 2, center + 2] {
			for y in north..north + PROJECTION {
				row(y, x, x, WALL);
			}
		}
	}

	// One more low block, then one more row of solid gallery.
	let ends: &[(usize, usize, usize, usize)] = match area {
		0 => &[(36, 50, 33, 42)],
		1 => &[(95, 118, 92, 101)],
		_ => &[(86, 106, 84, 87), (94, 106, 93, 102)],
	};
	for &(x, y, left, right) in ends {
		row(y, x, x, 414);
		row(y + 1, x, x, 397);
		row(y + 2, left, right, WALL);
	}

	// Each bank starts with a solid rail at the north edge. The sides
	// run back to the existing wall or stop at the striped front panel.
	// Keep the stair approaches and their playable landings as projected.
	let banks: &[(usize, usize, usize, usize)] = match area {
		0 => &[
			(106, 147, 25, 28), // below the lamp loop
			(47, 51, 94, 97),
			(60, 69, 94, 97),
			(51, 60, 101, 104),
			(74, 90, 104, 107),
			(42, 74, 114, 117), // southern loop
		],
		1 => &[
			(52, 58, 29, 32),
			(160, 167, 33, 36),
			(52, 65, 49, 50),
			(57, 64, 55, 58), // candle alcove
			(84, 91, 47, 49),
			(87, 97, 54, 56),
			(56, 66, 65, 68),
			(70, 76, 65, 68),
			(80, 87, 65, 67),
			(27, 43, 101, 104),
			(46, 57, 101, 104),
			(21, 43, 110, 113), // west switchback
		],
		_ => &[(99, 115, 177, 180)], // below the rabbit
	};
	for &(left, right, north, south) in banks {
		row(north, left, right, WALL);
		for y in north + 1..=south {
			row(y, left, left, WALL);
			row(y, left + 1, right - 1, CHECKS);
			row(y, right, right, WALL);
		}
	}

	match area {
		0 => {
			for y in 6..=7 {
				row(y, 4, 41, CHECKS);
			}
			row(10, 111, 133, WALL);
			row(13, 113, 131, CHECKS);
			row(15, 134, 142, WALL);
			row(18, 133, 140, CHECKS);
			// Join the stepped shoulders of the sofa gate to its jambs.
			row(30, 12, 14, WALL);
			row(31, 11, 12, WALL);
			row(31, 13, 13, CHECKS);
			row(31, 14, 14, WALL);
			row(31, 18, 19, WALL);
			row(32, 13, 14, WALL);
			row(33, 13, 13, WALL);
			// The narrow lintel beside the clown matches its twin on
			// the left. Carry the blocks one farther at that end.
			row(38, 55, 55, 414);
			row(39, 55, 55, 414);
			row(40, 55, 55, 397);
			row(40, 56, 59, WALL);
			row(41, 57, 60, CHECKS);
			row(53, 32, 43, CHECKS);
		}
		1 => {
			// Keep the playable gallery and its posts in place. Fill
			// the rows vacated by projection up to the original belt.
			for (north, west, east) in [
				// Rear walls behind the pennants.
				(37, 139, 147),
				(67, 99, 112),
				(73, 92, 98),
				(80, 84, 91),
				(87, 65, 69),
				(107, 103, 111),
				(109, 95, 98),
				(109, 112, 114),
				(143, 79, 80),
				// Short steps along the eastern conveyor.
				(62, 163, 163),
				(65, 162, 162),
				(68, 161, 161),
				(72, 160, 160),
				(89, 159, 159),
				(109, 158, 158),
				// Lamp sockets, spotted ball and return by the hat.
				(90, 99, 100),
				(96, 119, 119),
				(97, 60, 60),
				(97, 64, 64),
				(99, 118, 118),
				(141, 89, 89),
			] {
				for y in north..north + PROJECTION {
					row(y, west, east, WALL);
				}
			}
			// Close the four isolated ends between the two runs of
			// pennants and the new rail with a matching corner post.
			for (x, y) in [(100, 69), (93, 75), (79, 145)] {
				row(y, x, x, 726);
			}
			row(109, 110, 110, 721);

			// Inside corners where the crossbars meet a taller bank.
			row(49, 53, 53, CHECKS);
			// Keep the candle visible over the lip and stop the belt
			// at the edge of its carpet.
			row(48, 55, 61, CARPET);
			for y in 48..=49 {
				row(y, 91, 91, CHECKS);
			}
			for y in 102..=104 {
				row(y, 57, 57, CHECKS);
			}
		}
		_ => {
			row(109, 85, 86, CHECKS);
			row(109, 94, 101, CHECKS);
			// Turn the pennants onto the rear wall beside the sofa.
			row(145, 80, 80, 726);
			// Join the orange key pocket to the rail above the starting room.
			row(208, 84, 84, 414);
			row(209, 84, 84, 397);
		}
	}
	extend_back_walls(tiles, directions, w, area);
}

// Rear edges of scenery with no way onto the top. Each run gives the
// original north row and inclusive west/east ends. End the runs at
// gates, stair approaches and playable galleries, even on a shared wall.
fn back_walls(area: usize) -> &'static [(usize, usize, usize)] {
	match area {
		0 => &[
			// Paired booths and the approach to the lamp loop.
			(10, 84, 88),
			(11, 89, 94),
			(13, 75, 79),
			(21, 99, 106),
			(23, 80, 98),
			// Sofa room and the three bays east of the slime.
			(32, 23, 34),
			(35, 35, 35),
			(44, 5, 21),
			(33, 88, 90),
			(37, 68, 69),
			(39, 79, 80),
			(40, 36, 38),
			(41, 70, 73),
			(45, 74, 78),
			(45, 81, 88),
			(45, 91, 98),
			// Block maze, clown arch and the teleporter room.
			(48, 30, 32),
			(53, 19, 29),
			(55, 56, 63),
			(57, 45, 55),
			(71, 79, 82),
			(71, 93, 102),
			(78, 84, 85),
			(78, 90, 91),
			(93, 5, 33),
		],
		1 => &[
			// Three gates, the starting court and its two flanking belts.
			(22, 97, 98),
			(22, 102, 103),
			(24, 84, 90),
			(31, 91, 95),
			(32, 115, 138),
			(38, 62, 66),
			(39, 91, 97),
			(39, 101, 109),
			// Eastern islands and the two small rooms inside the loop.
			(41, 172, 175),
			(46, 152, 155),
			(54, 145, 151),
			(58, 125, 140),
			(58, 164, 171),
			(63, 44, 45),
			(73, 77, 83),
			(74, 140, 144),
			(76, 122, 123),
			(76, 133, 134),
			// Lamp strips, the slime islands and the return belt.
			(87, 57, 59),
			(92, 120, 152),
			(113, 74, 77),
			(120, 202, 212),
			(123, 81, 88),
			(128, 54, 60),
			(128, 63, 70),
			(129, 189, 196),
			(131, 96, 110),
			(141, 114, 117),
			(143, 46, 78),
		],
		_ => &[
			// Stepped wall at the start and the back of the slime pool.
			(30, 52, 58),
			(33, 59, 64),
			(36, 65, 69),
			(49, 55, 64),
			(49, 70, 73),
			(56, 49, 52),
			(56, 58, 58),
			(78, 53, 75),
			(78, 78, 86),
			(90, 99, 99),
			// Either side of the block chains and the magic hats.
			(107, 66, 73),
			(107, 107, 114),
			(107, 120, 120),
			(111, 36, 43),
			(113, 74, 77),
			(119, 101, 106),
			(123, 83, 88),
			(128, 58, 60),
			(128, 63, 66),
			(131, 19, 35),
			// Follow the steps around the arch and stop at the two stairways.
			(141, 89, 93),
			(141, 114, 119),
			(143, 79, 82),
			(145, 94, 97),
			(145, 110, 113),
			(148, 98, 109),
			(152, 73, 77),
			(155, 57, 69),
			(163, 43, 55),
			// Outside of the tent, the key pocket and the south passage.
			(186, 92, 98),
			(190, 88, 88),
			(206, 55, 59),
			(206, 87, 91),
			(208, 68, 80),
			(210, 81, 86),
			(224, 67, 99),
			(228, 60, 66),
		],
	}
}

fn extend_back_walls(tiles: &mut [u16], directions: &mut [u8], w: usize, area: usize) {
	let runs = back_walls(area);

	// Restore both rows before joining turns where two runs meet.
	for &(y, west, east) in runs {
		for row in y..y + PROJECTION {
			let span = row * w + west..=row * w + east;
			tiles[span.clone()].fill(WALL);
			directions[span].fill(0);
		}
	}
	// The old rail is now inside the checkerboard. Only plain rails
	// can disappear into the top. Keep panels, lamp sockets and flags.
	let raised = |id: u16| match id & 2047 {
		321..=325 | 341..=345 | 429..=430 | 447 => true,
		347..=355 | 401..=405 | 407..=411 => true,
		172 | 190 | 194 | 211 | 233 => true,
		721..=726 | 741..=746 | 761..=765 | 781..=785 | 801..=804 => true,
		_ => false,
	};
	for &(y, west, east) in runs {
		for row in y + 1..=y + PROJECTION {
			for i in row * w + west - 1..=row * w + east + 1 {
				if matches!(tiles[i] & 2047, 321 | 325 | 341..=343 | 345 | 429..=430)
					&& [i - 1, i + 1, i - w, i + w].into_iter().all(|j| raised(tiles[j]))
				{
					tiles[i] = CHECKS;
				}
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use crate::{Cover, Level, PLAYER_RADIUS, STOREY};
	use cvmath::Vec2f;

	const MAPS: &[u8] = include_bytes!("../../../assets/mike/maps.bin");

	#[test]
	fn sofa_room_ends_at_the_original_rail() {
		let level = Level::decode(MAPS, 3, 0).unwrap();
		let map = &level.terrain;
		for x in 5..=21 {
			let start = Vec2f(x as f32 + 0.5, 42.5);
			let end = level.slide(start, Vec2f::Y * 6., PLAYER_RADIUS);
			assert_eq!(end.y, 44. - PLAYER_RADIUS);
			assert!(!map.floor.patch(x, 44).walkable);
			for y in 45..48 {
				assert_eq!(map.floor.patch(x, y).center(), STOREY);
			}
			assert!(!map.floor.patch(x, 48).walkable);
		}
	}

	#[test]
	fn extended_walls_are_separate_from_playable_galleries() {
		for area in 0..3 {
			let level = Level::decode(MAPS, 3, area).unwrap();
			let map = &level.terrain;
			let w = map.width;
			let mut queue = Vec::new();
			let mut seen = vec![false; map.tiles.len()];
			// Start at every ramp and upper occupant, including portal
			// destinations. Follow floor links without entering carpet.
			for i in 0..map.tiles.len() {
				if map.floor.patch(i % w, i / w).is_ramp() {
					queue.push(i);
				}
			}
			for o in &level.objects {
				if level.height(o.pos) == STOREY {
					queue.push(o.pos.y as usize * w + o.pos.x as usize);
				}
			}
			while let Some(i) = queue.pop() {
				let patch = map.floor.patch(i % w, i / w);
				if seen[i] || patch.center() == 0. {
					continue;
				}
				seen[i] = true;
				for (face, j) in [(1, i.wrapping_sub(w)), (2, i + w), (4, i.wrapping_sub(1)), (8, i + 1)] {
					if patch.connected(face, false) {
						queue.push(j);
					}
				}
			}
			for &(row, west, east) in super::back_walls(area) {
				for x in west..=east {
					assert!(!map.floor.patch(x, row).walkable);
					for y in row..=row + super::PROJECTION {
						assert!(!seen[y * w + x], "4-{} playable at {x},{y}", area + 1);
					}
				}
			}
		}
	}

	#[test]
	fn block_chains_finish_against_a_solid_rail() {
		let mut ends = 0;
		for area in 0..3 {
			let level = Level::decode(MAPS, 3, area).unwrap();
			let map = &level.terrain;
			for (i, &id) in map.tiles.iter().enumerate() {
				if id & 2047 != 397 {
					continue;
				}
				let (x, y) = (i % map.width, i / map.width);
				assert!(matches!(map.tiles[i - map.width] & 2047, 414 | 416));
				assert!(matches!(map.tiles[i + map.width] & 2047, super::WALL | 404));
				for row in y - 1..=y + 1 {
					assert!(!map.floor.patch(x, row).walkable);
					assert_eq!(map.bits(Vec2f(x as f32 + 0.5, row as f32 + 0.5)) & 15, 15);
				}
				ends += 1;
			}
		}
		assert_eq!(ends, 6);
	}

	#[test]
	fn orange_key_pocket_cannot_be_entered_under_the_blocks() {
		let level = Level::decode(MAPS, 3, 2).unwrap();
		let east = Vec2f(86.5, 210. - PLAYER_RADIUS);
		let west = Vec2f(82.5, east.y);
		assert_eq!(level.slide(east, west - east, PLAYER_RADIUS).x, 85. + PLAYER_RADIUS);
		assert_eq!(level.slide(west, east - west, PLAYER_RADIUS).x, 84. - PLAYER_RADIUS);
	}

	#[test]
	fn entrance_and_conveyor_clearances() {
		for (area, left, right, start, rows) in [
			(0, 17, 31, 9, 5), // entrance carpet
			(0, 111, 133, 7, 3),
			(0, 137, 142, 12, 3),
			(0, 111, 142, 22, 3),
			(1, 28, 43, 98, 3),
			(1, 28, 43, 107, 3),
			(1, 57, 64, 52, 3),
		] {
			let level = Level::decode(MAPS, 3, area).unwrap();
			let map = &level.terrain;
			for x in left..=right {
				for y in start - 1..=start + rows {
					let p = Vec2f(x as f32 + 0.5, y as f32 + 0.5);
					let clear = (start..start + rows).contains(&y);
					assert_eq!(map.floor.at(p).walkable, clear, "{area} {x} {y}");
					assert_eq!(map.attr(p).wind() != Vec2f::ZERO, clear && rows == 3, "{area} {x} {y}");
				}
				let p = Vec2f(x as f32 + 0.5, start as f32 + 0.5);
				assert_eq!(level.slide(p, Vec2f::Y * 7., PLAYER_RADIUS).y, (start + rows) as f32 - PLAYER_RADIUS);
			}
		}
	}

	#[test]
	fn gallery_walls_stop_at_the_last_conveyor_tile() {
		let level = Level::decode(MAPS, 3, 1).unwrap();
		let map = &level.terrain;
		// Both sides of the stairs, the spotted ball, the lamps and the eastern steps.
		for (x, y) in [(96, 109), (98, 109), (114, 109), (119, 96), (118, 99), (60, 97), (162, 65), (89, 141)] {
			let belt = Vec2f(x as f32 + 0.5, y as f32 - 0.5);
			assert!(map.floor.at(belt).walkable && map.attr(belt).wind() != Vec2f::ZERO);
			assert_eq!(level.slide(belt, Vec2f::Y * 3., PLAYER_RADIUS).y, y as f32 - PLAYER_RADIUS);
			for p in [belt + Vec2f::Y, belt + Vec2f::Y * 2.] {
				assert!(!map.floor.at(p).walkable);
				assert_eq!(map.attr(p).wind(), Vec2f::ZERO);
			}
		}
		for x in 97..=113 {
			let landing = map.floor.patch(x, 113);
			assert!(landing.walkable && landing.center() == STOREY, "{x}");
		}
	}

	#[test]
	fn upper_floor_and_occupants_move_together() {
		let level = Level::decode(MAPS, 3, 0).unwrap();
		// The post by the stairs, bunny in the booth and key under
		// the skylight are upstairs. The carpet spawn stays put.
		let map = &level.terrain;
		assert_eq!(map.tiles[29 * map.width + 52] & 2047, 781);
		for (kind, pos) in [(3, Vec2f(24.4375, 23.53125)), (19, Vec2f(48.96875, 8.125))] {
			assert!(level.objects.iter().any(|o| o.kind == kind && o.pos == pos));
			assert_eq!(level.height(pos), STOREY);
		}
		assert_eq!(level.spawn, Vec2f(12.90625, 15.03125));
		for area in 0..3 {
			let level = Level::decode(MAPS, 3, area).unwrap();
			let map = &level.terrain;
			for (i, tile) in map.tiles.iter().enumerate() {
				let patch = map.floor.patch(i % map.width, i / map.width);
				match tile & 2047 {
					322 | 324 | 447 | 766 => assert_eq!(patch.center(), STOREY),
					1 if !patch.is_ramp() => assert_eq!(patch.center(), 0.),
					_ => {}
				}
			}
			for o in &level.objects {
				assert!(map.floor.at(o.pos).walkable, "4-{} object {} at {:?}", area + 1, o.kind, o.pos);
			}
		}
	}

	#[test]
	fn playable_galleries_keep_a_single_solid_row() {
		// The hat in 4-3 and the raised floor in 4-1.
		for (area, x, y) in [(2, 66, 199), (0, 11, 8)] {
			let level = Level::decode(MAPS, 3, area).unwrap();
			let back = Vec2f(x as f32 + 0.5, y as f32 - 2.5);
			let front = back + Vec2f::Y * 4.;
			for dy in [1., 2.] {
				let p = back + Vec2f::Y * dy;
				assert_eq!(level.height(p), STOREY);
				assert_eq!(level.terrain.bits(p) & 15, 0);
				assert!(level.terrain.floor.at(p).walkable);
			}
			assert_eq!(level.slide(back, front - back, PLAYER_RADIUS).y, y as f32 - PLAYER_RADIUS);
			assert_eq!(level.slide(front, back - front, PLAYER_RADIUS).y, y as f32 + 1. + PLAYER_RADIUS);
		}
	}

	#[test]
	fn sofa_gate_joins_the_raised_platform_at_the_original_corner() {
		let level = Level::decode(MAPS, 3, 0).unwrap();
		let map = &level.terrain;
		for y in 31..=34 {
			for x in 11..35 {
				let upper = matches!((x, y), (13, 31) | (22..=33, 33) | (23..=33, 34));
				let carpet = (15..18).contains(&x) || y == 31 && x >= 20;
				let blocked = !upper && !carpet;
				let p = Vec2f(x as f32 + 0.5, y as f32 + 0.5);
				assert_eq!(map.bits(p) & 15 == 15, blocked, "{x}, {y}");
				assert_eq!(map.floor.at(p).walkable, !blocked);
				if !blocked {
					assert_eq!(map.height(p), if upper { STOREY } else { 0. });
				}
			}
		}
		// The platform continues behind the east face, one storey up.
		assert_eq!(map.height(Vec2f(23.5, 35.5)), STOREY);
	}

	#[test]
	fn corridor_walls_narrow_the_carpet_for_four_rows() {
		for (area, x, north) in [(0, 66, 59), (1, 197, 145), (2, 67, 54), (2, 90, 110), (2, 80, 129)] {
			let level = Level::decode(MAPS, 3, area).unwrap();
			let map = &level.terrain;
			for y in north - 1..=north + 4 {
				let narrow = (north..north + 4).contains(&y);
				for col in x - 2..=x + 2 {
					let p = map.floor.patch(col, y);
					let blocked = narrow && (col == x - 2 || col == x + 2);
					assert_eq!(p.walkable, !blocked, "4-{} at {col},{y}", area + 1);
					if !blocked {
						assert_eq!(p.center(), 0.);
					}
				}
			}
			for col in [x - 2, x + 2] {
				let start = Vec2f(col as f32 + 0.5, north as f32 - 0.5);
				assert_eq!(level.slide(start, Vec2f::Y * 3., PLAYER_RADIUS).y, north as f32 - PLAYER_RADIUS);
			}
		}
	}

	#[test]
	fn dividers_keep_the_original_three_solid_rows() {
		// The clown door by the slime, the return conveyor and the sofa.
		for (area, x, y) in [(0, 46, 39), (1, 103, 155), (2, 72, 143)] {
			let level = Level::decode(MAPS, 3, area).unwrap();
			let back = Vec2f(x as f32 + 0.5, y as f32 - 0.5);
			let front = back + Vec2f::Y * 4.;
			for dy in [1., 2., 3.] {
				let p = back + Vec2f::Y * dy;
				assert_eq!(level.terrain.bits(p) & 15, 15);
				assert!(!level.terrain.floor.at(p).walkable);
			}
			assert_eq!(level.slide(back, front - back, PLAYER_RADIUS).y, y as f32 - PLAYER_RADIUS);
			assert_eq!(level.slide(front, back - front, PLAYER_RADIUS).y, y as f32 + 3. + PLAYER_RADIUS);
		}
	}

	#[test]
	fn carpet_reaches_the_gate_behind_the_divider() {
		let level = Level::decode(MAPS, 3, 0).unwrap();
		let start = Vec2f(42.5, 38.5);
		let corner = Vec2f(49.5, 38.5);
		assert_eq!(level.slide(start, corner - start, PLAYER_RADIUS), corner);
		assert_eq!(level.slide(corner, Vec2f::Y * 4., PLAYER_RADIUS), Vec2f(49.5, 42.5));
	}

	#[test]
	fn covered_bays_keep_their_roof_and_room_dividers() {
		let level = Level::decode(MAPS, 3, 1).unwrap();
		let floor = &level.terrain.floor;
		for y in 40..43 {
			let p = floor.patch(126, y);
			assert_eq!(p.cover, Cover::Tunnel);
			assert!(p.walkable && p.center() == STOREY);
		}
		assert!(!floor.patch(126, 43).walkable);
		// Divider beside the stairs and the end of the fast conveyor.
		for (x, y) in [(105, 116), (105, 117), (85, 50), (86, 50)] {
			assert!(!floor.patch(x, y).walkable, "{x} {y}");
		}
	}

	#[test]
	fn flights_extend_past_the_wall_and_join_both_floors() {
		let mut flights = 0;
		for area in 0..3 {
			let level = Level::decode(MAPS, 3, area).unwrap();
			let map = &level.terrain;
			for (i, &id) in map.tiles.iter().enumerate() {
				if id & 2047 != 379 {
					continue;
				}
				flights += 1;
				let top = Vec2f((i % map.width) as f32 + 0.5, (i / map.width) as f32 - 0.5);
				let foot = top + Vec2f::Y * 3.;
				assert_eq!(level.height(top), STOREY);
				assert_eq!(level.height(foot), 0.);
				assert_eq!(level.slide(top, foot - top, PLAYER_RADIUS), foot);
				assert_eq!(level.slide(foot, top - foot, PLAYER_RADIUS), top);
				for row in 0..2 {
					let p = top + Vec2f::Y * (row + 1) as f32;
					assert!((level.height(p) - STOREY * (1.5 - row as f32) / 2.).abs() < 0.001);
				}
			}
		}
		assert_eq!(flights, 11);
	}
}
