
struct Camera {
    view: mat4x4<f32>,
    proj: mat4x4<f32>,
    view_proj: mat4x4<f32>,
    prev_view_proj: mat4x4<f32>,
    inv_view: mat4x4<f32>,
    inv_proj: mat4x4<f32>,
    position: vec4<f32>,
    resolution: vec4<f32>,
    jitter: vec4<f32>,
};

struct Meshlet {
    vertex_offset: u32,
    vertex_count: u32,
    triangle_offset: u32,
    triangle_count: u32,
    bounds_center: vec3<f32>,
    bounds_radius: f32,
    cone_axis: vec3<f32>,
    cone_cutoff: f32,
    lod_error: f32,
    material_id: u32,
    _pad0: u32,
    _pad1: u32,
};

struct Instance {
    transform: mat4x4<f32>,
    prev_transform: mat4x4<f32>,
    material_index: u32,
    meshlet_offset: u32,
    meshlet_count: u32,
    flags: u32,
};

@group(0) @binding(0) var<uniform> cam: Camera;
@group(0) @binding(1) var<storage, read> meshlets: array<Meshlet>;
@group(0) @binding(2) var<storage, read> instances: array<Instance>;
@group(0) @binding(3) var<storage, read_write> visible_meshlets: array<u32>;
@group(0) @binding(4) var<storage, read_write> indirect_args: array<u32>;

fn sphere_in_frustum(center_ws: vec3<f32>, radius: f32) -> bool {
    let clip = cam.view_proj * vec4<f32>(center_ws, 1.0);
    let w = max(abs(clip.w), 1e-5);
    let p = clip.xyz / w;
    let r = radius / w;
    return all(p + vec3<f32>(r) >= vec3<f32>(-1.2, -1.2, 0.0)) && all(p - vec3<f32>(r) <= vec3<f32>(1.2, 1.2, 1.0));
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i == 0u) {
        indirect_args[0] = 3u;
        indirect_args[1] = 1u;
        indirect_args[2] = 0u;
        indirect_args[3] = 0u;
    }
    if (i >= arrayLength(&meshlets)) {
        return;
    }

    let m = meshlets[i];
    let world_center = m.bounds_center;
    let visible = sphere_in_frustum(world_center, m.bounds_radius * 1.2);
    visible_meshlets[i] = select(0u, i + 1u, visible);
}
