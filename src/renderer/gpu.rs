use anyhow::{Context, Result};
use winit::{dpi::PhysicalSize, window::Window};

use crate::{
    camera::{Camera, CameraUniform},
    scene::Scene,
};

#[derive(Clone, Copy, Debug)]
pub struct EngineConfig {
    pub enable_ray_query_if_available: bool,
    pub enable_subgroups_if_available: bool,
    pub probe_grid_dim: [u32; 3],
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            enable_ray_query_if_available: true,
            enable_subgroups_if_available: true,
            probe_grid_dim: [24, 12, 24],
        }
    }
}

pub struct GpuContext {
    pub instance: wgpu::Instance,
    pub surface: wgpu::Surface<'static>,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub surface_config: wgpu::SurfaceConfiguration,
    pub size: PhysicalSize<u32>,
    pub format: wgpu::TextureFormat,
    pub features: wgpu::Features,
    pub limits: wgpu::Limits,
    pub sampler_linear: wgpu::Sampler,
    pub sampler_nearest: wgpu::Sampler,
}

impl GpuContext {
    pub async fn new(
        window: &Window,
        size: PhysicalSize<u32>,
        config: EngineConfig,
    ) -> Result<Self> {
        let instance = wgpu::Instance::default();
        let surface = unsafe {
            std::mem::transmute::<wgpu::Surface<'_>, wgpu::Surface<'static>>(
                instance
                    .create_surface(window)
                    .context("falha criando surface")?,
            )
        };

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .context("nenhum adapter compatível")?;

        let adapter_features = adapter.features();
        let mut requested = wgpu::Features::empty();

        if config.enable_subgroups_if_available
            && adapter_features.contains(wgpu::Features::SUBGROUP)
        {
            requested |= wgpu::Features::SUBGROUP;
        }
        if config.enable_ray_query_if_available
            && adapter_features.contains(wgpu::Features::EXPERIMENTAL_RAY_QUERY)
        {
            requested |= wgpu::Features::EXPERIMENTAL_RAY_QUERY;
        }

        let limits = wgpu::Limits::default();

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("mini-nanite-lumen-device"),
                required_features: requested,
                required_limits: limits.clone(),
                memory_hints: wgpu::MemoryHints::Performance,
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                trace: wgpu::Trace::Off,
            })
            .await?;

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);

        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &surface_config);

        let sampler_linear = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("linear-sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let sampler_nearest = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("nearest-sampler"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });

        Ok(Self {
            instance,
            surface,
            adapter,
            device,
            queue,
            surface_config,
            size,
            format,
            features: requested,
            limits,
            sampler_linear,
            sampler_nearest,
        })
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        self.size = size;
        self.surface_config.width = size.width.max(1);
        self.surface_config.height = size.height.max(1);
        self.surface.configure(&self.device, &self.surface_config);
    }

    pub fn shader(&self, path: &str) -> wgpu::ShaderModule {
        let source = std::fs::read_to_string(path).expect("shader WGSL não encontrado");
        self.device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(path),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            })
    }
}

pub struct HistoryPair {
    pub a: wgpu::Texture,
    pub b: wgpu::Texture,
    pub a_view: wgpu::TextureView,
    pub b_view: wgpu::TextureView,
    pub ping: bool,
}

impl HistoryPair {
    pub fn current(&self) -> &wgpu::TextureView {
        if self.ping {
            &self.a_view
        } else {
            &self.b_view
        }
    }
    pub fn previous(&self) -> &wgpu::TextureView {
        if self.ping {
            &self.b_view
        } else {
            &self.a_view
        }
    }
    pub fn swap(&mut self) {
        self.ping = !self.ping;
    }
}

pub struct FrameTargets {
    pub depth: wgpu::TextureView,
    pub normal: wgpu::TextureView,
    pub albedo: wgpu::TextureView,
    pub material: wgpu::TextureView,
    pub motion: wgpu::TextureView,
    pub direct_light: HistoryPair,
    pub radiance: HistoryPair,
    pub moments: HistoryPair,
    pub svgf_ping: HistoryPair,
    pub probe_grid: wgpu::TextureView,
    pub procedural_material: wgpu::TextureView,
    pub fluid_sdf: wgpu::TextureView,
}

impl FrameTargets {
    pub fn new(ctx: &GpuContext, size: PhysicalSize<u32>) -> Self {
        fn make_tex(
            ctx: &GpuContext,
            size: PhysicalSize<u32>,
            format: wgpu::TextureFormat,
            usage: wgpu::TextureUsages,
            label: &str,
        ) -> (wgpu::Texture, wgpu::TextureView) {
            let tex = ctx.device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: size.width.max(1),
                    height: size.height.max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            });
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            (tex, view)
        }

        fn make_pair(
            ctx: &GpuContext,
            size: PhysicalSize<u32>,
            format: wgpu::TextureFormat,
            label: &str,
        ) -> HistoryPair {
            let (a, a_view) = make_tex(
                ctx,
                size,
                format,
                wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::STORAGE_BINDING
                    | wgpu::TextureUsages::RENDER_ATTACHMENT,
                &format!("{label}-a"),
            );
            let (b, b_view) = make_tex(
                ctx,
                size,
                format,
                wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::STORAGE_BINDING
                    | wgpu::TextureUsages::RENDER_ATTACHMENT,
                &format!("{label}-b"),
            );
            HistoryPair {
                a,
                b,
                a_view,
                b_view,
                ping: true,
            }
        }

        let (_, depth) = make_tex(
            ctx,
            size,
            wgpu::TextureFormat::R32Float,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
            "depth",
        );
        let (_, normal) = make_tex(
            ctx,
            size,
            wgpu::TextureFormat::Rgba16Float,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
            "normal",
        );
        let (_, albedo) = make_tex(
            ctx,
            size,
            wgpu::TextureFormat::Rgba8Unorm,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
            "albedo",
        );
        let (_, material) = make_tex(
            ctx,
            size,
            wgpu::TextureFormat::Rgba16Float,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
            "material",
        );
        let (_, motion) = make_tex(
            ctx,
            size,
            wgpu::TextureFormat::Rg16Float,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
            "motion",
        );

        let probe = ctx.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("probe-grid"),
            size: wgpu::Extent3d {
                width: 24,
                height: 12,
                depth_or_array_layers: 24,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
            view_formats: &[],
        });
        let probe_grid = probe.create_view(&wgpu::TextureViewDescriptor::default());
        let (_, procedural_material) = make_tex(
            ctx,
            size,
            wgpu::TextureFormat::Rgba16Float,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
            "procedural-material",
        );
        let (_, fluid_sdf) = make_tex(
            ctx,
            size,
            wgpu::TextureFormat::R16Float,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
            "fluid-sdf",
        );

        Self {
            depth,
            normal,
            albedo,
            material,
            motion,
            direct_light: make_pair(ctx, size, wgpu::TextureFormat::Rgba16Float, "direct-light"),
            radiance: make_pair(ctx, size, wgpu::TextureFormat::Rgba16Float, "radiance"),
            moments: make_pair(ctx, size, wgpu::TextureFormat::Rg16Float, "moments"),
            svgf_ping: make_pair(ctx, size, wgpu::TextureFormat::Rgba16Float, "svgf"),
            probe_grid,
            procedural_material,
            fluid_sdf,
        }
    }

    pub fn swap_history(&mut self) {
        self.direct_light.swap();
        self.radiance.swap();
        self.moments.swap();
        self.svgf_ping.swap();
    }
}

pub struct SceneGpu {
    pub camera: wgpu::Buffer,
    pub materials: wgpu::Buffer,
    pub instances: wgpu::Buffer,
    pub meshlets: wgpu::Buffer,
    pub meshlet_vertices: wgpu::Buffer,
    pub meshlet_triangles: wgpu::Buffer,
    pub visible_meshlets: wgpu::Buffer,
    pub indirect_args: wgpu::Buffer,
    pub stats: wgpu::Buffer,
}

impl SceneGpu {
    pub fn new(ctx: &GpuContext) -> Self {
        fn empty_storage(ctx: &GpuContext, size: u64, label: &str) -> wgpu::Buffer {
            ctx.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::COPY_DST
                    | wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_SRC
                    | wgpu::BufferUsages::INDIRECT
                    | wgpu::BufferUsages::VERTEX,
                mapped_at_creation: false,
            })
        }

        Self {
            camera: ctx.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("camera"),
                size: std::mem::size_of::<CameraUniform>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            materials: empty_storage(ctx, 1 << 20, "materials"),
            instances: empty_storage(ctx, 1 << 20, "instances"),
            meshlets: empty_storage(ctx, 1 << 22, "meshlets"),
            meshlet_vertices: empty_storage(ctx, 1 << 22, "meshlet-vertices"),
            meshlet_triangles: empty_storage(ctx, 1 << 22, "meshlet-triangles"),
            visible_meshlets: empty_storage(ctx, 1 << 22, "visible-meshlets"),
            indirect_args: empty_storage(ctx, 1 << 16, "indirect-args"),
            stats: empty_storage(ctx, 256, "stats"),
        }
    }

    pub fn upload_scene(&self, ctx: &GpuContext, scene: &Scene) {
        let mats = scene.gpu_materials();
        let inst = scene.gpu_instances();
        ctx.queue
            .write_buffer(&self.materials, 0, bytemuck::cast_slice(&mats));
        ctx.queue
            .write_buffer(&self.instances, 0, bytemuck::cast_slice(&inst));
        ctx.queue
            .write_buffer(&self.meshlets, 0, bytemuck::cast_slice(&scene.gpu_meshlets));
        ctx.queue.write_buffer(
            &self.meshlet_vertices,
            0,
            bytemuck::cast_slice(&scene.meshlet_vertices),
        );
        ctx.queue.write_buffer(
            &self.meshlet_triangles,
            0,
            bytemuck::cast_slice(&scene.meshlet_triangles),
        );
    }

    pub fn upload_camera(&self, ctx: &GpuContext, camera: &Camera, width: u32, height: u32) {
        let uniform = camera.uniform(width, height);
        ctx.queue
            .write_buffer(&self.camera, 0, bytemuck::bytes_of(&uniform));
    }
}
