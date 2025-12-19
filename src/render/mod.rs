// src/render/mod.rs
pub struct TopoRenderPipeline {
    gpu: GpuContext,
    vertex_buffer: Buffer,
    stress_texture: Texture,  // Heatmap cho tension
}

impl TopoRenderPipeline {
    pub fn render_frame(&mut self, bodies: &[TopoBody]) {
        // 1. Convert physics state → GPU format
        let gpu_data: Vec<GpuVertex> = bodies.iter().map(|b| {
            GpuVertex {
                pos: [b.pos.x as f32, b.pos.y as f32],
                stress: b.q3_tension as f32,
                omega: b.q1_omega as f32,
                consciousness: b.q4_consciousness as f32,
            }
        }).collect();
        
        // 2. Upload to GPU
        self.gpu.queue.write_buffer(
            &self.vertex_buffer, 
            0, 
            bytemuck::cast_slice(&gpu_data)
        );
        
        // 3. Draw
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        {
            let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[/* ... */],
                ..Default::default()
            });
            
            render_pass.set_pipeline(&self.pipeline);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.draw(0..gpu_data.len() as u32 * 6, 0..1);  // 6 vertices/circle
        }
        
        self.gpu.queue.submit([encoder.finish()]);
    }
}