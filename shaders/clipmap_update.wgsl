@group(0) @binding(0) var radiance_tex: texture_2d<f32>;
@group(0) @binding(1) var probe_grid: texture_storage_3d<rgba16float, write>;

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
  let pd = textureDimensions(probe_grid);
  if (gid.x >= pd.x || gid.y >= pd.y || gid.z >= pd.z) {
    return;
  }
  let rd = textureDimensions(radiance_tex);
  let uv = vec2<i32>((gid.xy * rd.xy) / max(pd.xy, vec2<u32>(1u)));
  let c = textureLoad(radiance_tex, uv, 0).xyz;
  let modulated = c * (0.75 + 0.25 * f32((gid.z % 4u)));
  textureStore(probe_grid, vec3<i32>(gid), vec4<f32>(modulated, 1.0));
}
