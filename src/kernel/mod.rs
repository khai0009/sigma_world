pub mod kernel {
    pub use super::topo_body::*;
    pub use super::forces::*;
    pub use super::collision::*;
    pub use super::math::*;
    pub use super::spatial_hash::*;
    pub use super::config::*;
    
    use std::collections::HashMap;
    
    /// Main physics update function
    pub fn update_physics(
        bodies: &mut [TopoBody],
        spatial_hash: &mut SpatialHash,
        kappa_field: f64,
        dt: f64,
    ) {
        // ═══ 1. REBUILD SPATIAL HASH ═══
        spatial_hash.clear();
        for body in bodies.iter() {
            spatial_hash.insert(body.id, body.pos, body.radius);
        }
        
        // ═══ 2. FIND COLLISION PAIRS ═══
        let pairs = spatial_hash.find_potential_collisions();
        
        // ═══ 3. COMPUTE FORCES ═══
        let mut forces: HashMap<u64, Vec2> = HashMap::new();
        
        // Gravity + EM forces
        for i in 0..bodies.len() {
            let mut total_force = Vec2::ZERO;
            
            // Only compute for active bodies
            if let SleepState::Active = bodies[i].sleep_state {
                // Nearby bodies
                let nearby = spatial_hash.query_radius(bodies[i].pos, 100.0);
                
                for &other_id in &nearby {
                    if let Some(j) = bodies.iter().position(|b| b.id == other_id) {
                        if i != j {
                            total_force = total_force + compute_gravity(&bodies[i], &bodies[j], kappa_field);
                            total_force = total_force + compute_em_force(&bodies[i], &bodies[j]);
                        }
                    }
                }
            }
            
            forces.insert(bodies[i].id, total_force);
        }
        
        // ═══ 4. COLLISION RESOLUTION ═══
        for &(id_a, id_b) in &pairs {
            let idx_a = bodies.iter().position(|b| b.id == id_a);
            let idx_b = bodies.iter().position(|b| b.id == id_b);
            
            if let (Some(i), Some(j)) = (idx_a, idx_b) {
                if let Some(result) = detect_collision(&bodies[i], &bodies[j]) {
                    // Apply collision forces
                    let force_a = forces.get_mut(&id_a).unwrap();
                    *force_a = *force_a + result.force;
                    
                    let force_b = forces.get_mut(&id_b).unwrap();
                    *force_b = *force_b - result.force;
                    
                    // Resolve velocities (need unsafe or split)
                    // Simplified: will be handled in integration
                }
            }
        }
        
        // ═══ 5. INTEGRATION ═══
        for body in bodies.iter_mut() {
            if let SleepState::Active = body.sleep_state {
                let force = forces.get(&body.id).copied().unwrap_or(Vec2::ZERO);
                
                let accel = force / body.mass;
                body.vel = body.vel + accel * dt;
                
                // Friction
                body.vel = body.vel * 0.98;
                
                body.pos = body.pos + body.vel * dt;
                
                // Tension decay
                body.q3_tension *= 0.95;
                
                // Update derived properties
                body.update_derived_properties();
                
                // Age
                body.age += dt;
            }
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::*;
    
    #[test]
    fn test_collision_detection() {
        let a = TopoBody::new(1, 0, Vec2::new(0.0, 0.0));
        let b = TopoBody::new(2, 0, Vec2::new(15.0, 0.0));
        
        let result = collision::detect_collision(&a, &b);
        assert!(result.is_some());
        
        let result = result.unwrap();
        assert!(result.has_collision);
        assert!(result.force.x > 0.0);  // Push apart
    }
    
    #[test]
    fn test_spatial_hash() {
        let mut hash = spatial_hash::SpatialHash::new(50.0);
        
        hash.insert(1, Vec2::new(0.0, 0.0), 10.0);
        hash.insert(2, Vec2::new(30.0, 0.0), 10.0);
        hash.insert(3, Vec2::new(200.0, 0.0), 10.0);
        
        let nearby = hash.query_radius(Vec2::new(0.0, 0.0), 50.0);
        assert!(nearby.contains(&1));
        assert!(nearby.contains(&2));
        assert!(!nearby.contains(&3));  // Too far
    }
}

fn main() {
    println!("Sigma Engine V7 - Phase 1: The Kernel");
    println!("Core physics implementation complete");
}