use super::*;

#[test]
fn clown_doors_center_between_the_walls_and_block_both_edges() {
	for (area, count) in [4, 5, 5].into_iter().enumerate() {
		let game = test_game(3, area);
		let floor = &game.level.terrain.floor;
		let mut doors = 0;
		for item in game.level.objects.iter().filter(|o| o.kind == 20) {
			let center = item.door_center().unwrap();
			let row = center.y.round() as usize - 1;
			let x = center.x as usize;
			assert_eq!(center.x, x as f32 + 0.5);
			assert!((x - 1..=x + 1).all(|col| floor.patch(col, row).walkable));
			for side in [-1., 1.] {
				let wall = center.x + side * 1.5;
				assert!(!floor.patch((wall + side * 0.5) as usize, row).walkable);
				let edge = Vec2f(wall - side * PLAYER_RADIUS, row as f32 + 0.5);
				assert!(game.triggers.blocked(edge, PLAYER_RADIUS), "area {area}, {edge:?}");
			}
			doors += 1;
		}
		assert_eq!(doors, count);
	}
}

#[test]
fn ordinary_doors_clear_on_contact_and_play_their_sound_once() {
	for (world, kind, cue) in [(0, 31, Cue::Crumble), (3, 20, Cue::ClownDoor), (4, 52, Cue::TruckDoor)] {
		for area in 0..AREAS_PER_WORLD {
			let mut game = test_game(world, area);
			let objects = game.level.objects.clone();
			assert!(objects.iter().any(|o| o.kind == kind));
			for door in objects.iter().filter(|o| o.kind == kind) {
				let pos = door.door_center().unwrap();
				let key = game.triggers.items.iter().find(|o| o.kind == 19 && o.params[0] == door.params[0]).unwrap();
				game.player.pos = key.pos;
				game.update_triggers(key.pos);
				assert_eq!(game.take_cues(), 1 << (Cue::Key as u32));
				assert!(game.triggers.blocked(pos, PLAYER_RADIUS));
				game.player.pos = pos;
				game.update_triggers(pos);
				assert!(!game.triggers.blocked(pos, PLAYER_RADIUS));
				assert_eq!(game.take_cues(), 1 << (cue as u32));
				game.update_triggers(pos);
				assert_eq!(game.take_cues(), 0);
			}
		}
	}
}

#[test]
fn locks_consume_only_matching_keys() {
	let mut g = test_game(0, 0);
	let origin = g.level.spawn;
	let object = |kind, color, pos| MapObject { kind, params: [color, 0, 0, 0], pos };
	let door = object(20, 1, origin + Vec2f::X * 4.);
	let contact = door.door_center().unwrap();
	g.triggers.items = vec![door, object(19, 3, origin)];
	g.update_triggers(origin);
	g.player.pos = contact;
	g.update_triggers(origin);
	assert!(g.triggers.blocked(contact, PLAYER_RADIUS));
	assert!(!g.triggers.can_unlock(contact, PLAYER_RADIUS));
	assert_eq!(g.player.pos, origin);
	assert_eq!(g.triggers.keys, 1 << 3);

	for _ in 0..2 {
		g.triggers.items.push(object(19, 1, origin));
		g.update_triggers(origin);
	}
	for i in 0..2 {
		assert!(g.triggers.can_unlock(contact, PLAYER_RADIUS));
		g.player.pos = contact;
		g.update_triggers(origin);
		assert!(!g.triggers.blocked(contact, PLAYER_RADIUS));
		assert_eq!(g.player.pos, contact);
		if i == 0 {
			assert_ne!(g.triggers.keys & (1 << 1), 0);
			g.triggers.items.push(door);
		}
	}
	assert_eq!(g.triggers.keys, 1 << 3);
}

#[test]
fn all_teleports_work_from_reachable_side() {
	for world in 0..WORLD_COUNT {
		for area in 0..AREAS_PER_WORLD {
			let mut g = test_game(world, area);
			for source in g.level.objects.clone().into_iter().filter(|o| o.kind == 17 && o.params[0] == 0) {
				let exit = g.level.objects.iter().find(|o| o.kind == 17 && o.params[..2] == [1, source.params[1]]).unwrap().pos;
				let mut p = source.pos;
				if g.level.terrain.bits(p) & 15 == 15 {
					p.y = p.y.ceil() + PLAYER_RADIUS;
				}
				g.player.pos = p;
				g.player.velocity = Vec2f::X;
				g.player.shield = 0.;
				g.update_triggers(p);
				assert!(g.triggers.teleported, "{source:?}");
				assert_eq!(g.player.pos, exit);
				assert_eq!(g.player.velocity, Vec2f::ZERO);
				assert!(g.player.shield > 0.);
				g.update_triggers(exit);
				assert!(!g.triggers.teleported);
			}
		}
	}
}

#[test]
fn cars_keep_moving_through_turns_and_crossings() {
	let mut cars = 0;
	for area in 0..AREAS_PER_WORLD {
		let mut g = test_game(4, area);
		for (car, item) in g.triggers.cars.iter_mut().zip(&mut g.triggers.items) {
			cars += 1;
			for _ in 0..3600 {
				let old = item.pos;
				car.advance(&g.level.terrain, item);
				assert_ne!(item.pos, old, "car stopped at {old:?} in area {area}");
				assert!((car.forward.len_sqr() - 1.).abs() < 0.001);
				assert!(car.steering.abs() <= 0.45);
				assert!(car.distance > 0.);
			}
		}
	}
	assert_eq!(cars, 47);
}

#[test]
fn cars_in_neighboring_lanes_each_trigger_a_sound() {
	let mut g = test_game(4, 0);
	// Two cars abreast approach along the straight north of the controller.
	g.player.pos = Vec2f(74., 39.);
	let mut passes = 0;
	for _ in 0..90 {
		g.update_triggers(g.player.pos);
		if g.take_cues() & (1 << PASS_BY_CUE) != 0 {
			let gains = g.proximity_gains();
			assert_eq!(gains.len(), 2);
			assert!(gains.iter().all(|gain| (0.8..=1.).contains(gain)));
			assert_ne!(gains[0], gains[1]);
			passes += gains.len();
			// Start roughly one fifth of a second before the closest point.
			assert!(g.triggers.race_cars().any(|(pos, car)| {
				let offset = g.player.pos - pos;
				(2.2..=2.4).contains(&offset.dot(car.forward)) && offset.len() < 3.
			}));
		}
	}
	assert_eq!(passes, 2);
}

#[test]
fn a_following_car_can_sound_on_the_very_next_frame() {
	let mut g = test_game(4, 0);
	g.cues.nearby(Cue::PassBy, 0.6);
	g.cues.nearby(Cue::PassBy, 0.8);
	assert_eq!(g.take_cues(), 1 << PASS_BY_CUE);
	assert_eq!(g.proximity_gains(), &[0.6, 0.8]);
	g.cues.nearby(Cue::PassBy, 0.4);
	assert_eq!(g.take_cues(), 1 << PASS_BY_CUE);
	assert_eq!(g.proximity_gains(), &[0.4]);
	assert_eq!(g.take_cues(), 0);
}

#[test]
fn riding_a_platform_prevents_floor_damage() {
	let mut g = test_game(1, 2);
	g.active = true;
	g.enemies.clear();
	let pad = g.triggers.items.iter().position(|o| o.kind == 21).unwrap();
	let start = g.triggers.items[pad].pos;
	g.player.pos = start;
	for a in &mut g.level.terrain.attributes {
		a.bits |= TileAttr::HURT;
	}
	for _ in 0..120 {
		g.tick(Controls::default());
		assert_eq!(g.player.pos, g.triggers.items[pad].pos);
	}
	assert!(g.player.pos.distance(start) > 2.);
	assert_eq!(g.player.hp, g.difficulty.max_hp());
	g.player.pos = g.level.spawn;
	g.tick(Controls::default());
	assert_eq!(g.player.hp, g.difficulty.max_hp() - HP_UNIT);
}

#[test]
fn ship_expires_and_can_idle() {
	let mut g = test_game(4, 0);
	let ship = g.triggers.items.iter().find(|o| o.kind == 49).unwrap().pos;
	g.player.pos = ship;
	g.update_triggers(ship);
	assert_eq!(g.triggers.ship, 15.);
	g.control(Controls::default());
	assert_eq!(g.player.velocity, Vec2f::ZERO);
	g.take_cues();
	g.player.aim = -g.player.aim;
	for _ in 0..TICKS_PER_SECOND - 1 {
		g.update_triggers(ship);
		assert!(g.triggers.departure.is_none());
		assert!(g.player.protected());
	}
	assert!(g.triggers.ship_heading.distance(g.player.aim) < 0.001);
	assert!(g.triggers.ship > 0.);
	g.triggers.ship = DT;
	g.update_triggers(ship);
	assert_eq!(g.triggers.ship, 0.);
	assert_eq!(g.take_cues(), 1 << Cue::ExitShip as u32);
	let exit = g.triggers.departure.as_ref().unwrap();
	assert_eq!((exit.pos, exit.heading, exit.age), (ship, g.triggers.ship_heading, 0.));
	g.shoot();
	assert!(!g.shots.is_empty());
	g.player.pos += Vec2f::X;
	g.update_triggers(ship);
	assert_eq!(g.triggers.departure.as_ref().unwrap().pos, ship);
	for _ in 0..(ShipDeparture::DURATION / DT).ceil() as usize {
		g.update_triggers(g.player.pos);
	}
	assert!(g.triggers.departure.is_none());
	assert_eq!(g.take_cues() & (1 << Cue::ExitShip as u32), 0);
}

#[test]
fn floors_apply_directional_forces_and_change_momentum() {
	let mut g = test_game(0, 0);
	let t = &mut g.level.terrain;
	let p = g.player.pos;
	let id = usize::from(t.tiles[p.y as usize * t.width + p.x as usize] & 0x7ff);
	let movement = |bits| TileAttr { bits, ..TileAttr::default() };
	let target = Vec2f(5., 5.);
	t.attributes[id] = movement(STAIRS);
	let stairs = g.triggers.motion(t.bits(p), p, target, target);
	assert_eq!(stairs.x, target.x);
	assert!(stairs.y < target.y);
	t.attributes[id] = movement(WATER);
	let water = g.triggers.motion(t.bits(p), p, target, target);
	assert_eq!(water.x, stairs.y);
	assert_eq!(water.x, water.y);
	t.attributes[id] = movement(TileAttr::SLIPPERY);
	let glide = g.triggers.motion(t.bits(p), p, Vec2f::ZERO, target);
	t.attributes[id] = movement(0);
	let stop = g.triggers.motion(t.bits(p), p, Vec2f::ZERO, target);
	assert!(glide.len_sqr() > stop.len_sqr());

	t.attributes[id] = TileAttr { parm: 7, data: [30, 0], ..movement(WIND) };
	let (push, platform) = g.triggers.carry(&g.level, p);
	assert!(!platform);
	assert_eq!(push, Vec2f(-15., -15.) * DT);
	g.level.terrain.attributes[id] = movement(DEATH);
	g.active = true;
	g.tick(Controls::default());
	assert_eq!(g.player.hp, 0);
}

#[test]
fn castle_bomb_holds_the_gate_until_the_blast_finishes() {
	for area in 0..2 {
		let mut g = test_game(2, area);
		for door in g.level.objects.clone().into_iter().filter(|o| o.kind == 44) {
			let pos = door.door_center().unwrap();
			let color = door.params[0] as usize;
			let key = *g.triggers.items.iter().find(|o| o.kind == 19 && o.params[0] == door.params[0]).unwrap();
			let outside = pos + Vec2f::Y;
			g.player.pos = pos;
			g.update_triggers(outside);
			assert_eq!(g.player.pos, outside);
			assert!(g.triggers.bombs.is_empty());
			// A second key of the same color must survive repeated contact.
			g.triggers.items.push(key);
			g.player.pos = key.pos;
			g.update_triggers(key.pos);
			assert_eq!(g.triggers.inventory[color], 2);
			g.take_cues();
			for tick in 0..=2 * TICKS_PER_SECOND {
				// Step away before ignition. The fuse must keep burning.
				g.player.pos = if tick < 40 { pos } else { outside };
				g.update_triggers(outside);
				assert_eq!(g.player.pos, outside);
				assert_eq!(g.triggers.inventory[color], 1);
				assert_eq!(g.triggers.blocked(pos, PLAYER_RADIUS), tick < 120);
				assert_eq!(g.triggers.blocked(pos, 0.06), tick < 120);
				assert_eq!(g.take_cues(), if tick == 90 { 1 << Cue::DoorBlast as u32 } else { 0 });
				assert_eq!(g.triggers.bombs.len(), usize::from(tick < 240));
			}
		}
	}
}
