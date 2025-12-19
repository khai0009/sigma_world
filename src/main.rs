// src/main.rs
fn main() {
    let mut world = WorldState::new("world.db");
    let mut audio_engine = StructuralAudioEngine::new();
    let mut island_manager = IslandManager::new();
    let mut attention_system = AttentionSystem { audio_threshold: 10.0 };
    
    loop {
        let dt = 1.0 / 60.0;
        
        // ═══ 1. SLEEP/WAKE MANAGEMENT ═══
        update_sleep_states(&mut world);
        
        // ═══ 2. BUILD PHYSICS ISLANDS ═══
        island_manager.build_islands(&world);
        
        // ═══ 3. UPDATE ACTIVE ISLANDS ONLY ═══
        island_manager.update_islands(&mut world, dt);
        
        // ═══ 4. PROCESS AUDIO ═══
        audio_engine.update(&world);
        
        // ═══ 5. AI ATTENTION ═══
        let audio_events = world.collision_events.clone();
        attention_system.process_audio_events(&mut world, &audio_events);
        
        // ═══ 6. RENDER ═══
        renderer.render_frame(&world.bodies);
        
        world.tick();
    }
}