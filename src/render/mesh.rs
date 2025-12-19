// src/render/mesh.rs
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuVertex {
    pub position: [f32; 2],
    pub stress: f32,
    pub omega: f32,
    pub consciousness: f32,
    pub structure: f32,
}

impl TopoBody {
    pub fn to_gpu_mesh(&self) -> Vec<GpuVertex> {
        // Generate circle vertices
        let segments = 16;
        let mut vertices = Vec::new();
        
        for i in 0..segments {
            let angle = (i as f32 / segments as f32) * std::f32::consts::TAU;
            let x = self.pos.x as f32 + angle.cos() * self.radius as f32;
            let y = self.pos.y as f32 + angle.sin() * self.radius as f32;
            
            vertices.push(GpuVertex {
                position: [x, y],
                stress: self.q3_tension as f32,
                omega: self.q1_omega as f32,
                consciousness: self.q4_consciousness as f32,
                structure: self.q5_structure as f32,
            });
        }
        
        vertices
    }
}