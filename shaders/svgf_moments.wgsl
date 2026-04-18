
@group(0) @binding(0) var radiance_tex: texture_2d<f32>;
@group(0) @binding(1) var prev_moments: texture_2d<f32>;
@group(0) @binding(2) var out_moments: texture_storage_2d<rg16float, write>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let size = vec2<i32>(textureDimensions(radiance_tex, 0));
    if (i32(gid.x) >= size.x || i32(gid.y) >= size.y) { return; }

    let p = vec2<i32>(gid.xy);
    let c = textureLoad(radiance_tex, p, 0).xyz;
    let lum = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    let prev = textureLoad(prev_moments, p, 0).xy;
    let m1 = mix(lum, prev.x, 0.7);
    let m2 = mix(lum * lum, prev.y, 0.7);
    textureStore(out_moments, p, vec4<f32>(m1, m2, 0.0, 0.0));
}
