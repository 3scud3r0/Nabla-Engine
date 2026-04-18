pub mod importer;
pub mod manifest;
pub mod mesh_format;
pub mod shader_pack;
pub mod streamer;
pub mod virtual_texture;

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AssetId(pub u64);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AssetKey {
    pub path: PathBuf,
    pub kind: AssetKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AssetKind {
    Mesh,
    Texture,
    Material,
    Scene,
    Shader,
}

impl AssetKey {
    pub fn new(path: impl AsRef<Path>, kind: AssetKind) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
            kind,
        }
    }
}
