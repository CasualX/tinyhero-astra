//! Hand-placed roof gardens, reading rooms and armouries. The thick
//! castle walls have a single level top, even across stair landings.
use super::*;

#[derive(Clone, Copy)]
enum Piece {
	Armillary,
	Lectern,
	Flowers,
	Topiary,
	Arms,
	Stores,
}

fn roof(t: Tile<'_>) -> Option<Piece> {
	use Piece::*;
	Some(match (t.level.area, t.y) {
		// The royal library. Pair the manuscripts with the stairs
		// and reserve the large star globes for the towers.
		(0, 71) => match t.x {
			105 | 129 => Armillary,
			102 | 108 | 126 | 132 => Flowers,
			_ => return None,
		},
		(0, 87) => match t.x {
			95 | 139 => Arms,
			99 | 135 => Stores,
			105 | 113 | 121 | 129 => Flowers,
			109 | 125 => Topiary,
			117 => Lectern,
			_ => return None,
		},
		(0, 90) if matches!(t.x, 77 | 88 | 146 | 157) => Stores,
		(0, 112) if matches!(t.x, 96 | 131) => Flowers,
		(0, 113) if matches!(t.x, 107 | 125) => Lectern,
		(0, 114) if matches!(t.x, 112 | 158 | 167) => Topiary,
		(0, 133) if t.x == 87 => Topiary,
		(0, 143) if matches!(t.x, 112 | 122) => Armillary,
		(0, 147) => match t.x {
			71 | 91 | 134 | 144 | 164 => Flowers,
			76 | 103 | 157 => Stores,
			88 | 139 | 161 => Arms,
			112 | 122 => Topiary,
			_ => return None,
		},
		(0, 168) if matches!(t.x, 108 | 127) => Lectern,
		(0, 169) if matches!(t.x, 105 | 111 | 124 | 130) => Topiary,
		(0, 170) => match t.x {
			78 | 146 => Arms,
			82 | 150 => Stores,
			88 | 156 => Flowers,
			_ => return None,
		},

		// The hanging gardens. Break the long gallery into bays with
		// a low bed at the midpoint of each pair of clipped trees.
		(1, 14) if matches!(t.x, 207 | 221) => Flowers,
		(1, 14) if t.x == 214 => Armillary,
		(1, 28) if matches!(t.x, 207 | 221) => Topiary,
		(1, 35) => match t.x {
			99 | 109 | 119 | 129 | 139 | 149 => Flowers,
			104 | 114 | 134 | 144 => Topiary,
			124 => Armillary,
			_ => return None,
		},
		(1, 38) if matches!(t.x, 83 | 94 | 154 | 165) => Flowers,
		(1, 64) if t.x == 160 => Lectern,
		(1, 80) if matches!(t.x, 84 | 93) => Topiary,
		(1, 81) if matches!(t.x, 211 | 218) => Topiary,
		(1, 90) if t.x == 79 => Lectern,
		(1, 95) if matches!(t.x, 120 | 127 | 138 | 151 | 167) => Flowers,
		(1, 106) if matches!(t.x, 99 | 110) => Topiary,
		(1, 119) if matches!(t.x, 145 | 166) => Stores,
		(1, 119) if t.x == 161 => Arms,
		(1, 130) if matches!(t.x, 66 | 80) => Flowers,
		(1, 130) if t.x == 73 => Armillary,
		(1, 140) => match t.x {
			88 | 102 | 143 | 158 | 167 => Flowers,
			96 | 151 => Lectern,
			92 | 106 | 147 | 155 | 163 => Topiary,
			_ => return None,
		},
		(1, 162) if matches!(t.x, 108 | 141) => Armillary,
		(1, 163) if matches!(t.x, 105 | 111 | 138 | 144) => Topiary,

		// The island forts. Supplies sit on the inner shoulders of
		// the diagonal walls, away from the turrets on the outside.
		(2, 72) if matches!(t.x, 93 | 100 | 114 | 121) => Topiary,
		(2, 98) if t.x == 131 => Arms,
		(2, 104) if t.x == 73 => Stores,
		(2, 104) if t.x == 83 => Flowers,
		(2, 110) if matches!(t.x, 142 | 150) => Stores,
		(2, 110) if t.x == 146 => Arms,
		(2, 122) if matches!(t.x, 70 | 131) => Flowers,
		(2, 126) if matches!(t.x, 66 | 135) => Stores,
		(2, 130) if matches!(t.x, 62 | 139) => Arms,
		(2, 134) if matches!(t.x, 58 | 143) => Flowers,
		(2, 142) if matches!(t.x, 68 | 75) => Topiary,
		(2, 151) if matches!(t.x, 51 | 150) => Arms,
		(2, 155) if matches!(t.x, 55 | 146) => Stores,
		(2, 159) if matches!(t.x, 59 | 142) => Flowers,
		(2, 173) if matches!(t.x, 89 | 97 | 107 | 115) => Topiary,
		(2, 182) => match t.x {
			118 | 137 => Flowers,
			126 | 133 => Stores,
			130 => Arms,
			_ => return None,
		},
		(2, 190) if matches!(t.x, 58 | 74) => Stores,
		(2, 190) if t.x == 63 => Arms,
		(2, 204) if matches!(t.x, 89 | 97) => Topiary,
		(2, 204) if matches!(t.x, 108 | 114) => Flowers,
		(2, 204) if t.x == 111 => Armillary,
		_ => return None,
	})
}

pub(super) fn furnish(t: Tile<'_>, cap: Vec3f, m: &mut Mesh) {
	match roof(t) {
		Some(Piece::Armillary) => terrace::armillary(m, cap),
		Some(Piece::Lectern) => terrace::lectern(m, cap),
		Some(Piece::Flowers) => terrace::garden(m, cap, t.seed(), false),
		Some(Piece::Topiary) => terrace::garden(m, cap, t.seed(), true),
		Some(Piece::Arms) => terrace::rack(m, cap),
		Some(Piece::Stores) => terrace::stores(m, cap),
		None => {}
	}
}

pub(super) fn inlay(t: Tile<'_>) -> Option<f32> {
	Some(match (t.level.area, t.x, t.y) {
		(0, 118, 102) | (1, 89, 30) | (1, 74, 77) | (2, 111, 197) => 3.12,
		(0, 84, 65)
		| (0, 130, 64)
		| (0, 118, 82)
		| (0, 101, 133)
		| (0, 134, 133)
		| (0, 151, 137)
		| (1, 124, 29)
		| (1, 147, 90)
		| (1, 108, 156)
		| (2, 97, 64)
		| (2, 117, 64) => 2.21,
		(1, 157, 30) | (2, 69, 100) => 1.63,
		(1, 152, 135) => 1.43,
		_ => return None,
	})
}

#[test]
fn terrace_props_stand_on_masonry_and_inlays_stay_on_flat_floors() {
	let maps = include_bytes!("../../../../../assets/mike/maps.bin");
	let mut mesh = Mesh::default();
	for area in 0..thcore::AREAS_PER_WORLD {
		let level = Level::decode(maps, 2, area).unwrap();
		let map = &level.terrain;
		let mut counts = (0, 0);
		for i in 0..map.tiles.len() {
			let t = Tile::new(&level, i % map.width, i / map.width);
			let floor = map.floor.patch(t.x, t.y);
			let cap = roof(t).is_some();
			mesh.clear();
			if cap {
				furnish(t, Z * t.style().height, &mut mesh);
				counts.0 += 1;
			} else if let Some(r) = inlay(t) {
				terrace::compass(&mut mesh, Vec3f::ZERO, r);
				counts.1 += 1;
			} else {
				continue;
			}
			assert!(!mesh.triangles.is_empty());
			for v in mesh.triangles.iter().flatten() {
				let dx = (v.pos.x + 0.5).floor() as i32;
				let dy = (v.pos.y + 0.5).floor() as i32;
				let n = t.neighbor(dx, dy).unwrap();
				let valid = if cap {
					wall(n) && !corner(n) && n.id != 895
				} else {
					let patch = map.floor.patch(n.x, n.y);
					patch.walkable
						&& !patch.is_ramp()
						&& patch.center() == floor.center()
						&& n.style().top == t.style().top
						&& v.pos.z <= 0.05
				};
				assert!(valid, "3-{} at {},{} reaches {},{} (tile {})", area + 1, t.x, t.y, n.x, n.y, n.id);
			}
		}
		assert_eq!(counts, [(56, 7), (57, 7), (43, 4)][area]);
	}
}
