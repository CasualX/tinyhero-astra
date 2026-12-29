//! Sloped banks for rivers, chocolate and tar. The endpoints are
//! shared with the land and water tiles, including across chunk seams.
use super::*;
use thcore::Bank;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Shore {
	River,
	Tar,
	Chocolate,
}

impl Geometry {
	pub(super) fn bank(&mut self, a: Bank, b: Bank, z: f32, kind: Shore) {
		let mut rng = urandom::seeded((u64::from(a.wet.x.to_bits()) << 32) | u64::from(a.wet.y.to_bits()));
		let profile = |t, rise| {
			let outer = a.dry.lerp(b.dry, t);
			let inner = a.wet.lerp(b.wet, t);
			[
				outer.vec3(0.),
				outer.lerp(inner, 0.32).vec3(rise),
				outer.lerp(inner, 0.83).vec3(z * 0.6 + rise * 0.4),
				inner.vec3(z),
			]
		};
		let colors = match kind {
			Shore::Tar => [0xad6029, 0x693027, 0x2a1423],
			Shore::River => [0xd6843f, 0xf6b866, 0xbf7945],
			Shore::Chocolate => [0x93bd38, 0xe9a456, 0x994522],
		};
		let mut prev = profile(0., 0.035);
		for t in [0.27, 0.64, 1.] {
			let next = profile(t, if t == 1. { 0.035 } else { rng.uniform(0.012..0.085) });
			for (i, c) in colors.iter().enumerate() {
				self.tile([prev[i], next[i], next[i + 1], prev[i + 1]], Surface::Bank, rgb(*c), [0.; 4]);
			}
			prev = next;
		}
		// Tar droplets belong to the slow tiles, not every stretch of bank.
		if kind == Shore::Tar {
			return;
		}
		let mut m = models::Mesh::default();
		let axis = b.dry - a.dry;
		let out = Vec2f(axis.y, -axis.x).norm();
		let dry = a.dry.lerp(b.dry, rng.uniform(0.2..0.8));
		if kind == Shore::Chocolate {
			// Crumbs of biscuit and chocolate at the rolled grass edge.
			if rng.chance(0.27) {
				for i in 0..3 {
					let pos = axis * rng.uniform(-0.15..0.15) + out * rng.uniform(0.02..0.19);
					let r = rng.uniform(0.044..0.118);
					m.bead(pos.vec3(0.), r, r * 0.85, [0xe8a551, 0xffcf77, 0x743420][i], 5);
				}
				self.place(&m, dry.vec3(0.), 0., 1.);
			}
		} else if rng.chance(0.14) {
			// Clumps of two-tone blades along the sunlit bank.
			for i in 0..9 {
				let angle = i as f32 * 2.4;
				let (s, c) = angle.sin_cos();
				let ray = Vec3f(s, c, 0.);
				let base = ray * rng.uniform(0.01..0.16);
				let side = Vec3f(c, -s, 0.) * 0.042;
				let high = Vec3f::Z * rng.uniform(0.26..0.67);
				let tip = base + ray * 0.23 + high;
				let mid = base + high * 0.62 + ray * 0.07;
				m.quad([base - side, base + side, mid + side, mid - side], 0x508131);
				m.triangle([mid - side, mid + side, tip], if i % 2 == 0 { 0xb2d83c } else { 0x89b732 });
			}
			self.place(&m, (dry + out * 0.12).vec3(-0.02), 0., 1.);
		} else if rng.chance(0.32) {
			let colors = [0x784138, 0xa86442, 0xd78e58, 0xf3bd81];
			for i in 0..3 {
				let r = rng.uniform(0.09..0.19) * (1. - i as f32 * 0.24);
				let pos = axis * (0.18 * (i as f32 - 1.)) + out * rng.uniform(0.01..0.25);
				let size = Vec3f(1., 0.76, 0.61) * r;
				models::jurassic::boulder(&mut m, pos.vec3(0.), size, rng.uniform(0.0..std::f32::consts::TAU), colors);
			}
			self.place(&m, dry.vec3(0.), 0., 1.);
		}
	}
}
