use bytemuck::{Pod, Zeroable};
use glam::{Vec3, Vec4};

use crate::materials::graph::MaterialGraph;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct GpuMaterialRecord {
    pub base_color: [f32; 4],
    pub emissive: [f32; 4],
    pub surface: [f32; 4],
    pub texture_indices: [u32; 8],
}

#[derive(Default)]
pub struct MaterialSystem {
    pub graphs: Vec<MaterialGraph>,
}

impl MaterialSystem {
    pub fn material(&self, index: u32) -> Option<&MaterialGraph> {
        self.graphs.get(index as usize)
    }

    pub fn push(&mut self, graph: MaterialGraph) -> u32 {
        let index = self.graphs.len() as u32;
        self.graphs.push(graph);
        index
    }

    pub fn compile_gpu_records(&self) -> Vec<GpuMaterialRecord> {
        self.graphs
            .iter()
            .map(|graph| {
                let bc = graph.evaluate_constant_vec3(graph.output_base_color, Vec3::ONE);
                let em = graph.evaluate_constant_vec3(graph.output_emissive, Vec3::ZERO);
                let sf = graph
                    .output_surface
                    .and_then(|id| graph.nodes.get(id as usize))
                    .map(|node| match node.output {
                        crate::materials::graph::NodeValue::Vec4(v) => v,
                        crate::materials::graph::NodeValue::Vec3(v) => Vec4::new(v.x, v.y, v.z, 1.5),
                        crate::materials::graph::NodeValue::Float(v) => Vec4::new(v, 0.0, 0.0, 1.5),
                        crate::materials::graph::NodeValue::Texture(_) => Vec4::new(0.5, 0.0, 0.0, 1.5),
                    })
                    .unwrap_or(Vec4::new(0.5, 0.0, 0.0, 1.5));

                GpuMaterialRecord {
                    base_color: [bc.x, bc.y, bc.z, 1.0],
                    emissive: [em.x, em.y, em.z, 1.0],
                    surface: [sf.x, sf.y, sf.z, sf.w],
                    texture_indices: [u32::MAX; 8],
                }
            })
            .collect()
    }
}
