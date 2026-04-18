use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

use anyhow::{Context, Result};
use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::scene::Material;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MaterialAsset {
    pub id: u32,
    pub name: String,
    pub base_color: [f32; 3],
    pub emissive: [f32; 3],
    pub roughness: f32,
    pub metallic: f32,
    pub transmission: f32,
    pub ior: f32,
    pub textures: BTreeMap<String, PathBuf>,
    pub keywords: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MaterialLibrary {
    pub materials: Vec<MaterialAsset>,
}

impl MaterialLibrary {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let text = fs::read_to_string(path).with_context(|| format!("falha lendo material lib {}", path.display()))?;
        let lib = toml::from_str(&text).context("falha parseando material lib")?;
        Ok(lib)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| format!("falha criando {}", parent.display()))?;
        }
        let text = toml::to_string_pretty(self).context("falha serializando material lib")?;
        fs::write(path, text).with_context(|| format!("falha escrevendo {}", path.display()))?;
        Ok(())
    }

    pub fn material(&self, id: u32) -> Option<&MaterialAsset> {
        self.materials.iter().find(|m| m.id == id)
    }

    pub fn find_by_keyword(&self, keyword: &str) -> Vec<&MaterialAsset> {
        let keyword = keyword.to_lowercase();
        self.materials.iter().filter(|m| {
            m.name.to_lowercase().contains(&keyword)
                || m.keywords.iter().any(|k| k.to_lowercase().contains(&keyword))
        }).collect()
    }

    pub fn to_runtime_materials(&self) -> Vec<Material> {
        self.materials.iter().map(|m| Material {
            base_color: Vec3::from_array(m.base_color),
            emissive: Vec3::from_array(m.emissive),
            roughness: m.roughness,
            metallic: m.metallic,
            transmission: m.transmission,
            ior: m.ior,
        }).collect()
    }

    pub fn default_library() -> Self {
        Self {
            materials: vec![
                MaterialAsset {
                    id: 0,
                    name: "Concrete_Warm".into(),
                    base_color: [0.72, 0.72, 0.70],
                    emissive: [0.0, 0.0, 0.0],
                    roughness: 0.92,
                    metallic: 0.0,
                    transmission: 0.0,
                    ior: 1.5,
                    textures: BTreeMap::new(),
                    keywords: vec!["wall".into(), "floor".into(), "city".into()],
                },
                MaterialAsset {
                    id: 1,
                    name: "Metal_Brushed_Gold".into(),
                    base_color: [0.98, 0.79, 0.32],
                    emissive: [0.0, 0.0, 0.0],
                    roughness: 0.15,
                    metallic: 1.0,
                    transmission: 0.0,
                    ior: 1.5,
                    textures: BTreeMap::new(),
                    keywords: vec!["hero".into(), "metal".into()],
                },
                MaterialAsset {
                    id: 2,
                    name: "AreaLight_WhiteWarm".into(),
                    base_color: [1.0, 1.0, 1.0],
                    emissive: [30.0, 28.0, 22.0],
                    roughness: 1.0,
                    metallic: 0.0,
                    transmission: 0.0,
                    ior: 1.0,
                    textures: BTreeMap::new(),
                    keywords: vec!["light".into(), "emissive".into()],
                },
            ],
        }
    }
}
