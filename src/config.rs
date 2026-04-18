use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppConfig {
    pub renderer: RendererConfig,
    pub streaming: StreamingConfig,
    pub gi: GiConfig,
    pub materials: MaterialConfig,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RendererConfig {
    pub width: u32,
    pub height: u32,
    pub vsync: bool,
    pub use_raster_gbuffer: bool,
    pub enable_restir: bool,
    pub enable_svgf: bool,
    pub enable_taa: bool,
    pub meshlet_debug: bool,
    pub max_visible_meshlets: u32,
    pub max_instances: u32,
    pub max_materials: u32,
    pub probe_grid_dim: [u32; 3],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StreamingConfig {
    pub max_upload_bytes_per_frame: u64,
    pub max_new_meshlets_per_frame: u32,
    pub max_texture_pages_per_frame: u32,
    pub residence_budget_mb: u32,
    pub high_priority_radius: f32,
    pub prefetch_horizon_seconds: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GiConfig {
    pub restir_candidates: u32,
    pub restir_temporal_boost: f32,
    pub restir_history_limit: u32,
    pub screen_probe_stride: u32,
    pub diffuse_history_alpha: f32,
    pub specular_history_alpha: f32,
    pub svgf_atrous_passes: u32,
    pub probe_hysteresis: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MaterialConfig {
    pub max_nodes: u32,
    pub max_textures: u32,
    pub bindless_page_table_size: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            renderer: RendererConfig {
                width: 1600,
                height: 900,
                vsync: false,
                use_raster_gbuffer: false,
                enable_restir: true,
                enable_svgf: true,
                enable_taa: true,
                meshlet_debug: false,
                max_visible_meshlets: 2_000_000,
                max_instances: 250_000,
                max_materials: 16_384,
                probe_grid_dim: [24, 12, 24],
            },
            streaming: StreamingConfig {
                max_upload_bytes_per_frame: 32 * 1024 * 1024,
                max_new_meshlets_per_frame: 4096,
                max_texture_pages_per_frame: 256,
                residence_budget_mb: 2048,
                high_priority_radius: 80.0,
                prefetch_horizon_seconds: 0.35,
            },
            gi: GiConfig {
                restir_candidates: 8,
                restir_temporal_boost: 12.0,
                restir_history_limit: 32,
                screen_probe_stride: 8,
                diffuse_history_alpha: 0.06,
                specular_history_alpha: 0.12,
                svgf_atrous_passes: 4,
                probe_hysteresis: 0.95,
            },
            materials: MaterialConfig {
                max_nodes: 131_072,
                max_textures: 16_384,
                bindless_page_table_size: 1 << 20,
            },
        }
    }
}
