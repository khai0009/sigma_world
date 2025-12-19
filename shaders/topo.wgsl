// shaders/topo.wgsl
struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) stress: f32,
    @location(2) omega: f32,
    @location(3) consciousness: f32,
    @location(4) structure: f32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) glow: f32,
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    
    // NDC conversion (assume 1000x1000 world)
    let ndc = vec2<f32>(
        (in.position.x / 500.0) - 1.0,
        1.0 - (in.position.y / 500.0)
    );
    out.clip_position = vec4<f32>(ndc, 0.0, 1.0);
    
    // ═══ RENDER-AS-EVENT ═══
    
    // Base color from structure
    var base_color = vec3<f32>(0.5, 0.5, 0.5);
    if (in.structure > 1.0) {
        base_color = vec3<f32>(0.2, 0.6, 0.3);  // Organic
    } else if (in.structure < 0.0) {
        base_color = vec3<f32>(0.6, 0.6, 0.7);  // Metallic
    }
    
    // Stress glow
    var glow = 0.0;
    if (in.stress > 80.0) {
        glow = (in.stress - 80.0) / 20.0;
        base_color = mix(base_color, vec3<f32>(1.0, 0.3, 0.0), glow);
    }
    
    // Consciousness glow (blue aura)
    if (in.consciousness > 0.5) {
        let aura = in.consciousness * 0.3;
        base_color += vec3<f32>(0.0, 0.2, aura);
    }
    
    // Scattering (transparency from Ω)
    let alpha = 1.0 / in.omega;
    out.color = base_color * alpha;
    out.glow = glow;
    
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    var color = in.color;
    
    // Add glow bloom
    if (in.glow > 0.1) {
        color += vec3<f32>(in.glow * 0.5);
    }
    
    return vec4<f32>(color, 1.0);
}