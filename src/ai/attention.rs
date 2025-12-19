// src/ai/attention.rs

pub struct AttentionSystem {
    pub audio_threshold: f64,  // Minimum ΔT to notice
}

impl AttentionSystem {
    /// Check if NPC should react to sound
    pub fn should_react(&self, npc: &TopoBody, sound_event: &CollisionEvent) -> bool {
        // Distance attenuation
        let distance = (sound_event.position - npc.pos).length();
        let perceived_intensity = sound_event.tension / (1.0 + distance / 50.0);
        
        // ═══ CONSCIOUSNESS FILTER ═══
        // Higher consciousness = more sensitive
        let sensitivity = npc.q4_consciousness * 0.5;
        let effective_threshold = self.audio_threshold / (1.0 + sensitivity);
        
        // ═══ FATIGUE DULLS SENSES ═══
        let fatigue_penalty = npc.q7_fatigue * 0.1;
        let adjusted_intensity = perceived_intensity - fatigue_penalty;
        
        adjusted_intensity > effective_threshold
    }
    
    pub fn process_audio_events(
        &self,
        world: &mut WorldState,
        audio_events: &[CollisionEvent],
    ) {
        for body in &mut world.bodies {
            if body.q4_consciousness <= 0.0 {
                continue;  // Dead/unconscious
            }
            
            for event in audio_events {
                if self.should_react(body, event) {
                    // Add reaction to AI queue
                    if let EntityType::Person(person_id) = body.entity_type {
                        let memory = format!(
                            "Heard loud crash at distance {:.1}m (intensity: {:.1})",
                            (event.position - body.pos).length(),
                            event.tension,
                        );
                        
                        world.db.queue_write(DbEvent::SaveMemory {
                            person_id,
                            content: memory,
                            importance: (event.tension as i32).min(100),
                        });
                        
                        // Trigger fear/curiosity response
                        body.q3_tension += event.tension * 0.1;  // Empathic stress
                    }
                }
            }
        }
    }
}