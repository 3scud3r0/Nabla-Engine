@group(0) @binding(0) var depth_tex: texture_2d<f32>;
@group(0) @binding(1) var normal_tex: texture_2d<f32>;
@group(0) @binding(2) var probe_grid: texture_storage_3d<rgba16float, write>;

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
  let pd = textureDimensions(probe_grid);
  if (any(gid >= pd)) { return; }
  let screen_dim = textureDimensions(depth_tex);
  let uv = vec2<i32>((gid.xy * screen_dim.xy) / max(pd.xy, vec2<u32>(1u)));
  let d = textureLoad(depth_tex, uv, 0).x;
  let n = normalize(textureLoad(normal_tex, uv, 0).xyz * 2.0 - 1.0);
  let hemi = max(n.y, 0.0);
  let c = vec3<f32>(0.12 + hemi * 0.6 + d * 0.2, 0.15 + hemi * 0.5, 0.22 + hemi * 0.35);
  textureStore(probe_grid, vec3<i32>(gid), vec4<f32>(c, 1.0));
}
