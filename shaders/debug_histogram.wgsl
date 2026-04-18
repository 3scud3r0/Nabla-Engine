@group(0) @binding(0) var color_tex: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> histogram: array<atomic<u32>>;

fn luminance(c: vec3<f32>) -> f32 {
  return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
  let dim = textureDimensions(color_tex);
  if (gid.x >= dim.x || gid.y >= dim.y) { return; }
  let c = textureLoad(color_tex, vec2<i32>(gid.xy), 0).xyz;
  let l = clamp(log2(max(luminance(c), 1e-4)) * 8.0 + 64.0, 0.0, 255.0);
  atomicAdd(&histogram[u32(l)], 1u);
}
