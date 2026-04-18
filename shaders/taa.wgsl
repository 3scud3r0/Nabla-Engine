@group(0) @binding(0) var curr_tex: texture_2d<f32>;
@group(0) @binding(1) var history_tex: texture_2d<f32>;
@group(0) @binding(2) var motion_tex: texture_2d<f32>;
@group(0) @binding(3) var out_tex: texture_storage_2d<rgba16float, write>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(curr_tex);
    if any(gid.xy >= dims) { return; }
    let curr = textureLoad(curr_tex, vec2<i32>(gid.xy), 0);
    let motion = textureLoad(motion_tex, vec2<i32>(gid.xy), 0).xy;
    let prev_xy = clamp(vec2<i32>(vec2<f32>(gid.xy) - motion * vec2<f32>(dims)), vec2<i32>(0), vec2<i32>(dims) - 1);
    let hist = textureLoad(history_tex, prev_xy, 0);
    let clamped = clamp(hist, curr - vec4<f32>(0.25), curr + vec4<f32>(0.25));
    textureStore(out_tex, vec2<i32>(gid.xy), mix(curr, clamped, 0.9));
}
