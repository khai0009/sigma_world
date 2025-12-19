pub mod collision {
    use super::math::Vec2;
    use super::topo_body::TopoBody;
    
    #[derive(Clone, Copy, Debug, Default)]
    pub struct CollisionResult {
        pub has_collision: bool,
        pub force: Vec2,
        pub tension_a: f64,
        pub tension_b: f64,
        pub contact_point: Vec2,
        pub impact_energy: f64,
    }
    
    pub fn detect_collision(a: &TopoBody, b: &TopoBody) -> Option<CollisionResult> {
        let r = b.pos - a.pos;
        let dist = r.length();
        let overlap = (a.radius + b.radius) - dist;
        
        if overlap <= 0.0 {
            return None;
        }
        
        // Contact point (weighted by mass)
        let t = a.mass / (a.mass + b.mass);
        let contact_point = a.pos + r * t;
        
        // Elastic repulsion
        let stiffness = (a.q2_kappa + b.q2_kappa) / 2.0;
        let force_mag = overlap * stiffness * 1000.0;
        let normal = r.normalize();
        
        // Tension accumulation
        let tension = overlap * overlap * 10.0;
        
        // Impact energy (kinetic)
        let relative_vel = (a.vel - b.vel).length();
        let reduced_mass = (a.mass * b.mass) / (a.mass + b.mass);
        let impact_energy = 0.5 * reduced_mass * relative_vel * relative_vel;
        
        Some(CollisionResult {
            has_collision: true,
            force: normal * force_mag,
            tension_a: tension,
            tension_b: tension,
            contact_point,
            impact_energy,
        })
    }
    
    pub fn resolve_collision(a: &mut TopoBody, b: &mut TopoBody, result: &CollisionResult) {
        // Apply impulse (elastic collision)
        let normal = (b.pos - a.pos).normalize();
        let relative_vel = a.vel - b.vel;
        let vel_along_normal = relative_vel.dot(normal);
        
        // Don't resolve if moving apart
        if vel_along_normal > 0.0 {
            return;
        }
        
        // Coefficient of restitution (bounciness)
        let restitution = 0.8;
        
        let impulse_scalar = -(1.0 + restitution) * vel_along_normal;
        let impulse_scalar = impulse_scalar / (1.0 / a.mass + 1.0 / b.mass);
        
        let impulse = normal * impulse_scalar;
        
        a.vel = a.vel + impulse * (1.0 / a.mass);
        b.vel = b.vel - impulse * (1.0 / b.mass);
        
        // Accumulate tension
        a.q3_tension += result.tension_a;
        b.q3_tension += result.tension_b;
        
        // Fatigue damage
        let damage = result.impact_energy * 0.01;
        a.q7_fatigue += damage;
        b.q7_fatigue += damage;
    }
}
