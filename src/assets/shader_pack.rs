use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShaderAsset {
    pub name: String,
    pub path: PathBuf,
    pub stage: String,
    pub entry_point: String,
    pub defines: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShaderPack {
    pub name: String,
    pub shaders: Vec<ShaderAsset>,
}

impl ShaderPack {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let text = fs::read_to_string(path).with_context(|| format!("falha lendo shader pack {}", path.display()))?;
        let pack = toml::from_str(&text).context("falha parseando shader pack")?;
        Ok(pack)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        let text = toml::to_string_pretty(self).context("falha serializando shader pack")?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| format!("falha criando {}", parent.display()))?;
        }
        fs::write(path, text).with_context(|| format!("falha escrevendo {}", path.display()))?;
        Ok(())
    }

    pub fn default_pack() -> Self {
        Self {
            name: "default_renderer_pack".into(),
            shaders: vec![
                ShaderAsset { name: "meshlet_cull".into(), path: PathBuf::from("shaders/meshlet_cull.wgsl"), stage: "compute".into(), entry_point: "main".into(), defines: BTreeMap::new() },
                ShaderAsset { name: "gbuffer".into(), path: PathBuf::from("shaders/gbuffer.wgsl"), stage: "compute".into(), entry_point: "main".into(), defines: BTreeMap::new() },
                ShaderAsset { name: "direct_lighting".into(), path: PathBuf::from("shaders/direct_lighting.wgsl"), stage: "compute".into(), entry_point: "main".into(), defines: BTreeMap::new() },
                ShaderAsset { name: "temporal".into(), path: PathBuf::from("shaders/temporal_reproject.wgsl"), stage: "compute".into(), entry_point: "main".into(), defines: BTreeMap::new() },
                ShaderAsset { name: "svgf_moments".into(), path: PathBuf::from("shaders/svgf_moments.wgsl"), stage: "compute".into(), entry_point: "main".into(), defines: BTreeMap::new() },
                ShaderAsset { name: "svgf_atrous".into(), path: PathBuf::from("shaders/svgf_atrous.wgsl"), stage: "compute".into(), entry_point: "main".into(), defines: BTreeMap::new() },
                ShaderAsset { name: "composite".into(), path: PathBuf::from("shaders/composite.wgsl"), stage: "render".into(), entry_point: "fs_main".into(), defines: BTreeMap::new() },
            ],
        }
    }

    pub fn shader(&self, name: &str) -> Option<&ShaderAsset> {
        self.shaders.iter().find(|s| s.name == name)
    }

    pub fn bake_manifest_lines(&self) -> Vec<String> {
        self.shaders
            .iter()
            .map(|s| format!("{}:{}:{}:{}", s.name, s.stage, s.entry_point, s.path.display()))
            .collect()
    }
}
