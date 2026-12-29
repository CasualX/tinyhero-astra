//! Exercise navigation independently of enemy AI. The planner picks a nearby
//! key, matching door or bunny and the driver steers through ordinary ticks.
use super::*;
use std::collections::VecDeque;

fn route(game: &Game) -> Vec<Vec2f> {
	let level = &game.level;
	let width = level.terrain.width;
	let cell = |p: Vec2f| p.y as usize * width + p.x as usize;
	let center = |i: usize| Vec2f((i % width) as f32 + 0.5, (i / width) as f32 + 0.5);
	let mut goals = vec![false; level.terrain.tiles.len()];
	for pickup in &game.pickups {
		if pickup.kind == PickupKind::Bunny {
			goals[cell(pickup.pos)] = true;
		}
	}
	for o in &game.triggers.items {
		if o.kind == 19 {
			goals[cell(o.pos)] = true;
		}
	}

	let start = cell(game.player.pos);
	let mut queue = VecDeque::from([start]);

	let mut prev = vec![None; goals.len()];
	prev[start] = Some((start, center(start)));
	while let Some(i) = queue.pop_front() {
		let p = center(i);
		if goals[i] {
			let mut j = i;
			let mut path = vec![];
			while j != start {
				let (parent, step) = prev[j].unwrap();
				path.push(step);
				j = parent;
			}
			if path.is_empty() {
				path.push(p);
			}
			path.reverse();
			return path;
		}
		for d in [Vec2f::X, Vec2f::Y, -Vec2f::X, -Vec2f::Y] {
			let q = level.slide(p, d, PLAYER_RADIUS);
			if level.terrain.attr(q).wind().dot(d) <= -7.5 {
				continue;
			}
			// Some portal sources are embedded in walls, reachable only at
			// the limit of travel, so test contact before rejecting the step.
			let destination = game.triggers.teleport_destination(q).unwrap_or(q);
			let j = cell(destination);
			if prev[j].is_some() || level.terrain.bits(destination) & 31 != 0 {
				continue;
			}
			if game.triggers.blocked(q, PLAYER_RADIUS) {
				if !game.triggers.can_unlock(q, PLAYER_RADIUS) {
					continue;
				}
				goals[j] = true;
			}
			prev[j] = Some((i, q));
			queue.push_back(j);
		}
	}
	vec![]
}

// Verify topology and inventory separately from timing. Traverse one graph
// edge at a time and apply actual key, door, portal and rescue contacts.
#[test]
fn original_routes_connect_every_bunny() {
	for world in 0..WORLD_COUNT {
		for area in 0..AREAS_PER_WORLD {
			let mut g = test_game(world, area);
			g.enemies.clear();
			for _ in 0..60 {
				let state = (g.rescued, g.triggers.items.len());
				for q in route(&g) {
					let old = g.player.pos;
					g.player.pos = q;
					g.update_triggers(old);
					// A planted bomb consumes the key before the route opens.
					for _ in 0..TICKS_PER_SECOND {
						if !g.triggers.bombs.iter().any(DoorBomb::blocking) {
							break;
						}
						g.update_triggers(g.player.pos);
					}
					g.collect();
					if g.triggers.teleported || state != (g.rescued, g.triggers.items.len()) {
						break;
					}
				}
				if g.rescued == g.total {
					break;
				}
			}
			assert_eq!(g.rescued, g.total, "{}-{} at {:?}", world + 1, area + 1, g.player.pos);
		}
	}
}

// Exercise actual movement and win conditions. Extra health isolates
// navigation from damage, especially on the Candy platforms.
#[test]
fn original_routes_with_player_controls() {
	for world in 0..WORLD_COUNT {
		for area in 0..AREAS_PER_WORLD {
			let mut g = test_game(world, area);
			// Water currents and the clown conveyors require timed lane changes.
			// Exercise the approach to those sections via ordinary ticks.
			let before_currents = match (world, area) {
				(1, 1) => 5,
				(3, 1) => 2,
				(3, 2) => 6,
				_ => g.total,
			};
			g.enemies.clear();
			g.player.hp = 255 * HP_UNIT;
			for _ in 0..60 {
				if g.status != Status::Playing || g.rescued >= before_currents {
					break;
				}
				let path = route(&g);
				let state = (g.rescued, g.triggers.items.len());
				'route: for (i, &q) in path.iter().enumerate() {
					let wind = g.level.terrain.attr(q).wind() != Vec2f::ZERO;
					// Ride straight runs of conveyor without trying to stop
					// at each tile center.
					if wind && i > 0 && i + 1 < path.len() && path[i + 1] - q == q - path[i - 1] {
						continue;
					}
					let tolerance = if wind { 1.0 } else { 0.12 };
					// Allow one second for a castle lock to blow while steering.
					let wait = if world == 2 { TICKS_PER_SECOND } else { 0 };
					for _ in 0..100 + wait {
						let d = q - g.player.pos;
						if d.len_sqr() < tolerance * tolerance && i + 1 < path.len() {
							break;
						}
						g.tick(Controls { movement: d.norm(), ..Controls::default() });
						if g.status != Status::Playing || g.triggers.teleported || state != (g.rescued, g.triggers.items.len())
						{
							break 'route;
						}
					}
				}
			}
			if before_currents < g.total {
				for _ in 0..50 {
					if g.status != Status::Playing {
						break;
					}
					let inputs = plan_lane_changes(&mut g);
					for (movement, count) in inputs {
						for _ in 0..count {
							g.tick(Controls { movement, ..Default::default() });
						}
					}
				}
			}
			for _ in 0..Liftoff::IGNITION + Liftoff::FLIGHT + 5 * TICKS_PER_SECOND {
				g.tick(Controls::default());
				if g.status == Status::Won {
					break;
				}
			}
			assert_eq!(g.status, Status::Won, "{}-{} at {:?}", world + 1, area + 1, g.player.pos);
			assert_eq!(g.rescued, g.total);
		}
	}
}

// At currents and conveyors search short sequences of eight-way input.
// Sample the actual acceleration and wind, marking visited positions at
// sub-tile resolution. Replay the chosen route through Game::tick above.
fn plan_lane_changes(g: &mut Game) -> Vec<(Vec2f, usize)> {
	use std::collections::HashSet;
	const BURST: usize = 18;
	let start = std::mem::take(&mut g.player);
	let mut nodes = vec![(start, 0, Vec2f::ZERO, 0)];
	let mut seen = HashSet::new();
	let mut i = 0;
	let end = 'search: loop {
		assert!(i < nodes.len(), "No input route in area {} after {} rescues", g.level.area + 1, g.rescued);
		for d in [Vec2f::X, Vec2f::Y, -Vec2f::X, -Vec2f::Y, Vec2f(1., 1.), Vec2f(1., -1.), Vec2f(-1., 1.), Vec2f(-1., -1.)] {
			g.player = nodes[i].0.clone();
			for ticks in 1..=BURST {
				let old = g.player.pos;
				g.control(Controls { movement: d, ..Default::default() });
				let drift = g.level.shore_attr(old).wind() * DT;
				let q = g.level.slide(g.player.pos, drift, PLAYER_RADIUS);
				g.player.pos = q;
				if g.triggers.blocked(q, PLAYER_RADIUS) && !g.triggers.can_unlock(q, PLAYER_RADIUS) {
					break;
				}
				let dest = g.triggers.teleport_destination(q);
				let goal = g.triggers.can_unlock(q, PLAYER_RADIUS)
					|| g.pickups.iter().any(|o| o.kind == PickupKind::Bunny && o.pos.distance_sqr(q) < 0.70)
					|| g.triggers.items.iter().any(|o| o.kind == 19 && o.pos.distance_sqr(q) < 0.70);
				if let Some(to) = dest {
					g.player.pos = to;
					g.player.velocity = Vec2f::ZERO;
				}
				if ticks == BURST || dest.is_some() || goal {
					let p = g.player.pos;
					// Half-tile bins keep adjacent conveyor approaches distinct.
					if goal || seen.insert(((p.x * 2.) as i32, (p.y * 2.) as i32)) {
						nodes.push((g.player.clone(), i, d, ticks));
						if goal {
							break 'search nodes.len() - 1;
						}
					}
					break;
				}
			}
		}
		i += 1;
	};
	let mut pos = end;
	let mut inputs = Vec::new();
	while pos > 0 {
		let (_, parent, dir, n) = nodes[pos];
		inputs.push((dir, n));
		pos = parent;
	}

	g.player = nodes.swap_remove(0).0;
	inputs.reverse();
	inputs
}
