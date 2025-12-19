pub mod forces {
    use super::math::Vec2;
    use super::topo_body::TopoBody;
    use super::config::*;
    
    /// Gravity: F = -Ω · ∇κ
    pub fn compute_gravity(a: &TopoBody, b: &TopoBody, kappa_field: f64) -> Vec2 {
        let r = b.pos - a.pos;
        let dist = r.length().max(0.1);
        
        let force_mag = G_TOPO * a.q1_omega * b.q1_omega * kappa_field / (dist * dist);
        r.normalize() * force_mag
    }
    
    /// Electromagnetic: Chirality interaction
    pub fn compute_em_force(a: &TopoBody, b: &TopoBody) -> Vec2 {
        let r = b.pos - a.pos;
        let dist = r.length().max(0.1);
        
        // Spin alignment check
        let spin_a = a.rot.sin();
        let spin_b = b.rot.sin();
        let chirality = spin_a * spin_b;
        
        let force_mag = chirality * Z0 / (dist * dist);
        r.normalize() * force_mag
    }
    
    /// Strong force: Knot confinement (short range)
    pub fn compute_strong_force(a: &TopoBody, b: &TopoBody) -> Vec2 {
        let r = b.pos - a.pos;
        let dist = r.length();
        
        // Only active at very short range (< 2 * radius)
        if dist > (a.radius + b.radius) * 2.0 {
            return Vec2::ZERO;
        }
        
        // Attractive force to prevent unraveling
        let confinement_strength = 1000.0;
        let force_mag = -confinement_strength * (a.q1_omega + b.q1_omega) / (dist + 1.0);
        
        r.normalize() * force_mag
    }
    
    /// Weak force: Structure transition (topology change)
    pub fn compute_weak_force(body: &mut TopoBody) -> f64 {
        // Returns structure change rate
        // Positive = knot tightening, Negative = unraveling
        
        if body.q3_tension > body.max_tension * 0.8 {
            // High tension → unraveling
            -LAMBDA * body.q3_tension / body.max_tension
        } else if body.q3_tension < body.max_tension * 0.2 && body.q7_fatigue < 20.0 {
            // Low tension + low fatigue → self-repair
            LAMBDA * 0.1
        } else {
            0.0
        }
    }
}