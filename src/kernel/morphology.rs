// src/kernel/morphology.rs
pub fn apply_morph_offset(body: &mut TopoBody, tension: f64) {
    if tension > body.q2_kappa * 0.5 {
        // Dịch chuyển để giảm stress
        let offset = (tension / body.q2_kappa) * 0.1;
        body.radius += offset;
        body.q3_tension -= offset * 10.0;
    }
}

pub fn accumulate_fatigue(body: &mut TopoBody, collision_energy: f64) {
    // q7 tích lũy theo thời gian
    body.q7_fatigue += collision_energy * 0.01;
    
    // Check breaking point
    if body.q3_tension > body.q1_omega * body.q2_kappa {
        // Knot unraveling → object breaks
        body.q5_structure -= 1.0;
    }
}