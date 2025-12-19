// src/kernel/sleep.rs

#[derive(Clone, Copy, Debug)]
pub enum SleepState {
    Active,
    Sleeping { sleep_time: f64 },
}

impl TopoBody {
    pub fn can_sleep(&self) -> bool {
        // Sleep if velocity is near zero and no external forces
        self.vel.length() < 0.01 && self.q3_tension < 1.0
    }
    
    pub fn wake_up(&mut self) {
        if let SleepState::Sleeping { .. } = self.sleep_state {
            self.sleep_state = SleepState::Active;
        }
    }
}

pub fn update_sleep_states(world: &mut WorldState) {
    for body in &mut world.bodies {
        match body.sleep_state {
            SleepState::Active => {
                if body.can_sleep() {
                    body.sleep_state = SleepState::Sleeping { sleep_time: 0.0 };
                }
            }
            SleepState::Sleeping { sleep_time } => {
                // Check if should wake up (collision nearby)
                let nearby_active = world.spatial_hash
                    .query_radius(body.pos, body.radius * 3.0)
                    .iter()
                    .any(|&id| {
                        if let Some(other) = world.bodies.iter().find(|b| b.id == id) {
                            matches!(other.sleep_state, SleepState::Active)
                        } else {
                            false
                        }
                    });
                
                if nearby_active {
                    body.wake_up();
                } else {
                    body.sleep_state = SleepState::Sleeping { sleep_time: sleep_time + world.delta_time };
                }
            }
        }
    }
}