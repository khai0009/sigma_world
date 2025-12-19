use wgpu::*;

pub struct SigmaRenderer {
    device: Device,
    queue: Queue,
    surface: Surface,
    pipeline: RenderPipeline,
}

impl SigmaRenderer {
    pub fn draw_topo_bodies(&self, bodies: &[TopoBody]) {
        // Upload vertex data
        let vertices: Vec<Vertex> = bodies.iter()
            .flat_map(|b| self.topo_to_mesh(b))
            .collect();
        
        // Draw call
        self.queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
        // ... render pass
    }
    
    fn topo_to_mesh(&self, body: &TopoBody) -> Vec<Vertex> {
        // Convert TopoBody → GPU vertices
        // Color based on q3_tension (stress glow)
        let color = self.stress_to_color(body);
        circle_mesh(body.pos, body.radius, color)
    }
}