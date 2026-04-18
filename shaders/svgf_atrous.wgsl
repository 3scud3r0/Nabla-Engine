
@group(0) @binding(0) var radiance_tex: texture_2d<f32>;
@group(0) @binding(1) var normal_tex: texture_2d<f32>;
@group(0) @binding(2) var depth_tex: texture_2d<f32>;
@group(0) @binding(3) var moments_tex: texture_2d<f32>;
@group(0) @binding(4) var linear_sampler: sampler;
@group(0) @binding(5) var out_tex: texture_storage_2d<rgba16float, write>;

fn weight(center_c: vec3<f32>, center_n: vec3<f32>, center_d: f32, sample_c: vec3<f32>, sample_n: vec3<f32>, sample_d: f32, variance: f32) -> f32 {
    let dc = length(center_c - sample_c);
    let dn = max(dot(center_n, sample_n), 0.0);
    let dd = abs(center_d - sample_d);
    let wc = exp(-dc / max(0.05 + variance * 4.0, 1e-4));
    let wn = pow(dn, 32.0);
    let wd = exp(-dd * 4.0);
    return wc * wn * wd;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let size = vec2<i32>(textureDimensions(radiance_tex, 0));
    if (i32(gid.x) >= size.x || i32(gid.y) >= size.y) { return; }

    let p = vec2<i32>(gid.xy);
    let center_c = textureLoad(radiance_tex, p, 0).xyz;
    let center_n = normalize(textureLoad(normal_tex, p, 0).xyz * 2.0 - 1.0);
    let center_d = textureLoad(depth_tex, p, 0).x;
    let mm = textureLoad(moments_tex, p, 0).xy;
    let variance = max(mm.y - mm.x * mm.x, 1e-4);

    var accum = vec3<f32>(0.0);
    var wsum = 0.0;

    for (var oy = -2; oy <= 2; oy++) {
        for (var ox = -2; ox <= 2; ox++) {
            let q = clamp(p + vec2<i32>(ox, oy), vec2<i32>(0), size - vec2<i32>(1));
            let c = textureLoad(radiance_tex, q, 0).xyz;
            let n = normalize(textureLoad(normal_tex, q, 0).xyz * 2.0 - 1.0);
            let d = textureLoad(depth_tex, q, 0).x;
            let w = weight(center_c, center_n, center_d, c, n, d, variance);
            accum += c * w;
            wsum += w;
        }
    }

    let filtered = accum / max(wsum, 1e-5);
    textureStore(out_tex, p, vec4<f32>(filtered, 1.0));
}
