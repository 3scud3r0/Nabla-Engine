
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

@group(0) @binding(0) var<uniform> cam: Camera;
@group(0) @binding(1) var depth_tex: texture_2d<f32>;
@group(0) @binding(2) var normal_tex: texture_2d<f32>;
@group(0) @binding(3) var albedo_tex: texture_2d<f32>;
@group(0) @binding(4) var material_tex: texture_2d<f32>;
@group(0) @binding(5) var probe_tex: texture_3d<f32>;
@group(0) @binding(6) var out_tex: texture_storage_2d<rgba16float, write>;

fn reconstruct_world(uv: vec2<f32>, depth: f32) -> vec3<f32> {
    let clip = vec4<f32>(uv * 2.0 - 1.0, 1.0, 1.0);
    let view = cam.inv_proj * clip;
    let dir_view = normalize(vec3<f32>(view.xy, -1.0));
    let dir_world = normalize((cam.inv_view * vec4<f32>(dir_view, 0.0)).xyz);
    return cam.position.xyz + dir_world * depth;
}

fn fresnel_schlick(cos_theta: f32, f0: vec3<f32>) -> vec3<f32> {
    let x = clamp(1.0 - cos_theta, 0.0, 1.0);
    return f0 + (vec3<f32>(1.0) - f0) * x * x * x * x * x;
}

fn sample_probe(world_pos: vec3<f32>) -> vec3<f32> {
    let dims = textureDimensions(probe_tex);
    let uvw = clamp(world_pos * vec3<f32>(0.03, 0.06, 0.03) + vec3<f32>(0.5, 0.25, 0.5), vec3<f32>(0.0), vec3<f32>(0.999));
    let p = vec3<i32>(uvw * vec3<f32>(dims));
    return textureLoad(probe_tex, p, 0).xyz;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let size = vec2<i32>(textureDimensions(depth_tex, 0));
    if (i32(gid.x) >= size.x || i32(gid.y) >= size.y) { return; }

    let p = vec2<i32>(gid.xy);
    let depth = textureLoad(depth_tex, p, 0).x;
    let normal_raw = textureLoad(normal_tex, p, 0).xyz;
    let albedo = textureLoad(albedo_tex, p, 0).xyz;
    let m = textureLoad(material_tex, p, 0);

    if (depth > 1e8) {
        let sky = vec3<f32>(0.03, 0.06, 0.12);
        textureStore(out_tex, p, vec4<f32>(sky, 1.0));
        return;
    }

    let uv = (vec2<f32>(gid.xy) + 0.5) / vec2<f32>(size);
    let n = normalize(normal_raw * 2.0 - 1.0);
    let wp = reconstruct_world(uv, depth);
    let v = normalize(cam.position.xyz - wp);

    let sun_dir = normalize(vec3<f32>(-0.6, 0.9, -0.35));
    let l = sun_dir;
    let h = normalize(v + l);

    let roughness = m.x;
    let metallic = m.y;
    let transmission = m.z;
    let base_f0 = mix(vec3<f32>(0.04), albedo, vec3<f32>(metallic));
    let F = fresnel_schlick(max(dot(v, h), 0.0), base_f0);
    let ndotl = max(dot(n, l), 0.0);

    let diffuse = (1.0 - metallic) * (1.0 - transmission) * albedo * ndotl * 0.318309886;
    let specular = F * pow(max(dot(n, h), 0.0), mix(128.0, 8.0, roughness)) * ndotl;

    let sun = vec3<f32>(7.0, 6.6, 5.8) * (diffuse + specular);
    let gi = sample_probe(wp) * (0.5 + 0.5 * max(n.y, 0.0)) * albedo;
    let emissive = select(vec3<f32>(0.0), vec3<f32>(22.0, 18.0, 14.0), roughness > 0.99 && metallic < 0.01 && transmission < 0.01 && length(albedo - vec3<f32>(1.0)) < 0.05);

    textureStore(out_tex, p, vec4<f32>(sun + gi + emissive, 1.0));
}
