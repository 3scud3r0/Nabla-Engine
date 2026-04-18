use std::collections::BTreeMap;

use anyhow::Result;

use crate::renderer::gpu::GpuContext;

pub struct TextureResource {
    pub name: String,
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub format: wgpu::TextureFormat,
    pub extent: wgpu::Extent3d,
}

pub struct BufferResource {
    pub name: String,
    pub buffer: wgpu::Buffer,
    pub size: u64,
    pub usage: wgpu::BufferUsages,
}

#[derive(Default)]
pub struct BindlessMaterialHeap {
    pub handles: Vec<String>,
}

impl BindlessMaterialHeap {
    pub fn register(&mut self, material_name: impl Into<String>) -> u32 {
        let name = material_name.into();
        if let Some(idx) = self.handles.iter().position(|v| v == &name) {
            return idx as u32;
        }
        self.handles.push(name);
        (self.handles.len() - 1) as u32
    }

    pub fn get(&self, handle: u32) -> Option<&str> {
        self.handles.get(handle as usize).map(String::as_str)
    }
}

#[derive(Default)]
pub struct RenderResourceRegistry {
    pub textures: BTreeMap<String, TextureResource>,
    pub buffers: BTreeMap<String, BufferResource>,
    pub bindless_material_heap: BindlessMaterialHeap,
}

impl RenderResourceRegistry {
    pub fn create_texture_2d(
        &mut self,
        ctx: &GpuContext,
        name: impl Into<String>,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
        usage: wgpu::TextureUsages,
    ) -> &TextureResource {
        let name = name.into();
        let texture = ctx.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(&name),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.textures.insert(
            name.clone(),
            TextureResource {
                name: name.clone(),
                texture,
                view,
                format,
                extent: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
            },
        );
        self.textures.get(&name).unwrap()
    }

    pub fn create_buffer(
        &mut self,
        ctx: &GpuContext,
        name: impl Into<String>,
        size: u64,
        usage: wgpu::BufferUsages,
    ) -> &BufferResource {
        let name = name.into();
        let buffer = ctx.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(&name),
            size,
            usage,
            mapped_at_creation: false,
        });
        self.buffers.insert(
            name.clone(),
            BufferResource {
                name: name.clone(),
                buffer,
                size,
                usage,
            },
        );
        self.buffers.get(&name).unwrap()
    }

    pub fn texture(&self, name: &str) -> Option<&TextureResource> {
        self.textures.get(name)
    }

    pub fn buffer(&self, name: &str) -> Option<&BufferResource> {
        self.buffers.get(name)
    }

    pub fn clear(&mut self) {
        self.textures.clear();
        self.buffers.clear();
        self.bindless_material_heap.handles.clear();
    }

    pub fn ensure_default_set(&mut self, ctx: &GpuContext, width: u32, height: u32) -> Result<()> {
        self.create_texture_2d(
            ctx,
            "hiz",
            width,
            height,
            wgpu::TextureFormat::R32Float,
            wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        self.create_texture_2d(
            ctx,
            "visibility",
            width,
            height,
            wgpu::TextureFormat::R32Uint,
            wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        self.create_texture_2d(
            ctx,
            "spec_history",
            width,
            height,
            wgpu::TextureFormat::Rgba16Float,
            wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        self.create_buffer(
            ctx,
            "meshlet_count_scan",
            1 << 20,
            wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC,
        );
        self.create_buffer(
            ctx,
            "debug_histogram",
            4096,
            wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC,
        );
        self.bindless_material_heap.register("default_lambert");
        self.bindless_material_heap.register("default_metal");
        Ok(())
    }
}
