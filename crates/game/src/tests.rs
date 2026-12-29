use super::*;

#[test]
fn campaign_ends_each_area_with_the_last_rescue() {
	let mut total = 0;
	for world in 0..WORLD_COUNT {
		for area in 0..AREAS_PER_WORLD {
			let mut g = test_game(world, area);
			total += g.total;
			assert!(g.total > 0);
			while let Some(item) = g.pickups.iter().find(|p| p.kind == PickupKind::Bunny) {
				g.player.pos = item.pos;
				g.collect();
			}
			g.player.pos = g.level.spawn;
			g.tick(Controls { fire: true, ..Default::default() });
			assert_eq!(g.rescued, g.total);
			assert_eq!(g.status, Status::Liftoff(Liftoff { ticks: 0 }));
			assert_ne!(g.take_cues() & (1 << Cue::Win as u32), 0);
			let score = g.score;
			let ammo = g.arsenal.ammo();
			for tick in 1..=Liftoff::IGNITION + Liftoff::FLIGHT {
				g.tick(Controls { fire: true, movement: Vec2f::X, ..Default::default() });
				assert_eq!(g.take_cues(), if tick == Liftoff::IGNITION { 1 << Cue::RocketLaunch as u32 } else { 0 });
				if tick < Liftoff::IGNITION + Liftoff::FLIGHT {
					let Status::Liftoff(launch) = g.status else { panic!("ended early") };
					assert_eq!(launch.flight().is_some(), tick >= Liftoff::IGNITION);
				}
			}
			assert_eq!(g.status, Status::Tally);
			assert_eq!(g.player.pos, g.level.spawn);
			assert_eq!(g.arsenal.ammo(), ammo);
			assert_eq!(g.score, score);
			for _ in 0..3 * TICKS_PER_SECOND {
				g.tick(Controls::default());
			}
			assert_eq!(g.status, Status::Won);
			assert_eq!(g.score, score + g.total as u32 * 600);
		}
	}
	assert_eq!(total, 100);
}

#[test]
fn dropped_bonuses_blink_and_expire_while_placed_items_stay() {
	let mut g = test_game(0, 0);
	g.active = true;
	g.enemies.clear();
	g.pickups.clear();
	let pos = g.player.pos + Vec2f::X * 5.;
	for kind in [PickupKind::Weapon(Weapon::Cake), PickupKind::Misc(2)] {
		g.pickups.push(Pickup::placed(pos, kind));
		g.pickups.push(Pickup::bonus(pos, kind));
	}
	let mut flashes = 0;
	let mut was_visible = true;
	for tick in 1..6 * TICKS_PER_SECOND {
		g.tick(Controls::default());
		assert_eq!(g.pickups.len(), 4);
		assert!(g.pickups[0].visible() && g.pickups[2].visible());
		let visible = g.pickups[1].visible();
		assert_eq!(visible, g.pickups[3].visible());
		if tick <= 4 * TICKS_PER_SECOND {
			assert!(visible);
		}
		if was_visible && !visible {
			flashes += 1;
		}
		was_visible = visible;
	}
	assert!(flashes > 1);
	g.tick(Controls::default());
	assert_eq!(g.pickups.len(), 2);
	assert!(g.pickups.iter().all(|p| p.remaining.is_none()));
}

#[test]
fn a_blinking_drop_can_be_collected_between_flashes() {
	let mut g = test_game(0, 0);
	g.pickups = vec![Pickup::bonus(g.player.pos, PickupKind::Misc(2))];
	for _ in 0..4 * TICKS_PER_SECOND + 1 {
		g.update_pickups();
	}
	assert!(!g.pickups[0].visible());
	g.collect();
	assert!(g.pickups.is_empty());
	assert!(g.player.shield > 0.);
}

#[test]
fn last_life_plays_the_land_death_once_and_holds_the_final_pose() {
	let mut g = test_game(0, 0);
	g.active = true;
	g.enemies.clear();
	g.player.hp = HP_UNIT;
	g.hurt();
	g.tick(Controls::default());
	assert_eq!(g.take_cues(), 1 << Cue::Dead as u32);
	let pos = g.player.pos;
	let held = Controls { movement: Vec2f::X, fire: true, ..Default::default() };
	for tick in 0..Death::DURATION {
		let Status::Dying(death) = g.status else { panic!("death ended early at tick {tick}") };
		assert_eq!(death.frame(), (usize::from(tick) * 32 / 360).min(21));
		g.tick(held);
		assert_eq!(g.player.pos, pos);
		assert!(g.shots.is_empty());
		assert_eq!(g.take_cues(), 0);
	}
	assert_eq!(g.status, Status::Dead);
}

#[test]
fn pickups_resolve_before_a_fatal_hit_on_the_same_tile() {
	for kind in [PickupKind::Heart, PickupKind::Misc(2), PickupKind::Bunny] {
		let mut g = test_game(0, 0);
		g.active = true;
		g.enemies.clear();
		g.player.hp = HP_UNIT;
		g.rescued = g.total - 1;
		g.pickups = vec![Pickup::placed(g.player.pos, kind)];
		for attr in &mut g.level.terrain.attributes {
			attr.bits |= TileAttr::HURT;
		}
		g.tick(Controls::default());
		assert!(g.pickups.is_empty());
		assert_eq!(g.player.hp, if kind == PickupKind::Heart { 2 * HP_UNIT } else { HP_UNIT });
		assert_eq!(matches!(g.status, Status::Liftoff(_)), kind == PickupKind::Bunny);
	}
}

#[test]
fn pickups_protect_and_revive_the_player() {
	let mut g = test_game(0, 0);
	g.pickups.clear();
	for kind in [2, 5] {
		g.pickups.push(Pickup::placed(g.player.pos, PickupKind::Misc(kind)));
	}
	g.collect();
	g.hurt();
	assert_eq!(g.player.hp, g.difficulty.max_hp());
	g.player.shield = 0.;
	g.player.hp = HP_UNIT;
	g.hurt();
	g.tick(Controls { fire: true, ..Default::default() });
	assert_eq!(g.status, Status::Playing);
	assert_eq!(g.player.hp, g.difficulty.max_hp());
	assert_eq!(g.extra_lives, 0);
	assert_eq!(g.player.pos, g.level.spawn);
}

#[test]
fn idle_start_is_safe_and_aim_is_independent() {
	let mut g = test_game(0, 0);
	for _ in 0..500 {
		g.tick(Controls::default());
	}
	assert_eq!(g.player.hp, g.difficulty.max_hp());
	assert_eq!(g.player.pos, g.level.spawn);
	g.tick(Controls { movement: Vec2f::X, aim: -Vec2f::Y, fire: true, ..Default::default() });
	assert_eq!(g.player.aim, -Vec2f::Y);
	assert!(g.player.moving);
	assert!(g.shots.iter().any(|s| !s.hostile && s.velocity.y < 0.));
}

#[test]
fn every_authored_object_has_a_role() {
	let mut count = 0;
	for world in 0..WORLD_COUNT {
		for area in 0..AREAS_PER_WORLD {
			let g = test_game(world, area);
			let special = g.level.objects.iter().filter(|o| matches!(o.kind, 17 | 29)).count();
			assert_eq!(g.level.objects.len(), special + g.pickups.len() + g.enemies.len() + g.triggers.items.len());
			count += g.level.objects.len();
		}
	}
	assert_eq!(count, 4111);
}

#[test]
fn combat_in_every_area() {
	for world in 0..WORLD_COUNT {
		for area in 0..AREAS_PER_WORLD {
			let mut g = test_game(world, area);
			for tick in 0..1200 {
				let aim = g
					.enemies
					.iter()
					.filter(|e| e.targetable())
					.min_by(|a, b| a.pos.distance_sqr(g.player.pos).total_cmp(&b.pos.distance_sqr(g.player.pos)))
					.map_or(g.player.aim, |e| e.pos - g.player.pos);
				let movement = [Vec2f::X, Vec2f::Y, -Vec2f::X, -Vec2f::Y][tick / 300];
				g.tick(Controls { aim, movement, fire: true, switch: 0 });
				if g.status != Status::Playing {
					break;
				}
			}
			let finite = |p: Vec2f| p.len_sqr().is_finite();
			assert!(finite(g.player.pos));
			assert!(g.enemies.iter().all(|e| finite(e.pos) && e.z.is_finite()));
			assert!(g.shots.iter().all(|s| finite(s.pos) && s.z.is_finite()));
		}
	}
}

#[test]
fn speed_shoes_leave_dust_only_while_running() {
	let mut g = test_game(2, 0);
	g.enemies.clear();
	g.player.pos = Vec2f(83., 82.5);
	let west = Controls { movement: -Vec2f::X, aim: Vec2f::Y, ..Default::default() };
	for _ in 0..24 {
		g.tick(west);
	}
	assert!(g.dust.is_empty());

	g.pickups.push(Pickup::bonus(g.player.pos, PickupKind::Misc(4)));
	g.tick(west);
	for _ in 0..30 {
		g.tick(west);
	}
	assert!((4..=6).contains(&g.dust.len()));
	assert!(g.dust.iter().all(|p| p.pos.x >= g.player.pos.x && p.drift.x > 0.));
	// Keep pushing against the west wall until the last puff fades.
	for _ in 0..80 {
		g.tick(west);
	}
	assert!(g.player.moving && g.player.power > 0. && g.dust.is_empty());

	let east = Controls { movement: Vec2f::X, ..Default::default() };
	for _ in 0..24 {
		g.tick(east);
	}
	assert!(!g.dust.is_empty());
	g.player.power = DT;
	for _ in 0..32 {
		g.tick(east);
	}
	assert!(g.dust.is_empty());
}

#[test]
fn speed_shoes_do_not_kick_up_dust_while_swimming() {
	let mut g = test_game(0, 1);
	g.enemies.clear();
	g.player.pos = Vec2f(39.5, 101.4);
	g.player.power = POWER_DURATION;
	for _ in 0..40 {
		g.tick(Controls { movement: Vec2f::X, ..Default::default() });
		assert_eq!(g.player.liquid, Some(Liquid::Water));
		assert!(g.dust.is_empty());
	}
}

#[test]
fn difficulty_preserves_whole_heart_hits_healing_and_revives() {
	let maps = include_bytes!("../../../assets/mike/maps.bin");
	for (mode, full, healing) in [(Difficulty::Easy, 20, 8), (Difficulty::Normal, 16, 8), (Difficulty::Hard, 16, 4)] {
		let mut g = Game::with_difficulty(maps, 0, 0, mode);
		assert_eq!(g.player.hp, full);
		g.hurt();
		assert_eq!(g.player.hp, full - 4);
		for kind in [PickupKind::Heart, PickupKind::Food(0)] {
			for (hp, expected) in [(4, 4 + healing), (full - 4, full), (full, full)] {
				g.player.hp = hp;
				g.pickups = vec![Pickup::placed(g.player.pos, kind)];
				g.collect();
				assert_eq!(g.player.hp, expected);
				assert_eq!(g.pickups.is_empty(), hp < full);
			}
		}
		g.extra_lives = 1;
		g.player.hp = 0;
		g.finish_death();
		assert_eq!(g.player.hp, full);
	}
}

#[test]
fn easy_removes_only_keys_doors_and_their_markers_even_on_direct_starts() {
	let maps = include_bytes!("../../../assets/mike/maps.bin");
	for world in 0..WORLD_COUNT {
		let normal = Game::new(maps, world, 0);
		let easy = Game::with_difficulty(maps, world, 0, Difficulty::Easy);
		let hard = Game::with_difficulty(maps, world, 0, Difficulty::Hard);
		assert_eq!(normal.triggers.items, hard.triggers.items);
		let mut items = normal.triggers.items;
		items.retain(|o| !matches!(o.kind, 19 | 20 | 22 | 31 | 44 | 52 | 55));
		assert_eq!(easy.triggers.items, items);
		assert!(easy.level.objects.iter().all(|o| o.door_center().is_none()));
		assert_eq!(easy.total, normal.total);
	}
}
