
@group(0) @binding(0) var direct_tex: texture_2d<f32>;
@group(0) @binding(1) var probe_tex: texture_storage_3d<rgba16float, read_write>;

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(probe_tex);
    if (any(gid >= dims)) { return; }

    let direct_dims = textureDimensions(direct_tex, 0);
    let uv = (vec2<f32>(gid.x, gid.z) + 0.5) / vec2<f32>(dims.x, dims.z);
    let texel = vec2<i32>(uv * vec2<f32>(direct_dims));
    let sample_a = textureLoad(direct_tex, texel, 0).xyz;
    let sample_b = textureLoad(direct_tex, clamp(texel + vec2<i32>(16, 16), vec2<i32>(0), direct_dims - vec2<i32>(1)), 0).xyz;
    let y_fade = 1.0 - abs((f32(gid.y) / f32(max(dims.y, 1u))) * 2.0 - 1.0);
    let old = textureLoad(probe_tex, vec3<i32>(gid), 0);
    let injected = mix(old.xyz, (sample_a + sample_b) * 0.5 * y_fade, vec3<f32>(0.08));
    textureStore(probe_tex, vec3<i32>(gid), vec4<f32>(injected, 1.0));
}
