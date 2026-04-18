struct FluidParams {
    resolution: vec2<u32>,
    frame_index: u32,
    particle_count: u32,
    pad0: u32,
};

@group(0) @binding(0) var<uniform> params: FluidParams;
@group(0) @binding(1) var out_sdf: texture_storage_2d<r16float, write>;

fn hash21(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(13.17, 91.41))) * 41718.31);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.resolution.x || gid.y >= params.resolution.y) {
        return;
    }

    let uv = (vec2<f32>(gid.xy) + 0.5) / vec2<f32>(params.resolution);
    let t = f32(params.frame_index) * 0.016;

    // Placeholder SDF field from animated pseudo-particles.
    var d = 1e6;
    let count = max(params.particle_count, 1u);
    for (var i = 0u; i < min(count, 64u); i = i + 1u) {
        let seed = vec2<f32>(f32(i), f32(i * 13u));
        let center = vec2<f32>(
            0.5 + 0.35 * sin(t * 0.7 + hash21(seed) * 6.28318),
            0.5 + 0.35 * cos(t * 0.9 + hash21(seed + 2.3) * 6.28318),
        );
        d = min(d, length(uv - center) - 0.03);
    }

    textureStore(out_sdf, vec2<i32>(gid.xy), vec4<f32>(d, 0.0, 0.0, 0.0));
}
