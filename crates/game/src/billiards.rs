//! The cushion noses and pocket lips are shared by rendering and ball motion.
//! Players still use the tile openings to reach the original teleports.
use super::*;

#[derive(Clone, Copy)]
pub struct PoolTable {
	pub lo: Vec2f,
	pub hi: Vec2f,
}

impl PoolTable {
	pub const LIP_RADIUS: f32 = 1.056;
	pub const LIP_HEIGHT: f32 = 0.048;

	pub fn clearance(self, p: Vec2f) -> f32 {
		let d = (p - self.lo).min(self.hi - p);
		d.x.min(d.y)
	}

	pub fn pockets(self) -> [Vec2f; 6] {
		let middle = (self.lo.x + self.hi.x) * 0.5;
		[
			self.lo,
			Vec2f(middle, self.lo.y),
			Vec2f(self.hi.x, self.lo.y),
			Vec2f(self.lo.x, self.hi.y),
			Vec2f(middle, self.hi.y),
			self.hi,
		]
	}
}

impl Scenery {
	pub(super) fn billiards(tiles: &[u16], width: usize) -> Self {
		let mut scenery = Self::default();
		// Read intact corners. Letter blocks and bumper walls can replace
		// stretches of the rails between them.
		for (i, &tile) in tiles.iter().enumerate() {
			if tile & 0x7ff != 321 {
				continue;
			}
			let (x, y) = (i % width, i / width);
			let Some(right) = tiles[i..i + width - x].iter().position(|v| v & 0x7ff == 334) else { continue };
			let Some(bottom) = tiles[i..].iter().step_by(width).position(|v| v & 0x7ff == 501) else { continue };
			if right < 8 || bottom < 8 || tiles[i + bottom * width + right] & 0x7ff != 514 {
				continue;
			}
			scenery.tables.push(PoolTable {
				lo: Vec2f((x + 2) as f32, (y + 2) as f32),
				hi: Vec2f((x + right - 1) as f32, (y + bottom - 1) as f32),
			});
		}
		scenery
	}
}
