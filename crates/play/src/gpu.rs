//! Render pass utilities shared by the diorama and the pixel overlay.
use cvmath::*;
use shade::*;

pub type Program = Box<dyn ShaderProgram>;
pub type Texture = Box<dyn Texture2D>;

pub fn target(g: &mut dyn IGraphics, size: Vec2i, format: TextureFormat) -> Texture {
	let props = if format.is_depth() {
		TextureProps {
			usage: TextureUsage!(SAMPLED | DEPTH_STENCIL_TARGET),
			filter_min: TextureFilter::Nearest,
			filter_mag: TextureFilter::Nearest,
			..Default::default()
		}
	} else {
		TextureProps { usage: TextureUsage!(SAMPLED | COLOR_TARGET), ..Default::default() }
	};
	g.texture2d_create(&Texture2DInfo { width: size.x, height: size.y, format, props })
}

pub struct Batch {
	buffer: Box<dyn VertexBuffer>,
	count: u32,
}

impl Batch {
	pub fn new<T: TVertex>(g: &mut dyn IGraphics, vertices: &[T], usage: BufferUsage) -> Self {
		Self { buffer: g.vertex_buffer(vertices, usage), count: vertices.len() as u32 }
	}

	pub fn draw(
		&self,
		pass: &mut RenderPass<'_>,
		shader: &dyn ShaderProgram,
		uniforms: &[&dyn UniformVisitor],
		depth: bool,
		blend: BlendMode,
	) {
		pass.draw(&DrawArgs {
			scissor: None,
			blend_mode: blend,
			depth_test: depth.then_some(Compare::LessEqual),
			cull_mode: None,
			mask: if depth && matches!(blend, BlendMode::Solid) { DrawMask::COLOR | DrawMask::DEPTH } else { DrawMask::COLOR },
			prim_type: PrimType::Triangles,
			shader,
			uniforms,
			vertices: &[DrawVertexBuffer { buffer: &*self.buffer, divisor: VertexDivisor::PerVertex }],
			vertex_start: 0,
			vertex_end: self.count,
			instances: -1,
		});
	}
}
pub fn rgb(hex: u32) -> Vec3f {
	let [_, r, g, b] = hex.to_be_bytes();
	Vec3f(r as f32, g as f32, b as f32) / 255.
}
