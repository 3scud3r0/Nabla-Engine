use glam::{Vec3, Vec4};

use crate::{
    renderer::{fluid::FluidSimSettings, procedural::ProceduralRuntimeSettings, RendererCapabilities},
    universal::{ImmediateApi, UniversalVisualizer},
};

#[derive(Clone, Debug)]
pub struct UniversalPipelineSettings {
    pub max_external_commands_per_frame: usize,
    pub fluid_voxel_radius: f32,
}

impl Default for UniversalPipelineSettings {
    fn default() -> Self {
        Self {
            max_external_commands_per_frame: 4096,
            fluid_voxel_radius: 0.08,
        }
    }
}

#[derive(Clone, Debug)]
pub struct HighLevelEngineConfig {
    pub procedural: ProceduralRuntimeSettings,
    pub fluid: FluidSimSettings,
    pub universal: UniversalPipelineSettings,
}

impl Default for HighLevelEngineConfig {
    fn default() -> Self {
        Self {
            procedural: ProceduralRuntimeSettings::default(),
            fluid: FluidSimSettings::default(),
            universal: UniversalPipelineSettings::default(),
        }
    }
}

pub struct HighLevelEngine {
    pub config: HighLevelEngineConfig,
    pub visualizer: UniversalVisualizer,
    immediate: ImmediateApi,
    frame_counter: u64,
}

#[derive(Clone, Debug, Default)]
pub struct EngineMaturityReport {
    pub procedural_vt: bool,
    pub sdf_raymarch_gbuffer: bool,
    pub external_ingest_json: bool,
    pub external_ingest_udp: bool,
    pub framegraph_data_driven_nodes: bool,
    pub fluid_solver_gpu: bool,
    pub hardware_ray_tracing: bool,
    pub bindless_material_heap: bool,
}

impl EngineMaturityReport {
    pub fn missing_capabilities(&self) -> Vec<&'static str> {
        let mut missing = Vec::new();
        if !self.fluid_solver_gpu {
            missing.push("gpu_fluid_solver_pass");
        }
        if !self.hardware_ray_tracing {
            missing.push("hardware_ray_query_pipeline");
        }
        if !self.bindless_material_heap {
            missing.push("bindless_material_heap");
        }
        missing
    }
}

impl HighLevelEngine {
    pub fn new() -> Self {
        Self {
            config: HighLevelEngineConfig::default(),
            visualizer: UniversalVisualizer::new(),
            immediate: ImmediateApi::default(),
            frame_counter: 0,
        }
    }

    pub fn bind_udp_ingest(&mut self, bind_addr: &str) -> anyhow::Result<()> {
        self.visualizer.bind_udp_ingest(bind_addr)
    }

    pub fn ingest_json_packet(&self, packet: &str) -> anyhow::Result<()> {
        self.visualizer.push_json(packet)
    }

    pub fn queue_debug_guide_lines(&mut self) {
        self.immediate.draw_line(
            Vec3::new(-4.0, 0.2, -4.0),
            Vec3::new(4.0, 0.2, 4.0),
            Vec4::new(0.1, 0.8, 1.0, 1.0),
        );
        self.immediate.draw_line(
            Vec3::new(-4.0, 0.2, 4.0),
            Vec3::new(4.0, 0.2, -4.0),
            Vec4::new(0.8, 0.2, 1.0, 1.0),
        );
    }

    pub fn queue_fluid_points(&mut self, particles: &[[f32; 3]]) {
        self.immediate.draw_fluid(
            particles,
            self.config.universal.fluid_voxel_radius,
            Vec4::new(0.2, 0.45, 0.95, 1.0),
        );
    }

    pub fn begin_frame(&mut self) {
        self.frame_counter = self.frame_counter.wrapping_add(1);

        // Exemplo: modulação suave da mistura procedural para dar feedback temporal
        // (simulando atualização de material VT por frame).
        let wave = (self.frame_counter as f32 * 0.013).sin() * 0.5 + 0.5;
        self.config.procedural.blend = 0.25 + wave * 0.5;
    }

    pub fn flush_into_debug(&mut self, debug_draw: &mut crate::debug_tools::DebugDrawList) {
        self.immediate.drain_into(&mut self.visualizer);
        self.visualizer
            .poll_udp_ingest(self.config.universal.max_external_commands_per_frame);
        self.visualizer.consume_external();
        self.visualizer.flush_into_debug(
            debug_draw,
            self.config.universal.max_external_commands_per_frame,
        );
    }

    pub fn maturity_report(&self, caps: RendererCapabilities) -> EngineMaturityReport {
        EngineMaturityReport {
            procedural_vt: caps.procedural_virtual_texture,
            sdf_raymarch_gbuffer: true,
            external_ingest_json: true,
            external_ingest_udp: true,
            framegraph_data_driven_nodes: true,
            fluid_solver_gpu: caps.gpu_fluid_sdf,
            hardware_ray_tracing: caps.hardware_ray_query,
            bindless_material_heap: caps.bindless_material_heap,
        }
    }
}
