struct Camera {
  view: mat4x4<f32>,
  proj: mat4x4<f32>,
  view_proj: mat4x4<f32>,
  prev_view_proj: mat4x4<f32>,
  inv_view: mat4x4<f32>,
  position: vec4<f32>,
  viewport: vec4<f32>,
};

struct GpuMeshlet {
  vertex_offset: u32,
  triangle_offset: u32,
  vertex_count: u32,
  triangle_count: u32,
  bounds_center_radius: vec4<f32>,
  cone_axis_cutoff: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var<storage, read> meshlets: array<GpuMeshlet>;
@group(0) @binding(2) var<storage, read> vertices: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read> visible_meshlets: array<u32>;
@group(0) @binding(4) var albedo_tex: texture_2d<u32>;
@group(0) @binding(5) var out_radiance: texture_storage_2d<rgba16float, write>;

fn ndc_to_uv(ndc: vec2<f32>) -> vec2<i32> {
  let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 1.0 - (ndc.y * 0.5 + 0.5));
  return vec2<i32>(uv * camera.viewport.xy);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
  if (gid.x >= u32(camera.viewport.x) || gid.y >= u32(camera.viewport.y)) {
    return;
  }

  let dim = textureDimensions(albedo_tex);
  let clamped = vec2<i32>(min(gid.xy, dim - vec2<u32>(1u)));
  let albedo_u = textureLoad(albedo_tex, clamped, 0);
  let albedo = vec3<f32>(albedo_u.xyz) / 255.0;

  let p = (vec2<f32>(gid.xy) + vec2<f32>(0.5)) / camera.viewport.xy;
  let ndc = vec2<f32>(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0);
  let vignette = smoothstep(1.2, 0.2, length(ndc));

  var meshlet_term = 0.0;
  let sample_count = min(32u, arrayLength(&visible_meshlets));
  for (var i = 0u; i < sample_count; i = i + 1u) {
    let meshlet_index = visible_meshlets[i];
    let m = meshlets[meshlet_index];
    let center = m.bounds_center_radius.xyz;
    let clip = camera.view_proj * vec4<f32>(center, 1.0);
    if (abs(clip.w) > 1e-5) {
      let q = clip.xyz / clip.w;
      let d = distance(q.xy, ndc);
      meshlet_term = meshlet_term + exp(-d * 18.0) * 0.01;
    }
  }

  let shaded = albedo * (0.3 + 0.7 * vignette) + vec3<f32>(meshlet_term);
  textureStore(out_radiance, vec2<i32>(gid.xy), vec4<f32>(shaded, 1.0));
}
