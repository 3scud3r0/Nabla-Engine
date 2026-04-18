struct Camera {
  view: mat4x4<f32>,
  proj: mat4x4<f32>,
  view_proj: mat4x4<f32>,
  prev_view_proj: mat4x4<f32>,
  inv_view: mat4x4<f32>,
  position: vec4<f32>,
  viewport: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var depth_tex: texture_2d<f32>;
@group(0) @binding(2) var normal_tex: texture_2d<f32>;
@group(0) @binding(3) var out_light: texture_storage_2d<rgba16float, write>;

fn hash3(p: vec3<u32>) -> f32 {
  let n = p.x * 1973u + p.y * 9277u + p.z * 26699u + 911u;
  return f32(n & 1023u) / 1023.0;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
  let dim = textureDimensions(depth_tex);
  if (gid.x >= dim.x || gid.y >= dim.y) {
    return;
  }
  let uv = vec2<i32>(gid.xy);
  let d = textureLoad(depth_tex, uv, 0).x;
  let n = normalize(textureLoad(normal_tex, uv, 0).xyz * 2.0 - 1.0);
  let sun_dir = normalize(vec3<f32>(-0.35, 0.8, -0.28));
  let cos_term = max(dot(n, sun_dir), 0.0);
  let noise = hash3(gid) * 0.12;
  let visibility = select(0.25, 1.0, d < 0.999 && cos_term > 0.1);
  let shadow = vec3<f32>((cos_term + noise) * visibility);
  textureStore(out_light, uv, vec4<f32>(shadow, 1.0));
}
