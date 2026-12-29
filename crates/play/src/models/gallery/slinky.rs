//! A single red ribbon winds around two straight ends and a circular bend.
//! The enemy moves at constant speed. Translate the mesh back along its
//! stride so one end stays planted until the other one takes the weight.
use super::*;
use std::sync::LazyLock;

const TURNS: usize = 12;
const WIDTH: f32 = 0.79;
const SIDES: usize = 14;
const RIM: f32 = 0.044;
const WIRE: u32 = 0xff3517;
const EDGE: u32 = 0xff8a38;
const INNER: u32 = 0x96051a;

// Only the bend and pitch change during the stride.
static RAYS: LazyLock<[Vec3f; SIDES]> = LazyLock::new(|| std::array::from_fn(|i| radial(turn(i, SIDES))));

struct Bend {
	foot: f32,
	side: f32,
	leg: f32,
	angle: f32,
}

impl Bend {
	fn new(progress: f32) -> Self {
		// After the halfway point the same curve is wound back up from
		// the opposite end. The radius is half a one-tile stride.
		let side = if progress <= 0.5 { 1. } else { -1. };
		let foot = if side > 0. { -progress } else { 1. - progress };
		let phase = 2. * foot.abs();
		let angle = PI * phase * phase * (3. - 2. * phase);
		let leg = 0.225 + 0.09 * phase + 0.047 * (PI * phase).sin() - 0.04 * (TAU * phase).sin();
		Self { foot, side, leg, angle }
	}

	fn length(&self) -> f32 {
		2. * self.leg + 0.5 * self.angle
	}

	// Arc length selects the center of each winding. Carry the local
	// cross section around the bend, including the hollow inside wall.
	fn frame(&self, distance: f32, ray: Vec3f) -> (Vec3f, Vec3f, Vec3f) {
		let along = distance - self.leg;
		let a = (2. * along).clamp(0., self.angle);
		let straight = along - 0.5 * a;
		let (s, c) = a.sin_cos();
		let tangent = Vec3(s * self.side, 0., c);
		let center = Vec3(self.foot + self.side * (0.5 - 0.5 * c), 0., self.leg + 0.5 * s) + tangent * straight;
		let outward = Vec3(c * ray.x * self.side, ray.y * self.side, -s * ray.x);
		(center, outward, tangent)
	}
}

pub(crate) fn slinky(m: &mut Mesh, progress: f32) {
	let bend = Bend::new(progress);
	let length = bend.length();
	// The first and last turns roll flat against the floor. Ramp the
	// ribbon out of each foot into the even pitch of the open coils.
	let pitch = (length - 2. * RIM) / ((TURNS - 2) as f32 + WIDTH);
	let section = |i: usize| {
		let turn_number = i as f32 / SIDES as f32;
		let end = turn_number.min(TURNS as f32 - turn_number);
		let rise = ((end - 0.6) / 0.4).clamp(0., 1.);
		let near = RIM * rise + pitch * (end - 1.).max(0.);
		let far = near + RIM * (1. - rise) + pitch * WIDTH * rise;
		let (lo, hi) = if i * 2 <= TURNS * SIDES { (near, far) } else { (length - far, length - near) };

		// Sample both edges along the bend so the inside of a turn
		// compresses without piercing the next winding.
		let ray = RAYS[i % SIDES];
		let (a, r, t) = bend.frame(lo, ray);
		let (b, q, u) = bend.frame(hi, ray);
		let bottom = a + r * 0.28;
		let top = b + q * 0.28;
		let vertex = |pos, normal, color| Vertex { normal, finish: Finish::Candy, ..Vertex::new(pos, color) };
		[
			vertex(a + r * 0.196, -r, INNER),
			vertex(a + r * 0.255, (r - t).norm(), EDGE),
			vertex(bottom.lerp(top, 0.24), (r - t * 0.24).norm(), WIRE),
			vertex(top.lerp(bottom, 0.24), (q + u * 0.24).norm(), WIRE),
			vertex(b + q * 0.255, (q + u).norm(), EDGE),
			vertex(b + q * 0.196, -q, INNER),
		]
	};
	let first = section(0);
	let mut a = first;
	for i in 1..=TURNS * SIDES {
		let b = section(i);
		for j in 0..a.len() {
			let k = (j + 1) % a.len();
			m.triangles.push([a[j], b[j], b[k]]);
			m.triangles.push([a[j], b[k], a[k]]);
		}
		a = b;
	}
	// Close the two cut ends of the wire, leaving the center open.
	for j in 1..first.len() - 1 {
		m.triangle([first[0].pos, first[j].pos, first[j + 1].pos], WIRE);
		m.triangle([a[0].pos, a[j + 1].pos, a[j].pos], WIRE);
	}

	let foot = X * bend.foot;
	m.contact(foot, 0.51, 0.86);
	let (tip, _, _) = bend.frame(length, X);
	m.contact(tip, 0.52, 0.82 * (1. - tip.z * 2.2).max(0.));
	let (arch, _, _) = bend.frame(length * 0.5, X);
	m.contact(arch, 0.59, 0.34);
}

#[test]
fn spring_keeps_one_foot_planted_through_the_stride() {
	let mut mesh = Mesh::default();
	for tick in 0..=60 {
		let progress = tick as f32 / 60.;
		mesh.clear();
		slinky(&mut mesh, progress);
		let foot = mesh.contacts[0].center.x + progress;
		assert!((foot - if tick <= 30 { 0. } else { 1. }).abs() < 0.0001);
		let mut height: f32 = 0.;
		for face in &mesh.triangles {
			let [a, b, c] = face.map(|v| v.pos);
			assert!((b - a).cross(c - a).len_sqr() > 0.);
			for p in [a, b, c] {
				assert!(p.z >= -0.0001, "tick {tick}, point {p:?}");
				height = height.max(p.z);
			}
		}
		if tick == 30 {
			assert!(height > 1.);
			assert!((mesh.contacts[1].center.x + progress - 1.).abs() < 0.0001);
		} else if tick == 0 || tick == 60 {
			assert!(height < 0.5);
		}
	}
}

#[test]
fn changing_support_at_full_extension_preserves_the_coil() {
	let rear = Bend::new(0.5);
	let front = Bend { foot: 0.5, side: -1., ..rear };
	for i in 0..=TURNS * SIDES {
		let s = rear.length() * i as f32 / (TURNS * SIDES) as f32;
		let angle = turn(i, SIDES);
		let (a, r, t) = rear.frame(s, radial(angle));
		let (b, q, u) = front.frame(front.length() - s, radial(-angle));
		assert!(a.distance(b) < 0.0001);
		assert!(r.distance(q) < 0.0001);
		assert!(t.distance(-u) < 0.0001);
	}
}
