@group(0) @binding(0) var input_radiance: texture_2d<f32>;
@group(0) @binding(1) var input_normal: texture_2d<f32>;
@group(0) @binding(2) var out_radiance: texture_storage_2d<rgba16float, write>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(input_radiance);
    if any(gid.xy >= dims) { return; }
    let center = textureLoad(input_radiance, vec2<i32>(gid.xy), 0);
    let n_center = normalize(textureLoad(input_normal, vec2<i32>(gid.xy), 0).xyz * 2.0 - 1.0);
    var accum = center;
    var wsum = 1.0;
    for (var oy: i32 = -1; oy <= 1; oy = oy + 1) {
        for (var ox: i32 = -1; ox <= 1; ox = ox + 1) {
            if ox == 0 && oy == 0 { continue; }
            let p = clamp(vec2<i32>(gid.xy) + vec2<i32>(ox, oy), vec2<i32>(0), vec2<i32>(dims) - 1);
            let c = textureLoad(input_radiance, p, 0);
            let n = normalize(textureLoad(input_normal, p, 0).xyz * 2.0 - 1.0);
            let w = max(dot(n_center, n), 0.0);
            accum += c * w;
            wsum += w;
        }
    }
    textureStore(out_radiance, vec2<i32>(gid.xy), accum / wsum);
}
