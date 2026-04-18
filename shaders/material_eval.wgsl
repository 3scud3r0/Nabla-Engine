struct SurfaceSample {
  base_color: vec3<f32>,
  emissive: vec3<f32>,
  roughness: f32,
  metallic: f32,
  normal_ts: vec3<f32>,
};

fn fresnel_schlick(cos_theta: vec3<f32>, f0: vec3<f32>) -> vec3<f32> {
  let x = clamp(vec3<f32>(1.0) - cos_theta, vec3<f32>(0.0), vec3<f32>(1.0));
  return f0 + (vec3<f32>(1.0) - f0) * x * x * x * x * x;
}

fn evaluate_default_material(uv: vec2<f32>, base_color: vec3<f32>, roughness: f32, metallic: f32) -> SurfaceSample {
  let checker = select(0.15, 0.85, ((i32(floor(uv.x * 6.0)) + i32(floor(uv.y * 6.0))) & 1) == 0);
  let color = base_color * checker;
  let emissive = max(vec3<f32>(0.0), base_color - vec3<f32>(0.92)) * 8.0;
  let normal_ts = normalize(vec3<f32>(sin(uv.x * 16.0) * 0.2, cos(uv.y * 16.0) * 0.2, 1.0));
  return SurfaceSample(color, emissive, roughness, metallic, normal_ts);
}
