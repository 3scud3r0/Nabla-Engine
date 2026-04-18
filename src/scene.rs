use glam::{Mat4, Quat, Vec3};

use crate::meshlet::{build_meshlets, flatten_meshlets, GpuMeshlet, Mesh};

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuMaterial {
    pub base_color: [f32; 4],
    pub emissive: [f32; 4],
    pub roughness_metallic_transmission_ior: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuInstance {
    pub transform: [[f32; 4]; 4],
    pub prev_transform: [[f32; 4]; 4],
    pub material_index: u32,
    pub meshlet_offset: u32,
    pub meshlet_count: u32,
    pub flags: u32,
}

#[derive(Clone, Debug)]
pub struct Material {
    pub base_color: Vec3,
    pub emissive: Vec3,
    pub roughness: f32,
    pub metallic: f32,
    pub transmission: f32,
    pub ior: f32,
}

#[derive(Clone, Debug)]
pub struct Entity {
    pub transform: Mat4,
    pub prev_transform: Mat4,
    pub material_index: usize,
    pub meshlet_offset: u32,
    pub meshlet_count: u32,
    pub flags: u32,
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub materials: Vec<Material>,
    pub entities: Vec<Entity>,
    pub meshlet_vertices: Vec<[f32; 4]>,
    pub meshlet_triangles: Vec<[u32; 4]>,
    pub gpu_meshlets: Vec<GpuMeshlet>,
    pub time: f32,
}

impl Scene {
    pub fn example_city_block() -> Self {
        let materials = vec![
            Material {
                base_color: Vec3::new(0.72, 0.74, 0.78),
                emissive: Vec3::ZERO,
                roughness: 0.85,
                metallic: 0.0,
                transmission: 0.0,
                ior: 1.5,
            },
            Material {
                base_color: Vec3::new(0.9, 0.7, 0.35),
                emissive: Vec3::ZERO,
                roughness: 0.12,
                metallic: 1.0,
                transmission: 0.0,
                ior: 1.5,
            },
            Material {
                base_color: Vec3::new(1.0, 1.0, 1.0),
                emissive: Vec3::new(25.0, 22.0, 18.0),
                roughness: 1.0,
                metallic: 0.0,
                transmission: 0.0,
                ior: 1.0,
            },
            Material {
                base_color: Vec3::new(0.97, 0.98, 1.0),
                emissive: Vec3::ZERO,
                roughness: 0.02,
                metallic: 0.0,
                transmission: 1.0,
                ior: 1.45,
            },
        ];

        let cube = Mesh::cube(1.0);
        let meshlets = build_meshlets(&cube, 16, 32, 0);
        let (meshlet_vertices, meshlet_triangles, gpu_meshlets) = flatten_meshlets(&cube, &meshlets);

        let mut entities = Vec::new();
        for x in -6..=6 {
            for z in -6..=6 {
                let xf = x as f32;
                let zf = z as f32;
                let h = ((x * x + z * z) % 5 + 1) as f32;
                let scale = Vec3::new(1.5, h * 1.5 + 0.8, 1.5);
                let pos = Vec3::new(xf * 3.2, scale.y * 0.5 - 0.5, zf * 3.2);
                let rot = Quat::from_rotation_y((x as f32 * 0.2 + z as f32 * 0.13).sin());
                let transform = Mat4::from_scale_rotation_translation(scale, rot, pos);
                entities.push(Entity {
                    prev_transform: transform,
                    transform,
                    material_index: if ((x as i32) + (z as i32)).abs() % 7 == 0 { 1 } else { 0 },
                    meshlet_offset: 0,
                    meshlet_count: gpu_meshlets.len() as u32,
                    flags: 0,
                });
            }
        }

        entities.push(Entity {
            prev_transform: Mat4::from_scale_rotation_translation(
                Vec3::new(20.0, 0.2, 20.0),
                Quat::IDENTITY,
                Vec3::new(0.0, -0.6, 0.0),
            ),
            transform: Mat4::from_scale_rotation_translation(
                Vec3::new(20.0, 0.2, 20.0),
                Quat::IDENTITY,
                Vec3::new(0.0, -0.6, 0.0),
            ),
            material_index: 0,
            meshlet_offset: 0,
            meshlet_count: gpu_meshlets.len() as u32,
            flags: 0,
        });

        entities.push(Entity {
            prev_transform: Mat4::from_scale_rotation_translation(
                Vec3::new(3.0, 0.1, 3.0),
                Quat::IDENTITY,
                Vec3::new(0.0, 8.0, 0.0),
            ),
            transform: Mat4::from_scale_rotation_translation(
                Vec3::new(3.0, 0.1, 3.0),
                Quat::IDENTITY,
                Vec3::new(0.0, 8.0, 0.0),
            ),
            material_index: 2,
            meshlet_offset: 0,
            meshlet_count: gpu_meshlets.len() as u32,
            flags: 1,
        });

        entities.push(Entity {
            prev_transform: Mat4::from_scale_rotation_translation(
                Vec3::new(2.0, 2.0, 2.0),
                Quat::IDENTITY,
                Vec3::new(0.0, 1.6, 0.0),
            ),
            transform: Mat4::from_scale_rotation_translation(
                Vec3::new(2.0, 2.0, 2.0),
                Quat::IDENTITY,
                Vec3::new(0.0, 1.6, 0.0),
            ),
            material_index: 3,
            meshlet_offset: 0,
            meshlet_count: gpu_meshlets.len() as u32,
            flags: 0,
        });

        Self {
            materials,
            entities,
            meshlet_vertices,
            meshlet_triangles,
            gpu_meshlets,
            time: 0.0,
        }
    }

    pub fn animate(&mut self) {
        self.time += 1.0 / 60.0;
        for (i, e) in self.entities.iter_mut().enumerate() {
            e.prev_transform = e.transform;
            if i % 19 == 0 {
                let t = self.time + i as f32 * 0.13;
                let pos = Vec3::new(t.sin() * 8.0, 1.0 + (t * 1.7).sin() * 0.25, t.cos() * 8.0);
                e.transform = Mat4::from_scale_rotation_translation(
                    Vec3::splat(0.35),
                    Quat::from_rotation_y(t * 1.2),
                    pos,
                );
                e.material_index = 1;
            }
        }
    }

    pub fn gpu_materials(&self) -> Vec<GpuMaterial> {
        self.materials
            .iter()
            .map(|m| GpuMaterial {
                base_color: [m.base_color.x, m.base_color.y, m.base_color.z, 1.0],
                emissive: [m.emissive.x, m.emissive.y, m.emissive.z, 1.0],
                roughness_metallic_transmission_ior: [m.roughness, m.metallic, m.transmission, m.ior],
            })
            .collect()
    }

    pub fn gpu_instances(&self) -> Vec<GpuInstance> {
        self.entities
            .iter()
            .map(|e| GpuInstance {
                transform: e.transform.to_cols_array_2d(),
                prev_transform: e.prev_transform.to_cols_array_2d(),
                material_index: e.material_index as u32,
                meshlet_offset: e.meshlet_offset,
                meshlet_count: e.meshlet_count,
                flags: e.flags,
            })
            .collect()
    }
}
