//! A toy aisle with a mirrored checker floor, scalloped curtains, a
//! suspended bulb marquee and boxed gifts between the display models.
use super::*;

const WHITE: u32 = 0xfff2cf;
const WRAP: [u32; 6] = [0xf74256, 0x983cf5, 0x197cdb, 0x23cd8b, 0xff8521, 0xff428c];

fn marquee(m: &mut Mesh, world: usize) {
	let trim = TRIM[world];
	let p = Vec3(0., 0.92, 5.25);
	for sign in [-1., 1.] {
		let end = p + X * (3.25 * sign);
		m.rod(end, end + Z * 3.6, 0.044, SUN, 8);
		for n in 0..5 {
			m.bead(end + Z * (0.94 + n as f32 * 0.28), 0.073, 0.11, BRASS, 8);
		}
		m.star(p + X * 4.22 * sign + Y * 0.26, 0.53, SUN);
	}
	for (depth, w, h, paint) in [
		(-0.15, 8.35, 1.88, NAVY),
		(0., 8.26, 1.8, BRASS),
		(0.06, 8.18, 1.72, SUN),
		(0.10, 8.09, 1.64, trim),
		(0.14, 7.44, 1.22, NAVY),
	] {
		m.block(p + Y * depth, Vec3(w, 0.14, h), paint);
	}
	for sign in [-1., 1.] {
		for j in -12..=12 {
			let bulb = p + Vec3(j as f32 * 0.311, 0.22, sign * 0.704);
			m.light(1., |m| m.bead(bulb, 0.079, 0.092, if j % 2 == 0 { WHITE } else { LIGHT }, 8));
		}
		for j in -2..=2 {
			let bulb = p + Vec3(sign * 3.88, 0.22, j as f32 * 0.314);
			m.light(1., |m| m.bead(bulb, 0.085, 0.092, WHITE, 8));
		}
	}
	let name = crate::themes::THEMES[world].name;
	let unit = 7.07 / (name.len() * 6 - 1) as f32;
	lettering(m, p + Y * 0.252 - Z * 0.07, name, unit, Y, 0xc54c26);
	m.light(0.45, |m| lettering(m, p + Y * 0.31 + Z * 0.024, name, unit, Y, 0xffed86));
}

fn gift(m: &mut Mesh, p: Vec3f, i: usize) {
	let h = 0.81 + (i % 4) as f32 * 0.09;
	let paint = WRAP[i % 6];
	let ribbon = if i % 3 == 0 { WHITE } else { SUN };
	m.block(p + Z * h * 0.5, Vec3(0.87, 1.07, h), paint);
	m.block(p + Z * h, Vec3(0.94, 1.14, 0.16), tint(paint, 1.25));
	m.block(p + Z * h * 0.5, Vec3(0.95, 0.16, h + 0.19), ribbon);
	m.block(p + Z * h * 0.5, Vec3(0.16, 1.15, h + 0.19), ribbon);
	for dir in [-1., 1.] {
		m.rod(p + Z * (h + 0.13), p + Z * (h + 0.27) + Y * dir * 0.24, 0.088, ribbon, 6);
	}
}

fn shelves(m: &mut Mesh, world: usize, sign: f32) {
	let paint = TRIM[world];
	let mid = Vec3(sign * 5.25, 8.1, 0.);
	m.block(mid + Z * 3.3 + X * sign * 0.78, Vec3(0.16, 10.4, 6.6), tint(paint, 0.4));
	for col in [-5.12, 0., 5.12] {
		m.block(mid + Y * col + Z * 3.3, Vec3(1.54, 0.15, 6.6), tint(paint, 0.68));
	}
	let mut toy = Mesh::default();
	TOYS[world](&mut toy);
	for row in 0..5 {
		let p = mid + Z * (row as f32 * 1.58 + 0.16);
		m.block(p, Vec3(1.7, 10.4, 0.24), paint);
		m.block(p - X * sign * 0.85, Vec3(0.05, 10.4, 0.062), SUN);
		m.light(0.6, |m| m.block(p - X * sign * 0.74 - Z * 0.124, Vec3(0.12, 10., 0.048), LIGHT));
		if row == 4 {
			break;
		}
		for col in 0..6 {
			let j = row * 6 + col;
			let pos = p + Vec3(-sign * 0.18, (col as f32 - 2.5) * 1.69, 0.124);
			if (row + (sign > 0.) as usize) % 2 == 0 && col < 4 {
				place(m, &toy, pos, 1., sign * 1.16);
			} else if (col + row) % 3 == 0 {
				ball(m, pos + Z * 0.56, 0.56);
			} else {
				gift(m, pos, j + world * 5 + (sign > 0.) as usize);
			}
			let tag = pos - X * sign * 0.71 - Z * 0.116;
			m.block(tag, Vec3(0.035, 0.39, 0.185), WHITE);
			for n in -1..=1 {
				m.block(tag + Y * (n as f32 * 0.072) - X * sign * 0.023, Vec3(0.02, 0.035, 0.084), NAVY);
			}
		}
	}
}

fn ball(m: &mut Mesh, p: Vec3f, r: f32) {
	let first = m.triangles.len();
	ellipsoid(m, p, Vec3f::dup(r), 0xffffff, 24, Finish::Paint);
	for (i, slice) in m.triangles[first..].chunks_mut(18).enumerate() {
		for v in slice.iter_mut().flatten() {
			v.color = [0xec274d, SUN, 0x24bebb, WHITE][i % 4];
		}
	}
	m.bead(p + Z * r, r * 0.24, r * 0.058, WHITE, 12);
}

pub(crate) fn aisle(world: usize) -> Mesh {
	let mut m = Mesh::default();
	let trim = TRIM[world];
	plinth(&mut m, world);
	SETS[world](&mut m);
	for v in m.triangles.iter_mut().flatten() {
		v.pos.z += 0.75;
	}
	// Velvet folds with a scalloped proscenium.
	for i in -28..=28 {
		let x = i as f32 * 0.48;
		m.rod(Vec3(x, -3.96, 0.), Vec3(x, -3.96, 9.), 0.344, tint(trim, 0.65), 14);
	}
	for j in -4..=4 {
		let p = Vec3(j as f32 * 2.7, -3.5, 7.6);
		ellipsoid(&mut m, p, Vec3(1.84, 0.68, 1.72), SUN, 16, Finish::Paint);
		ellipsoid(&mut m, p + Z * 0.16 + Y * 0.02, Vec3(1.84, 0.69, 1.72), trim, 16, Finish::Paint);
		m.star(p + Y * 0.71 - Z * 0.91, 0.42, LIGHT);
	}
	m.block(Vec3(0., 5., 8.5), Vec3(30., 22., 0.3), NAVY);
	for sign in [-1., 1.] {
		shelves(&mut m, world, sign);
		for i in 0..3 {
			let p = Vec3(2.42 * sign, 2.4 + i as f32 * 3.6, 8.2);
			m.light(0.8, |m| m.block(p, Vec3(0.29, 3.2, 0.38), WHITE));
		}
	}
	marquee(&mut m, world);
	ball(&mut m, Vec3(-3.74, 3.41, 0.48), 0.48);
	gift(&mut m, Vec3(3.41, 3.68, 0.), world + 1);
	m
}

// The loose toy in each original aisle was different. These sit near
// the lens so there's a second layer of parallax before the big display.
pub(crate) fn floor_toy(world: usize) -> Mesh {
	let mut m = Mesh::default();
	match world {
		0 => miniature(&mut m, O, 0.83, plaza::toy),
		1 => {
			let end = Vec3(0., -0.18, 0.47);
			m.rod(end, end + Vec3(1., 0.93, -0.425), 0.05, WHITE, 12);
			ellipsoid(&mut m, end, Vec3f::dup(0.47), 0x9828f7, 20, Finish::Candy);
			ellipsoid(&mut m, end + Vec3(-0.15, 0.32, 0.29), Vec3(0.096, 0.051, 0.067), 0xffceff, 10, Finish::Candy);
		}
		2 => {
			for h in [0.045, 0.41] {
				m.block(Z * h, Vec3(1.95, 1.49, 0.09), 0x962939);
				m.block(Z * (h + 0.026), Vec3(1.915, 1.46, 0.054), SUN);
			}
			m.block(Z * 0.22, Vec3(1.84, 1.38, 0.31), WHITE);
			for i in 0..5 {
				m.block(Z * (0.104 + 0.061 * i as f32), Vec3(1.85, 1.39, 0.012), 0xdea269);
			}
			m.rod(Vec3(-0.88, -0.746, 0.226), Vec3(-0.88, 0.746, 0.226), 0.22, 0x7d2838, 18);
			for side in [-1., 1.] {
				m.rod(Vec3(-0.88, side * 0.49, 0.226), Vec3(-0.88, side * 0.57, 0.226), 0.23, SUN, 18);
			}
			m.block(Vec3(0.54, 0.86, 0.21), Vec3(0.18, 0.39, 0.03), 0xf21a3a);
			m.block(Vec3(0., 0., 0.46), Vec3(1.54, 1.28, 0.03), 0x76223a);
			lettering(&mut m, Vec3(0., -0.2, 0.49), "THE FROG", 0.029, Z, LIGHT);
			lettering(&mut m, Vec3(0., 0.19, 0.49), "PRINCE", 0.038, Z, SUN);
		}
		3 => miniature(&mut m, O, 0.86, |m| circus::magic_hat(m, 0.)),
		_ => gallery::spinning_top(&mut m),
	}
	m
}

pub(crate) fn toy_pose(world: usize, time: f32) -> (Vec3f, f32) {
	match world {
		0 => (Vec3(-2.56 + time * 0.49, 5.92, 0.09 * (time * 6.).sin().abs()), -0.87 + 0.09 * (time * 6.).cos()),
		1 => (Vec3(1.12, 6.12, 0.), 1.61),
		2 => (Vec3(-1.48, 6.12, 0.), 0.32),
		3 => (Vec3(-1.67, 5.77, 0.), -0.51),
		_ => (Vec3(1.55 * (time * 0.94).sin(), 6. + (time * 0.94).cos() * 0.43, 0.), time * 5.7),
	}
}
