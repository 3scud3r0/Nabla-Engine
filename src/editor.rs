use std::{collections::BTreeMap, fs, path::PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::{
    config::AppConfig,
    debug_tools::{DebugView, DebugViewState},
    materials::{MaterialGraph, MaterialSystem},
    scene::Scene,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EditorProject {
    pub name: String,
    pub scene_path: PathBuf,
    pub material_library_path: PathBuf,
    pub startup_camera: [f32; 16],
    pub startup_settings: AppConfig,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ViewportState {
    pub width: u32,
    pub height: u32,
    pub exposure: f32,
    pub enable_taa: bool,
    pub enable_svgf: bool,
    pub enable_probe_debug: bool,
    pub active_debug_channel: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MaterialInspectorState {
    pub selected_material: Option<u32>,
    pub selected_node: Option<u32>,
    pub preview_sphere_rotation: f32,
    pub dirty: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SceneInspectorState {
    pub selected_entity: Option<usize>,
    pub search_filter: String,
    pub show_bounds: bool,
    pub show_meshlets: bool,
    pub show_streaming: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MetricsOverlay {
    pub values: BTreeMap<String, f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EditorState {
    pub project: EditorProject,
    pub viewport: ViewportState,
    pub material_inspector: MaterialInspectorState,
    pub scene_inspector: SceneInspectorState,
    pub metrics: MetricsOverlay,
}

impl EditorState {
    pub fn new_default() -> Self {
        Self {
            project: EditorProject {
                name: "mini-nanite-lumen".into(),
                scene_path: PathBuf::from("assets/scenes/city_block.scene.toml"),
                material_library_path: PathBuf::from("assets/materials/materials.toml"),
                startup_camera: [
                    1.0, 0.0, 0.0, 0.0,
                    0.0, 1.0, 0.0, 0.0,
                    0.0, 0.0, 1.0, 0.0,
                    0.0, 3.5, 12.0, 1.0,
                ],
                startup_settings: AppConfig::default(),
                tags: vec!["prototype".into(), "wgpu".into(), "meshlets".into()],
            },
            viewport: ViewportState {
                width: 1600,
                height: 900,
                exposure: 1.0,
                enable_taa: true,
                enable_svgf: true,
                enable_probe_debug: false,
                active_debug_channel: "Final".into(),
            },
            material_inspector: MaterialInspectorState {
                selected_material: None,
                selected_node: None,
                preview_sphere_rotation: 0.0,
                dirty: false,
            },
            scene_inspector: SceneInspectorState {
                selected_entity: None,
                search_filter: String::new(),
                show_bounds: false,
                show_meshlets: false,
                show_streaming: true,
            },
            metrics: MetricsOverlay { values: BTreeMap::new() },
        }
    }

    pub fn load(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        let text = fs::read_to_string(&path).with_context(|| format!("falha lendo editor state em {}", path.display()))?;
        let state: Self = toml::from_str(&text).with_context(|| format!("falha parseando editor state em {}", path.display()))?;
        Ok(state)
    }

    pub fn save(&self, path: impl Into<PathBuf>) -> Result<()> {
        let path = path.into();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| format!("falha criando pasta {}", parent.display()))?;
        }
        let text = toml::to_string_pretty(self).context("falha serializando editor state")?;
        fs::write(&path, text).with_context(|| format!("falha escrevendo {}", path.display()))?;
        Ok(())
    }

    pub fn apply_debug_state(&self, state: &mut DebugViewState) {
        state.exposure = self.viewport.exposure;
        state.mode = match self.viewport.active_debug_channel.as_str() {
            "Depth" => DebugView::Depth,
            "Normals" => DebugView::Normals,
            "Albedo" => DebugView::Albedo,
            "Material" => DebugView::Material,
            "Motion" => DebugView::Motion,
            "Meshlets" => DebugView::Meshlets,
            "ProbeGrid" => DebugView::ProbeGrid,
            "DiffuseHistory" => DebugView::DiffuseHistory,
            "SpecularHistory" => DebugView::SpecularHistory,
            "RestirReservoirs" => DebugView::RestirReservoirs,
            _ => DebugView::Final,
        };
    }

    pub fn refresh_metrics(&mut self, pairs: impl IntoIterator<Item = (String, f64)>) {
        self.metrics.values.clear();
        for (k, v) in pairs {
            self.metrics.values.insert(k, v);
        }
    }

    pub fn sync_material_graph(&mut self, material_system: &MaterialSystem) {
        if let Some(sel) = self.material_inspector.selected_material {
            if material_system.material(sel).is_some() {
                self.material_inspector.dirty = false;
            }
        }
    }

    pub fn sync_scene(&mut self, scene: &Scene) {
        if let Some(sel) = self.scene_inspector.selected_entity {
            if sel >= scene.entities.len() {
                self.scene_inspector.selected_entity = None;
            }
        }
    }

    pub fn set_graph_dirty(&mut self) {
        self.material_inspector.dirty = true;
    }
}

pub struct EditorRuntime {
    pub state: EditorState,
    pub active_graph: Option<MaterialGraph>,
}

impl Default for EditorRuntime {
    fn default() -> Self {
        Self::with_default_state()
    }
}

impl EditorRuntime {
    pub fn with_default_state() -> Self {
        Self { state: EditorState::new_default(), active_graph: None }
    }

    pub fn apply_scene_filter<'a>(&self, scene: &'a Scene) -> Vec<(usize, &'a crate::scene::Entity)> {
        let needle = self.state.scene_inspector.search_filter.to_lowercase();
        scene.entities
            .iter()
            .enumerate()
            .filter(|(i, _)| needle.is_empty() || format!("entity_{i}").contains(&needle))
            .collect()
    }

    pub fn set_active_graph(&mut self, graph: MaterialGraph) {
        self.active_graph = Some(graph);
        self.state.set_graph_dirty();
    }
}
