// src/render/color.rs
pub fn compute_color(body: &TopoBody) -> [f32; 3] {
    let base = [0.5, 0.5, 0.5];
    
    // Glow khi stress cao
    let glow = if body.q3_tension > 80.0 {
        let intensity = (body.q3_tension - 80.0) / 20.0;
        [intensity, intensity * 0.5, 0.0] // Red-orange glow
    } else {
        [0.0, 0.0, 0.0]
    };
    
    // Scattering (opacity) based on Ω
    let alpha = 1.0 / body.q1_omega;
    
    [base[0] + glow[0], base[1] + glow[1], base[2] + glow[2]]
}