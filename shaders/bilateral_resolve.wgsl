@group(0) @binding(0) var color_tex: texture_2d<f32>;
@group(0) @binding(1) var normal_tex: texture_2d<f32>;
@group(0) @binding(2) var depth_tex: texture_2d<f32>;
@group(0) @binding(3) var out_tex: texture_storage_2d<rgba16float, write>;

fn w_color(a: vec3<f32>, b: vec3<f32>) -> f32 {
  let d = a - b;
  return exp(-dot(d, d) * 6.0);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
  let dim = textureDimensions(color_tex);
  if (gid.x >= dim.x || gid.y >= dim.y) { return; }
  let p = vec2<i32>(gid.xy);
  let c0 = textureLoad(color_tex, p, 0).xyz;
  let n0 = textureLoad(normal_tex, p, 0).xyz;
  let d0 = textureLoad(depth_tex, p, 0).x;
  var sum = vec3<f32>(0.0);
  var wsum = 0.0;
  for (var oy = -2; oy <= 2; oy = oy + 1) {
    for (var ox = -2; ox <= 2; ox = ox + 1) {
      let q = clamp(p + vec2<i32>(ox, oy), vec2<i32>(0), vec2<i32>(dim) - vec2<i32>(1));
      let c = textureLoad(color_tex, q, 0).xyz;
      let n = textureLoad(normal_tex, q, 0).xyz;
      let d = textureLoad(depth_tex, q, 0).x;
      let wn = pow(max(dot(normalize(n0 * 2.0 - 1.0), normalize(n * 2.0 - 1.0)), 0.0), 32.0);
      let wd = exp(-abs(d - d0) * 48.0);
      let wc = w_color(c0, c);
      let w = wn * wd * wc;
      sum += c * w;
      wsum += w;
    }
  }
  textureStore(out_tex, p, vec4<f32>(sum / max(wsum, 1e-4), 1.0));
}
