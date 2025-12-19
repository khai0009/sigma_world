// src/world/state.rs
pub struct WorldState {
    // ═══ ENTITIES ═══
    pub bodies: Vec<TopoBody>,
    pub spatial_hash: SpatialHash,
    
    // ═══ TIME ═══
    pub tick: u64,
    pub game_time: f64,          // In-game seconds
    pub delta_time: f64,         // Frame dt
    
    // ═══ ENVIRONMENT ═══
    pub kappa_field: f64,        // Global stiffness (pressure)
    pub weather: Weather,
    
    // ═══ DATABASE ═══
    pub db: Arc<DbPool>,
    
    // ═══ EVENTS LOG ═══
    pub events: VecDeque<WorldEvent>,
}

impl WorldState {
    pub fn spawn_person(&mut self, person_id: i64) -> Result<u64> {
        // Load từ DB
        let person_data = self.db.get_person(person_id)?;
        let material = self.db.get_material("living_tissue")?;
        
        let body = TopoBody {
            id: self.next_id(),
            entity_type: EntityType::Person(person_id),
            q1_omega: material.q1_omega,
            q2_kappa: material.q2_kappa,
            q4_consciousness: 1.0,  // Alive
            pos: person_data.location.into(),
            ..Default::default()
        };
        
        self.bodies.push(body);
        self.spatial_hash.insert(body.id, body.pos);
        Ok(body.id)
    }
    
    pub fn tick(&mut self) {
        self.tick += 1;
        self.game_time += self.delta_time;
        
        // Update environment
        self.kappa_field = 1.0 + 0.1 * (self.game_time * 0.01).sin();  // Breathing space
    }
}