// src/ai/decision.rs
use rand::Rng;

#[derive(Clone, Debug)]
pub struct Action {
    pub name: String,
    pub delta_tension: f64,
    pub duration: f64,
}

pub fn choose_action(body: &TopoBody, world: &WorldState) -> Action {
    let mut actions = generate_actions(body, world);
    
    // ═══ SOFTMAX SELECTION (Boltzmann) ═══
    let temperature = 5.0;  // Higher = more random
    let weights: Vec<f64> = actions.iter().map(|a| {
        (-a.delta_tension / temperature).exp()
    }).collect();
    
    let total: f64 = weights.iter().sum();
    let normalized: Vec<f64> = weights.iter().map(|w| w / total).collect();
    
    // Random selection based on weights
    let mut rng = rand::thread_rng();
    let roll: f64 = rng.gen();
    
    let mut cumulative = 0.0;
    for (i, &prob) in normalized.iter().enumerate() {
        cumulative += prob;
        if roll < cumulative {
            return actions[i].clone();
        }
    }
    
    actions.pop().unwrap()  // Fallback
}
fn generate_actions(body: &TopoBody, world: &WorldState) -> Vec<Action> {
    let mut actions = vec![
        Action { name: "rest".into(), delta_tension: -5.0, duration: 10.0 },
        Action { name: "idle".into(), delta_tension: 0.0, duration: 1.0 },
    ];
    
    // Check if stressed
    if body.q3_tension > 50.0 {
        actions.push(Action {
            name: "flee".into(),
            delta_tension: -20.0,
            duration: 2.0,
        });
    }
    
    // Check if fatigued
    if body.q7_fatigue > 30.0 {
        actions.push(Action {
            name: "sleep".into(),
            delta_tension: -15.0,
            duration: 60.0,
        });
    }
    
    // Economic actions
    if let EntityType::Person(person_id) = body.entity_type {
        if let Some(job) = world.db.get_person_job(person_id) {
            actions.push(Action {
                name: "work".into(),
                delta_tension: 10.0,  // Work causes stress
                duration: 480.0,      // 8 hours
            });
        }
    }
    
    actions
}