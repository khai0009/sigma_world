// src/audio/acoustic.rs

pub struct AcousticSystem {
    listener_pos: Vec2,
    sound_speed: f64,  // ~343 m/s in air
}

impl AcousticSystem {
    /// Calculate audio delay based on distance
    pub fn compute_delay(&self, source_pos: Vec2) -> f64 {
        let distance = (source_pos - self.listener_pos).length();
        
        // Time = Distance / Speed
        let delay = distance / self.sound_speed;
        
        // Also apply impedance-based attenuation
        let attenuation = 1.0 / (1.0 + distance / 100.0);  // Inverse square-ish
        
        delay
    }
    
    /// Schedule sound to play after propagation delay
    pub fn emit_sound_delayed(
        &self,
        sound: Vec<f32>,
        source_pos: Vec2,
        audio_queue: &mut AudioQueue,
    ) {
        let delay = self.compute_delay(source_pos);
        let attenuation = 1.0 / (1.0 + (source_pos - self.listener_pos).length() / 100.0);
        
        audio_queue.schedule(sound, delay, attenuation as f32);
    }
}