pub mod debug;
pub mod frame_graph;
pub mod fluid;
pub mod gpu;
pub mod hardware_rt;
pub mod meshlet_draw;
pub mod passes;
pub mod postfx;
pub mod procedural;
pub mod ray_pipeline;
pub mod resources;
pub mod shadow;
pub mod transient;
pub mod visibility;

use anyhow::Result;
use winit::{dpi::PhysicalSize, window::Window};

use crate::{camera::Camera, scene::Scene};
use fluid::{FluidSimPass, FluidSimSettings};
use hardware_rt::HardwareRayTracingPass;

pub use gpu::{EngineConfig, GpuContext};
use gpu::{FrameTargets, SceneGpu};
use meshlet_draw::MeshletDrawPass;
use passes::{
    CompositePass, CullingPass, DirectLightingPass, GBufferPass, ProbeInjectPass, SvgfPass,
    TemporalPass,
};
use postfx::{HistogramPass, TaaPass};
use procedural::{ProceduralRuntimeSettings, ProceduralTexturePass};
use resources::RenderResourceRegistry;
use shadow::ShadowReservoirPass;

pub struct Renderer {
    pub ctx: GpuContext,
    pub scene_gpu: SceneGpu,
    pub targets: FrameTargets,
    pub culling_pass: CullingPass,
    pub gbuffer_pass: GBufferPass,
    pub direct_pass: DirectLightingPass,
    pub temporal_pass: TemporalPass,
    pub svgf_pass: SvgfPass,
    pub probe_pass: ProbeInjectPass,
    pub composite_pass: CompositePass,
    pub meshlet_draw_pass: MeshletDrawPass,
    pub shadow_pass: ShadowReservoirPass,
    pub taa_pass: TaaPass,
    pub histogram_pass: HistogramPass,
    pub procedural_pass: ProceduralTexturePass,
    pub fluid_pass: FluidSimPass,
    pub hardware_rt_pass: HardwareRayTracingPass,
    pub frame_index: u32,
    pub frame_graph: frame_graph::FrameGraph,
    pub debug: debug::DebugRenderer,
    pub resources: RenderResourceRegistry,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RendererCapabilities {
    pub hardware_ray_query: bool,
    pub procedural_virtual_texture: bool,
    pub gpu_fluid_sdf: bool,
    pub bindless_material_heap: bool,
}

impl Renderer {
    pub async fn new(
        window: &Window,
        size: PhysicalSize<u32>,
        config: EngineConfig,
    ) -> Result<Self> {
        let ctx = GpuContext::new(window, size, config).await?;
        let scene_gpu = SceneGpu::new(&ctx);
        let targets = FrameTargets::new(&ctx, size);

        let culling_pass = CullingPass::new(&ctx, &targets);
        let gbuffer_pass = GBufferPass::new(&ctx, &targets);
        let direct_pass = DirectLightingPass::new(&ctx, &targets);
        let temporal_pass = TemporalPass::new(&ctx, &targets);
        let svgf_pass = SvgfPass::new(&ctx, &targets);
        let probe_pass = ProbeInjectPass::new(&ctx, &targets);
        let composite_pass = CompositePass::new(&ctx, &targets);
        let meshlet_draw_pass = MeshletDrawPass::new(&ctx, &targets);
        let shadow_pass = ShadowReservoirPass::new(&ctx);
        let taa_pass = TaaPass::new(&ctx);
        let histogram_pass = HistogramPass::new(&ctx);
        let mut resources = RenderResourceRegistry::default();
        resources.ensure_default_set(&ctx, size.width.max(1), size.height.max(1))?;
        let procedural_pass = ProceduralTexturePass::new(&ctx);
        let fluid_pass = FluidSimPass::new(&ctx);
        let hardware_rt_pass = HardwareRayTracingPass::new(&ctx);

        Ok(Self {
            ctx,
            scene_gpu,
            targets,
            culling_pass,
            gbuffer_pass,
            direct_pass,
            temporal_pass,
            svgf_pass,
            probe_pass,
            composite_pass,
            meshlet_draw_pass,
            shadow_pass,
            taa_pass,
            histogram_pass,
            procedural_pass,
            fluid_pass,
            hardware_rt_pass,
            frame_index: 0,
            frame_graph: frame_graph::FrameGraph::default_renderer_graph(),
            debug: debug::DebugRenderer::default(),
            resources,
        })
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        self.ctx.resize(size);
        self.targets = FrameTargets::new(&self.ctx, size);
        self.culling_pass = CullingPass::new(&self.ctx, &self.targets);
        self.gbuffer_pass = GBufferPass::new(&self.ctx, &self.targets);
        self.direct_pass = DirectLightingPass::new(&self.ctx, &self.targets);
        self.temporal_pass = TemporalPass::new(&self.ctx, &self.targets);
        self.svgf_pass = SvgfPass::new(&self.ctx, &self.targets);
        self.probe_pass = ProbeInjectPass::new(&self.ctx, &self.targets);
        self.composite_pass = CompositePass::new(&self.ctx, &self.targets);
        self.meshlet_draw_pass = MeshletDrawPass::new(&self.ctx, &self.targets);
        self.shadow_pass = ShadowReservoirPass::new(&self.ctx);
        self.taa_pass = TaaPass::new(&self.ctx);
        self.histogram_pass = HistogramPass::new(&self.ctx);
        self.procedural_pass = ProceduralTexturePass::new(&self.ctx);
        self.fluid_pass = FluidSimPass::new(&self.ctx);
        self.hardware_rt_pass = HardwareRayTracingPass::new(&self.ctx);
        self.resources.clear();
        let _ = self
            .resources
            .ensure_default_set(&self.ctx, size.width.max(1), size.height.max(1));
    }

    pub fn update_scene(&mut self, scene: &Scene) {
        self.scene_gpu.upload_scene(&self.ctx, scene);
    }

    pub fn update_camera(&mut self, camera: &Camera) {
        self.scene_gpu
            .upload_camera(&self.ctx, camera, self.ctx.size.width, self.ctx.size.height);
    }

    pub fn configure_procedural(&mut self, settings: ProceduralRuntimeSettings) {
        self.procedural_pass.update_settings(settings);
    }

    pub fn configure_fluid(&mut self, settings: FluidSimSettings) {
        self.fluid_pass.update_settings(settings);
    }

    pub fn capabilities(&self) -> RendererCapabilities {
        RendererCapabilities {
            hardware_ray_query: self.hardware_rt_pass.is_enabled(),
            procedural_virtual_texture: true,
            gpu_fluid_sdf: true,
            bindless_material_heap: !self.resources.bindless_material_heap.handles.is_empty(),
        }
    }

    pub fn render(&mut self, scene: &Scene, camera: &Camera) -> Result<()> {
        let surface = self.ctx.surface.get_current_texture();
        let frame = match surface {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            _ => return Ok(()),
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("main-encoder"),
            });

        self.culling_pass
            .execute(&mut encoder, &self.ctx, &self.targets, &self.scene_gpu);
        self.procedural_pass.execute(
            &mut encoder,
            &self.ctx,
            &self.targets,
            self.frame_index,
            camera,
        );
        self.fluid_pass
            .execute(&mut encoder, &self.ctx, &self.targets, self.frame_index);
        self.hardware_rt_pass.execute();
        self.gbuffer_pass
            .execute(&mut encoder, &self.ctx, &self.targets, &self.scene_gpu);
        self.shadow_pass
            .execute(&mut encoder, &self.ctx, &self.targets, &self.scene_gpu);
        self.direct_pass.execute(
            &mut encoder,
            &self.ctx,
            &self.targets,
            &self.scene_gpu,
            self.frame_index,
        );
        self.meshlet_draw_pass
            .execute(&mut encoder, &self.ctx, &self.targets, &self.scene_gpu);
        self.probe_pass
            .execute(&mut encoder, &self.ctx, &self.targets, &self.scene_gpu);
        self.temporal_pass.execute(
            &mut encoder,
            &self.ctx,
            &self.targets,
            &self.scene_gpu,
            self.frame_index,
        );
        self.taa_pass
            .execute(&mut encoder, &self.ctx, &self.targets);
        self.svgf_pass
            .execute(&mut encoder, &self.ctx, &self.targets, &self.scene_gpu);
        self.composite_pass
            .execute(&mut encoder, &self.ctx, &self.targets, &view);

        self.ctx.queue.submit(Some(encoder.finish()));
        frame.present();

        self.targets.swap_history();
        self.frame_index = self.frame_index.wrapping_add(1);
        let _ = (scene, camera, &self.histogram_pass);
        Ok(())
    }
}
