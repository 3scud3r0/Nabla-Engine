@group(0) @binding(0) var depth_tex: texture_2d<f32>;
@group(0) @binding(1) var normal_tex: texture_2d<f32>;
@group(0) @binding(2) var albedo_tex: texture_2d<f32>;
@group(0) @binding(3) var gi_out: texture_storage_2d<rgba16float, write>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(depth_tex);
    if any(gid.xy >= dims) { return; }
    let uv = (vec2<f32>(gid.xy) + 0.5) / vec2<f32>(dims);
    let depth = textureLoad(depth_tex, vec2<i32>(gid.xy), 0).x;
    let normal = normalize(textureLoad(normal_tex, vec2<i32>(gid.xy), 0).xyz * 2.0 - 1.0);
    let albedo = textureLoad(albedo_tex, vec2<i32>(gid.xy), 0).xyz;
    let horizon = max(normal.y, 0.0);
    let bent = vec3<f32>(uv.x, horizon, uv.y);
    let gi = albedo * (0.08 + 0.35 * bent.y) / max(depth + 0.2, 0.2);
    textureStore(gi_out, vec2<i32>(gid.xy), vec4<f32>(gi, 1.0));
}
