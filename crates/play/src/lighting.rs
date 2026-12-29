//! Lighting for the playable sets, in the same display-space palette as the artwork.
//! The store aisle and miniature tour have their own studio lights.
use cvmath::*;
use thcore::WORLD_COUNT;

pub(crate) struct LightingProfile {
	/// Horizontal displacement of the cast shadow per tile of height.
	pub slope: Vec2f,
	/// Shadow filter radius in texels on the sun depth map.
	pub softness: f32,
	pub ambient: Vec3f,
	pub direct: Vec3f,
	pub lamp: Vec3f,
	/// Distant fog color and maximum opacity.
	pub mist: Vec4f,
	pub saturation: f32,
	pub bloom: f32,
}

pub(crate) const LIGHTING: [LightingProfile; WORLD_COUNT] = [
	// Late sunlight under the jungle canopy.
	LightingProfile {
		slope: Vec2f(1.14, 0.69),
		softness: 1.55,
		ambient: Vec3f(0.46, 0.54, 0.56),
		direct: Vec3f(0.94, 0.66, 0.36),
		lamp: Vec3f(0.52, 0.25, 0.06),
		mist: Vec4f(0.98, 0.73, 0.41, 0.29),
		saturation: 0.97,
		bloom: 0.92,
	},
	// A broad soft light over the confectionery.
	LightingProfile {
		slope: Vec2f(0.55, 0.37),
		softness: 2.,
		ambient: Vec3f(0.74, 0.65, 0.78),
		direct: Vec3f(0.46, 0.46, 0.34),
		lamp: Vec3f(0.74, 0.33, 0.26),
		mist: Vec4f(1., 0.75, 0.86, 0.38),
		saturation: 0.86,
		bloom: 1.,
	},
	// Fairy Tale Trail at twilight.
	LightingProfile {
		slope: Vec2f(0.74, 0.52),
		softness: 1.37216,
		ambient: Vec3f(0.27, 0.26, 0.49),
		direct: Vec3f(0.32, 0.43, 0.61),
		lamp: Vec3f(1.48, 0.67, 0.14),
		mist: Vec4f(0.62, 0.39, 0.79, 0.34),
		saturation: 0.91,
		bloom: 1.,
	},
	// Warm overhead rig with burgundy fill between the moving pools.
	LightingProfile {
		slope: Vec2f(0.26, 0.32),
		softness: 1.9,
		ambient: Vec3f(0.49, 0.27, 0.43),
		direct: Vec3f(0.39, 0.39, 0.25),
		lamp: Vec3f(0.78, 0.28, 0.08),
		mist: Vec4f(0.69, 0.28, 0.45, 0.26),
		saturation: 0.97,
		bloom: 0.95,
	},
	// Games Gallery under the ultraviolet house lights. Pink and cyan
	// fixtures contribute the rest of the light in gallery_light.glsl.
	LightingProfile {
		slope: Vec2f(-0.49, 0.43),
		softness: 1.48,
		ambient: Vec3f(0.31, 0.28, 0.52),
		direct: Vec3f(0.36, 0.39, 0.36),
		lamp: Vec3f(1.05, 0.10, 0.83),
		mist: Vec4f(0.24, 0.17, 0.60, 0.35),
		saturation: 1.,
		bloom: 1.12,
	},
];
