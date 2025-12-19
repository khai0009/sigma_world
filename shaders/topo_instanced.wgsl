// shaders/topo_instanced.wgsl
struct VertexInput {
    @location(0) local_pos: vec2<f32>,  // Base circle vertex
}

struct InstanceInput {
    @location(1) world_pos: vec2<f32>,
    @location(2) scale: f32,
    @location(3) stress: f32,
    @location(4) omega: f32,
    @location(5) consciousness: f32,
}

@vertex
fn vs_main(vertex: VertexInput, instance: InstanceInput) -> VertexOutput {
    // Transform local vertex by instance data
    let world_pos = instance.world_pos + vertex.local_pos * instance.scale;
    
    var out: VertexOutput;
    out.position = vec4<f32>(world_pos, 0.0, 1.0);
    out.color = stress_to_color(instance.stress, instance.omega);
    out.glow = f32(instance.stress > 80.0);
    return out;
}