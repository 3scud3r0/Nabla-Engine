@group(0) @binding(0) var src_depth: texture_2d<f32>;
@group(0) @binding(1) var dst_hiz: texture_storage_2d<r32float, write>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
  let dim = textureDimensions(dst_hiz);
  if (gid.x >= dim.x || gid.y >= dim.y) { return; }
  let base = vec2<i32>(gid.xy * 2u);
  let src_dim = textureDimensions(src_depth);
  var max_depth = 0.0;
  for (var oy = 0; oy < 2; oy = oy + 1) {
    for (var ox = 0; ox < 2; ox = ox + 1) {
      let q = min(base + vec2<i32>(ox, oy), vec2<i32>(src_dim) - vec2<i32>(1));
      max_depth = max(max_depth, textureLoad(src_depth, q, 0).x);
    }
  }
  textureStore(dst_hiz, vec2<i32>(gid.xy), vec4<f32>(max_depth, 0.0, 0.0, 0.0));
}
