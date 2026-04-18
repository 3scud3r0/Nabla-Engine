@group(0) @binding(0) var probe_grid: texture_3d<f32>;
@group(0) @binding(1) var out_tex: texture_storage_2d<rgba16float, write>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if any(gid.xy >= dims.xy) { return; }
    let grid_dims = textureDimensions(probe_grid);
    let uv = (vec2<f32>(gid.xy) + 0.5) / vec2<f32>(dims.xy);
    let p = vec3<i32>(i32(uv.x * f32(grid_dims.x - 1u)), i32(0.5 * f32(grid_dims.y - 1u)), i32(uv.y * f32(grid_dims.z - 1u)));
    let c = textureLoad(probe_grid, p, 0);
    textureStore(out_tex, vec2<i32>(gid.xy), c);
}
