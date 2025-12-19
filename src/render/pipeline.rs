// src/render/pipeline.rs
pub struct TopoRenderPipeline {
    gpu: GpuContext,
    instance_buffer: Buffer,
    base_mesh: Vec<Vertex>,  // 1 circle mesh
}

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct InstanceData {
    position: [f32; 2],
    scale: f32,
    stress: f32,
    omega: f32,
    consciousness: f32,
}

impl TopoRenderPipeline {
    pub fn render_frame(&mut self, bodies: &[TopoBody]) {
        // ═══ 1. BUILD INSTANCE DATA ═══
        let instances: Vec<InstanceData> = bodies.iter().map(|b| {
            InstanceData {
                position: [b.pos.x as f32, b.pos.y as f32],
                scale: b.radius as f32,
                stress: b.q3_tension as f32,
                omega: b.q1_omega as f32,
                consciousness: b.q4_consciousness as f32,
            }
        }).collect();
        
        // ═══ 2. UPLOAD 1 LẦN ═══
        self.gpu.queue.write_buffer(
            &self.instance_buffer,
            0,
            bytemuck::cast_slice(&instances),
        );
        
        // ═══ 3. DRAW INSTANCED ═══
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(/* ... */);
            pass.set_pipeline(&self.pipeline);
            pass.set_vertex_buffer(0, self.base_mesh_buffer.slice(..));  // Circle mesh
            pass.set_vertex_buffer(1, self.instance_buffer.slice(..));   // Instance data
            pass.draw(0..self.base_mesh.len() as u32, 0..instances.len() as u32);
        }
        
        self.gpu.queue.submit([encoder.finish()]);
    }
}