use std::{collections::HashMap, fs, path::{Path, PathBuf}};

use anyhow::{bail, Context, Result};
use glam::{Mat4, Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::{meshlet::Mesh, scene::{Entity, Material, Scene}};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImportedMaterial {
    pub name: String,
    pub base_color: [f32; 3],
    pub emissive: [f32; 3],
    pub roughness: f32,
    pub metallic: f32,
    pub transmission: f32,
    pub ior: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImportedSubMesh {
    pub name: String,
    pub vertices: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
    pub material: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImportedNode {
    pub name: String,
    pub transform: [[f32; 4]; 4],
    pub mesh: Option<String>,
    pub children: Vec<ImportedNode>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImportedScene {
    pub name: String,
    pub meshes: HashMap<String, ImportedSubMesh>,
    pub materials: Vec<ImportedMaterial>,
    pub root: ImportedNode,
}

pub struct ImportOptions {
    pub recenter: bool,
    pub uniform_scale: f32,
    pub generate_missing_normals: bool,
    pub deduplicate_vertices: bool,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self {
            recenter: true,
            uniform_scale: 1.0,
            generate_missing_normals: true,
            deduplicate_vertices: false,
        }
    }
}

pub struct SceneImporter;

impl SceneImporter {
    pub fn load_scene(path: impl AsRef<Path>, options: &ImportOptions) -> Result<ImportedScene> {
        let path = path.as_ref();
        let text = fs::read_to_string(path).with_context(|| format!("falha lendo {}", path.display()))?;
        let mut scene: ImportedScene = if path.extension().and_then(|x| x.to_str()) == Some("json") {
            serde_json::from_str(&text).context("falha parseando json")?
        } else {
            toml::from_str(&text).context("falha parseando toml")?
        };
        Self::sanitize_scene(&mut scene, options)?;
        Ok(scene)
    }

    fn sanitize_scene(scene: &mut ImportedScene, options: &ImportOptions) -> Result<()> {
        for mesh in scene.meshes.values_mut() {
            if mesh.vertices.is_empty() || mesh.indices.len() < 3 {
                bail!("mesh {} inválida", mesh.name);
            }
            if options.generate_missing_normals && mesh.normals.len() != mesh.vertices.len() {
                mesh.normals = Self::generate_normals(&mesh.vertices, &mesh.indices);
            }
            if mesh.uvs.len() != mesh.vertices.len() {
                mesh.uvs = vec![[0.0, 0.0]; mesh.vertices.len()];
            }
            if options.uniform_scale != 1.0 {
                for v in &mut mesh.vertices {
                    v[0] *= options.uniform_scale;
                    v[1] *= options.uniform_scale;
                    v[2] *= options.uniform_scale;
                }
            }
            if options.recenter {
                let center = Self::mesh_center(&mesh.vertices);
                for v in &mut mesh.vertices {
                    v[0] -= center.x;
                    v[1] -= center.y;
                    v[2] -= center.z;
                }
            }
            if options.deduplicate_vertices {
                Self::deduplicate(mesh);
            }
        }
        Ok(())
    }

    fn mesh_center(vertices: &[[f32; 3]]) -> Vec3 {
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for v in vertices {
            let p = Vec3::from_array(*v);
            min = min.min(p);
            max = max.max(p);
        }
        (min + max) * 0.5
    }

    fn generate_normals(vertices: &[[f32; 3]], indices: &[u32]) -> Vec<[f32; 3]> {
        let mut out = vec![Vec3::ZERO; vertices.len()];
        for tri in indices.chunks_exact(3) {
            let a = Vec3::from_array(vertices[tri[0] as usize]);
            let b = Vec3::from_array(vertices[tri[1] as usize]);
            let c = Vec3::from_array(vertices[tri[2] as usize]);
            let n = (b - a).cross(c - a).normalize_or_zero();
            out[tri[0] as usize] += n;
            out[tri[1] as usize] += n;
            out[tri[2] as usize] += n;
        }
        out.into_iter().map(|n| n.normalize_or_zero().to_array()).collect()
    }

    fn deduplicate(mesh: &mut ImportedSubMesh) {
        let mut map: HashMap<(i32, i32, i32, i32, i32), u32> = HashMap::new();
        let mut new_vertices = Vec::new();
        let mut new_normals = Vec::new();
        let mut new_uvs = Vec::new();
        let mut remap = vec![0u32; mesh.vertices.len()];

        for i in 0..mesh.vertices.len() {
            let v = mesh.vertices[i];
            let uv = mesh.uvs.get(i).copied().unwrap_or([0.0, 0.0]);
            let key = (
                (v[0] * 4096.0) as i32,
                (v[1] * 4096.0) as i32,
                (v[2] * 4096.0) as i32,
                (uv[0] * 4096.0) as i32,
                (uv[1] * 4096.0) as i32,
            );
            let idx = *map.entry(key).or_insert_with(|| {
                let id = new_vertices.len() as u32;
                new_vertices.push(v);
                new_normals.push(mesh.normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]));
                new_uvs.push(uv);
                id
            });
            remap[i] = idx;
        }

        for index in &mut mesh.indices {
            *index = remap[*index as usize];
        }
        mesh.vertices = new_vertices;
        mesh.normals = new_normals;
        mesh.uvs = new_uvs;
    }

    pub fn imported_to_runtime(scene: &ImportedScene) -> Result<Scene> {
        let materials: Vec<Material> = scene.materials.iter().map(|m| Material {
            base_color: Vec3::from_array(m.base_color),
            emissive: Vec3::from_array(m.emissive),
            roughness: m.roughness,
            metallic: m.metallic,
            transmission: m.transmission,
            ior: m.ior,
        }).collect();

        let mut runtime = Scene::example_city_block();
        runtime.materials = if materials.is_empty() { runtime.materials } else { materials };
        runtime.entities.clear();
        runtime.time = 0.0;

        Self::flatten_nodes(&scene.root, Mat4::IDENTITY, &mut runtime.entities);
        if runtime.entities.is_empty() {
            runtime.entities.push(Entity {
                transform: Mat4::IDENTITY,
                prev_transform: Mat4::IDENTITY,
                material_index: 0,
                meshlet_offset: 0,
                meshlet_count: runtime.gpu_meshlets.len() as u32,
                flags: 0,
            });
        }
        Ok(runtime)
    }

    fn flatten_nodes(node: &ImportedNode, parent: Mat4, out: &mut Vec<Entity>) {
        let local = Mat4::from_cols_array_2d(&node.transform);
        let world = parent * local;
        if node.mesh.is_some() {
            out.push(Entity {
                transform: world,
                prev_transform: world,
                material_index: 0,
                meshlet_offset: 0,
                meshlet_count: 1,
                flags: 0,
            });
        }
        for child in &node.children {
            Self::flatten_nodes(child, world, out);
        }
    }

    pub fn procedural_quad(name: &str, size: Vec2, material: &str) -> ImportedSubMesh {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        ImportedSubMesh {
            name: name.into(),
            vertices: vec![[-hx, 0.0, -hy], [hx, 0.0, -hy], [hx, 0.0, hy], [-hx, 0.0, hy]],
            normals: vec![[0.0, 1.0, 0.0]; 4],
            uvs: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            indices: vec![0, 1, 2, 0, 2, 3],
            material: material.into(),
        }
    }

    pub fn save_scene(scene: &ImportedScene, path: impl Into<PathBuf>) -> Result<()> {
        let path = path.into();
        let text = toml::to_string_pretty(scene).context("falha serializando imported scene")?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| format!("falha criando {}", parent.display()))?;
        }
        fs::write(&path, text).with_context(|| format!("falha escrevendo {}", path.display()))?;
        Ok(())
    }

    pub fn build_runtime_mesh(mesh: &ImportedSubMesh) -> Mesh {
        Mesh {
            positions: mesh.vertices.iter().map(|v| Vec3::from_array(*v)).collect(),
            normals: mesh.normals.iter().map(|n| Vec3::from_array(*n)).collect(),
            tangents: vec![glam::Vec4::new(1.0, 0.0, 0.0, 1.0); mesh.vertices.len()],
            uvs: mesh.uvs.clone(),
            indices: mesh.indices.clone(),
        }
    }
}
