pub mod topo_body {
    use super::math::Vec2;
    
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum EntityType {
        Person(i64),
        Item(i64),
        Asset(i64),
        Environment,
    }
    
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum SleepState {
        Active,
        Sleeping { sleep_time: f64 },
    }
    
    #[derive(Clone, Debug)]
    pub struct TopoBody {
        pub id: u64,
        pub entity_type: EntityType,
        pub material_id: i64,
        
        // ═══ 7 BIẾN Σ-TOPO ═══
        pub q1_omega: f64,           // Complexity (mass-like)
        pub q2_kappa: f64,           // Stiffness
        pub q3_tension: f64,         // Stress (current)
        pub q4_consciousness: f64,   // Awareness
        pub q5_structure: f64,       // Euler χ (topology)
        pub q6_size: f64,            // Knot size L
        pub q7_fatigue: f64,         // Accumulated damage
        
        // ═══ TRANSFORM ═══
        pub pos: Vec2,
        pub vel: Vec2,
        pub rot: f64,                // Spin orientation
        pub angular_vel: f64,
        
        // ═══ DERIVED PROPERTIES ═══
        pub mass: f64,               // M = Ω·√(κ/L³)
        pub radius: f64,             // Collision radius
        pub max_tension: f64,        // Breaking point
        
        // ═══ STATE ═══
        pub sleep_state: SleepState,
        pub age: f64,                // Time alive
    }
    
    impl TopoBody {
        pub fn new(id: u64, material_id: i64, pos: Vec2) -> Self {
            Self {
                id,
                entity_type: EntityType::Environment,
                material_id,
                
                q1_omega: 1.0,
                q2_kappa: 0.5,
                q3_tension: 0.0,
                q4_consciousness: 0.0,
                q5_structure: 0.0,
                q6_size: 10.0,
                q7_fatigue: 0.0,
                
                pos,
                vel: Vec2::ZERO,
                rot: 0.0,
                angular_vel: 0.0,
                
                mass: 1.0,
                radius: 10.0,
                max_tension: 100.0,
                
                sleep_state: SleepState::Active,
                age: 0.0,
            }
        }
        
        pub fn compute_mass(&self) -> f64 {
            self.q1_omega * (self.q2_kappa / self.q6_size.powi(3)).sqrt()
        }
        
        pub fn is_alive(&self) -> bool {
            self.q4_consciousness > 0.0 && self.q5_structure > -2.0
        }
        
        pub fn can_sleep(&self) -> bool {
            self.vel.length() < 0.01 && self.q3_tension < 1.0
        }
        
        pub fn update_derived_properties(&mut self) {
            self.mass = self.compute_mass();
            self.radius = self.q6_size;
        }
    }
}