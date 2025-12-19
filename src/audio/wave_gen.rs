// src/audio/wave_gen.rs
use cpal::{Stream, StreamConfig};  // Cross-platform audio

pub struct SWaveGenerator {
    sample_rate: f32,
    time: f32,
}

impl SWaveGenerator {
    /// Chuyển tension oscillation → audio waveform
    pub fn generate_collision_sound(
        &mut self,
        tension: f64,
        material_freq: f64,  // From q1/q2 ratio
        duration: f64,
    ) -> Vec<f32> {
        let samples = (duration * self.sample_rate as f64) as usize;
        let mut buffer = Vec::with_capacity(samples);
        
        // ═══ IMPACT SOUND MODEL ═══
        // Peak at collision, then exponential decay
        let attack = 0.001;  // 1ms rise
        let decay_rate = 5.0;  // Fast decay
        
        for i in 0..samples {
            let t = i as f64 / self.sample_rate as f64;
            
            // Envelope (ADSR-like)
            let envelope = if t < attack {
                t / attack  // Attack phase
            } else {
                (-decay_rate * (t - attack)).exp()  // Decay phase
            };
            
            // ═══ FREQUENCY COMPONENTS ═══
            // Fundamental: material resonance
            let fundamental = (2.0 * PI * material_freq * t).sin();
            
            // Harmonics (overtones from knot vibration)
            let harmonic2 = 0.3 * (2.0 * PI * material_freq * 2.0 * t).sin();
            let harmonic3 = 0.15 * (2.0 * PI * material_freq * 3.0 * t).sin();
            
            // Noise component (chaos from unraveling)
            let noise = self.pink_noise() * 0.1;
            
            // ═══ MIX ═══
            let amplitude = (tension / 100.0).min(1.0);  // Normalize tension
            let sample = (fundamental + harmonic2 + harmonic3 + noise) 
                         * envelope 
                         * amplitude;
            
            buffer.push(sample as f32 * 0.3);  // Volume limit
        }
        
        buffer
    }
    
    /// Pink noise (1/f spectrum - natural sound)
    fn pink_noise(&mut self) -> f64 {
        // Simple pink noise approximation
        let white = rand::random::<f64>() * 2.0 - 1.0;
        white * 0.5  // Placeholder - use proper pink noise filter
    }
}