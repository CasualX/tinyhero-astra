//! Disc collision with closed, solid scenery outlines in tile coordinates.
use cvmath::{Capsule2, HitSide, Interval, Ray2, Trace2, Vec2d, Vec2f};
use std::collections::BTreeMap;

#[derive(Debug, Copy, Clone)]
struct Edge {
	a: Vec2d,
	b: Vec2d,
	polygon: usize,
}

impl Edge {
	// Sweeping a disc past an edge equals casting its center against a
	// capsule, including the two rounded endpoints.
	fn contact(self, ray: &Ray2<f64>, radius: f64) -> Option<(f64, Vec2d)> {
		let axis = self.b - self.a;
		let relative = ray.origin - self.a;
		let offset = relative - relative.project_sat(axis);
		let (distance, normal) = if offset.len_sqr() <= radius * radius {
			// A spawn or a rounded previous result can already touch the wall.
			let normal = if offset == Vec2d::ZERO { axis.ccw().norm() } else { offset.norm() };
			(0., normal)
		} else {
			let hit = Capsule2(self.a, axis, radius).trace(ray)?;
			if hit.side != HitSide::Entry {
				return None;
			}
			(hit.distance.max(0.), hit.normal)
		};
		// Allow separating and tangential motion.
		(ray.direction.dot(normal) < -1e-8).then_some((distance, normal))
	}
}

// Both horizontal parity rays and short actor steps touch very few rows.
// Insertion order keeps the edges of each outline together within a row.
#[derive(Debug, Default)]
pub struct Contours {
	rows: BTreeMap<i32, Vec<Edge>>,
	polygons: usize,
}

fn row(y: f64) -> i32 {
	y.floor() as i32
}

impl Contours {
	pub fn is_empty(&self) -> bool {
		self.rows.is_empty()
	}

	/// Either winding is valid. The closing edge is implicit.
	pub fn add(&mut self, outline: &[Vec2f]) {
		if outline.len() < 3 {
			return;
		}
		// Normalize winding for actors that start exactly on the edge and
		// have no radial normal. Positive area is clockwise in map space.
		let area = outline.windows(2).map(|w| (w[0] - outline[0]).cross(w[1] - outline[0])).sum::<f32>();
		let mut a = outline[outline.len() - 1].cast::<f64>();
		for &point in outline {
			let b = point.cast::<f64>();
			if a != b {
				let (a, b) = if area < 0. { (b, a) } else { (a, b) };
				let edge = Edge { a, b, polygon: self.polygons };
				for y in row(a.y.min(b.y))..=row(a.y.max(b.y)) {
					self.rows.entry(y).or_default().push(edge);
				}
			}
			a = b;
		}
		self.polygons += 1;
	}

	/// A point on the boundary or inside any individual outline is solid.
	pub fn contains(&self, p: Vec2f) -> bool {
		let p = p.cast::<f64>();
		let Some(edges) = self.rows.get(&row(p.y)) else { return false };
		let mut polygon = 0;
		let mut inside = false;
		for &Edge { a, b, polygon: id } in edges {
			if id != polygon {
				if inside {
					return true;
				}
				polygon = id;
			}
			let side = (b - a).cross(p - a);
			if side == 0. && (p - a).dot(p - b) <= 0. {
				return true;
			}
			// A half-open Y interval counts a shared vertex just once.
			if (a.y > p.y) != (b.y > p.y) && (side > 0.) == (b.y > a.y) {
				inside = !inside;
			}
		}
		inside
	}

	/// Move to first contact, then sweep the remaining tangent motion. A
	/// bounded number of contacts also handles pockets between angled walls.
	pub fn slide(&self, from: Vec2f, step: Vec2f, r: f32) -> Vec2f {
		if self.rows.is_empty() {
			return from + step;
		}
		let mut p = from.cast::<f64>();
		let mut motion = step.cast::<f64>();
		let radius = f64::from(r);
		for _ in 0..4 {
			let (dir, length) = motion.norm_len();
			if length < 1e-9 {
				break;
			}
			let mut ray = Ray2(p, dir, Interval(-1e-9, length));
			let mut normal = Vec2d::ZERO;
			let end = p + motion;
			let lo = p.min(end) - Vec2d::dup(radius);
			let hi = p.max(end) + Vec2d::dup(radius);
			for (&y, edges) in self.rows.range(row(lo.y)..=row(hi.y)) {
				for &edge in edges {
					let Edge { a, b, .. } = edge;
					// Visit long edges only in their first overlapping row.
					if y > row(lo.y) && a.y.min(b.y) < f64::from(y) {
						continue;
					}
					if a.x.min(b.x) > hi.x || a.x.max(b.x) < lo.x {
						continue;
					}
					if let Some((distance, n)) = edge.contact(&ray, radius) {
						ray.distance.max = distance;
						normal = n;
					}
				}
			}
			p = ray.at(ray.distance.max);
			if normal == Vec2d::ZERO {
				break;
			}
			motion = (dir - normal * dir.dot(normal)) * (length - ray.distance.max);
		}
		p.cast()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn close(p: Vec2f, q: Vec2f) {
		assert!(p.distance(q) < 0.0001, "{p:?} expected {q:?}");
	}

	#[test]
	fn concave_and_overlapping_solids() {
		let mut c = Contours::default();
		c.add(&[Vec2f(0., 0.), Vec2f(0., 4.), Vec2f(1., 4.), Vec2f(1., 1.), Vec2f(4., 1.), Vec2f(4., 0.)]);
		assert!(!c.contains(Vec2f(2., 2.)));
		assert!(c.contains(Vec2f(1., 2.)));
		assert!(c.contains(Vec2f(4., 1.)));
		close(c.slide(Vec2f(3., 4.), Vec2f(-4., -4.), 0.25), Vec2f(1.25, 1.25));
		c.add(&[Vec2f(-1., 0.), Vec2f(3., 0.), Vec2f(0., 3.)]);
		assert!(c.contains(Vec2f(0.5, 0.5)));
		assert!(!c.contains(Vec2f(-2., 0.5)));
	}

	#[test]
	fn fast_sweep_hits_face_and_round_corner() {
		let mut c = Contours::default();
		c.add(&[Vec2f(0., 0.), Vec2f(0.1, 0.), Vec2f(0.1, 4.), Vec2f(0., 4.)]);
		close(c.slide(Vec2f(-150., 2.), Vec2f(300., 0.), 0.35), Vec2f(-0.35, 2.));
		close(c.slide(Vec2f::dup(-10.), Vec2f::dup(20.), 0.5), Vec2f::dup(-0.5 / 2f32.sqrt()));
		close(c.slide(Vec2f(-1., -0.5), Vec2f(2., 0.), 0.5), Vec2f(1., -0.5));
	}

	#[test]
	fn diagonal_slide_in_both_directions_and_windings() {
		let mut points = [Vec2f(-5., -5.), Vec2f(5., 5.), Vec2f(-5., 5.)];
		for _ in 0..2 {
			let mut c = Contours::default();
			c.add(&points);
			let n = Vec2f(1., -1.).norm();
			let tangent = Vec2f(1., 1.).norm();
			close(c.slide(Vec2f::ZERO, -n, 0.5), Vec2f::ZERO);
			close(c.slide(Vec2f::ZERO, n, 0.5), n);
			for along in [tangent, -tangent] {
				let p = c.slide(n * 2., along - n * 3., 0.5);
				close(p, n * 0.5 + along);
				close(c.slide(p, along - n, 0.5), n * 0.5 + along * 2.);
				close(c.slide(p, n, 0.5), p + n);
			}
			points.reverse();
		}
	}
}
