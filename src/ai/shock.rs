// src/ai/shock.rs
pub fn apply_structural_shock(body: &mut TopoBody, structure_damage: f64) {
    // When structure is damaged, consciousness suffers 10x
    let consciousness_damage = structure_damage * 10.0;
    body.q4_consciousness -= consciousness_damage;
    
    if body.q4_consciousness <= 0.0 {
        // Death event
        body.q4_consciousness = 0.0;
        println!("Entity {} died (consciousness dispersed)", body.id);
        
        // Log to DB
        // world.db.save_memory(person_id, "death", 100);
    }
}

pub fn process_shock(body: &mut TopoBody, event: ShockEvent) {
    match event {
        ShockEvent::PhysicalTrauma(damage) => {
            body.q3_tension += damage;
            if damage > body.max_tension * 0.5 {
                let structure_loss = damage / body.max_tension;
                body.q5_structure -= structure_loss;
                apply_structural_shock(body, structure_loss);
            }
        }
        ShockEvent::Witnessing(intensity) => {
            // Empathy-based shock
            if body.q4_consciousness > 0.5 {
                body.q3_tension += intensity * body.q4_consciousness;
            }
        }
    }
}