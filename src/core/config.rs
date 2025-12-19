pub mod config {
    /// Impedance của không gian (Ohms)
    pub const Z0: f64 = 376.73;
    
    /// Hằng số ghép cặp (coupling constant)
    pub const LAMBDA: f64 = 0.05;
    
    /// Hằng số hấp dẫn Topo (G_topo)
    pub const G_TOPO: f64 = 1e-7;
    
    /// Hằng số thích nghi (adaptation rate)
    pub const LAMBDA_ADAPT: f64 = 0.05;
    
    /// Tốc độ ánh sáng (m/s)
    pub const C: f64 = 299_792_458.0;
    
    /// Tốc độ âm thanh trong không khí (m/s)
    pub const SOUND_SPEED: f64 = 343.0;
    
    /// Trọng lực (m/s²)
    pub const GRAVITY: f64 = 9.8;
}