use crate::assets::AssetId;

#[derive(Clone, Debug)]
pub struct MeshletUploadChunk {
    pub asset: AssetId,
    pub first_meshlet: u32,
    pub meshlet_count: u32,
    pub byte_offset: u64,
    pub byte_count: u64,
}

#[derive(Clone, Debug)]
pub struct TexturePageUpload {
    pub asset: AssetId,
    pub page_id: u32,
    pub mip: u32,
    pub x: u32,
    pub y: u32,
    pub layer: u32,
    pub byte_offset: u64,
    pub byte_count: u64,
}

#[derive(Clone, Debug)]
pub enum GpuUploadRequest {
    Meshlets(MeshletUploadChunk),
    TexturePage(TexturePageUpload),
}
