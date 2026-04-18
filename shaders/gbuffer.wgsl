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

struct SdfSample {
    dist: f32,
    albedo: vec3<f32>,
    material: vec4<f32>,
};

fn ray_dir(uv: vec2<f32>) -> vec3<f32> {
    let ndc = vec4<f32>(uv * 2.0 - 1.0, 1.0, 1.0);
    let view = cam.inv_proj * ndc;
    let dir_view = normalize(vec3<f32>(view.xy, -1.0));
    return normalize((cam.inv_view * vec4<f32>(dir_view, 0.0)).xyz);
}

fn sdf_sphere(p: vec3<f32>, c: vec3<f32>, r: f32) -> f32 {
    return length(p - c) - r;
}

fn sdf_box(p: vec3<f32>, c: vec3<f32>, b: vec3<f32>) -> f32 {
    let q = abs(p - c) - b;
    return length(max(q, vec3<f32>(0.0))) + min(max(q.x, max(q.y, q.z)), 0.0);
}

fn sdf_torus(p: vec3<f32>, c: vec3<f32>, t: vec2<f32>) -> f32 {
    let q = vec2<f32>(length((p - c).xz) - t.x, (p - c).y);
    return length(q) - t.y;
}

fn merge(a: SdfSample, b: SdfSample) -> SdfSample {
    if (b.dist < a.dist) {
        return b;
    }
    return a;
}

fn scene_sdf(p: vec3<f32>) -> SdfSample {
    var s = SdfSample(1e6, vec3<f32>(0.0), vec4<f32>(0.0));

    // chão implícito (y + 0.5 = 0)
    let checker = select(0.18, 0.82, (i32(floor(p.x)) + i32(floor(p.z))) & 1 == 0);
    s = merge(s, SdfSample(p.y + 0.5, vec3<f32>(checker), vec4<f32>(0.85, 0.0, 0.0, 1.5)));

    s = merge(s, SdfSample(
        sdf_sphere(p, vec3<f32>(0.0, 1.6, 0.0), 2.0),
        vec3<f32>(0.98, 0.99, 1.0),
        vec4<f32>(0.02, 0.0, 1.0, 1.45),
    ));

    s = merge(s, SdfSample(
        sdf_box(p, vec3<f32>(-3.2, 1.0, -1.8), vec3<f32>(0.9, 0.9, 0.9)),
        vec3<f32>(0.88, 0.52, 0.24),
        vec4<f32>(0.2, 1.0, 0.0, 1.5),
    ));

    s = merge(s, SdfSample(
        sdf_torus(p, vec3<f32>(3.7, 1.0, 1.0), vec2<f32>(0.85, 0.3)),
        vec3<f32>(1.0, 1.0, 1.0),
        vec4<f32>(1.0, 0.0, 0.0, 1.0),
    ));

    return s;
}

fn calc_normal(p: vec3<f32>) -> vec3<f32> {
    let e = 0.0015;
    let x = scene_sdf(p + vec3<f32>(e, 0.0, 0.0)).dist - scene_sdf(p - vec3<f32>(e, 0.0, 0.0)).dist;
    let y = scene_sdf(p + vec3<f32>(0.0, e, 0.0)).dist - scene_sdf(p - vec3<f32>(0.0, e, 0.0)).dist;
    let z = scene_sdf(p + vec3<f32>(0.0, 0.0, e)).dist - scene_sdf(p - vec3<f32>(0.0, 0.0, e)).dist;
    return normalize(vec3<f32>(x, y, z));
}

fn raymarch(ro: vec3<f32>, rd: vec3<f32>) -> Hit {
    var t = 0.0;
    var best = scene_sdf(ro);

    for (var i = 0; i < 128; i = i + 1) {
        let p = ro + rd * t;
        best = scene_sdf(p);
        if (best.dist < 0.001) {
            let n = calc_normal(p);
            return Hit(t, n, best.albedo, best.material, true);
        }
        t = t + best.dist;
        if (t > 120.0) {
            break;
        }
    }

    return Hit(1e9, vec3<f32>(0.0), vec3<f32>(0.0), vec4<f32>(0.0), false);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let size = vec2<u32>(u32(cam.resolution.x), u32(cam.resolution.y));
    if (gid.x >= size.x || gid.y >= size.y) { return; }

    let uv = (vec2<f32>(gid.xy) + 0.5) / vec2<f32>(size);
    let ro = cam.position.xyz;
    let rd = ray_dir(uv);
    let best = raymarch(ro, rd);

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
