struct Meshlet {
  vertex_offset: u32,
  triangle_offset: u32,
  vertex_count: u32,
  triangle_count: u32,
  bounds_center_radius: vec4<f32>,
  cone_axis_cutoff: vec4<f32>,
};

@group(0) @binding(0) var<uniform> view_proj: mat4x4<f32>;
@group(0) @binding(1) var<storage, read> meshlets: array<Meshlet>;
@group(0) @binding(2) var hiz: texture_2d<f32>;
@group(0) @binding(3) var<storage, read_write> visible: array<u32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
  let i = gid.x;
  if (i >= arrayLength(&meshlets)) { return; }
  let m = meshlets[i];
  let center = m.bounds_center_radius.xyz;
  let radius = m.bounds_center_radius.w;
  let clip = view_proj * vec4<f32>(center, 1.0);
  if (abs(clip.w) < 1e-5) { visible[i] = 0u; return; }
  let ndc = clip.xyz / clip.w;
  let uv = vec2<i32>((ndc.xy * vec2<f32>(0.5, -0.5) + vec2<f32>(0.5)) * vec2<f32>(textureDimensions(hiz)));
  let d = textureLoad(hiz, clamp(uv, vec2<i32>(0), vec2<i32>(textureDimensions(hiz)) - vec2<i32>(1)), 0).x;
  let conservative_depth = ndc.z - radius * 0.02;
  visible[i] = select(0u, 1u, conservative_depth <= d + 0.001);
}
