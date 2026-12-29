//! Map coordinates run east, south, up. The camera looks north and down.
//! One pinhole model drives the GPU, screen markers and cursor rays.
use cvmath::*;
use thcore::{Cover, STOREY, Terrain};

pub const NEAR: f32 = 0.35;
pub const FAR: f32 = 100.;
// Unit vector toward the eye for a 57° downward pitch.
pub const BACK: Vec3f = Vec3f(0., 0.54463905, 0.83867055);
pub const UP: Vec3f = Vec3f(0., -BACK.z, BACK.y);
pub const FOCUS_HEIGHT: f32 = 0.9;

pub struct Camera {
	pub size: Vec2f,
	pub eye: Vec3f,
	pub transform: Mat4f,
	pub center: Vec2f,
	pub extent: Vec2f,
	pub distance: f32,
	slope: Vec2f,
}

impl Camera {
	pub fn new(focus: Vec3f, screen: Vec2i, terrain: &Terrain) -> Self {
		let size = Vec2f(screen.x as f32, screen.y as f32);
		let aspect = size.x / size.y;
		// Pull back on portrait screens instead of inclining the upper
		// rays all the way to the horizon.
		let half_height = 5.8 / aspect.clamp(0.52, 1.);
		let distance = 13.0 * (half_height / 5.8).powf(0.78);
		let slope = Vec2f(aspect, 1.) * (half_height / distance);
		let extent = slope * distance;
		let bounds = Vec2f(terrain.width as f32, terrain.height as f32);

		// The upper ray reaches farther across the floor than the lower one.
		// Split the difference between centering Pete and centering the
		// visible ground, accounting for the current aspect and pitch.
		let offset = BACK * distance;
		let floor_y = |ray: Vec3f| offset.y - (offset.z + FOCUS_HEIGHT) * ray.y / ray.z;
		let north = floor_y(-BACK + UP * slope.y);
		let south = floor_y(-BACK - UP * slope.y);
		let ground_center = (north + south) * 0.5;
		let correction = -ground_center * 0.5;

		// Limit sideways drift near the corner HUD panels and avoid
		// pushing Pete up at the north edge.
		let drift = (extent.x - extent.y).clamp(0., extent.x * 0.40);
		let x = focus.x.max(extent.x * 1.13).min(bounds.x - extent.x * 1.13);
		let x = x.clamp(focus.x - drift, focus.x + drift);
		let y = (focus.y + correction).min(bounds.y - south).max(focus.y - extent.y * 0.52);
		let center = Vec2f(x, y);
		let target = center.vec3(focus.z);
		let eye = target + offset;
		let view = Transform3f::look_at(eye, target, -Vec3f::Y, Hand::LH);
		let projection = Mat4f::perspective(Angle::atan(slope.y) * 2., aspect, NEAR, FAR, (Hand::LH, Clip::NO));
		Self { size, eye, transform: projection * view, center, extent, distance, slope }
	}

	pub fn project(&self, p: Vec3f) -> Vec2f {
		let clip = self.transform * p.vec4(1.);
		// Off-screen objectives behind the camera still point south.
		let ndc = Vec2f(clip.x, -clip.y) / clip.w.max(0.1);
		(ndc + Vec2f::dup(1.)) * self.size * 0.5
	}

	/// Intersect the cursor ray with a parallel copy of the floor at
	/// muzzle height. At a cliff the ray may only hit a vertical face,
	/// in which case stay on the shooter's plane.
	pub fn target(&self, terrain: &Terrain, player: Vec3f, mouse: Vec2f) -> Vec3f {
		const MUZZLE: f32 = 0.78;
		let ndc = (mouse * 2. / self.size - Vec2f::dup(1.)) * self.slope;
		let ray = -BACK + Vec3f::X * ndc.x - UP * ndc.y;
		let hit = |z: f32| self.eye + ray * ((z + MUZZLE - self.eye.z) / ray.z);
		let base = hit(player.z);
		let lower = player.z < STOREY * 0.5;
		if (terrain.floor.height_on(base.xy(), lower) - player.z).abs() < 0.0001 {
			return base;
		}

		// All walkable triangles are flat in X and linear in Y. Test
		// only the cells between the highest and lowest possible hit.
		let near = hit(STOREY).xy();
		let far = hit(-STOREY).xy();
		let lo = near.min(far).max(Vec2f::ZERO);
		let hi = near.max(far).min(Vec2f(terrain.width as f32, terrain.height as f32));
		let mut best = None;
		for y in lo.y.floor() as i32..=hi.y.floor() as i32 {
			for x in lo.x.floor() as i32..=hi.x.floor() as i32 {
				let origin = Vec2f(x as f32, y as f32);
				let patch = terrain.floor.at(origin);
				let below = lower && patch.cover == Cover::Span;
				if !patch.walkable && !below {
					continue;
				}
				let north = if below { 0. } else { patch.north };
				let slope = patch.south - patch.north;
				let t = (north + MUZZLE - self.eye.z + slope * (self.eye.y - origin.y)) / (ray.z - slope * ray.y);
				let p = self.eye + ray * t;
				let uv = p.xy() - origin;
				if (0.0..1.).contains(&uv.x)
					&& (0.0..1.).contains(&uv.y)
					&& best.is_none_or(|q: Vec3f| (p.z - base.z).abs() < (q.z - base.z).abs())
				{
					best = Some(p);
				}
			}
		}
		best.unwrap_or(base)
	}

	/// Conservative horizontal and vertical frustum tests for a sphere.
	pub fn visible(&self, p: Vec3f, r: f32) -> bool {
		let v = p - self.eye;
		let depth = -v.dot(BACK);
		let reach = self.slope * (depth + r) + Vec2f::dup(r);
		depth + r > 0. && v.x.abs() < reach.x && v.dot(UP).abs() < reach.y
	}

	/// Test the most inward corner of the box against each side of the frustum.
	pub fn visible_bounds(&self, bounds: Bounds3f) -> bool {
		let v = bounds.center() - self.eye;
		let half = bounds.size() * 0.5;
		let inside = |n: Vec3f| v.dot(n) + half.dot(n.abs()) >= -0.001;
		let x = -BACK * self.slope.x;
		let y = -BACK * self.slope.y;
		inside(x + Vec3f::X) && inside(x - Vec3f::X) && inside(y + UP) && inside(y - UP)
	}
}
