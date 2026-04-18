struct PageRequest {
    value: atomic<u32>,
};

@group(0) @binding(0) var input_color: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> requests: array<PageRequest>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(input_color);
    if any(gid.xy >= dims) { return; }
    let c = textureLoad(input_color, vec2<i32>(gid.xy), 0).xyz;
    let bucket = u32(clamp(dot(c, vec3<f32>(0.3, 0.59, 0.11)) * 255.0, 0.0, 255.0));
    atomicStore(&requests[bucket].value, bucket + 1u);
}
