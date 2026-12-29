//! Baked goods and chocolates in Candy Cane Lane.
use super::*;
use std::sync::LazyLock;

// The deck is the local origin. The lowest band stays under the chocolate
// even at the crest of the bob. All moving cookies share this rest mesh.
pub(crate) static FLOATING_COOKIE: LazyLock<Mesh> = LazyLock::new(|| {
	let mut m = Mesh::default();
	let mut rng = urandom::seeded(0xc00c1e);
	const N: usize = 32;
	let rim: [_; N] = std::array::from_fn(|i| {
		let dir = radial(turn(i, N));
		let r = rng.uniform(1.235..1.30);
		let h = rng.uniform(-0.027..0.027);
		[
			dir * (r - 0.06) - Z * 0.60,
			dir * r + Z * (h - 0.34),
			dir * (r + 0.018) + Z * (h - 0.19),
			dir * (r - 0.036) + Z * (h - 0.105),
			dir * (r - 0.15) - Z * 0.051,
			dir * 0.71 - Z * 0.018,
		]
	});
	for i in 0..N {
		let a = rim[i];
		let b = rim[(i + 1) % N];
		for (j, color) in [0x58231a, 0x8e3c18, 0xa65521, 0xc07731, 0xb57736].into_iter().enumerate() {
			m.quad([a[j], b[j], b[j + 1], a[j + 1]], tint(color, rng.uniform(0.94..1.06)));
		}
		m.triangle([a[5], b[5], O], 0xc38640);
		m.triangle([b[0], a[0], -Z * 0.60], 0x55201b);
	}
	for v in m.triangles.iter_mut().flatten() {
		v.finish = Finish::Biscuit;
	}

	// Match the red, yellow and green buttons on the original platform.
	let (red, yellow, green) = (0xf31419, 0xffe515, 0x38df23);
	for (x, y, radius, color) in [
		(-0.66, -0.65, 0.228, yellow),
		(0.25, -0.73, 0.222, red),
		(-0.15, -0.25, 0.192, green),
		(0.89, -0.13, 0.201, green),
		(-0.70, -0.01, 0.194, yellow),
		(0.43, 0.10, 0.168, red),
		(-0.65, 0.62, 0.216, red),
		(0.32, 0.64, 0.228, yellow),
	] {
		let p = Vec3(x, y, -0.04 * (x * x + y * y));
		// The dark socket sinks into the crust. Smooth normals on the
		// candy shell let its highlight move independently of the crumb.
		m.lathe(p, 12, &[(-0.026, radius * 1.43, 0x823c1b), (0.021, radius * 1.08, 0x481d17), (0.03, radius * 0.89, 0)]);
		let start = m.triangles.len();
		m.lathe(
			p,
			12,
			&[
				(0., radius * 0.92, tint(color, 0.64)),
				(0.044, radius, color),
				(0.11, radius * 0.78, color),
				(0.15, radius * 0.44, tint(color, 1.11)),
				(0.16, 0., 0),
			],
		);
		for v in m.triangles[start..].iter_mut().flatten() {
			let d = v.pos - p;
			v.normal = d.xy().vec3((d.z - 0.028) * 2.4).norm();
			v.finish = Finish::Candy;
		}
	}
	m
});

// Partly buried in the turf. Keep the walking surface level and the highest
// chocolate chips below the player's ankles.
pub(crate) fn cookie(m: &mut Mesh, seed: u32) {
	let mut rng = urandom::seeded(seed as u64);
	let p = Y * 0.5;
	m.contact(p, 1.53, 0.58);
	const N: usize = 24;
	let start = rng.uniform(0.0..TAU);
	let points: [_; N] = std::array::from_fn(|i| {
		let dir = radial(turn(i, N) + start);
		let r = rng.uniform(1.16..1.26);
		let h = rng.uniform(0.066..0.119);
		[
			p + dir * (r + 0.05) - Z * 0.055,
			p + dir * r + Z * h,
			p + dir * (r - 0.128) + Z * (0.068 + h),
			p + dir * rng.uniform(0.58..0.75) + Z * rng.uniform(0.17..0.21),
		]
	});
	for i in 0..N {
		let a = points[i];
		let b = points[(i + 1) % N];
		for (j, color) in [0x9b4420, 0xd17a2f, 0xe9a14b].into_iter().enumerate() {
			m.quad([a[j], b[j], b[j + 1], a[j + 1]], tint(color, rng.uniform(0.93..1.055)));
		}
		m.triangle([a[3], b[3], p + Z * 0.213], 0xf0ac59);
		// Split crust and a few crumbs at the grass line.
		if i % 4 == 0 {
			let lift = Z * 0.008;
			m.triangle([a[2] + lift, a[2].lerp(b[2], 0.19) + lift, a[3] + lift], 0xb35e24);
			let crumb = p + (a[1] - p).xy().vec3(0.) * rng.uniform(1.08..1.18);
			m.bead(crumb, rng.uniform(0.039..0.09), 0.048, 0xe49134, 5);
		}
	}
	// A toasted hollow under each chunk, with a broken, lighter top.
	for i in 0..13 {
		let r = ((i as f32 + 0.5) / 13.).sqrt() * rng.uniform(0.92..1.04);
		let dir = radial(start + i as f32 * 2.40 + rng.uniform(-0.15..0.15));
		let chip = p + dir * r + Z * (0.21 - 0.047 * r * r);
		let size = rng.uniform(0.072..0.146);
		let tip = chip + dir * (size * 0.35) + Z * rng.uniform(0.068..0.122);
		let ring: [_; 6] = std::array::from_fn(|j| {
			let offset = radial(turn(j, 6) + start) * (size * rng.uniform(0.81..1.19));
			[chip + offset * 1.52 - Z * 0.056, chip + offset + Z * 0.025, tip + offset * rng.uniform(0.29..0.73) - Z * 0.019]
		});
		for j in 0..6 {
			let a = ring[j];
			let b = ring[(j + 1) % 6];
			m.quad([a[0], b[0], b[1], a[1]], 0x994622);
			m.quad([a[1], b[1], b[2], a[2]], 0x3c1b1b);
			m.triangle([a[2], b[2], tip], 0x59291e);
		}
	}
}

pub(crate) fn caramel(m: &mut Mesh, seed: u32) {
	let p = X * 0.5;
	for sign in [-1., 1.] {
		m.contact(p + X * (0.46 * sign), 0.84, 0.42);
	}
	furniture::slab(
		m,
		p,
		1.98,
		1.08,
		0.24,
		0.,
		&[
			(-0.05, 0.07, 0x96401b),
			(0.14, 0.018, 0xcb641e),
			(0.99, 0.035, 0xf3922a),
			(1.062, 0., 0xffb335),
			(1.19, 0.039, 0xffd568),
			(1.258, 0.15, 0xf69b24),
		],
	);
	// Soft caramel spilling over the front, with flakes of sea salt.
	let mut rng = urandom::seeded(seed as u64);
	for x in [-0.56, 0.26, 0.54] {
		let h = rng.uniform(0.12..0.27);
		m.bead(p + Vec3(x, 0.472, 1.15 - h), 0.104, h, 0xf49023, 8);
	}
	for i in 0..6 {
		let salt = p + Vec3(i as f32 * 0.25 - 0.64, rng.uniform(-0.26..0.26), 1.277);
		m.bead(salt, rng.uniform(0.037..0.078), 0.036, ICING, 4);
	}
}

pub(crate) fn bonbon(m: &mut Mesh, id: u16) {
	let p = X * 0.5;
	let flavor = ((id - 373) % 20 / 2) as usize;
	m.contact(p, 1.06, 0.51);
	m.lathe(
		p,
		18,
		&[
			(-0.06, 0.67, 0x341925),
			(0.26, 0.85, 0x562336),
			(0.63, 0.872, 0x6a3234),
			(0.88, 0.75, 0x753737),
			(1.04, 0.52, 0x632930),
			(1.11, 0., 0),
		],
	);
	if id >= 413 {
		// The dark truffles have three lines of drizzled icing.
		let color = [0xadf623, 0xff314c, 0x366fff][flavor];
		for stripe in [-1., 0., 1.] {
			let point = |i| {
				let a = i as f32 * PI / 12.;
				let x = 0.436 * stripe + 0.095 * a.cos();
				let r = (1. - x * x).sqrt();
				p + Vec3(x, 0.88 * r * a.cos(), 0.53 + 0.605 * r * a.sin())
			};
			for i in 0..12 {
				m.rod(point(i), point(i + 1), 0.052, color, 5);
			}
		}
	} else {
		let glaze = [0xff51c2, 0xa65aff, 0x3fbcff][flavor];
		m.lathe(p, 16, &[(0.916, 0.764, glaze), (1.074, 0.551, tint(glaze, 1.15)), (1.152, 0., 0)]);
		for i in 0..7 {
			let r = radial(turn(i, 7));
			m.bead(p + r * 0.74 + Z * 0.844, 0.135, 0.18 + 0.066 * (i % 3) as f32, glaze, 8);
		}
		m.bead(p + Z * 1.26, 0.21, 0.21, 0xf62040, 10);
		m.bead(p + Vec3(-0.069, 0.125, 1.393), 0.046, 0.037, 0xffdddf, 6);
	}
}

#[test]
fn floating_cookie_has_a_submerged_rim_and_raised_candies() {
	let mut radius = 0f32;
	let mut bottom = 0f32;
	let mut top = 0f32;
	for face in &FLOATING_COOKIE.triangles {
		let [a, b, c] = face.map(|v| v.pos);
		assert!((b - a).cross(c - a).len_sqr() > 0.);
		for v in face {
			radius = radius.max(v.pos.xy().len());
			bottom = bottom.min(v.pos.z);
			top = top.max(v.pos.z);
			if v.finish == Finish::Candy {
				assert!((v.normal.len_sqr() - 1.).abs() < 0.001);
			}
		}
	}
	// The platform spans 80 source pixels, with a little crust beyond it.
	assert!((1.25..1.34).contains(&radius));
	assert!(bottom + 0.29 < crate::themes::CHOCOLATE_WATERLINE);
	assert!((0.12..0.18).contains(&top));
}

#[test]
fn cookies_are_buried_at_the_edges_with_a_low_crown() {
	let mut m = Mesh::default();
	for seed in 0..16 {
		m.clear();
		cookie(&mut m, seed);
		let mut top: f32 = 0.;
		let mut buried = false;
		for v in m.triangles.iter().flatten() {
			let radius = (v.pos - Y * 0.5).xy().len();
			assert!(radius < 1.55);
			buried |= radius > 1. && v.pos.z < 0.;
			top = top.max(v.pos.z);
		}
		assert!(buried && (0.23..0.34).contains(&top));
	}
}
