use crate::gpu::{Batch, rgb};
use cvmath::*;
use shade::*;

shade::TVertex! {
	#[derive(Clone,Copy,Default,dataview::Pod)]
	#[repr(C)]
	struct Vertex {
		#[attrib(name="a_pos")]
		pos:Vec2f,
		#[attrib(name="a_color")]
		color:Vec4f,
		#[attrib(name="a_uv")]
		uv:Vec2f,
		#[attrib(name="a_frame_x")]
		frame_x:[u16;2],
	}
}

pub struct Ui {
	pub size: Vec2i,
	scale: f32,
	vertices: Vec<Vertex>,
}
impl Ui {
	pub fn new(screen: Vec2i) -> Self {
		let scale = ((screen.x.min(screen.y) as f32 / 255.).round() as i32).max(1);
		Self { size: screen / scale, scale: scale as f32, vertices: Vec::new() }
	}
	/// Reserve a margin around intermission graphics even on narrow displays.
	pub fn intermission(screen: Vec2i) -> Self {
		let fit = (screen.x as f32 / 312.).min(screen.y as f32 / 228.);
		let scale = if fit >= 1. { fit.floor() } else { fit };
		Self { size: (screen.cast::<f32>() / scale).cast(), scale, vertices: Vec::new() }
	}

	pub fn sprite(&mut self, cx: i32, cy: i32, rect: [u32; 4]) {
		self.scaled_sprite(Vec2i(cx, cy).cast(), rect, 1., None);
	}

	pub fn scaled_sprite(&mut self, center: Vec2f, rect: [u32; 4], factor: f32, silhouette: Option<u32>) {
		let [x, y, w, h] = rect.map(|n| n as i32);
		let vertex = |u, v| Vertex {
			pos: (center + Vec2i(u - w / 2, v - h / 2).cast::<f32>() * factor) * self.scale,
			uv: Vec2i(x + u, y + v).cast(),
			frame_x: [x as u16, (x + w) as u16],
			color: silhouette.map_or(Vec4f::dup(1.), |c| rgb(c).vec4(0.)),
		};
		let (a, b, c, d) = (vertex(0, 0), vertex(w, 0), vertex(w, h), vertex(0, h));
		self.vertices.extend([a, b, c, a, c, d]);
	}
	pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
		let alpha = (color >> 24) as u8;
		let color = rgb(color).vec4(if alpha == 0 { 1. } else { alpha as f32 / 255. });
		let v = |x: i32, y: i32| Vertex {
			pos: Vec2f(x as f32, y as f32) * self.scale,
			color,
			uv: Vec2f::dup(-1.),
			frame_x: [0; 2],
		};
		let (a, b, c, d) = (v(x, y), v(x + w, y), v(x + w, y + h), v(x, y + h));
		self.vertices.extend([a, b, c, a, c, d]);
	}
	/// Balloons share a bottom-right tail in the atlas. Anchor that tail to
	/// the projected head, at integer pixel scale even in a portrait view.
	pub fn speech(&mut self, head: Vec2f, line: thcore::Speech) {
		let [x, y, w, h] = crate::sprites::Sprite::Speech.rect(0, 0, line as usize, false).map(|v| v as f32);
		let screen = Vec2f(self.size.x as f32, self.size.y as f32) * self.scale;
		let scale = (screen.y / 340.).round().min((screen.x / 280.).floor()).max(1.);
		let right = head.x.round();
		let bottom = head.y.round() - 3.;
		let vertex = |u, v| Vertex {
			pos: Vec2f(right - (w - u) * scale, bottom - (h - v) * scale),
			uv: Vec2f(x + u, y + v),
			frame_x: [x as u16, (x + w) as u16],
			color: Vec4f::dup(1.),
		};
		let (a, b, c, d) = (vertex(0., 0.), vertex(w, 0.), vertex(w, h), vertex(0., h));
		self.vertices.extend([a, b, c, a, c, d]);
	}
	pub fn cursor(&mut self, point: Vec2f) {
		let (x, y) = ((point.x / self.scale).round() as i32, (point.y / self.scale).round() as i32);
		for i in [-1, 1] {
			self.rect(x + i * 5 - 2, y - 1, 5, 3, 0x231833);
			self.rect(x - 1, y + i * 5 - 2, 3, 5, 0x231833);
			self.rect(x + i * 5 - 1, y, 3, 1, 0xfff7db);
			self.rect(x, y + i * 5 - 1, 1, 3, 0xfff7db);
		}
		self.rect(x, y, 1, 1, 0xffcb38);
	}
	pub fn target(&self, origin: Vec2f, point: Vec2f) -> Option<Vec2f> {
		let p = point / self.scale;
		(p.x < 8. || p.y < 8. || p.x > self.size.x as f32 - 8. || p.y > self.size.y as f32 - 8.).then_some(point - origin)
	}
	pub fn render(&self, pass: &mut RenderPass<'_>, shader: &dyn ShaderProgram, screen: Vec2i, atlas: &dyn Texture2D) {
		let batch = Batch::new(pass.graphics(), &self.vertices, BufferUsage::Stream);
		let uniforms = UniformFn(|set| {
			set.value("u_size", &Vec2f(screen.x as f32, screen.y as f32));
			set.value("u_atlas", atlas);
		});
		batch.draw(pass, shader, &[&uniforms], false, BlendMode::Alpha);
	}
}

#[test]
fn speech_tail_follows_the_player_even_under_the_hud() {
	let mut ui = Ui::new(Vec2i(720, 720));
	for head in [Vec2f(180., 110.), Vec2f(360., 230.)] {
		ui.vertices.clear();
		ui.speech(head, thcore::Speech::Food);
		assert_eq!(ui.vertices[2].pos, head - Vec2f::Y * 3.);
	}
}
