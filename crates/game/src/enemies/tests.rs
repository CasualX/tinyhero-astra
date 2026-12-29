use super::*;

fn arena(kind: u8, delta: Vec2f) -> Game {
	let mut g = test_game(0, 0);
	g.level.terrain.tiles.fill(0);
	g.level.terrain.attributes[0].bits = 0;
	g.level.terrain.directions.fill(0);
	g.triggers.items.clear();
	g.pickups.clear();
	g.player.pos = Vec2f(20.5, 20.5);
	let pos = g.player.pos + delta;
	g.enemies = vec![Enemy::from_object(&MapObject { kind, pos, params: [0; 4] }).unwrap()];
	g
}

fn advance(g: &mut Game, ticks: usize) {
	for _ in 0..ticks {
		g.move_enemies();
	}
}

#[test]
fn spinning_top_leans_with_travel_and_settles_against_a_wall() {
	let mut g = arena(TOP, Vec2f::X * 6.);
	let terrain = &mut g.level.terrain;
	terrain.tiles[20 * terrain.width + 22] = 1;
	terrain.attributes[1].bits = 15;
	advance(&mut g, 120);
	let pose = g.enemies[0].pose;
	let EnemyPose::SpinningTop { phase, lean } = pose else { panic!() };
	assert!(lean.x < -3. && lean.y.abs() < 0.001);
	g.active = true;
	g.freeze = DT;
	g.tick(Controls::default());
	assert_eq!(g.enemies[0].pose, pose);

	advance(&mut g, 120);
	let EnemyPose::SpinningTop { phase: after, lean } = g.enemies[0].pose else { panic!() };
	assert_ne!(after, phase);
	assert!((g.enemies[0].pos.x - 23.4).abs() < 0.001);
	assert!(lean.len() < 0.01);
}

#[test]
fn starter_shots_thunk_against_the_ball_and_robot_in_area_5_2() {
	for kind in [EIGHT_BALL, ROBOT] {
		for difficulty in [Difficulty::Normal, Difficulty::Hard, Difficulty::Easy] {
			let mut g = test_game(4, 1);
			g.difficulty = difficulty;
			let spawn = g.player.pos;
			let distance = |e: &Enemy| e.pos.distance_sqr(spawn);
			let target =
				g.enemies.iter().filter(|e| e.kind == kind).min_by(|a, b| distance(a).total_cmp(&distance(b))).unwrap();
			let (pos, hp) = (target.pos, target.hp);
			// Shoot from the left on each target's own side of the table rail.
			let aim = Vec2f::X;
			g.player.pos = pos - aim * 2.5;
			g.freeze = 1.;
			let mut thunks = 0;
			for _ in 0..40 {
				g.tick(Controls { aim, fire: true, ..Controls::default() });
				thunks += (g.take_cues() >> Cue::ArmorBlock as usize) & 1;
			}
			let remaining = g.enemies.iter().find(|e| e.kind == kind && e.pos == pos).map_or(0, |e| e.hp);
			if difficulty == Difficulty::Easy {
				assert_eq!(thunks, 0);
				assert!(remaining < hp);
			} else {
				assert_eq!(thunks, 2, "{kind} on {difficulty:?}");
				assert_eq!(remaining, hp);
			}
		}
	}
}

#[test]
fn sustained_armor_contacts_do_not_mask_a_penetrating_hit() {
	let mut g = arena(TOP, Vec2f::X * 2.);
	let hp = g.enemies[0].hp;
	let mut thunks = 0;
	for _ in 0..24 {
		g.time += DT;
		g.damage_enemy(0, Damage::Full(3));
		thunks += (g.take_cues() >> Cue::ArmorBlock as usize) & 1;
	}
	assert_eq!(thunks, 2);
	assert_eq!(g.enemies[0].flash, 0.);
	g.damage_enemy(0, Damage::Half(4));
	assert_eq!(g.enemies[0].hp, hp - 2 * HP_UNIT);
	assert_eq!(g.take_cues(), 0);
}

#[test]
fn armor_and_rewards_follow_species() {
	let mut g = arena(REX, Vec2f::X);
	assert!(!g.damage_enemy(0, Damage::Full(2)));
	assert_eq!(g.enemies[0].hp, 7 * HP_UNIT);
	assert!(!g.damage_enemy(0, Damage::Full(3)));
	assert_eq!(g.enemies[0].hp, 4 * HP_UNIT);
	assert!(g.damage_enemy(0, Damage::Full(4)));
	assert!(g.enemies.is_empty());
	assert_eq!(g.score, 100);
	assert_eq!(g.pickups.iter().filter(|p| matches!(p.kind, PickupKind::Jawbreaker(_))).count(), 2);
}

#[test]
fn weapon_and_powerup_drops_use_starting_health() {
	for (kind, weapon, powerup) in
		[(CLOWN, 15, 10), (CAVEMAN, 15, 10), (SOLDIER, 20, 15), (REX, 20, 15), (ROBOT, 25, 20), (TURTLE, 25, 20)]
	{
		let mut enemy = Enemy::from_object(&MapObject { kind, pos: Vec2f::ZERO, params: [0; 4] }).unwrap();
		enemy.hp = 0;
		assert_eq!(enemy.drop_percentages(), (weapon, powerup));
	}
}

#[test]
fn summoned_enemies_get_the_lowest_drop_rates() {
	let mut g = arena(GUMMY, Vec2f::X);
	assert!(g.damage_enemy(0, Damage::Full(2)));
	assert_eq!(g.enemies.len(), 3);
	g.summon(g.player.pos, HAT_BUNNY, 1);
	g.summon(g.player.pos, CAVEMAN, 1);
	for enemy in &g.enemies {
		assert_eq!(enemy.drop_percentages(), (10, 5));
	}
}

#[test]
fn candy_defenses_split_or_retaliate() {
	let mut g = arena(GUMMY, Vec2f::X * 3.);
	assert!(g.damage_enemy(0, Damage::Full(2)));
	advance(&mut g, 10);
	assert_eq!(g.enemies.len(), 3);
	assert!(g.enemies.iter().all(|e| e.kind == SMALL_GUMMY));
	assert!(g.enemies[0].pos.distance(g.enemies[1].pos) > 0.1);
	let mut g = arena(LEMON, Vec2f::X * 3.);
	assert!(!g.damage_enemy(0, Damage::Full(1)));
	assert_eq!(g.shots.len(), 8);
	assert!(g.shots.iter().all(|s| s.hostile));
	assert!(g.damage_enemy(0, Damage::Full(6)));
	assert_eq!(g.shots.len(), 8);
}

#[test]
fn shield_pickup_beats_gummy_contact_on_the_same_tick() {
	for kind in [GUMMY, SMALL_GUMMY] {
		let mut g = test_game(1, 0);
		g.active = true;
		let pos = g.player.pos;
		g.enemies = vec![Enemy::from_object(&MapObject { kind, pos, params: [0; 4] }).unwrap()];
		g.pickups = vec![Pickup::bonus(pos, PickupKind::Misc(2))];
		g.tick(Controls::default());
		assert_eq!(g.player.shield, SHIELD_DURATION);
		assert_eq!(g.player.hp, g.max_hp());
		assert_eq!(g.player.invulnerable, 0.);
		assert_eq!(g.speech(), None);
		assert!(g.pickups.is_empty());

		g.player.shield = 2. * DT;
		g.tick(Controls::default());
		assert!(g.player.shield > 0.);
		assert_eq!(g.player.hp, g.max_hp());
		g.tick(Controls::default());
		assert_eq!(g.player.shield, 0.);
		assert_eq!(g.player.hp, g.max_hp() - HP_UNIT);
	}
}

#[test]
fn shield_blocks_the_witch_until_it_expires() {
	let mut g = arena(WITCH, Vec2f::ZERO);
	g.player.shield = DT;
	g.move_enemies();
	assert_eq!(g.player.frog, 0.);
	assert_eq!(g.enemies[0].hp, 2 * HP_UNIT);
	g.control(Controls::default());
	g.move_enemies();
	assert!(g.player.frog > 0.);
	assert_eq!(g.player.hp, g.difficulty.max_hp());
	g.player.invulnerable = 0.;
	g.move_enemies();
	assert_eq!(g.player.hp, g.difficulty.max_hp() - HP_UNIT);
	assert_eq!(g.player.frog, 0.);
}

#[test]
fn shield_protects_against_contact_and_shots_but_only_the_ship_rams() {
	let mut g = arena(CAVEMAN, Vec2f::X * 0.3);
	g.pickups.push(Pickup::placed(g.player.pos, PickupKind::Misc(2)));
	g.collect();
	g.move_enemies();
	g.shots.push(Shot::enemy(CAVEMAN, g.player.pos, Vec2f::X, 1.));
	g.update_shots();
	assert!(g.shots.is_empty());
	assert_eq!(g.player.hp, g.max_hp());
	assert_eq!(g.enemies[0].hp, 2 * HP_UNIT);
	assert_eq!(g.enemies[0].flash, 0.);
	assert_eq!(g.score, 0);

	g.triggers.ship = 1.;
	g.move_enemies();
	assert!(g.enemies.is_empty());
}

#[test]
fn ship_can_ram_a_frozen_top_again_after_the_hit_flash() {
	let mut g = arena(TOP, Vec2f::X * 1.1);
	let (pos, pose) = (g.enemies[0].pos, g.enemies[0].pose);
	g.triggers.ship = 1.;
	g.pickups.push(Pickup::placed(g.player.pos, PickupKind::Misc(1)));
	g.collect();
	let fly = Controls { movement: Vec2f::X, ..Controls::default() };
	g.tick(fly);
	assert_eq!(g.enemies[0].hp, 16 * HP_UNIT);
	for _ in 0..5 {
		g.tick(fly);
	}
	assert_eq!(g.enemies[0].hp, 6 * HP_UNIT);
	for _ in 0..5 {
		g.tick(Controls::default());
	}
	assert_eq!(g.enemies[0].hp, 6 * HP_UNIT);
	assert_eq!((g.enemies[0].pos, g.enemies[0].pose), (pos, pose));
	for _ in 0..12 {
		g.tick(Controls::default());
	}
	assert!(g.enemies.is_empty());
	assert_eq!(g.score, 100);
	assert!(g.freeze > 0.);
}

#[test]
fn dino_stomps_once_on_contact_then_recovers() {
	let mut g = arena(BABY_DINO, Vec2f::X * 4.);
	g.enemies[0].cooldown = 0.;
	g.move_enemies();
	g.player.pos.y += 3.;
	advance(&mut g, 140);
	assert!(g.enemies[0].z > 0.);
	assert!(g.stomps.is_empty());
	assert_eq!(g.take_cues(), 0);
	for _ in 0..15 {
		g.move_enemies();
		if !g.stomps.is_empty() {
			break;
		}
	}
	assert_eq!(g.enemies[0].z, 0.);
	assert_eq!(g.stomps.len(), 1);
	assert_eq!(g.stomps[0].pos, g.enemies[0].pos);
	assert_eq!(g.take_cues(), 1 << STOMP_CUE);
	assert!(g.stomp_kick() > 0.);
	g.active = true;
	for _ in 0..30 {
		g.tick(Controls::default());
	}
	assert_eq!(g.enemies[0].pose, EnemyPose::Dino { recovery: 0. });
	assert_eq!(g.stomp_kick(), 0.);
	assert_eq!(g.stomps.len(), 1);
	for _ in 0..20 {
		g.tick(Controls::default());
	}
	assert!(g.stomps.is_empty());
	assert_eq!(g.take_cues() & (1 << STOMP_CUE), 0);
}

#[test]
fn dino_impacts_attenuate_and_do_not_stack() {
	let mut g = arena(BABY_DINO, Vec2f::X * 11.);
	g.enemies[0].action = DT;
	g.move_enemies();
	assert_eq!(g.stomps.len(), 1);
	assert_eq!(g.take_cues(), 0);
	assert_eq!(g.stomp_kick(), 0.);
	let p = g.player.pos;
	g.land_stomp(p + Vec2f::X * 5.);
	assert_eq!(g.proximity_gains(), &[0.5]);
	let half = g.stomp_kick();
	g.land_stomp(p);
	g.land_stomp(p + Vec2f::Y * 2.);
	assert_eq!(g.proximity_gains(), &[1.]);
	assert_eq!(g.stomp_kick(), half * 2.);
	assert_eq!(g.take_cues(), 1 << STOMP_CUE);
	// A later, quieter sound gets its own volume.
	g.land_stomp(p + Vec2f::Y * 8.);
	assert!((0. ..0.12).contains(&g.proximity_gains()[0]));
}

#[test]
fn ambush_range_and_giant_landing() {
	let mut g = arena(CARAMEL, Vec2f::X * 5.);
	g.move_enemies();
	assert!(!g.enemies[0].targetable());
	g.player.pos.x += 1.;
	g.move_enemies();
	assert!(g.enemies[0].targetable());
	let mut g = arena(GIANT, Vec2f::X * 3.);
	advance(&mut g, 190);
	assert!(!g.enemies[0].targetable());
	assert!(g.shots.is_empty());
	advance(&mut g, 100);
	assert!(g.enemies[0].targetable());
	assert_eq!(g.shots.len(), 16);
	assert!(g.stomps.is_empty());
}

#[test]
fn egg_hatches_once_and_hat_limits_population() {
	let mut g = arena(EGG, Vec2f::X * 4.);
	advance(&mut g, 120);
	assert_eq!(g.enemies.len(), 1);
	g.player.pos.x += 2.;
	advance(&mut g, 120);
	assert_eq!(g.enemies.len(), 6);
	assert!(g.enemies.iter().all(|e| e.kind == HATCHLING));
	let mut g = arena(HAT, Vec2f::X * 3.);
	advance(&mut g, 120 * 35);
	assert_eq!(g.enemies.iter().filter(|e| e.kind == HAT_BUNNY).count(), 6);
}

#[test]
fn triceratops_waits_then_charges_the_authored_distance() {
	let mut g = arena(TRICERATOPS, Vec2f(-3., 4.));
	g.enemies[0].params[1] = 7;
	let start = g.enemies[0].pos;
	advance(&mut g, 90);
	assert_eq!(g.enemies[0].pos, start);
	g.player.pos.y += 4.;
	advance(&mut g, 60);
	assert!((g.enemies[0].pos.x - start.x - 3.5).abs() < 0.001);
	advance(&mut g, 65);
	assert!(g.enemies.is_empty());
}

#[test]
fn path_follower_turns() {
	let mut g = arena(GUMBALL, Vec2f::X * 3.);
	let terrain = &mut g.level.terrain;
	terrain.directions[20 * terrain.width + 23] = 1;
	terrain.directions[19 * terrain.width + 23] = 7;
	advance(&mut g, 30);
	assert_eq!(g.enemies[0].facing, -Vec2f::X);
}

#[test]
fn battery_wall_impact_leaves_only_short_lived_debris() {
	let mut g = arena(BATTERY, Vec2f::X * 3.);
	let terrain = &mut g.level.terrain;
	terrain.tiles[19 * terrain.width + 23] = 1;
	terrain.attributes[1].bits = 15;
	advance(&mut g, 15);
	assert!(g.enemies.is_empty());
	let [impact] = g.battery_impacts.as_slice() else { panic!() };
	assert_eq!(impact.heading, -Vec2f::Y);
	assert!(impact.pos.distance(Vec2f(23.5, 20.4)) < 0.001);
	assert!((impact.distance - 0.1).abs() < 0.001);
	assert!(g.pickups.is_empty());
	assert_eq!(g.score, 0);
	assert_eq!(g.take_cues(), 0);
	for _ in 0..TICKS_PER_SECOND / 2 {
		g.tick(Controls::default());
	}
	assert!(g.battery_impacts.is_empty());
}

#[test]
fn battery_rolls_with_travel_and_freezes_in_place() {
	let mut g = arena(BATTERY, Vec2f::X * 3.);
	let start = g.enemies[0].pos;
	assert_eq!(g.enemies[0].facing, -Vec2f::Y);
	advance(&mut g, 20);
	let pose = g.enemies[0].pose;
	let EnemyPose::Battery { distance } = pose else { panic!() };
	assert!((distance - 0.5).abs() < 0.001);
	assert!(g.enemies[0].pos.distance(start - Vec2f::Y * distance) < 0.001);
	g.active = true;
	g.freeze = DT;
	g.tick(Controls::default());
	assert_eq!(g.enemies[0].pose, pose);
	g.tick(Controls::default());
	assert_ne!(g.enemies[0].pose, pose);
	assert!(g.damage_enemy(0, Damage::Full(7)));
	assert_eq!(g.score, 100);
	assert!(g.pickups.iter().any(|item| matches!(item.kind, PickupKind::Jawbreaker(_))));
	assert!(g.battery_impacts.is_empty());
}

#[test]
fn hostile_projectiles_select_their_source() {
	for (id, variant, source) in [
		(CAVEMAN, 1, CAVEMAN),
		(CAVEMAN, 2, STONE_WHEEL),
		(CLOWN, 1, CLOWN),
		(FLOWER_CLOWN, 0, FLOWER_CLOWN),
		(GINGERBREAD, 0, GINGERBREAD),
		(PLANT, 0, PLANT),
		(HYDRANT, 0, HYDRANT),
		(CARAMEL, 1, CARAMEL),
	] {
		let mut g = arena(id, Vec2f(4., 3.));
		g.enemies[0].params[0] = variant;
		g.enemies[0].cooldown = DT;
		advance(&mut g, 60);
		assert!(!g.shots.is_empty(), "enemy {id} variant {variant}");
		assert!(g.shots.iter().all(|shot| shot.hostile && shot.source == source));
	}
}

#[test]
fn crowded_rooms_activate_nearest_opponents_first() {
	let mut g = arena(WOLF, Vec2f::X * 10.);
	for x in 4..10 {
		let pos = g.player.pos + Vec2f::X * (x as f32);
		g.enemies.push(Enemy::from_object(&MapObject { kind: WOLF, pos, params: [0; 4] }).unwrap());
	}
	let rear = g.enemies[0].pos;
	advance(&mut g, 10);
	assert_eq!(g.enemies[0].pos, rear);
	assert!(g.enemies[1..].iter().all(|e| e.velocity.x < 0.));
	assert!(g.damage_enemy(1, Damage::Full(3)));
	advance(&mut g, 10);
	assert!(g.enemies[0].pos.x < rear.x);
}

#[test]
fn plant_unfolds_and_releases_a_single_pod_on_the_attack_tick() {
	let mut g = arena(PLANT, Vec2f::X * 4.);
	g.enemies[0].cooldown = 2. * DT;
	g.move_enemies();
	assert!(matches!(g.enemies[0].pose, EnemyPose::Plant { charge, attack: 0. } if charge > 0.9));
	assert!(g.shots.is_empty());
	g.move_enemies();
	assert_eq!(g.enemies[0].pose, EnemyPose::Plant { charge: 0., attack: 1. });
	assert_eq!(g.shots.len(), 1);
	assert_eq!(g.shots[0].source, PLANT);
	advance(&mut g, 80);
	assert_eq!(g.enemies[0].pose, EnemyPose::Plant { charge: 0., attack: 0. });
	assert_eq!(g.shots.len(), 1);
}

#[test]
fn turtle_turns_on_track_and_freeze_holds_both_poses() {
	let mut g = arena(TURTLE, Vec2f::X * 3.);
	let pos = g.enemies[0].pos;
	let index = pos.y as usize * g.level.terrain.width + pos.x as usize;
	g.level.terrain.directions[index] = 5;
	g.enemies.push(Enemy::from_object(&MapObject { pos: pos + Vec2f::Y, kind: PLANT, params: [0; 4] }).unwrap());
	g.enemies[1].cooldown = 0.21;
	g.move_enemies();
	let EnemyPose::Turtle { distance, heading } = g.enemies[0].pose else { panic!() };
	assert_eq!(g.enemies[0].pos, pos + Vec2f::Y * distance);
	assert!(heading.x > 0. && heading.y > 0.);
	let poses: Vec<_> = g.enemies.iter().map(|e| e.pose).collect();
	g.active = true;
	g.freeze = DT;
	g.tick(Controls::default());
	assert_eq!(g.enemies[0].pose, poses[0]);
	assert_eq!(g.enemies[1].pose, poses[1]);
	g.tick(Controls::default());
	assert_ne!(g.enemies[0].pose, poses[0]);
	assert_ne!(g.enemies[1].pose, poses[1]);
}

#[test]
fn slinky_freezes_mid_stride_and_turns_after_landing() {
	let mut g = arena(SLINKY, -Vec2f::X * 4.);
	let start = g.enemies[0].pos;
	advance(&mut g, 30);
	let pose = g.enemies[0].pose;
	let EnemyPose::Slinky { progress } = pose else { panic!() };
	assert!((progress - 0.5).abs() < 0.001);
	assert!(g.enemies[0].pos.distance(start + Vec2f::X * progress) < 0.001);
	assert_eq!(g.enemies[0].z, 0.);

	g.active = true;
	g.freeze = DT;
	g.tick(Controls::default());
	assert_eq!(g.enemies[0].pose, pose);
	g.player.pos = start + Vec2f::Y * 4.;
	advance(&mut g, 30);
	assert!(g.enemies[0].pos.distance(start + Vec2f::X) < 0.001);
	assert_eq!(g.enemies[0].facing, Vec2f::X);
	advance(&mut g, 1);
	assert_eq!(g.enemies[0].facing, Vec2f::Y);
	let EnemyPose::Slinky { progress } = g.enemies[0].pose else { panic!() };
	assert!((progress - 2. * DT).abs() < 0.001);
}

#[test]
fn muffet_shrieks_once_per_encounter_without_interrupting_speech() {
	let mut g = arena(MUFFET, Vec2f::X * 4.);
	let shriek = 1 << Cue::Shriek as usize;
	g.enemies[0].cooldown = 0.;
	g.move_enemies();
	assert_eq!(g.enemies.iter().filter(|e| e.kind == SPIDER).count(), 3);
	assert_eq!(g.enemies[0].pose, EnemyPose::Frightened { elapsed: 0. });
	// The last voice uses the high half of the cue mask, alongside the independent effect.
	g.say(Speech::FireInTheHole);
	assert_eq!(g.take_cues(), shriek | (1 << (VOICE_START + Speech::FireInTheHole as usize)));

	g.enemies[0].cooldown = 0.;
	g.move_enemies();
	assert_eq!(g.enemies.iter().filter(|e| e.kind == SPIDER).count(), 6);
	assert_eq!(g.take_cues(), 0);

	g.player.pos.x -= 20.;
	g.move_enemies();
	assert_eq!(g.enemies[0].pose, EnemyPose::Sprite);
	g.player.pos.x += 20.;
	g.enemies[0].cooldown = 0.;
	g.move_enemies();
	assert_eq!(g.take_cues(), shriek);
}

#[test]
fn muffet_stays_seated_if_the_spider_spawn_is_blocked() {
	let mut g = arena(MUFFET, Vec2f::X * 4.);
	g.summon(g.enemies[0].pos, SPIDER, (MAX_ACTIVE * 2) as u8);
	g.enemies[0].cooldown = 0.;
	g.move_enemies();
	assert_eq!(g.enemies[0].pose, EnemyPose::Sprite);
	assert_eq!(g.take_cues(), 0);
}

#[test]
fn jack_rises_bounces_and_retracts_before_it_can_restart() {
	let mut g = arena(JACK, Vec2f::X * 2.);
	let pos = g.enemies[0].pos;
	assert!(!g.enemies[0].touches(pos));
	g.enemies[0].cooldown = 0.;
	let mut frames = Vec::new();
	let mut previous = 0.;
	for tick in 0..(105 * TICKS_PER_SECOND).div_ceil(32) {
		g.move_enemies();
		let e = &g.enemies[0];
		let EnemyPose::Jack(jack) = e.pose else { panic!("prematurely hidden at tick {tick}") };
		assert!(e.visible() && e.touches(pos));
		assert_eq!(e.pos, pos);
		let extension = jack.extension();
		assert!((0. ..=1.).contains(&extension));
		assert!((extension - previous).abs() < 0.09);
		previous = extension;
		let frame = jack.frame();
		if frames.last() != Some(&frame) {
			frames.push(frame);
		}
		assert_eq!(g.take_cues(), if tick == 0 { 1 << Cue::Spring as usize } else { 0 });
	}
	assert_eq!(previous, 0.);
	assert_eq!(&frames[..7], &[0, 1, 2, 3, 4, 5, 6]);
	assert!(frames[6..35].iter().all(|f| (4..=6).contains(f)));
	assert_eq!(&frames[35..], &[3, 2, 1, 0]);
	g.move_enemies();
	assert!(!g.enemies[0].visible() && !g.enemies[0].touches(pos));
	assert!(g.enemies[0].cooldown > 0.);
	g.enemies[0].cooldown = 0.;
	g.move_enemies();
	assert!(matches!(g.enemies[0].pose, EnemyPose::Jack(jack) if jack.frame() == 0));
}

#[test]
fn jack_holds_its_pose_during_freeze_and_resets_out_of_range() {
	let mut g = arena(JACK, Vec2f::X * 3.);
	g.enemies[0].cooldown = 0.;
	advance(&mut g, 25);
	let pose = g.enemies[0].pose;
	assert!(matches!(pose, EnemyPose::Jack(jack) if jack.frame() == 6));
	g.active = true;
	g.freeze = 1.;
	for _ in 0..60 {
		g.tick(Controls::default());
	}
	assert_eq!(g.enemies[0].pose, pose);
	g.freeze = 0.;
	g.tick(Controls::default());
	assert_ne!(g.enemies[0].pose, pose);
	g.player.pos.x -= 20.;
	g.move_enemies();
	assert!(!g.enemies[0].visible());
	assert_eq!(g.enemies[0].pose, EnemyPose::Sprite);
}

#[test]
fn hat_releases_one_rabbit_at_the_brim_and_it_lands_once() {
	let mut g = arena(HAT, Vec2f::X * 5.);
	g.enemies[0].cooldown = 1.;
	let mut frames = Vec::new();
	for _ in 0..125 {
		g.move_enemies();
		let EnemyPose::Hat { charge } = g.enemies[0].pose else { panic!() };
		let frame = (charge * 7.).ceil() as usize;
		if frames.last() != Some(&frame) {
			frames.push(frame);
		}
		if g.enemies.len() > 1 {
			break;
		}
	}
	assert_eq!(frames, [0, 1, 2, 3, 4, 5, 6, 7, 0]);
	let bunny = &g.enemies[1];
	assert_eq!(bunny.kind, HAT_BUNNY);
	assert_eq!(bunny.pos, g.enemies[0].pos);
	assert_eq!(bunny.z, HAT_RIM);
	assert_eq!(bunny.velocity, Vec2f::ZERO);
	advance(&mut g, 60);
	let bunny = &g.enemies[1];
	assert!((2.9..3.2).contains(&bunny.z));
	assert!(!bunny.touches(bunny.pos));
	assert!(matches!(bunny.pose, EnemyPose::HatBunny { distance, emerging: 1. } if distance > 0.));
	advance(&mut g, 76);
	for _ in 0..120 {
		let bunny = &g.enemies[1];
		assert_eq!(bunny.z, 0.);
		assert!(bunny.touches(bunny.pos));
		g.move_enemies();
	}
	assert_eq!(g.enemies.len(), 2);
}

#[test]
fn hat_waits_for_room_and_freeze_pauses_the_release() {
	let mut g = arena(HAT, Vec2f::X * 5.);
	g.enemies[0].cooldown = 0.;
	g.summon(g.enemies[0].pos, HAT_BUNNY, MAX_ACTIVE as u8);
	advance(&mut g, 80);
	assert_eq!(g.enemies[0].pose, EnemyPose::Hat { charge: 0. });
	g.enemies.truncate(1);
	advance(&mut g, 30);
	let pose = g.enemies[0].pose;
	assert!(matches!(pose, EnemyPose::Hat { charge } if charge > 0. && charge < 1.));
	g.active = true;
	g.freeze = 1.;
	for _ in 0..60 {
		g.tick(Controls::default());
	}
	assert_eq!(g.enemies[0].pose, pose);
	assert_eq!(g.enemies.len(), 1);
	g.freeze = 0.;
	advance(&mut g, 30);
	assert_eq!(g.enemies.len(), 2);
	assert!(matches!(g.enemies[1].pose, EnemyPose::HatBunny{emerging, ..} if (0.0..1.).contains(&emerging)));
}

#[test]
fn clown_car_rolls_to_a_stop_then_opens_for_the_passenger() {
	let mut g = arena(CLOWN_CAR, Vec2f::X * 4.);
	let start = g.enemies[0].pos;
	let index = start.y as usize * g.level.terrain.width + start.x as usize;
	g.level.terrain.directions[index] = 5;
	g.move_enemies();
	let EnemyPose::ClownCar { heading, distance, .. } = g.enemies[0].pose else { panic!() };
	assert!(heading.x > 0. && heading.y > 0.);
	assert_eq!(g.enemies[0].pos, start + Vec2f::Y * distance);

	g.player.pos = start + Vec2f(2., 1.);
	g.enemies[0].cooldown = 1.;
	advance(&mut g, 30);
	assert!(matches!(g.enemies[0].pose, EnemyPose::ClownCar { brake, door: 0., .. } if brake > 0.5));
	advance(&mut g, 80);
	let waiting = g.enemies[0].pose;
	let EnemyPose::ClownCar { distance, door, .. } = waiting else { panic!() };
	assert!(door > 0. && door < 1.);
	assert!((g.enemies[0].pos.distance(start) - distance).abs() < 0.001);
	g.active = true;
	g.freeze = 1.;
	g.tick(Controls::default());
	assert_eq!(g.enemies[0].pose, waiting);
	g.freeze = 0.;
	advance(&mut g, 12);
	assert_eq!(g.enemies.len(), 2);
	let rider = &g.enemies[1];
	assert_eq!(rider.kind, CAR_CLOWN);
	assert!(rider.pos.x > g.enemies[0].pos.x + 0.7);
	assert!(matches!(g.enemies[0].pose, EnemyPose::ClownCar { door, .. } if door > 0.92));
	advance(&mut g, 48);
	let EnemyPose::ClownCar { distance: stopped, door, .. } = g.enemies[0].pose else { panic!() };
	assert_eq!(door, 0.);
	assert_eq!(distance, stopped);
}

#[test]
fn clown_passenger_cannot_exit_through_a_wall() {
	let mut g = arena(CLOWN_CAR, Vec2f::Y * -2.);
	let car = g.enemies[0].pos;
	let map = &mut g.level.terrain;
	let wall = (car.y as usize + 1) * map.width + car.x as usize;
	map.tiles[wall] = 1;
	map.attributes[1].bits = 15;
	g.enemies[0].cooldown = 0.;
	g.move_enemies();
	let rider = &g.enemies[1];
	assert!(rider.pos.y + rider.radius <= car.y + 0.5);
}

#[test]
fn clown_car_stops_at_a_wall_if_the_track_is_broken() {
	let mut g = arena(CLOWN_CAR, Vec2f::X * 4.);
	let start = g.enemies[0].pos;
	let map = &mut g.level.terrain;
	let x = start.x as usize + 2;
	map.attributes[1].bits = 15;
	map.tiles[start.y as usize * map.width + x] = 1;
	advance(&mut g, 30);
	let car = &g.enemies[0];
	assert_eq!(car.pos.x, x as f32 - car.radius);
	let stopped = car.pose;
	advance(&mut g, 60);
	assert_eq!(g.enemies[0].pose, stopped);
}

#[test]
fn all_clown_cars_complete_their_loops_with_clearance_even_after_braking() {
	let mut cars = 0;
	for area in 0..3 {
		let mut g = test_game(3, area);
		let level = &g.level;
		let map = &level.terrain;
		for o in level.objects.iter().filter(|o| o.kind == CLOWN_CAR) {
			cars += 1;
			let mut car = Enemy::from_map(o, map).unwrap();
			let mut departed = false;
			let mut laps = 0;
			for tick in 0..40 * TICKS_PER_SECOND {
				// Stop and restart at different points on the second lap.
				let brake = laps > 0 && tick % 277 < 90;
				let old = car.pos;
				let player = old + Vec2f::X * if brake { 1. } else { 6. };
				car.step(level, &g.triggers, player, &mut g.shots, &mut g.random);
				let pos = car.pos;
				assert!(brake || pos != old, "stalled in 4-{} at {pos:?}", area + 1);
				assert!(map.track_direction(pos).is_some(), "left track at {pos:?}");
				for x in [-car.radius, car.radius] {
					for y in [-car.radius, car.radius] {
						let patch = map.floor.at(pos + Vec2f(x, y));
						assert!(patch.walkable && patch.center() == level.height(o.pos), "4-{} at {pos:?}", area + 1);
					}
				}
				if pos.distance(o.pos) > 2. {
					departed = true;
				} else if departed && pos.distance(o.pos) < 0.2 {
					departed = false;
					laps += 1;
					if laps == 2 {
						break;
					}
				}
			}
			assert_eq!(laps, 2, "car at {:?}", o.pos);
		}
	}
	assert_eq!(cars, 9);
}

#[test]
fn hydrant_streams_join_at_the_nozzle_and_drain_when_frozen() {
	// Two opposite nozzles, one splash per side, even after many hits.
	let mut g = test_game(4, 0);
	g.enemies.retain(|e| e.kind == HYDRANT && e.pos.distance(Vec2f(21., 20.)) < 2.);
	assert_eq!(g.enemies.len(), 2);
	g.player.pos = Vec2f(21., 24.);
	g.active = true;
	for _ in 0..360 {
		g.tick(Controls::default());
	}
	for _ in 0..16 {
		g.tick(Controls::default());
		assert_eq!(g.water_impacts.len(), 2);
		for hit in &g.water_impacts {
			assert!(hit.age > 0.5 && hit.dry < WaterJet::SPACING);
			assert_eq!(hit.jet.end, 1.);
			let mut ranges: Vec<_> =
				g.shots.iter().filter_map(Shot::water_jet).filter(|jet| jet.travel == hit.jet.travel).collect();
			ranges.sort_by(|a, b| a.start.total_cmp(&b.start));
			let mut last = 0.;
			for jet in ranges.iter().chain([&hit.jet]) {
				assert!(jet.origin.distance(hit.jet.origin) < 0.001);
				assert!((jet.start - last).abs() < 0.0001);
				last = jet.end;
			}
			assert_eq!(last, 1.);
		}
	}
	g.freeze = 3.;
	for _ in 0..105 {
		g.tick(Controls::default());
	}
	assert!(g.shots.is_empty());
	assert_eq!(g.water_impacts.len(), 2);
	for _ in 0..120 {
		g.tick(Controls::default());
	}
	assert!(g.water_impacts.is_empty());
}

#[test]
fn hydrant_splashes_against_a_block_without_orange_sparks() {
	let mut g = test_game(4, 2);
	// The west-facing hydrant in 5-3 points directly at an alphabet block.
	let pos = Vec2f(97.5625, 104.27375);
	g.shots.push(Shot::enemy(HYDRANT, pos, -Vec2f::X * 9., WaterJet::LIFETIME).arc());
	for _ in 0..90 {
		g.update_shots();
	}
	assert!(g.shots.is_empty() && g.particles.is_empty());
	let [hit] = g.water_impacts.as_slice() else { panic!("expected a wall splash") };
	assert!(WaterJet::height(hit.jet.end) > 1.);
	assert!((96.0..96.08).contains(&hit.pos.x));
}

#[test]
fn gallery_tracks_match_ground_contact_and_stop_during_freeze() {
	for (kind, shape) in [(SLINKY, Imprint::Coil), (ROBOT, Imprint::Robot), (TOP, Imprint::Point)] {
		let mut g = test_game(4, 2);
		g.pickups.clear();
		g.player.pos = Vec2f(85., 101.);
		let pos = g.player.pos - Vec2f::X * 4.;
		g.enemies = vec![Enemy::from_object(&MapObject { kind, pos, params: [0; 4] }).unwrap()];
		for _ in 0..60 {
			g.update_enemies();
		}
		let count = g.sand_prints.len();
		assert!(count > 0);
		assert!(g.sand_prints.iter().all(|p| p.shape == shape));
		if kind == SLINKY {
			assert_eq!(count, 1);
			assert!(g.sand_prints[0].pos.distance(pos + Vec2f::X) < 0.001);
		}
		g.freeze = 1.;
		for _ in 0..60 {
			g.update_enemies();
		}
		assert_eq!(g.sand_prints.len(), count);
	}
}

#[test]
fn gummy_churns_caramel_only_while_walking() {
	let mut g = test_game(1, 2);
	g.player.pos = Vec2f(134.5, 68.5);
	let pos = g.player.pos + Vec2f::X * 5.;
	g.enemies = vec![Enemy::from_object(&MapObject { kind: GUMMY, pos, params: [0; 4] }).unwrap()];
	g.active = true;
	for _ in 0..30 {
		g.tick(Controls::default());
	}
	assert!(!g.sloshes.is_empty());
	assert!(g.sloshes.iter().all(|s| s.forward.x < 0.));
	g.freeze = 2.;
	for _ in 0..TICKS_PER_SECOND {
		g.tick(Controls::default());
	}
	assert!(g.sloshes.is_empty());
}

#[test]
fn robot_marches_with_travel_and_freezes_mid_turn() {
	let mut g = arena(ROBOT, Vec2f::Y * 6.);
	let start = g.enemies[0].pos;
	let pose = |g: &Game| match g.enemies[0].pose {
		EnemyPose::Robot(robot) => robot,
		_ => panic!("missing robot pose"),
	};
	advance(&mut g, 9);
	let turning = pose(&g);
	assert!(turning.heading.x.abs() > 0.1);
	assert!((turning.heading.len() - 1.).abs() < 0.0001);
	assert!((turning.stride * 2. * Robot::STEP - g.enemies[0].pos.distance(start)).abs() < 0.0001);
	g.freeze = 0.25;
	g.update_enemies();
	assert_eq!(pose(&g), turning);
	g.freeze = 0.;
	advance(&mut g, 25);
	let moving = pose(&g);
	assert!(moving.heading.distance(-Vec2f::Y) < 0.001);
	assert_eq!(moving.march, 1.);

	g.player.pos += Vec2f::X * 30.;
	advance(&mut g, 20);
	let parked = pose(&g);
	assert_eq!(parked.stride, moving.stride);
	assert_eq!(parked.march, 0.);
}
