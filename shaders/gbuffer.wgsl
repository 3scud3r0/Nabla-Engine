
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
@group(0) @binding(1) var depth_tex: texture_storage_2d<r32float, write>;
@group(0) @binding(2) var normal_tex: texture_storage_2d<rgba16float, write>;
@group(0) @binding(3) var albedo_tex: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(4) var material_tex: texture_storage_2d<rgba16float, write>;
@group(0) @binding(5) var motion_tex: texture_storage_2d<rg16float, write>;

struct Hit {
    t: f32,
    n: vec3<f32>,
    albedo: vec3<f32>,
    material: vec4<f32>,
    valid: bool,
};

fn ray_dir(uv: vec2<f32>) -> vec3<f32> {
    let ndc = vec4<f32>(uv * 2.0 - 1.0, 1.0, 1.0);
    let view = cam.inv_proj * ndc;
    let dir_view = normalize(vec3<f32>(view.xy, -1.0));
    let dir_world = normalize((cam.inv_view * vec4<f32>(dir_view, 0.0)).xyz);
    return dir_world;
}

fn plane_hit(ro: vec3<f32>, rd: vec3<f32>, y: f32) -> Hit {
    let denom = rd.y;
    if (abs(denom) < 1e-4) {
        return Hit(1e9, vec3<f32>(0.0), vec3<f32>(0.0), vec4<f32>(0.0), false);
    }
    let t = (y - ro.y) / denom;
    if (t <= 0.0) {
        return Hit(1e9, vec3<f32>(0.0), vec3<f32>(0.0), vec4<f32>(0.0), false);
    }
    let p = ro + rd * t;
    let checker = select(0.18, 0.82, (i32(floor(p.x)) + i32(floor(p.z))) & 1 == 0);
    return Hit(t, vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(checker), vec4<f32>(0.85, 0.0, 0.0, 1.5), true);
}

fn sphere_hit(ro: vec3<f32>, rd: vec3<f32>, c: vec3<f32>, r: f32, albedo: vec3<f32>, material: vec4<f32>) -> Hit {
    let oc = ro - c;
    let b = dot(oc, rd);
    let c0 = dot(oc, oc) - r * r;
    let h = b * b - c0;
    if (h < 0.0) {
        return Hit(1e9, vec3<f32>(0.0), vec3<f32>(0.0), vec4<f32>(0.0), false);
    }
    let s = sqrt(h);
    var t = -b - s;
    if (t <= 0.0) {
        t = -b + s;
    }
    if (t <= 0.0) {
        return Hit(1e9, vec3<f32>(0.0), vec3<f32>(0.0), vec4<f32>(0.0), false);
    }
    let p = ro + rd * t;
    let n = normalize(p - c);
    return Hit(t, n, albedo, material, true);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let size = vec2<u32>(u32(cam.resolution.x), u32(cam.resolution.y));
    if (gid.x >= size.x || gid.y >= size.y) { return; }

    let uv = (vec2<f32>(gid.xy) + 0.5) / vec2<f32>(size);
    let ro = cam.position.xyz;
    let rd = ray_dir(uv);

    var best = Hit(1e9, vec3<f32>(0.0), vec3<f32>(0.0), vec4<f32>(0.0), false);
    let ground = plane_hit(ro, rd, -0.5);
    if (ground.valid && ground.t < best.t) { best = ground; }

    let s0 = sphere_hit(ro, rd, vec3<f32>(0.0, 1.6, 0.0), 2.0, vec3<f32>(0.98, 0.99, 1.0), vec4<f32>(0.02, 0.0, 1.0, 1.45));
    if (s0.valid && s0.t < best.t) { best = s0; }

    let s1 = sphere_hit(ro, rd, vec3<f32>(-3.0, 1.0, -2.0), 1.1, vec3<f32>(0.90, 0.72, 0.35), vec4<f32>(0.14, 1.0, 0.0, 1.5));
    if (s1.valid && s1.t < best.t) { best = s1; }

    let s2 = sphere_hit(ro, rd, vec3<f32>(4.0, 1.0, 1.0), 0.9, vec3<f32>(1.0, 1.0, 1.0), vec4<f32>(1.0, 0.0, 0.0, 1.0));
    if (s2.valid && s2.t < best.t) { best = s2; }

    if (!best.valid) {
        textureStore(depth_tex, vec2<i32>(gid.xy), vec4<f32>(1e9, 0.0, 0.0, 0.0));
        textureStore(normal_tex, vec2<i32>(gid.xy), vec4<f32>(0.0, 0.0, 0.0, 0.0));
        textureStore(albedo_tex, vec2<i32>(gid.xy), vec4<f32>(0.03, 0.06, 0.12, 1.0));
        textureStore(material_tex, vec2<i32>(gid.xy), vec4<f32>(1.0, 0.0, 0.0, 1.0));
        textureStore(motion_tex, vec2<i32>(gid.xy), vec4<f32>(0.0, 0.0, 0.0, 0.0));
        return;
    }

    let hit_p = ro + rd * best.t;
    let prev_clip = cam.prev_view_proj * vec4<f32>(hit_p, 1.0);
    let curr_clip = cam.view_proj * vec4<f32>(hit_p, 1.0);
    let prev_ndc = prev_clip.xy / max(prev_clip.w, 1e-5);
    let curr_ndc = curr_clip.xy / max(curr_clip.w, 1e-5);
    let motion = curr_ndc - prev_ndc;

    textureStore(depth_tex, vec2<i32>(gid.xy), vec4<f32>(best.t, 0.0, 0.0, 0.0));
    textureStore(normal_tex, vec2<i32>(gid.xy), vec4<f32>(best.n * 0.5 + 0.5, 1.0));
    textureStore(albedo_tex, vec2<i32>(gid.xy), vec4<f32>(best.albedo, 1.0));
    textureStore(material_tex, vec2<i32>(gid.xy), best.material);
    textureStore(motion_tex, vec2<i32>(gid.xy), vec4<f32>(motion, 0.0, 0.0));
}
