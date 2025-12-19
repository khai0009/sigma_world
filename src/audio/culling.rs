// src/audio/culling.rs

pub struct AudioCuller {
    max_distance: f64,
    min_amplitude: f32,
    max_sources: usize,
}

impl AudioCuller {
    /// Filter sounds that won't be heard
    pub fn cull_sounds(
        &self,
        events: Vec<CollisionEvent>,
        listener_pos: Vec2,
    ) -> Vec<CollisionEvent> {
        let mut audible: Vec<_> = events.into_iter()
            .filter(|e| {
                let distance = (e.position - listener_pos).length();
                
                // ═══ DISTANCE CULL ═══
                if distance > self.max_distance {
                    return false;
                }
                
                // ═══ AMPLITUDE CULL ═══
                let amplitude = e.tension / 100.0;
                let attenuation = 1.0 / (1.0 + distance / 100.0);
                if amplitude * attenuation < self.min_amplitude as f64 {
                    return false;
                }
                
                true
            })
            .collect();
        
        // ═══ PRIORITY SORTING ═══
        // Keep only the N loudest sounds
        audible.sort_by(|a, b| {
            let amp_a = a.tension / (1.0 + (a.position - listener_pos).length());
            let amp_b = b.tension / (1.0 + (b.position - listener_pos).length());
            amp_b.partial_cmp(&amp_a).unwrap()
        });
        
        audible.truncate(self.max_sources);
        audible
    }
}