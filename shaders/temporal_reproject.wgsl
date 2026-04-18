
struct Camera {
    view: mat4x4<f32>,
    proj: mat4x4<f32>,
    view_proj: mat4x4<f32>,
    prev_view_proj: mat4x4<f32>,
    inv_view: mat4x4<f32>,
    inv_proj: mat4x4<f32>,
    position: vec4<f32>,
    resolution: vec4<f32>,
    jitter: vec4<f32>,
};

@group(0) @binding(0) var<uniform> cam: Camera;
@group(0) @binding(1) var curr_direct: texture_2d<f32>;
@group(0) @binding(2) var prev_radiance: texture_2d<f32>;
@group(0) @binding(3) var motion_tex: texture_2d<f32>;
@group(0) @binding(4) var depth_tex: texture_2d<f32>;
@group(0) @binding(5) var linear_sampler: sampler;
@group(0) @binding(6) var out_radiance: texture_storage_2d<rgba16float, write>;
@group(0) @binding(7) var out_moments: texture_storage_2d<rg16float, write>;

fn clamp_box3(v: vec3<f32>, lo: vec3<f32>, hi: vec3<f32>) -> vec3<f32> {
    return clamp(v, lo, hi);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let size = vec2<i32>(textureDimensions(curr_direct, 0));
    if (i32(gid.x) >= size.x || i32(gid.y) >= size.y) { return; }

    let p = vec2<i32>(gid.xy);
    let curr = textureLoad(curr_direct, p, 0).xyz;
    let motion = textureLoad(motion_tex, p, 0).xy;
    let uv = (vec2<f32>(gid.xy) + 0.5) / vec2<f32>(size);
    let prev_uv = uv - motion * 0.5;
    let prev = textureSampleLevel(prev_radiance, linear_sampler, prev_uv, 0.0).xyz;

    var lo = curr;
    var hi = curr;
    for (var oy = -1; oy <= 1; oy++) {
        for (var ox = -1; ox <= 1; ox++) {
            let q = clamp(p + vec2<i32>(ox, oy), vec2<i32>(0), size - vec2<i32>(1));
            let s = textureLoad(curr_direct, q, 0).xyz;
            lo = min(lo, s);
            hi = max(hi, s);
        }
    }

    let clamped_prev = clamp_box3(prev, lo - vec3<f32>(0.05), hi + vec3<f32>(0.05));
    let depth = textureLoad(depth_tex, p, 0).x;
    let history_w = select(0.92, 0.0, depth > 1e8);
    let accum = mix(curr, clamped_prev, vec3<f32>(history_w));
    let lum = dot(accum, vec3<f32>(0.2126, 0.7152, 0.0722));

    textureStore(out_radiance, p, vec4<f32>(accum, 1.0));
    textureStore(out_moments, p, vec4<f32>(lum, lum * lum, 0.0, 0.0));
}
