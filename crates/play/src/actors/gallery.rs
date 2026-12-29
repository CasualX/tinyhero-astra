use super::*;
use std::f32::consts::{PI, TAU};

fn phase(center: Vec2f, t: f32) -> f32 {
	t * 2.45 + center.x
}

pub(super) fn buoy_deck(level: &Level, center: Vec2f, t: f32) -> Vec3f {
	waterline(level, center) + Vec3f::Z * (0.371 + 0.051 * phase(center, t).sin())
}

pub(super) fn buoy(platforms: &mut Sprites, effects: &mut Sprites, mesh: &mut Mesh, level: &Level, center: Vec2f, t: f32) {
	let wave = phase(center, t);
	let (s, c) = (0.097 * (wave * 0.61).sin()).sin_cos();
	mesh.clear();
	crate::models::gallery::buoy(mesh, wave);
	platforms.model(mesh, buoy_deck(level, center, t), Vec2f(c, s), 0.);
	let water = waterline(level, center);
	effects.pool(&level.terrain.floor, water + Vec3f(0.10, 0.12, 0.), Vec2f::dup(1.48), 0.54);
	effects.ripple(water, 1.21 + 0.04 * wave.cos(), 0x92eaff, 0.32);
	let age = (wave / TAU).rem_euclid(1.);
	effects.ripple(water, 1.26 + 0.81 * age, 0xb5f8ff, 0.22 * (1. - age));
}

#[test]
fn both_buoys_bob_in_continuous_water_and_keep_their_dry_footing() {
	use crate::themes::{Tile, gallery};
	let maps = include_bytes!("../../../../assets/mike/maps.bin");
	let level = Level::decode(maps, 4, 2).unwrap();
	let centers = gallery::buoys(&level);
	assert_eq!(centers.len(), 2);
	let mut mesh = Mesh::default();
	for center in centers {
		assert_ne!(level.terrain.bits(center) & TileAttr::SLIPPERY, 0);
		let water = Tile::new(&level, center.x as usize - 2, center.y as usize).style();
		for y in center.y as usize - 1..=center.y as usize + 1 {
			for x in center.x as usize - 1..=center.x as usize + 1 {
				let tile = Tile::new(&level, x, y).style();
				assert_eq!((tile.top, tile.height), (water.top, water.height));
			}
		}
		for i in 0..12 {
			let t = i as f32 * 0.22;
			let mut ring = Sprites::default();
			buoy(&mut ring, &mut Sprites::default(), &mut mesh, &level, center, t);
			assert!(ring.0.iter().any(|v| v.pos.z < water.height));
			assert!(ring.0.iter().any(|v| v.pos.z > water.height));
			assert!(ring.0.iter().all(|v| v.pos.xy().distance(center) > 0.32));
		}
	}
}

pub(super) fn atmosphere(effects: &mut Sprites, cam: &Camera, level: &Level, lanterns: &[Lamp], t: f32) {
	// Glints are fixed to the beveled bumper corners and the pearl sights.
	// Match the travelling highlight along the tubes in gallery.glsl.
	for &Lamp { center, color } in lanterns {
		if !cam.visible(center, 1.) {
			continue;
		}
		let phase = center.x * 0.95 + center.y * 1.13 - 2.3 * t;
		let pulse = (0.5 + 0.5 * phase.cos()).powi(10);
		let p = center + crate::camera::BACK * 0.08;
		effects.spot(p, Vec2f::dup(1.48), color, 0.42 + pulse * 0.55);
		if pulse > 0.04 {
			effects.spot(p, Vec2f(1.02, 0.09), 0xfffaff, 3.2 * pulse);
			effects.spot(p, Vec2f(0.10, 0.62), 0xffffff, 3.2 * pulse);
		}
	}

	// Dust drifting through the ultraviolet light. Stagger the fade so
	// each pixel disappears before the next one rises from the floor.
	const PATCH: f32 = 3.4;
	for (cell, mut rng) in patches(cam, PATCH) {
		let base = (cell + Vec2f(rng.uniform(0.1..0.9), rng.uniform(0.1..0.9))) * PATCH;
		let phase = rng.uniform(0.0..1.0);
		let age = (phase + t * rng.uniform(0.12..0.23)).fract();
		let a = TAU * phase + t * 0.88;
		let drift = Vec2f(0.26 * a.cos(), 0.18 * a.sin());
		let p = (base + drift).vec3(level.height(base) + 0.23 + age * 3.1);
		if !cam.visible(p, 0.3) {
			continue;
		}
		let color = if phase < 0.5 { 0x85ffff } else { 0xff96ee };
		let intensity = (age * PI).sin();
		effects.spot(p, Vec2f::dup(0.36), color, intensity * 0.68);
		effects.quad(p, Vec2f::dup(0.046), Vec2f::ZERO, Vec2f::ZERO, rgb(color).vec4(0.87 * intensity), 2.);
	}
}
