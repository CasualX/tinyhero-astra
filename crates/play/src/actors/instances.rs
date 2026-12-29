//! Many toys in the Gallery are visible before they start moving. Keep one
//! copy of each resting pose on the GPU and stream just the visible origins.
use super::*;

shade::TVertex! {
	#[derive(Clone, Copy, Default, dataview::Pod)]
	#[repr(C)]
	struct Instance {
		#[attrib(name="a_origin")]
		origin: Vec3f,
	}
}

#[derive(Default)]
pub(super) struct RestPose {
	vertices: Option<Box<dyn VertexBuffer>>,
	contacts: Vec<crate::models::Contact>,
	origins: Vec<Instance>,
}

impl RestPose {
	pub(super) fn place(
		&mut self,
		g: &mut dyn IGraphics,
		mesh: &mut Mesh,
		at: Vec3f,
		forward: Vec2f,
		build: impl FnOnce(&mut Mesh),
	) -> &[crate::models::Contact] {
		if self.vertices.is_none() {
			mesh.clear();
			build(mesh);
			let mut local = Sprites::default();
			local.model(mesh, Vec3f::ZERO, forward, 0.);
			self.vertices = Some(g.vertex_buffer(&local.0, BufferUsage::Static));
			self.contacts.clone_from(&mesh.contacts);
		}
		self.origins.push(Instance { origin: at });
		&self.contacts
	}

	pub(super) fn upload(&mut self, g: &mut dyn IGraphics) -> Option<Instances<'_>> {
		if self.origins.is_empty() {
			return None;
		}
		let origins = g.vertex_buffer(&self.origins, BufferUsage::Stream);
		self.origins.clear();
		Some(Instances { vertices: self.vertices.as_deref()?, origins })
	}
}

pub(super) struct Instances<'a> {
	vertices: &'a dyn VertexBuffer,
	origins: Box<dyn VertexBuffer>,
}

impl Instances<'_> {
	pub(super) fn draw(
		&self,
		pass: &mut RenderPass<'_>,
		shader: &dyn ShaderProgram,
		uniforms: &dyn UniformVisitor,
		silhouette: bool,
	) {
		pass.draw(&DrawArgs {
			vertices: &[
				DrawVertexBuffer { buffer: self.vertices, divisor: VertexDivisor::PerVertex },
				DrawVertexBuffer { buffer: &*self.origins, divisor: VertexDivisor::PerInstance },
			],
			vertex_start: 0,
			vertex_end: self.vertices.len() as u32,
			instances: self.origins.len() as i32,
			shader,
			uniforms: &[uniforms],
			prim_type: PrimType::Triangles,
			depth_test: (!silhouette).then_some(Compare::LessEqual),
			blend_mode: if silhouette { BlendMode::Alpha } else { BlendMode::Solid },
			mask: if silhouette { DrawMask::COLOR } else { DrawMask::COLOR | DrawMask::DEPTH },
			cull_mode: None,
			scissor: None,
		});
	}
}
