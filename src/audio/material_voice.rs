// src/audio/material_voice.rs

pub struct MaterialVoice {
    pub base_freq: f64,      // Hz
    pub damping: f64,        // Decay rate
    pub brightness: f64,     // Harmonic content
}

impl MaterialVoice {
    /// Compute characteristic frequency from Σ-Topo variables
    pub fn from_topo(q1_omega: f64, q2_kappa: f64, q6_size: f64) -> Self {
        // ═══ PHYSICS-BASED FREQUENCY ═══
        // Speed of sound in material ∝ √(κ/Ω)
        let sound_speed = (q2_kappa / q1_omega).sqrt() * 1000.0;
        
        // Resonant frequency = c / λ (wavelength ~ size)
        let base_freq = sound_speed / (q6_size * 2.0);
        
        // Clamp to audible range (20Hz - 20kHz)
        let base_freq = base_freq.clamp(20.0, 20000.0);
        
        // ═══ MATERIAL CHARACTERISTICS ═══
        let damping = if q2_kappa > 0.8 {
            2.0  // Rigid materials (metal) - short ring
        } else if q2_kappa < 0.3 {
            10.0  // Soft materials (cloth) - quick damping
        } else {
            5.0  // Medium (wood)
        };
        
        let brightness = q2_kappa * 0.5;  // Stiff = more harmonics
        
        MaterialVoice {
            base_freq,
            damping,
            brightness,
        }
    }
}

// Preset examples
impl MaterialVoice {
    pub fn steel() -> Self {
        Self { base_freq: 4000.0, damping: 2.0, brightness: 0.8 }
    }
    
    pub fn wood() -> Self {
        Self { base_freq: 800.0, damping: 5.0, brightness: 0.3 }
    }
    
    pub fn glass() -> Self {
        Self { base_freq: 5000.0, damping: 1.5, brightness: 0.9 }
    }
}