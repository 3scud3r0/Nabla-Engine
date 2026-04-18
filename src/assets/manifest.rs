use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectManifest {
    pub scenes: Vec<SceneManifest>,
    pub meshes: Vec<MeshManifest>,
    pub textures: Vec<TextureManifest>,
    pub materials: Vec<MaterialManifest>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SceneManifest {
    pub name: String,
    pub root: PathBuf,
    pub default_camera: CameraPreset,
    pub instances: Vec<SceneInstanceManifest>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SceneInstanceManifest {
    pub mesh: String,
    pub material: String,
    pub transform: [[f32; 4]; 4],
    pub flags: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MeshManifest {
    pub name: String,
    pub source: PathBuf,
    pub lod_chain: Vec<PathBuf>,
    pub cluster_target_triangles: usize,
    pub cluster_target_vertices: usize,
    pub generate_meshlets: bool,
    pub generate_bvh: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TextureManifest {
    pub name: String,
    pub source: PathBuf,
    pub page_size: u32,
    pub layers: u32,
    pub is_srgb: bool,
    pub generate_mips: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MaterialManifest {
    pub name: String,
    pub base_color: [f32; 3],
    pub emissive: [f32; 3],
    pub roughness: f32,
    pub metallic: f32,
    pub transmission: f32,
    pub ior: f32,
    pub textures: MaterialTextureSet,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct MaterialTextureSet {
    pub base_color: Option<String>,
    pub normal: Option<String>,
    pub roughness: Option<String>,
    pub metallic: Option<String>,
    pub emissive: Option<String>,
    pub opacity: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CameraPreset {
    pub position: [f32; 3],
    pub target: [f32; 3],
    pub up: [f32; 3],
    pub fov_y_deg: f32,
    pub near_plane: f32,
    pub far_plane: f32,
}
