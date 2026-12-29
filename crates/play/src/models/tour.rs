//! Miniature departments sit on toy bases on the map. In the shop the
//! very same scenery is the window display at the end of the aisle.
use super::*;
use crate::hud::glyph;
use thcore::{AREAS_PER_WORLD, WORLD_COUNT};

mod candy;
mod castle;
mod clown;
mod gallery;
mod plaza;
mod shop;

pub(crate) use shop::{aisle, floor_toy, toy_pose};
type Builder = fn(&mut Mesh);
const SETS: [Builder; WORLD_COUNT] = [plaza::build, candy::build, castle::build, clown::build, gallery::build];
const TOYS: [Builder; WORLD_COUNT] = [plaza::toy, candy::toy, castle::toy, clown::toy, gallery::toy];
const BASE: [u32; WORLD_COUNT] = [0xd38743, 0x54b84c, 0x189de8, 0xe62977, 0x393067];
const TRIM: [u32; WORLD_COUNT] = [0x00b988, 0xfa3981, 0x4069eb, 0xa43be8, 0xf04736];
const NAVY: u32 = 0x211c4f;
const BRASS: u32 = 0xe47a24;
const SUN: u32 = 0xffca36;

pub(crate) const CENTERS: [Vec3f; WORLD_COUNT] =
	[Vec3f(4.75, 6., 0.), Vec3f(-4.75, 6., 0.), Vec3f(0., 0., 0.), Vec3f(4.75, -6., 0.), Vec3f(-4.75, -6., 0.)];

fn spot(world: usize, area: usize) -> Vec3f {
	let step = if matches!(world, 1 | 2) { 2.55 } else { -2.55 };
	Vec3((area as f32 - 1.) * step, 1.89, 0.15)
}

pub(crate) fn station(index: usize) -> Vec3f {
	CENTERS[index / AREAS_PER_WORLD] + spot(index / AREAS_PER_WORLD, index % AREAS_PER_WORLD)
}

// Rounded corners swept through the profile of the raised rim.
fn plinth(m: &mut Mesh, world: usize) {
	let rings = [
		(-0.74, 0.26, NAVY),
		(-0.67, 0.4, BRASS),
		(-0.59, 0.49, SUN),
		(-0.54, 0.51, NAVY),
		(-0.48, 0.5, TRIM[world]),
		(-0.21, 0.5, NAVY),
		(-0.17, 0.51, BRASS),
		(-0.09, 0.54, SUN),
		(-0.035, 0.52, LIGHT),
		(0., 0.48, BASE[world]),
	];
	let edge = |i: usize, (z, r, _)| {
		let k = (i / 9) % 4;
		let a = turn(k, 4);
		let center = radial(a + PI / 4.) * 2f32.sqrt() * Vec3(3.52, 2.02, 0.);
		center + radial(a + turn(i % 9, 32)) * r + Z * z
	};
	for i in 0..36 {
		for pair in rings.windows(2) {
			let [a, b] = [pair[0], pair[1]];
			m.quad([edge(i, a), edge(i + 1, a), edge(i + 1, b), edge(i, b)], a.2);
		}
		m.triangle([O, edge(i, rings[9]), edge(i + 1, rings[9])], BASE[world]);
		m.triangle([-Z * 0.74, edge(i + 1, rings[0]), edge(i, rings[0])], NAVY);
	}
	for i in -5..=5 {
		let p = Vec3(i as f32 * 0.66, 2.53, -0.346);
		m.light(0.65, |m| m.star(p, 0.115, LIGHT));
	}
}

// Run-lengths keep the raised letters on the shop sign and enamel
// numbers on the board in the same typeface as the game.
fn lettering(m: &mut Mesh, center: Vec3f, text: &str, unit: f32, face: Vec3f, color: u32) {
	let width = (text.len() * 6 - 1) as f32;
	let down = if face == Z { Y } else { -Z };
	for (i, c) in text.bytes().enumerate() {
		for (j, row) in glyph(c).into_iter().enumerate() {
			let mut bits = row.reverse_bits() >> 3;
			let mut col = 0;
			while bits != 0 {
				let gap = bits.trailing_zeros();
				bits >>= gap;
				col += gap;
				let len = bits.trailing_ones();
				let mid = (i * 6 + col as usize) as f32 + (len as f32 - width) * 0.5;
				let p = center + (X * mid + down * (j as f32 - 3.)) * unit;
				m.block(p, (X * len as f32 + down.abs() * 1.01 + face * 0.62) * unit, color);
				col += len;
				bits >>= len;
			}
		}
	}
}

fn route(m: &mut Mesh, world: usize, dest: usize) {
	for i in (-7..=-3).chain(3..=7) {
		let p = Vec3(i as f32 * 0.255, 1.89, 0.032);
		m.bead(p, 0.072, 0.052, 0xffe684, 8);
	}
	for area in 0..AREAS_PER_WORLD {
		let index = world * AREAS_PER_WORLD + area;
		let p = spot(world, area);
		let color = if index < dest {
			0x17c683
		} else if index == dest {
			0xfd3d4c
		} else {
			0x443882
		};
		m.lathe(
			p,
			32,
			&[
				(-0.16, 0.51, NAVY),
				(-0.1, 0.54, BRASS),
				(-0.05, 0.52, SUN),
				(0., 0.46, LIGHT),
				(0., 0.415, color),
				(0.025, 0.37, color),
				(0.025, 0., 0),
			],
		);
		if index < dest {
			let c = p + Z * 0.07;
			m.rod(c - X * 0.204, c + Y * 0.14 - X * 0.045, 0.066, 0xeaffdc, 7);
			m.rod(c + Y * 0.14 - X * 0.045, c + X * 0.24 - Y * 0.17, 0.066, 0xeaffdc, 7);
		} else {
			lettering(m, p + Z * 0.042, ["1", "2", "3"][area], 0.078, Z, 0xfff9d1);
		}
	}
}

pub(crate) fn island(world: usize, dest: usize) -> Mesh {
	let mut m = Mesh::default();
	plinth(&mut m, world);
	SETS[world](&mut m);
	route(&mut m, world, dest);
	m
}

fn miniature(m: &mut Mesh, p: Vec3f, scale: f32, build: impl FnOnce(&mut Mesh)) {
	let first = m.triangles.len();
	let contacts = m.contacts.len();
	build(m);
	for vertex in m.triangles[first..].iter_mut().flatten() {
		vertex.pos = p + vertex.pos * scale;
	}
	m.contacts.truncate(contacts);
}

fn place(m: &mut Mesh, piece: &Mesh, pos: Vec3f, scale: f32, angle: f32) {
	let right = radial(angle);
	let forward = Z.cross(right);
	let rotate = |p: Vec3f| right * p.x + forward * p.y + Z * p.z;
	m.triangles.extend(
		piece
			.triangles
			.iter()
			.map(|tri| tri.map(|v| Vertex { pos: pos + rotate(v.pos) * scale, normal: rotate(v.normal), ..v })),
	);
}
