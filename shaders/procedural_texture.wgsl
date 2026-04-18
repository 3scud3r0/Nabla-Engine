struct Params {
    out_size: vec2<u32>,
    frame_index: u32,
    pad0: u32,
    tile_offset: vec2<f32>,
    tile_scale: f32,
    blend: f32,
};

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var out_tex: texture_storage_2d<rgba16float, write>;

fn hash21(p: vec2<f32>) -> f32 {
    let h = dot(p, vec2<f32>(127.1, 311.7));
    return fract(sin(h) * 43758.5453123);
}

fn hash22(p: vec2<f32>) -> vec2<f32> {
    let x = hash21(p + vec2<f32>(17.0, 0.7));
    let y = hash21(p + vec2<f32>(3.2, 11.9));
    return vec2<f32>(x, y);
}

fn worley(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    var min_dist = 1e9;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            let cell = vec2<f32>(f32(x), f32(y));
            let feature = hash22(i + cell);
            let d = length((cell + feature) - f);
            min_dist = min(min_dist, d);
        }
    }
    return min_dist;
}

fn grad2(p: vec2<f32>) -> vec2<f32> {
    let a = hash21(p) * 6.2831853;
    return vec2<f32>(cos(a), sin(a));
}

fn simplex_like(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);

    let n00 = dot(grad2(i + vec2<f32>(0.0, 0.0)), f - vec2<f32>(0.0, 0.0));
    let n10 = dot(grad2(i + vec2<f32>(1.0, 0.0)), f - vec2<f32>(1.0, 0.0));
    let n01 = dot(grad2(i + vec2<f32>(0.0, 1.0)), f - vec2<f32>(0.0, 1.0));
    let n11 = dot(grad2(i + vec2<f32>(1.0, 1.0)), f - vec2<f32>(1.0, 1.0));

    return mix(mix(n00, n10, u.x), mix(n01, n11, u.x), u.y) * 0.5 + 0.5;
}

fn fbm(p: vec2<f32>) -> f32 {
    var v = 0.0;
    var a = 0.5;
    var f = p;
    for (var i = 0; i < 5; i = i + 1) {
        v += simplex_like(f) * a;
        f *= 2.0;
        a *= 0.5;
    }
    return v;
}

fn reaction_diffusion_proxy(p: vec2<f32>, t: f32) -> f32 {
    let base = fbm(p * 3.0 + vec2<f32>(t * 0.03, -t * 0.02));
    let ring = sin((p.x * 4.2 + p.y * 3.7 + base * 9.0) * 6.2831853 + t * 0.08);
    return clamp(0.5 + 0.5 * ring, 0.0, 1.0);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.out_size.x || gid.y >= params.out_size.y) {
        return;
    }

    let uv = (vec2<f32>(gid.xy) + 0.5) / vec2<f32>(params.out_size);
    let p = (uv + params.tile_offset) * params.tile_scale;
    let time = f32(params.frame_index);

    let cell = 1.0 - worley(p * 9.0);
    let dirt = fbm(p * 6.0 + vec2<f32>(time * 0.001, 0.0));
    let organic = reaction_diffusion_proxy(p, time);

    let mask = clamp(mix(cell, organic, params.blend), 0.0, 1.0);
    let rough = clamp(0.1 + dirt * 0.85, 0.02, 1.0);
    let metal = smoothstep(0.72, 0.94, cell * organic);
    let ao = clamp(0.4 + 0.6 * mask, 0.0, 1.0);

    textureStore(out_tex, vec2<i32>(gid.xy), vec4<f32>(mask, rough, metal, ao));
}
