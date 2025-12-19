// src/kernel/islands.rs

pub struct PhysicsIsland {
    pub body_ids: Vec<u64>,
    pub is_active: bool,
}

pub struct IslandManager {
    islands: Vec<PhysicsIsland>,
}

impl IslandManager {
    /// Group connected bodies into islands
    pub fn build_islands(&mut self, world: &WorldState) {
        self.islands.clear();
        
        let mut visited = HashSet::new();
        
        for body in &world.bodies {
            if visited.contains(&body.id) {
                continue;
            }
            
            // BFS to find connected component
            let mut island = PhysicsIsland {
                body_ids: Vec::new(),
                is_active: false,
            };
            
            let mut queue = VecDeque::new();
            queue.push_back(body.id);
            
            while let Some(id) = queue.pop_front() {
                if visited.contains(&id) {
                    continue;
                }
                visited.insert(id);
                island.body_ids.push(id);
                
                // Find neighbors (bodies in contact)
                if let Some(current) = world.bodies.iter().find(|b| b.id == id) {
                    let neighbors = world.spatial_hash.query_radius(
                        current.pos,
                        current.radius * 2.0,
                    );
                    
                    for &neighbor_id in neighbors {
                        if !visited.contains(&neighbor_id) {
                            queue.push_back(neighbor_id);
                        }
                    }
                    
                    // Island is active if ANY body is active
                    if matches!(current.sleep_state, SleepState::Active) {
                        island.is_active = true;
                    }
                }
            }
            
            self.islands.push(island);
        }
    }
    
    /// Update only active islands
    pub fn update_islands(&self, world: &mut WorldState, dt: f64) {
        use rayon::prelude::*;
        
        // Process islands in parallel
        self.islands.par_iter()
            .filter(|island| island.is_active)
            .for_each(|island| {
                // Extract bodies in this island
                let mut island_bodies: Vec<_> = island.body_ids.iter()
                    .filter_map(|&id| world.bodies.iter().find(|b| b.id == id).cloned())
                    .collect();
                
                // Update physics for this island only
                update_island_physics(&mut island_bodies, dt);
                
                // Write back results
                // (In real code, need synchronization)
            });
    }
}