// src/world/mod.rs
pub struct WorldState {
    pub bodies: Vec<TopoBody>,
    pub db: DbPool,
    pub tick: u64,
    pub delta_time: f64,
}

impl WorldState {
    pub fn spawn_person(&mut self, person_id: i64) -> Result<()> {
        // Load từ DB: person + location + inventory
        let material = self.db.get_material("living_tissue")?;
        let body = TopoBody::from_material(material);
        self.bodies.push(body);
        Ok(())
    }
}