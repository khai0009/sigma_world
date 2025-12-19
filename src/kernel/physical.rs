// src/kernel/physics.rs - IMPROVED VERSION
pub fn update_physics(world: &mut WorldState, dt: f64) {
    use rayon::prelude::*;
    
    // ═══ 1. SPATIAL PARTITIONING ═══
    world.spatial_hash.clear();
    for body in &world.bodies {
        world.spatial_hash.insert(body.id, body.pos, body.radius);
    }
    
    // ═══ 2. BROAD PHASE - Only check nearby pairs ═══
    let collision_pairs = world.spatial_hash.find_potential_collisions();
    
    // ═══ 3. FORCE COMPUTATION (Parallel) ═══
    let forces: Vec<(Vec2, f64)> = world.bodies.par_iter().enumerate().map(|(i, body)| {
        let mut total_force = Vec2::ZERO;
        let mut total_tension = 0.0;
        
        // ── Gravity: CHỈ TỪ CÁC VẬT GẦN (trong spatial hash) ──
        let nearby = world.spatial_hash.query_radius(body.pos, 100.0); // Cutoff distance
        for &other_id in nearby {
            if let Some(other) = world.bodies.iter().find(|b| b.id == other_id) {
                if body.id != other.id {
                    total_force += compute_gravity(body, other, world.kappa_field);
                }
            }
        }
        
        // ── Barnes-Hut cho trọng lực xa ──
        if world.bodies.len() > 1000 {
            let far_field = world.gravity_tree.compute_force(body);
            total_force += far_field;
        }
        
        // ── Collision: CHỈ VỚI CÁC CẶP ĐÃ LỌC ──
        for &(a_id, b_id) in &collision_pairs {
            if body.id == a_id || body.id == b_id {
                let other = world.bodies.iter().find(|b| b.id == (if body.id == a_id { b_id } else { a_id })).unwrap();
                let result = compute_collision(body, other);
                if result.has_collision {
                    total_force += result.force;
                    total_tension += result.tension_a;
                }
            }
        }
        
        (total_force, total_tension)
    }).collect();
    
    // ═══ 4. INTEGRATION ═══
    for (i, body) in world.bodies.iter_mut().enumerate() {
        let (force, tension) = forces[i];
        
        let accel = force / body.mass;
        body.vel += accel * dt;
        body.vel *= 0.98;  // Friction
        body.pos += body.vel * dt;
        
        // Update tension
        body.q3_tension = (body.q3_tension * 0.9 + tension * 0.1).min(body.max_tension);
        
        // Morphology
        if body.q3_tension > body.q2_kappa * 0.5 {
            apply_morph_offset(body);
        }
        
        accumulate_fatigue(body, tension * dt);
    }
}