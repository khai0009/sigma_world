// ═══════════════════════════════════════════════════════════════════════
// SIGMA ENGINE V7 - THRESHOLD ACTIVATION SYSTEM
// Event-Driven Physics: Chỉ tính toán khi vượt ngưỡng
// ═══════════════════════════════════════════════════════════════════════

use std::collections::HashSet;

// ═══════════════════════════════════════════════════════════════════════
// NGƯỠNG KÍCH HOẠT CHO TỪNG BIẾN q_i
// ═══════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, Debug)]
pub struct TopoThresholds {
    // ═══ q1: OMEGA (Complexity) ═══
    pub omega_change_threshold: f64,      // Thay đổi > 5% → recalc mass
    
    // ═══ q2: KAPPA (Stiffness) ═══
    pub kappa_change_threshold: f64,      // Thay đổi > 10% → recalc elasticity
    
    // ═══ q3: TENSION (Stress) ═══
    pub tension_update_threshold: f64,    // > 10 → update visual
    pub tension_glow_threshold: f64,      // > 80 → emit glow
    pub tension_critical_threshold: f64,  // > 100 → structural failure
    
    // ═══ q4: CONSCIOUSNESS (Awareness) ═══
    pub consciousness_awake_threshold: f64,     // > 0.5 → AI active
    pub consciousness_decision_threshold: f64,  // Change > 0.2 → recalc decision
    pub consciousness_death_threshold: f64,     // < 0.01 → entity dies
    
    // ═══ q5: STRUCTURE (Topology χ) ═══
    pub structure_transition_threshold: f64,    // Change > 0.5 → knot type changed
    pub structure_collapse_threshold: f64,      // < -2.0 → complete unraveling
    
    // ═══ q6: SIZE (Knot Length L) ═══
    pub size_change_threshold: f64,       // > 10% → update collision radius
    
    // ═══ q7: FATIGUE (Memory) ═══
    pub fatigue_visual_threshold: f64,    // > 20 → show aging
    pub fatigue_critical_threshold: f64,  // > 80 → weakening multiplier
}

impl Default for TopoThresholds {
    fn default() -> Self {
        Self {
            // q1
            omega_change_threshold: 0.05,  // 5%
            
            // q2
            kappa_change_threshold: 0.1,   // 10%
            
            // q3
            tension_update_threshold: 10.0,
            tension_glow_threshold: 80.0,
            tension_critical_threshold: 100.0,
            
            // q4
            consciousness_awake_threshold: 0.5,
            consciousness_decision_threshold: 0.2,
            consciousness_death_threshold: 0.01,
            
            // q5
            structure_transition_threshold: 0.5,
            structure_collapse_threshold: -2.0,
            
            // q6
            size_change_threshold: 0.1,    // 10%
            
            // q7
            fatigue_visual_threshold: 20.0,
            fatigue_critical_threshold: 80.0,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════
// ACTIVATION FLAGS - Bitmap cho performance
// ═══════════════════════════════════════════════════════════════════════

bitflags::bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct ActivationFlags: u32 {
        const NONE = 0;
        
        // Per-variable flags
        const Q1_CHANGED       = 1 << 0;   // Omega changed
        const Q2_CHANGED       = 1 << 1;   // Kappa changed
        const Q3_UPDATE        = 1 << 2;   // Tension needs update
        const Q3_GLOW          = 1 << 3;   // Emit glow
        const Q3_CRITICAL      = 1 << 4;   // About to break
        const Q4_AWAKE         = 1 << 5;   // Consciousness active
        const Q4_DECISION      = 1 << 6;   // Need new decision
        const Q4_DYING         = 1 << 7;   // Near death
        const Q5_TRANSITION    = 1 << 8;   // Structure changing
        const Q5_COLLAPSED     = 1 << 9;   // Complete unravel
        const Q6_CHANGED       = 1 << 10;  // Size changed
        const Q7_VISUAL        = 1 << 11;  // Show aging
        const Q7_WEAKENED      = 1 << 12;  // Material weakened
        
        // Composite flags
        const PHYSICS_ACTIVE   = Self::Q1_CHANGED.bits() | Self::Q2_CHANGED.bits() | Self::Q6_CHANGED.bits();
        const VISUAL_UPDATE    = Self::Q3_UPDATE.bits() | Self::Q3_GLOW.bits() | Self::Q7_VISUAL.bits();
        const AI_ACTIVE        = Self::Q4_AWAKE.bits() | Self::Q4_DECISION.bits();
        const CRITICAL_STATE   = Self::Q3_CRITICAL.bits() | Self::Q4_DYING.bits() | Self::Q5_COLLAPSED.bits();
    }
}

// ═══════════════════════════════════════════════════════════════════════
// TOPO BODY VỚI NGƯỠNG KÍCH HOẠT
// ═══════════════════════════════════════════════════════════════════════

#[derive(Clone, Debug)]
pub struct TopoBodyThreshold {
    pub id: u64,
    
    // ═══ CURRENT STATE ═══
    pub q1_omega: f64,
    pub q2_kappa: f64,
    pub q3_tension: f64,
    pub q4_consciousness: f64,
    pub q5_structure: f64,
    pub q6_size: f64,
    pub q7_fatigue: f64,
    
    // ═══ PREVIOUS STATE (for delta detection) ═══
    prev_q1: f64,
    prev_q2: f64,
    prev_q3: f64,
    prev_q4: f64,
    prev_q5: f64,
    prev_q6: f64,
    prev_q7: f64,
    
    // ═══ ACTIVATION STATE ═══
    pub flags: ActivationFlags,
    pub last_update_time: f64,
    pub update_counter: u64,
    
    // ═══ TRANSFORM (always updated) ═══
    pub pos: Vec2,
    pub vel: Vec2,
    pub mass: f64,
    pub radius: f64,
}

impl TopoBodyThreshold {
    pub fn new(id: u64, initial_state: TopoState) -> Self {
        Self {
            id,
            q1_omega: initial_state.omega,
            q2_kappa: initial_state.kappa,
            q3_tension: 0.0,
            q4_consciousness: initial_state.consciousness,
            q5_structure: initial_state.structure,
            q6_size: initial_state.size,
            q7_fatigue: 0.0,
            
            prev_q1: initial_state.omega,
            prev_q2: initial_state.kappa,
            prev_q3: 0.0,
            prev_q4: initial_state.consciousness,
            prev_q5: initial_state.structure,
            prev_q6: initial_state.size,
            prev_q7: 0.0,
            
            flags: ActivationFlags::NONE,
            last_update_time: 0.0,
            update_counter: 0,
            
            pos: Vec2::ZERO,
            vel: Vec2::ZERO,
            mass: initial_state.omega,
            radius: initial_state.size,
        }
    }
    
    /// Kiểm tra ngưỡng và cập nhật flags
    pub fn check_thresholds(&mut self, thresholds: &TopoThresholds) {
        self.flags = ActivationFlags::NONE;
        
        // ═══ Q1: OMEGA (MASS) ═══
        let omega_delta = (self.q1_omega - self.prev_q1).abs() / self.prev_q1;
        if omega_delta > thresholds.omega_change_threshold {
            self.flags |= ActivationFlags::Q1_CHANGED;
        }
        
        // ═══ Q2: KAPPA (STIFFNESS) ═══
        let kappa_delta = (self.q2_kappa - self.prev_q2).abs() / self.prev_q2;
        if kappa_delta > thresholds.kappa_change_threshold {
            self.flags |= ActivationFlags::Q2_CHANGED;
        }
        
        // ═══ Q3: TENSION (STRESS) ═══
        let tension_delta = (self.q3_tension - self.prev_q3).abs();
        
        if tension_delta > thresholds.tension_update_threshold {
            self.flags |= ActivationFlags::Q3_UPDATE;
        }
        
        if self.q3_tension > thresholds.tension_glow_threshold {
            self.flags |= ActivationFlags::Q3_GLOW;
        }
        
        if self.q3_tension > thresholds.tension_critical_threshold {
            self.flags |= ActivationFlags::Q3_CRITICAL;
        }
        
        // ═══ Q4: CONSCIOUSNESS (AI) ═══
        if self.q4_consciousness > thresholds.consciousness_awake_threshold {
            self.flags |= ActivationFlags::Q4_AWAKE;
        }
        
        let consciousness_delta = (self.q4_consciousness - self.prev_q4).abs();
        if consciousness_delta > thresholds.consciousness_decision_threshold {
            self.flags |= ActivationFlags::Q4_DECISION;
        }
        
        if self.q4_consciousness < thresholds.consciousness_death_threshold {
            self.flags |= ActivationFlags::Q4_DYING;
        }
        
        // ═══ Q5: STRUCTURE (TOPOLOGY) ═══
        let structure_delta = (self.q5_structure - self.prev_q5).abs();
        if structure_delta > thresholds.structure_transition_threshold {
            self.flags |= ActivationFlags::Q5_TRANSITION;
        }
        
        if self.q5_structure < thresholds.structure_collapse_threshold {
            self.flags |= ActivationFlags::Q5_COLLAPSED;
        }
        
        // ═══ Q6: SIZE (COLLISION RADIUS) ═══
        let size_delta = (self.q6_size - self.prev_q6).abs() / self.prev_q6;
        if size_delta > thresholds.size_change_threshold {
            self.flags |= ActivationFlags::Q6_CHANGED;
        }
        
        // ═══ Q7: FATIGUE (AGING) ═══
        if self.q7_fatigue > thresholds.fatigue_visual_threshold {
            self.flags |= ActivationFlags::Q7_VISUAL;
        }
        
        if self.q7_fatigue > thresholds.fatigue_critical_threshold {
            self.flags |= ActivationFlags::Q7_WEAKENED;
        }
    }
    
    /// Snapshot state sau khi update
    pub fn commit_state(&mut self) {
        self.prev_q1 = self.q1_omega;
        self.prev_q2 = self.q2_kappa;
        self.prev_q3 = self.q3_tension;
        self.prev_q4 = self.q4_consciousness;
        self.prev_q5 = self.q5_structure;
        self.prev_q6 = self.q6_size;
        self.prev_q7 = self.q7_fatigue;
        
        self.update_counter += 1;
    }
    
    /// Kiểm tra có cần update không
    pub fn needs_update(&self) -> bool {
        !self.flags.is_empty()
    }
    
    /// Kiểm tra cần update physics
    pub fn needs_physics_update(&self) -> bool {
        self.flags.intersects(ActivationFlags::PHYSICS_ACTIVE)
    }
    
    /// Kiểm tra cần update visual
    pub fn needs_visual_update(&self) -> bool {
        self.flags.intersects(ActivationFlags::VISUAL_UPDATE)
    }
    
    /// Kiểm tra cần AI processing
    pub fn needs_ai_update(&self) -> bool {
        self.flags.intersects(ActivationFlags::AI_ACTIVE)
    }
    
    /// Kiểm tra trạng thái nguy hiểm
    pub fn is_critical(&self) -> bool {
        self.flags.intersects(ActivationFlags::CRITICAL_STATE)
    }
}

// ═══════════════════════════════════════════════════════════════════════
// THRESHOLD-DRIVEN UPDATE SYSTEM
// ═══════════════════════════════════════════════════════════════════════

pub struct ThresholdUpdateSystem {
    pub thresholds: TopoThresholds,
    pub stats: UpdateStats,
}

#[derive(Default, Debug)]
pub struct UpdateStats {
    pub total_bodies: usize,
    pub physics_updates: usize,
    pub visual_updates: usize,
    pub ai_updates: usize,
    pub skipped_updates: usize,
}

impl ThresholdUpdateSystem {
    pub fn new() -> Self {
        Self {
            thresholds: TopoThresholds::default(),
            stats: UpdateStats::default(),
        }
    }
    
    /// Update có điều kiện theo ngưỡng
    pub fn update_world(&mut self, world: &mut WorldStateThreshold, dt: f64) {
        self.stats = UpdateStats {
            total_bodies: world.bodies.len(),
            ..Default::default()
        };
        
        // ═══ PHASE 1: CHECK THRESHOLDS ═══
        for body in &mut world.bodies {
            body.check_thresholds(&self.thresholds);
        }
        
        // ═══ PHASE 2: CONDITIONAL UPDATES ═══
        
        // Physics (chỉ khi cần)
        let physics_bodies: Vec<_> = world.bodies.iter()
            .filter(|b| b.needs_physics_update() || b.vel.length() > 0.1)
            .map(|b| b.id)
            .collect();
        
        if !physics_bodies.is_empty() {
            self.update_physics_subset(world, &physics_bodies, dt);
            self.stats.physics_updates = physics_bodies.len();
        }
        
        // Visual (chỉ khi tension/fatigue thay đổi)
        let visual_bodies: Vec<_> = world.bodies.iter()
            .filter(|b| b.needs_visual_update())
            .map(|b| b.id)
            .collect();
        
        for &id in &visual_bodies {
            self.update_visual(world, id);
        }
        self.stats.visual_updates = visual_bodies.len();
        
        // AI (chỉ entities có ý thức)
        let ai_bodies: Vec<_> = world.bodies.iter()
            .filter(|b| b.needs_ai_update())
            .map(|b| b.id)
            .collect();
        
        for &id in &ai_bodies {
            self.update_ai(world, id);
        }
        self.stats.ai_updates = ai_bodies.len();
        
        // ═══ PHASE 3: CRITICAL HANDLING ═══
        let critical_bodies: Vec<_> = world.bodies.iter()
            .filter(|b| b.is_critical())
            .map(|b| b.id)
            .collect();
        
        for &id in &critical_bodies {
            self.handle_critical_state(world, id);
        }
        
        // ═══ PHASE 4: COMMIT CHANGES ═══
        for body in &mut world.bodies {
            body.commit_state();
        }
        
        self.stats.skipped_updates = self.stats.total_bodies 
            - self.stats.physics_updates
            - self.stats.visual_updates
            - self.stats.ai_updates;
    }
    
    fn update_physics_subset(&self, world: &mut WorldStateThreshold, body_ids: &[u64], dt: f64) {
        for &id in body_ids {
            if let Some(body) = world.bodies.iter_mut().find(|b| b.id == id) {
                // Recalculate derived properties
                if body.flags.contains(ActivationFlags::Q1_CHANGED) {
                    body.mass = body.q1_omega * (body.q2_kappa / body.q6_size.powi(3)).sqrt();
                }
                
                if body.flags.contains(ActivationFlags::Q6_CHANGED) {
                    body.radius = body.q6_size;
                }
                
                // Normal physics integration
                body.vel.y += 980.0 * dt;  // Gravity
                body.pos = body.pos + body.vel * dt;
            }
        }
    }
    
    fn update_visual(&self, world: &mut WorldStateThreshold, body_id: u64) {
        if let Some(body) = world.bodies.iter().find(|b| b.id == body_id) {
            // Trigger visual cache update
            println!("Visual update for body {}: tension={:.1}, fatigue={:.1}", 
                     body.id, body.q3_tension, body.q7_fatigue);
        }
    }
    
    fn update_ai(&self, world: &mut WorldStateThreshold, body_id: u64) {
        if let Some(body) = world.bodies.iter().find(|b| b.id == body_id) {
            println!("AI update for body {}: consciousness={:.2}", 
                     body.id, body.q4_consciousness);
        }
    }
    
    fn handle_critical_state(&self, world: &mut WorldStateThreshold, body_id: u64) {
        if let Some(body) = world.bodies.iter_mut().find(|b| b.id == body_id) {
            if body.flags.contains(ActivationFlags::Q3_CRITICAL) {
                println!("💥 CRITICAL: Body {} structural failure!", body.id);
                body.q5_structure -= 1.0;
            }
            
            if body.flags.contains(ActivationFlags::Q4_DYING) {
                println!("☠️  DYING: Body {} consciousness fading", body.id);
            }
            
            if body.flags.contains(ActivationFlags::Q5_COLLAPSED) {
                println!("🌀 COLLAPSED: Body {} knot unraveled", body.id);
            }
        }
    }
    
    /// Hiển thị thống kê
    pub fn print_stats(&self) {
        let efficiency = (self.stats.skipped_updates as f64 / self.stats.total_bodies as f64) * 100.0;
        
        println!("═══ THRESHOLD UPDATE STATS ═══");
        println!("Total bodies:    {}", self.stats.total_bodies);
        println!("Physics updates: {}", self.stats.physics_updates);
        println!("Visual updates:  {}", self.stats.visual_updates);
        println!("AI updates:      {}", self.stats.ai_updates);
        println!("Skipped:         {} ({:.1}% efficiency)", 
                 self.stats.skipped_updates, efficiency);
    }
}

// ═══════════════════════════════════════════════════════════════════════
// PLACEHOLDER TYPES
// ═══════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, Debug)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };
    
    pub fn length(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

impl std::ops::Add for Vec2 {
    type Output = Vec2;
    fn add(self, other: Vec2) -> Vec2 {
        Vec2 { x: self.x + other.x, y: self.y + other.y }
    }
}

impl std::ops::Mul<f64> for Vec2 {
    type Output = Vec2;
    fn mul(self, scalar: f64) -> Vec2 {
        Vec2 { x: self.x * scalar, y: self.y * scalar }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TopoState {
    pub omega: f64,
    pub kappa: f64,
    pub consciousness: f64,
    pub structure: f64,
    pub size: f64,
}

pub struct WorldStateThreshold {
    pub bodies: Vec<TopoBodyThreshold>,
}

// ═══════════════════════════════════════════════════════════════════════
// EXAMPLE USAGE & TESTS
// ═══════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_threshold_activation() {
        let mut body = TopoBodyThreshold::new(1, TopoState {
            omega: 1.0,
            kappa: 0.5,
            consciousness: 1.0,
            structure: 1.0,
            size: 10.0,
        });
        
        let thresholds = TopoThresholds::default();
        
        // No change → no flags
        body.check_thresholds(&thresholds);
        assert!(!body.needs_update());
        
        // Large tension → flags set
        body.q3_tension = 95.0;
        body.check_thresholds(&thresholds);
        assert!(body.flags.contains(ActivationFlags::Q3_UPDATE));
        assert!(body.flags.contains(ActivationFlags::Q3_GLOW));
        
        println!("Flags: {:?}", body.flags);
    }
    
    #[test]
    fn test_update_efficiency() {
        let mut world = WorldStateThreshold {
            bodies: (0..1000).map(|i| {
                TopoBodyThreshold::new(i, TopoState {
                    omega: 1.0,
                    kappa: 0.5,
                    consciousness: if i < 100 { 1.0 } else { 0.0 },
                    structure: 1.0,
                    size: 10.0,
                })
            }).collect(),
        };
        
        // Set only 10% có tension cao
        for i in 0..100 {
            world.bodies[i].q3_tension = 90.0;
        }
        
        let mut system = ThresholdUpdateSystem::new();
        system.update_world(&mut world, 1.0 / 60.0);
        system.print_stats();
        
        // Should skip ~90% of bodies
        assert!(system.stats.skipped_updates > 800);
    }
}

fn main() {
    println!("Sigma Engine V7 - Threshold Activation System");
    println!("Run: cargo test");
}