use bytemuck::{Pod, Zeroable};

use crate::{
    assets::virtual_texture::{VirtualPageId, VirtualTexturePageTable},
    camera::Camera,
    renderer::gpu::{FrameTargets, GpuContext},
};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct ProceduralParams {
    out_size: [u32; 2],
    frame_index: u32,
    _pad0: u32,
    tile_offset: [f32; 2],
    tile_scale: f32,
    blend: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ProceduralRuntimeSettings {
    pub tile_scale: f32,
    pub blend: f32,
    pub page_budget_per_frame: usize,
    pub eviction_age_frames: u64,
}

impl Default for ProceduralRuntimeSettings {
    fn default() -> Self {
        Self {
            tile_scale: 2.5,
            blend: 0.45,
            page_budget_per_frame: 24,
            eviction_age_frames: 180,
        }
    }
}

pub struct ProceduralTexturePass {
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::ComputePipeline,
    params: wgpu::Buffer,
    pub page_table: VirtualTexturePageTable,
    settings: ProceduralRuntimeSettings,
}

impl ProceduralTexturePass {
    pub fn new(ctx: &GpuContext) -> Self {
        let layout = ctx
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("procedural-texture-bgl"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::StorageTexture {
                            access: wgpu::StorageTextureAccess::WriteOnly,
                            format: wgpu::TextureFormat::Rgba16Float,
                            view_dimension: wgpu::TextureViewDimension::D2,
                        },
                        count: None,
                    },
                ],
            });

        let shader = ctx.shader("shaders/procedural_texture.wgsl");
        let pipeline_layout = ctx
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("procedural-texture-layout"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
        let pipeline = ctx
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("procedural-texture-pipeline"),
                layout: Some(&pipeline_layout),
                module: &shader,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                cache: None,
            });

        let params = ctx.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("procedural-texture-params"),
            size: std::mem::size_of::<ProceduralParams>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            layout,
            pipeline,
            params,
            page_table: VirtualTexturePageTable::with_capacity(8192),
            settings: ProceduralRuntimeSettings::default(),
        }
    }

    pub fn update_settings(&mut self, settings: ProceduralRuntimeSettings) {
        self.settings = settings;
    }

    pub fn execute(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        ctx: &GpuContext,
        targets: &FrameTargets,
        frame_index: u32,
        camera: &Camera,
    ) {
        let center_page_x = ((camera.position.x * 0.125).floor() as i32).max(0) as u16;
        let center_page_y = ((camera.position.z * 0.125).floor() as i32).max(0) as u16;
        for oy in -1..=1 {
            for ox in -1..=1 {
                self.page_table.touch_feedback(VirtualPageId {
                    texture_id: 0,
                    mip: 0,
                    x: center_page_x.saturating_add_signed(ox),
                    y: center_page_y.saturating_add_signed(oy),
                    layer: 0,
                });
            }
        }
        let _requested_pages = self
            .page_table
            .resolve_requests(frame_index as u64, self.settings.page_budget_per_frame);
        let _freed_pages = self
            .page_table
            .evict_oldest(frame_index as u64, self.settings.eviction_age_frames);

        let params = ProceduralParams {
            out_size: [ctx.size.width.max(1), ctx.size.height.max(1)],
            frame_index,
            _pad0: 0,
            tile_offset: [camera.position.x * 0.003, camera.position.z * 0.003],
            tile_scale: self.settings.tile_scale,
            blend: self.settings.blend,
        };
        ctx.queue
            .write_buffer(&self.params, 0, bytemuck::bytes_of(&params));

        let bind = ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("procedural-texture-bind"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.params.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&targets.procedural_material),
                },
            ],
        });

        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("procedural-texture-pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.dispatch_workgroups(ctx.size.width.div_ceil(8), ctx.size.height.div_ceil(8), 1);
    }
}
