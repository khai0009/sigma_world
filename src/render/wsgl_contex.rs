// ═══════════════════════════════════════════════════════════════════════
// SIGMA ENGINE V7 - TOPO SHADER (WGSL)
// Render-as-Event: Physics state → Visual output
// ═══════════════════════════════════════════════════════════════════════

// ═══════════════════════════════════════════════════════════════════════
// UNIFORMS
// ═══════════════════════════════════════════════════════════════════════

struct CameraUniform {
    view_proj: mat4x4<f32>,
    view_pos: vec2<f32>,
    zoom: f32,
    aspect: f32,
}

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

// ═══════════════════════════════════════════════════════════════════════
// VERTEX INPUTS
// ═══════════════════════════════════════════════════════════════════════

struct VertexInput {
    @location(7) local_pos: vec2<f32>,     // Base circle mesh
    @location(8) uv: vec2<f32>,
}

struct InstanceInput {
    // Transform
    @location(0) world_pos: vec2<f32>,
    @location(1) scale: f32,
    @location(2) rotation: f32,
    
    // Physics state (q1-q7)
    @location(3) physics: vec4<f32>,       // stress, omega, consciousness, structure
    
    // Visual properties
    @location(4) visual1: vec4<f32>,       // fatigue, base_color.rgb
    @location(5) visual2: vec4<f32>,       // glow_intensity, glow_color.rgb
    @location(6) material: vec2<f32>,      // roughness, metallic
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) base_color: vec3<f32>,
    @location(3) glow_color: vec3<f32>,
    @location(4) glow_intensity: f32,
    @location(5) stress: f32,
    @location(6) omega: f32,
    @location(7) consciousness: f32,
    @location(8) fatigue: f32,
    @location(9) roughness: f32,
    @location(10) metallic: f32,
}

// ═══════════════════════════════════════════════════════════════════════
// VERTEX SHADER
// ═══════════════════════════════════════════════════════════════════════

@vertex
fn vs_main(
    vertex: VertexInput,
    instance: InstanceInput,
) -> VertexOutput {
    var out: VertexOutput;
    
    // ═══ ROTATION MATRIX ═══
    let cos_r = cos(instance.rotation);
    let sin_r = sin(instance.rotation);
    let rot_matrix = mat2x2<f32>(
        cos_r, -sin_r,
        sin_r, cos_r,
    );
    
    // ═══ TRANSFORM LOCAL → WORLD ═══
    let rotated = rot_matrix * vertex.local_pos;
    let scaled = rotated * instance.scale;
    let world_pos = scaled + instance.world_pos;
    
    // ═══ PROJECT TO SCREEN ═══
    out.clip_position = camera.view_proj * vec4<f32>(world_pos, 0.0, 1.0);
    out.world_pos = world_pos;
    out.uv = vertex.uv;
    
    // ═══ PASS THROUGH ATTRIBUTES ═══
    out.base_color = instance.visual1.yzw;  // Skip fatigue in x
    out.glow_color = instance.visual2.yzw;
    out.glow_intensity = instance.visual2.x;
    
    out.stress = instance.physics.x;
    out.omega = instance.physics.y;
    out.consciousness = instance.physics.z;
    out.fatigue = instance.visual1.x;
    
    out.roughness = instance.material.x;
    out.metallic = instance.material.y;
    
    return out;
}

// ═══════════════════════════════════════════════════════════════════════
// FRAGMENT SHADER - RENDER-AS-EVENT
// ═══════════════════════════════════════════════════════════════════════

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // ═══ 1. BASE COLOR WITH AGING ═══
    var color = in.base_color;
    
    // Desaturation from fatigue
    let gray = (color.r + color.g + color.b) / 3.0;
    let saturation = 1.0 - (in.fatigue / 100.0 * 0.7);
    color = mix(vec3<f32>(gray), color, saturation);
    
    // ═══ 2. PROCEDURAL SURFACE (SCRATCHES) ═══
    let scratch_noise = simplex_noise_2d(in.uv * 20.0);
    let scratch_intensity = in.fatigue / 100.0 * abs(scratch_noise);
    color = color * (1.0 - scratch_intensity * 0.3);
    
    // ═══ 3. STRESS GLOW (EMISSION) ═══
    var emission = vec3<f32>(0.0);
    
    if (in.stress > 80.0) {
        let excess = in.stress - 80.0;
        let glow_power = excess / 20.0;
        
        // Glow color progression: yellow → orange → red → white
        var glow_col = vec3<f32>(0.0);
        if (excess < 10.0) {
            // Yellow
            glow_col = vec3<f32>(1.0, 1.0, 0.0);
        } else if (excess < 30.0) {
            // Orange
            let t = (excess - 10.0) / 20.0;
            glow_col = vec3<f32>(1.0, 1.0 - t * 0.5, 0.0);
        } else {
            // Red to white
            let t = min((excess - 30.0) / 30.0, 1.0);
            glow_col = vec3<f32>(1.0, t * 0.5, t * 0.5);
        }
        
        // Pulsing effect at edge
        let edge_dist = length(in.uv - vec2<f32>(0.5, 0.5));
        let edge_glow = 1.0 - smoothstep(0.4, 0.5, edge_dist);
        
        emission = glow_col * glow_power * (0.5 + edge_glow * 0.5);
    }
    
    // Add custom glow from visual system
    if (in.glow_intensity > 0.1) {
        emission += in.glow_color * in.glow_intensity;
    }
    
    // ═══ 4. CONSCIOUSNESS AURA (BLUE GLOW) ═══
    if (in.consciousness > 0.5) {
        let aura_strength = in.consciousness * 0.4;
        let edge_dist = length(in.uv - vec2<f32>(0.5, 0.5));
        let aura = (1.0 - smoothstep(0.45, 0.55, edge_dist)) * aura_strength;
        
        emission += vec3<f32>(0.1, 0.3, 0.8) * aura;
    }
    
    // ═══ 5. SCATTERING (TRANSPARENCY FROM Ω) ═══
    let alpha = min(1.0 / in.omega, 1.0);
    
    // ═══ 6. LIGHTING (SIMPLE DIFFUSE) ═══
    let light_dir = normalize(vec3<f32>(0.5, -0.8, 0.6));
    
    // Normal from UV (fake sphere normal)
    let uv_centered = (in.uv - vec2<f32>(0.5, 0.5)) * 2.0;
    let z = sqrt(max(0.0, 1.0 - dot(uv_centered, uv_centered)));
    let normal = normalize(vec3<f32>(uv_centered.x, uv_centered.y, z));
    
    let n_dot_l = max(dot(normal, light_dir), 0.0);
    let diffuse = n_dot_l * 0.8 + 0.2;  // Ambient + diffuse
    
    // Specular (for metallic materials)
    let view_dir = vec3<f32>(0.0, 0.0, 1.0);
    let reflect_dir = reflect(-light_dir, normal);
    let spec = pow(max(dot(reflect_dir, view_dir), 0.0), 32.0 * (1.0 - in.roughness));
    let specular = spec * in.metallic * 0.5;
    
    // ═══ 7. FINAL COMPOSITION ═══
    var final_color = color * diffuse + vec3<f32>(specular);
    
    // Add emission (glow doesn't receive lighting)
    final_color += emission;
    
    // Bloom effect for bright areas
    let brightness = (final_color.r + final_color.g + final_color.b) / 3.0;
    if (brightness > 0.8) {
        let bloom = (brightness - 0.8) * 5.0;
        final_color += emission * bloom;
    }
    
    return vec4<f32>(final_color, alpha);
}

// ═══════════════════════════════════════════════════════════════════════
// UTILITY FUNCTIONS
// ═══════════════════════════════════════════════════════════════════════

/// Simplified Perlin-like noise (2D)
fn simplex_noise_2d(uv: vec2<f32>) -> f32 {
    let p = floor(uv);
    let f = fract(uv);
    
    // Smooth interpolation
    let u = f * f * (3.0 - 2.0 * f);
    
    // Hash function (simple)
    let hash = |p: vec2<f32>| -> f32 {
        let dot_p = dot(p, vec2<f32>(127.1, 311.7));
        return fract(sin(dot_p) * 43758.5453);
    };
    
    // Sample corners
    let a = hash(p + vec2<f32>(0.0, 0.0));
    let b = hash(p + vec2<f32>(1.0, 0.0));
    let c = hash(p + vec2<f32>(0.0, 1.0));
    let d = hash(p + vec2<f32>(1.0, 1.0));
    
    // Bilinear interpolation
    return mix(
        mix(a, b, u.x),
        mix(c, d, u.x),
        u.y
    ) * 2.0 - 1.0;
}

/// RGB to HSV color space
fn rgb_to_hsv(rgb: vec3<f32>) -> vec3<f32> {
    let max_val = max(max(rgb.r, rgb.g), rgb.b);
    let min_val = min(min(rgb.r, rgb.g), rgb.b);
    let delta = max_val - min_val;
    
    var h: f32 = 0.0;
    if (delta > 0.0) {
        if (max_val == rgb.r) {
            h = ((rgb.g - rgb.b) / delta) % 6.0;
        } else if (max_val == rgb.g) {
            h = ((rgb.b - rgb.r) / delta) + 2.0;
        } else {
            h = ((rgb.r - rgb.g) / delta) + 4.0;
        }
        h = h / 6.0;
    }
    
    let s = select(0.0, delta / max_val, max_val > 0.0);
    let v = max_val;
    
    return vec3<f32>(h, s, v);
}

/// HSV to RGB color space
fn hsv_to_rgb(hsv: vec3<f32>) -> vec3<f32> {
    let h = hsv.x * 6.0;
    let s = hsv.y;
    let v = hsv.z;
    
    let c = v * s;
    let x = c * (1.0 - abs((h % 2.0) - 1.0));
    let m = v - c;
    
    var rgb = vec3<f32>(0.0);
    let h_floor = floor(h);
    
    if (h_floor == 0.0) {
        rgb = vec3<f32>(c, x, 0.0);
    } else if (h_floor == 1.0) {
        rgb = vec3<f32>(x, c, 0.0);
    } else if (h_floor == 2.0) {
        rgb = vec3<f32>(0.0, c, x);
    } else if (h_floor == 3.0) {
        rgb = vec3<f32>(0.0, x, c);
    } else if (h_floor == 4.0) {
        rgb = vec3<f32>(x, 0.0, c);
    } else {
        rgb = vec3<f32>(c, 0.0, x);
    }
    
    return rgb + vec3<f32>(m);
}