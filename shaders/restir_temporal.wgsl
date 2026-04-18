@group(0) @binding(0) var curr_depth: texture_2d<f32>;
@group(0) @binding(1) var curr_normal: texture_2d<f32>;
@group(0) @binding(2) var curr_motion: texture_2d<f32>;
@group(0) @binding(3) var prev_radiance: texture_2d<f32>;
@group(0) @binding(4) var out_radiance: texture_storage_2d<rgba16float, write>;

fn valid_reprojection(normal_a: vec3<f32>, normal_b: vec3<f32>) -> f32 {
    return select(0.0, 1.0, dot(normal_a, normal_b) > 0.85);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(curr_depth);
    if any(gid.xy >= dims) { return; }
    let motion = textureLoad(curr_motion, vec2<i32>(gid.xy), 0).xy;
    let prev_uv = vec2<i32>(vec2<f32>(gid.xy) - motion * vec2<f32>(dims));
    let n0 = normalize(textureLoad(curr_normal, vec2<i32>(gid.xy), 0).xyz * 2.0 - 1.0);
    let n1 = normalize(textureLoad(curr_normal, clamp(prev_uv, vec2<i32>(0), vec2<i32>(dims) - 1), 0).xyz * 2.0 - 1.0);
    let hist = textureLoad(prev_radiance, clamp(prev_uv, vec2<i32>(0), vec2<i32>(dims) - 1), 0);
    let weight = valid_reprojection(n0, n1);
    let curr = vec4<f32>(0.05 + 0.95 * n0 * n0, 1.0);
    textureStore(out_radiance, vec2<i32>(gid.xy), mix(curr, hist, weight * 0.92));
}
