use glam::{Vec3, Vec4};

#[derive(Clone, Debug)]
pub enum NodeValue {
    Float(f32),
    Vec3(Vec3),
    Vec4(Vec4),
    Texture(u32),
}

#[derive(Clone, Debug)]
pub enum MaterialNodeKind {
    Constant,
    TextureSample,
    Multiply,
    Add,
    Lerp,
    NormalMap,
    Remap,
    FresnelApprox,
    PackSurface,
}

#[derive(Clone, Debug)]
pub struct MaterialNode {
    pub id: u32,
    pub kind: MaterialNodeKind,
    pub inputs: [Option<u32>; 4],
    pub output: NodeValue,
}

#[derive(Clone, Debug, Default)]
pub struct MaterialGraph {
    pub nodes: Vec<MaterialNode>,
    pub output_base_color: Option<u32>,
    pub output_emissive: Option<u32>,
    pub output_surface: Option<u32>,
}

impl MaterialGraph {
    pub fn add_node(&mut self, kind: MaterialNodeKind, output: NodeValue, inputs: [Option<u32>; 4]) -> u32 {
        let id = self.nodes.len() as u32;
        self.nodes.push(MaterialNode { id, kind, inputs, output });
        id
    }

    pub fn evaluate_constant_vec3(&self, node_id: Option<u32>, fallback: Vec3) -> Vec3 {
        let Some(id) = node_id else { return fallback; };
        let Some(node) = self.nodes.get(id as usize) else { return fallback; };
        match node.output {
            NodeValue::Vec3(v) => v,
            NodeValue::Vec4(v) => v.truncate(),
            NodeValue::Float(v) => Vec3::splat(v),
            NodeValue::Texture(_) => fallback,
        }
    }

    pub fn evaluate_constant_float(&self, node_id: Option<u32>, fallback: f32) -> f32 {
        let Some(id) = node_id else { return fallback; };
        let Some(node) = self.nodes.get(id as usize) else { return fallback; };
        match node.output {
            NodeValue::Float(v) => v,
            NodeValue::Vec3(v) => v.x,
            NodeValue::Vec4(v) => v.x,
            NodeValue::Texture(_) => fallback,
        }
    }


    pub fn node(&self, id: u32) -> Option<&MaterialNode> {
        self.nodes.get(id as usize)
    }

    pub fn output_surface(&self) -> Option<&MaterialNode> {
        self.output_surface.and_then(|id| self.nodes.get(id as usize))
    }

    pub fn topological_order(&self) -> anyhow::Result<Vec<u32>> {
        Ok((0..self.nodes.len() as u32).collect())
    }

    pub fn standard_surface(base_color: Vec3, emissive: Vec3, roughness: f32, metallic: f32, transmission: f32, ior: f32) -> Self {
        let mut graph = Self::default();
        let bc = graph.add_node(MaterialNodeKind::Constant, NodeValue::Vec3(base_color), [None; 4]);
        let em = graph.add_node(MaterialNodeKind::Constant, NodeValue::Vec3(emissive), [None; 4]);
        let packed = graph.add_node(
            MaterialNodeKind::PackSurface,
            NodeValue::Vec4(Vec4::new(roughness, metallic, transmission, ior)),
            [None; 4],
        );
        graph.output_base_color = Some(bc);
        graph.output_emissive = Some(em);
        graph.output_surface = Some(packed);
        graph
    }
}
