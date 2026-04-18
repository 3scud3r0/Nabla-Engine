use std::collections::BTreeMap;

use crate::renderer::gpu::GpuContext;

pub struct TransientTextureDesc {
    pub width: u32,
    pub height: u32,
    pub format: wgpu::TextureFormat,
    pub usage: wgpu::TextureUsages,
}

pub struct TransientTexture {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
}

#[derive(Default)]
pub struct TransientPool {
    textures: BTreeMap<String, TransientTexture>,
}

impl TransientPool {
    pub fn get_or_create<'a>(&'a mut self, ctx: &GpuContext, name: &str, desc: &TransientTextureDesc) -> &'a TransientTexture {
        self.textures.entry(name.to_string()).or_insert_with(|| {
            let texture = ctx.device.create_texture(&wgpu::TextureDescriptor {
                label: Some(name),
                size: wgpu::Extent3d { width: desc.width, height: desc.height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: desc.format,
                usage: desc.usage,
                view_formats: &[],
            });
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            TransientTexture { texture, view }
        })
    }

    pub fn reset(&mut self) {
        self.textures.clear();
    }
}
