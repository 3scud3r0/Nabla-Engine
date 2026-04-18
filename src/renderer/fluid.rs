use bytemuck::{Pod, Zeroable};

use crate::renderer::gpu::{FrameTargets, GpuContext};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct FluidParams {
    resolution: [u32; 2],
    frame_index: u32,
    particle_count: u32,
    _pad0: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct FluidSimSettings {
    pub particle_count: u32,
}

impl Default for FluidSimSettings {
    fn default() -> Self {
        Self {
            particle_count: 256,
        }
    }
}

pub struct FluidSimPass {
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::ComputePipeline,
    params: wgpu::Buffer,
    settings: FluidSimSettings,
}

impl FluidSimPass {
    pub fn new(ctx: &GpuContext) -> Self {
        let layout = ctx
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("fluid-sim-bgl"),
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
                            format: wgpu::TextureFormat::R16Float,
                            view_dimension: wgpu::TextureViewDimension::D2,
                        },
                        count: None,
                    },
                ],
            });

        let shader = ctx.shader("shaders/fluid_sdf.wgsl");
        let pipeline_layout = ctx
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("fluid-sim-layout"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });

        let pipeline = ctx
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("fluid-sim-pipeline"),
                layout: Some(&pipeline_layout),
                module: &shader,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                cache: None,
            });

        let params = ctx.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("fluid-sim-params"),
            size: std::mem::size_of::<FluidParams>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            layout,
            pipeline,
            params,
            settings: FluidSimSettings::default(),
        }
    }

    pub fn update_settings(&mut self, settings: FluidSimSettings) {
        self.settings = settings;
    }

    pub fn execute(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        ctx: &GpuContext,
        targets: &FrameTargets,
        frame_index: u32,
    ) {
        let params = FluidParams {
            resolution: [ctx.size.width.max(1), ctx.size.height.max(1)],
            frame_index,
            particle_count: self.settings.particle_count,
            _pad0: 0,
        };
        ctx.queue
            .write_buffer(&self.params, 0, bytemuck::bytes_of(&params));

        let bind = ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fluid-sim-bind"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.params.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&targets.fluid_sdf),
                },
            ],
        });

        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("fluid-sim-pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.dispatch_workgroups(ctx.size.width.div_ceil(8), ctx.size.height.div_ceil(8), 1);
    }
}
