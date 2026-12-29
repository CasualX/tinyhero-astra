//! Static model library. The origin is at the foot of the model, with +Y
//! towards the player and +Z up. Colors are sRGB, lighting is added at draw time.
use cvmath::{Vec2f, Vec3, Vec3f};
use std::f32::consts::{PI, TAU};
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropKind {
	Tree,
	Rock,
	Crate,
	Lamp,
	Bush,
	Landmark,
	Fence,
}

pub(crate) mod candy;
pub(crate) mod circus;
pub(crate) mod fairy;
pub(crate) mod gallery;
pub(crate) mod hedge;
pub(crate) mod jurassic;
pub(crate) mod tour;

const X: Vec3f = Vec3f::X;
const Y: Vec3f = Vec3f::Y;
const Z: Vec3f = Vec3f::Z;
const O: Vec3f = Vec3f::ZERO;
const GOLD: u32 = 0xffb536;
const LIGHT: u32 = 0xfff493;

// Shared with grain.glsl. UVs are in tile units in the part's rest pose.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Finish {
	Paint,
	Leaf,
	Bark,
	Shell,
	Skin,
	Biscuit,
	Candy,
	Leather,
	Timber,
	Billiard,
	Alloy,
	Indicator,
	Glass,
	Ice,
	Fondue,
}

#[derive(Clone, Copy)]
pub struct Vertex {
	pub pos: Vec3f,
	/// Zero selects the flat geometric normal.
	pub normal: Vec3f,
	pub color: u32,
	pub glow: f32,
	pub finish: Finish,
	pub uv: Vec2f,
}

impl Vertex {
	fn new(pos: Vec3f, color: u32) -> Self {
		let uv = pos.xy() + Vec2f(0.43, -0.87) * pos.z;
		Self { pos, normal: O, color, glow: 0., finish: Finish::Paint, uv }
	}
}

#[derive(Clone, Copy)]
pub(crate) struct Contact {
	pub center: Vec3f,
	pub radius: f32,
	pub opacity: f32,
}

#[derive(Clone, Copy)]
pub(crate) struct Lamp {
	pub center: Vec3f,
	pub color: u32,
}

#[derive(Default)]
pub struct Mesh {
	pub triangles: Vec<[Vertex; 3]>,
	pub contacts: Vec<Contact>,
	/// Local lights that move with the mesh when it is placed.
	pub lanterns: Vec<Lamp>,
}

fn turn(i: usize, n: usize) -> f32 {
	TAU * i as f32 / n as f32
}

fn radial(a: f32) -> Vec3f {
	let (s, c) = a.sin_cos();
	Vec3(c, s, 0.)
}

fn tint(rgb: u32, factor: f32) -> u32 {
	let channel = |shift: usize| (((rgb >> shift) & 255) as f32 * factor).min(255.) as u32;
	(channel(16) << 16) | (channel(8) << 8) | channel(0)
}

// A low-poly ellipsoid with smooth normals and a shaded underside.
fn ellipsoid(m: &mut Mesh, center: Vec3f, radius: Vec3f, color: u32, n: usize, finish: Finish) {
	let ring = |i| {
		let ray = radial(turn(i, n));
		[-1., -0.65, 0., 0.65, 1.].map(|z: f32| {
			let p = ray * (1. - z * z).sqrt() + Z * z;
			let mut v = Vertex { normal: (p / radius).norm(), ..Vertex::new(p * radius, color) };
			v.pos += center;
			if radius.x > 0.20 {
				v.finish = finish;
				// Flatten the upper hemisphere, wrapping the sides just below the equator.
				v.uv = (ray * radius).xy() * (1. - z);
				v.color = tint(color, 1. - 0.29 * (-z).max(0.));
			}
			v
		})
	};
	let mut a = ring(0);
	for i in 1..=n {
		let b = ring(i % n);
		for j in 0..4 {
			if j > 0 {
				m.triangles.push([a[j], b[j], a[j + 1]]);
			}
			if j < 3 {
				m.triangles.push([b[j], b[j + 1], a[j + 1]]);
			}
		}
		a = b;
	}
}

impl Mesh {
	fn part(&mut self, part: &Mesh, origin: Vec3f, scale: f32, rotate: impl Fn(Vec3f) -> Vec3f) {
		self.triangles.extend(
			part.triangles
				.iter()
				.map(|tri| tri.map(|v| Vertex { pos: (origin + rotate(v.pos)) * scale, normal: rotate(v.normal), ..v })),
		);
	}

	pub fn clear(&mut self) {
		self.triangles.clear();
		self.contacts.clear();
		self.lanterns.clear();
	}

	pub(crate) fn lamp(&mut self, center: Vec3f, color: u32) {
		self.lanterns.push(Lamp { center, color });
	}

	// Project the part's center onto the model's ground plane.
	pub fn contact(&mut self, part: Vec3f, radius: f32, opacity: f32) {
		self.contacts.push(Contact { center: part.xy().vec3(0.), radius, opacity });
	}

	pub(crate) fn triangle(&mut self, pos: [Vec3f; 3], color: u32) {
		self.triangles.push(pos.map(|pos| Vertex::new(pos, color)));
	}

	pub(crate) fn quad(&mut self, [a, b, c, d]: [Vec3f; 4], color: u32) {
		self.triangle([a, b, c], color);
		self.triangle([a, c, d], color);
	}

	pub(crate) fn light(&mut self, strength: f32, draw: impl FnOnce(&mut Self)) {
		let first = self.triangles.len();
		draw(self);
		for v in self.triangles[first..].iter_mut().flatten() {
			v.glow = strength;
		}
	}

	// Mix a little violet shadow into the lowest vertices.
	fn ground_shadow(&mut self, height: f32) {
		for v in self.triangles.iter_mut().flatten() {
			let f = (1. - v.pos.z / height).clamp(0., 1.) * (1. - v.glow);
			v.color = (tint(v.color, 1. - f * 0.33) & 0xffff00) | (tint(v.color, 1. - f * 0.14) & 255);
		}
	}

	// The paint at each station runs up to the next. Zero-radius ends
	// form triangular fans. Omit caps where the surface continues underground.
	pub(crate) fn lathe(&mut self, p: Vec3f, n: usize, profile: &[(f32, f32, u32)]) {
		for i in 0..n {
			let u = radial(turn(i, n));
			let v = radial(turn(i + 1, n));
			for pair in profile.windows(2) {
				let (z, r, paint) = pair[0];
				let (top, end, _) = pair[1];
				let a = p + Z * z;
				let b = p + Z * top;
				if r > 0. {
					self.triangle([a + u * r, a + v * r, b + v * end], paint);
				}
				if end > 0. {
					self.triangle([b + v * end, b + u * end, a + u * r], paint);
				}
			}
		}
	}

	pub(crate) fn bead(&mut self, p: Vec3f, radius: f32, height: f32, color: u32, n: usize) {
		self.lathe(
			p,
			n,
			&[
				(-height, 0., tint(color, 0.8)),
				(-height * 0.42, radius, color),
				(height * 0.42, radius, tint(color, 1.12)),
				(height, 0., 0),
			],
		);
	}

	pub(crate) fn rod(&mut self, a: Vec3f, b: Vec3f, r: f32, color: u32, n: usize) {
		let axis = (b - a).norm();
		let u = axis.cross(if axis.z.abs() < 0.9 { Z } else { X }).norm() * r;
		let v = axis.cross(u);
		let offset = |i| {
			let (s, c) = turn(i, n).sin_cos();
			u * c + v * s
		};
		for i in 0..n {
			let (left, right) = (offset(i), offset(i + 1));
			self.quad([a + left, a + right, b + right, b + left], color);
			self.triangle([a, a + right, a + left], color);
			self.triangle([b, b + left, b + right], color);
		}
	}

	pub(crate) fn block(&mut self, p: Vec3f, size: Vec3f, color: u32) {
		let x = X * size.x * 0.5;
		let y = Y * size.y * 0.5;
		let z = Z * size.z * 0.5;
		for (u, v, w) in [(x, y, z), (y, z, x), (z, x, y)] {
			for sign in [-1., 1.] {
				let base = p + w * sign;
				let u = u * sign;
				self.quad([base - u - v, base + u - v, base + u + v, base - u + v], color);
			}
		}
	}

	pub(crate) fn star(&mut self, p: Vec3f, radius: f32, color: u32) {
		let point = |i| {
			let (s, c) = turn(i, 10).sin_cos();
			p + (X * s + Z * c) * radius * if i % 2 == 0 { 1. } else { 0.48 }
		};
		for i in 0..10 {
			let a = point(i);
			let b = point(i + 1);
			let face = if i % 2 == 0 { color } else { tint(color, 0.84) };
			self.triangle([a, b, p + Y * (radius * 0.38)], face);
			self.triangle([b, a, p - Y * (radius * 0.38)], face);
		}
	}
}

struct Trim {
	dark: u32,
	wood: u32,
	rim: u32,
}

struct Theme {
	trim: Trim,
	build: fn(&mut Mesh, PropKind),
	detail: fn(&mut Mesh, usize),
}

// Keep the procedural asset sets in level order. Each theme supplies its
// own landmarks, scatter models and colors for the shared construction kit.
const THEMES: [Theme; thcore::WORLD_COUNT] = [
	Theme {
		trim: Trim { dark: 0x512939, wood: 0xa15135, rim: 0xe8994e },
		build: jurassic::build,
		detail: |m, i| garden(m, i, 0x4ca93e, 0xff682f, 0x9b816d, 0xffdc24, 0xe36328),
	},
	Theme {
		trim: Trim { dark: 0x792744, wood: 0xd74566, rim: 0xffefbd },
		build: candy::build,
		detail: |m, i| garden(m, i, 0x35bbac, 0xe43176, 0xb35a4f, 0xffdf83, 0xe43176),
	},
	Theme {
		trim: Trim { dark: 0x34254d, wood: 0x795b9d, rim: 0xcda6ed },
		build: fairy::build,
		detail: |m, i| garden(m, i, 0x37bdb3, 0xe986e1, 0x826caf, 0x8cfafe, 0xe986e1),
	},
	Theme {
		trim: Trim { dark: 0x233d83, wood: 0xdd2742, rim: 0xffe6ad },
		build: circus::build,
		detail: |m, i| {
			if i == 3 { circus::confetti(m) } else { garden(m, i, 0x6ab74a, 0xffd840, 0x927c97, 0xec3262, 0xec3262) }
		},
	},
	Theme { trim: Trim { dark: 0x181634, wood: 0x425498, rim: 0x2fe9de }, build: gallery::build, detail: gallery::detail },
];

fn crate_box(m: &mut Mesh, t: &Trim) {
	m.block(Z * 0.34, Vec3(0.84, 0.84, 0.89), t.dark);
	for i in -1..=1 {
		let x = i as f32 * 0.26;
		let plank = if i == 0 { tint(t.wood, 1.14) } else { t.wood };
		m.block(Z * 0.39 + X * x, Vec3(0.25, 0.88, 0.86), plank);
	}
	for sign in [-1., 1.] {
		let edge = sign * 0.395;
		m.block(X * edge + Z * 0.39, Vec3(0.12, 0.91, 0.94), t.rim);
		m.block(Y * edge + Z * 0.8, Vec3(0.69, 0.12, 0.12), t.rim);
		m.block(Y * edge + Z * 0.05, Vec3(0.69, 0.12, 0.12), t.rim);
		m.rod(X * 0.32 - Y * (sign * 0.32) + Z * 0.82, -X * 0.32 + Y * (sign * 0.32) + Z * 0.82, 0.055, t.rim, 4);
	}
	m.star(Y * 0.45 + Z * 0.41, 0.3, GOLD);
}

fn fence(m: &mut Mesh, t: &Trim) {
	for z in [0.19, 0.46] {
		m.block(Z * z, Vec3(1.11, 0.14, 0.13), t.wood);
	}
	for i in -1..=1 {
		let p = X * (i as f32 * 0.38) + Y * 0.11;
		let h = if i == 0 { 0.74 } else { 0.66 };
		m.block(p + Z * (h * 0.5 - 0.09), Vec3(0.24, 0.13, h + 0.18), t.rim);
		m.lathe(p, 4, &[(h, 0.14, t.rim), (h + 0.13, 0., 0)]);
		m.rod(p + Z * 0.46, p + Z * 0.46 + Y * 0.086, 0.043, t.dark, 6);
	}
}

pub fn prop(world: usize, kind: PropKind) -> Mesh {
	let mut m = Mesh::default();
	let theme = &THEMES[world];
	match kind {
		PropKind::Crate => crate_box(&mut m, &theme.trim),
		PropKind::Fence => fence(&mut m, &theme.trim),
		_ => (theme.build)(&mut m, kind),
	}
	m.ground_shadow(0.43);
	m
}

pub fn flora(world: usize, variant: usize) -> Mesh {
	let mut m = Mesh::default();
	(THEMES[world].detail)(&mut m, variant);
	m.ground_shadow(0.16);
	m
}

fn garden(m: &mut Mesh, variant: usize, leaf: u32, petal: u32, stone: u32, bud: u32, cap: u32) {
	match variant {
		0 => {
			for i in 0..7 {
				let dir = radial(i as f32 * 2.4);
				let side = Z.cross(dir) * 0.041;
				let p = dir * 0.042 - Z * 0.035;
				let tip = p + dir * (0.09 + i as f32 * 0.023) + Z * (0.28 - i as f32 * 0.023);
				let fold = (p + tip) * 0.5 + Z * 0.051;
				m.triangle([p - side, p + side, fold], leaf);
				m.triangle([p - side, tip, fold], tint(leaf, 1.17));
				m.triangle([p + side, tip, fold], tint(leaf, 1.28));
			}
		}
		1 => {
			let p = Z * 0.22;
			m.triangle([-X * 0.033 - Z * 0.03, X * 0.033 - Z * 0.03, p], leaf);
			for i in 0..5 {
				let dir = radial(turn(i, 5));
				let side = Z.cross(dir) * 0.077;
				let end = p + dir * 0.117;
				m.quad([p, end + side, p + dir * 0.16 + Z * 0.025, end - side], petal);
			}
			m.light(0.52, |m| m.bead(p, 0.064, 0.071, bud, 4));
		}
		2 => {
			for (x, y, r) in [(-0.055, 0., 0.133), (0.14, 0.075, 0.082), (0.06, -0.13, 0.06)] {
				m.lathe(Vec3(x, y, 0.), 4, &[(-0.042, r, stone), (r * 0.62, r * 0.72, tint(stone, 1.22)), (r * 0.80, 0., 0)]);
			}
		}
		_ => {
			m.lathe(
				O,
				5,
				&[(-0.04, 0.065, 0xffdcba), (0.16, 0.048, 0xffefb8), (0.14, 0.156, cap), (0.24, 0.117, cap), (0.30, 0., 0)],
			);
		}
	}
}

#[test]
fn all_models_have_valid_surfaces() {
	use self::PropKind::*;
	for world in 0..thcore::WORLD_COUNT {
		let props = [Tree, Rock, Crate, Lamp, Bush, Landmark, Fence].into_iter().map(|kind| prop(world, kind));
		let details = (0..4).map(|i| flora(world, i));
		for mesh in props.chain(details) {
			assert!(!mesh.triangles.is_empty());
			for face in mesh.triangles {
				let [a, b, c] = face.map(|v| v.pos);
				let normal = (b - a).cross(c - a);
				assert!(normal.len_sqr() > 0. && normal.len_sqr().is_finite());
				assert!(face.iter().all(|v| (0.0..=1.0).contains(&v.glow)));
			}
		}
	}
}
