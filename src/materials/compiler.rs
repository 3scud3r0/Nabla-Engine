use anyhow::{bail, Result};
use glam::{Vec3, Vec4};

use crate::materials::{MaterialGraph, MaterialNodeKind, NodeValue};

#[derive(Clone, Debug, Default)]
pub struct CompiledMaterial {
    pub evaluation_order: Vec<u32>,
    pub wgsl: String,
}

pub struct MaterialCompiler;

impl MaterialCompiler {
    pub fn compile(graph: &MaterialGraph) -> Result<CompiledMaterial> {
        Self::validate(graph)?;
        let order = graph.topological_order()?;
        let mut wgsl = String::new();
        wgsl.push_str(&Self::common_library());
        wgsl.push_str("
fn evaluate_material(uv: vec2<f32>) -> SurfaceSample {
");
        for node_id in &order {
            let node = graph.node(*node_id).ok_or_else(|| anyhow::anyhow!("nó {node_id} inexistente"))?;
            let expr = match (&node.kind, &node.output) {
                (MaterialNodeKind::Constant, NodeValue::Float(v)) => format!("{}", v),
                (MaterialNodeKind::Constant, NodeValue::Vec3(v)) => format!("vec3<f32>({}, {}, {})", v.x, v.y, v.z),
                (MaterialNodeKind::Constant, NodeValue::Vec4(v)) => format!("vec4<f32>({}, {}, {}, {})", v.x, v.y, v.z, v.w),
                (MaterialNodeKind::TextureSample, NodeValue::Texture(slot)) => format!("sample_texture_{}(uv)", slot),
                (MaterialNodeKind::Multiply, _) => Self::binary_expr(graph, node.inputs[0], node.inputs[1], "*")?,
                (MaterialNodeKind::Add, _) => Self::binary_expr(graph, node.inputs[0], node.inputs[1], "+")?,
                (MaterialNodeKind::Lerp, _) => {
                    let a = Self::ref_name(node.inputs[0])?;
                    let b = Self::ref_name(node.inputs[1])?;
                    let t = Self::ref_name(node.inputs[2])?;
                    format!("mix({}, {}, {})", a, b, t)
                }
                (MaterialNodeKind::NormalMap, _) => "vec3<f32>(0.0, 0.0, 1.0)".into(),
                (MaterialNodeKind::Remap, NodeValue::Float(v)) => format!("{}", v),
                (MaterialNodeKind::FresnelApprox, _) => "vec3<f32>(0.04)".into(),
                (MaterialNodeKind::PackSurface, NodeValue::Vec4(v)) => format!("SurfaceSample(vec3<f32>(1.0), vec3<f32>(0.0), {}, {}, vec3<f32>(0.0,0.0,1.0))", v.x, v.y),
                (_, NodeValue::Vec3(v)) => format!("vec3<f32>({}, {}, {})", v.x, v.y, v.z),
                (_, NodeValue::Vec4(v)) => format!("vec4<f32>({}, {}, {}, {})", v.x, v.y, v.z, v.w),
                (_, NodeValue::Float(v)) => format!("{}", v),
                (_, NodeValue::Texture(slot)) => format!("sample_texture_{}(uv)", slot),
            };
            wgsl.push_str(&format!("  let n_{} = {};
", node_id, expr));
        }
        let output = graph.output_surface().ok_or_else(|| anyhow::anyhow!("graph sem OutputSurface"))?;
        wgsl.push_str(&format!("  return n_{};
}}
", output.id));
        Ok(CompiledMaterial { evaluation_order: order, wgsl })
    }

    fn ref_name(input: Option<u32>) -> Result<String> {
        input.map(|i| format!("n_{}", i)).ok_or_else(|| anyhow::anyhow!("entrada de nó ausente"))
    }

    fn binary_expr(_graph: &MaterialGraph, a: Option<u32>, b: Option<u32>, op: &str) -> Result<String> {
        Ok(format!("({} {} {})", Self::ref_name(a)?, op, Self::ref_name(b)?))
    }

    fn common_library() -> String {
        r#"
struct SurfaceSample {
  base_color: vec3<f32>,
  emissive: vec3<f32>,
  roughness: f32,
  metallic: f32,
  normal_ts: vec3<f32>,
};
fn sample_texture_0(uv: vec2<f32>) -> vec4<f32> {
  let c = select(0.25, 0.85, ((i32(floor(uv.x * 8.0)) + i32(floor(uv.y * 8.0))) & 1) == 0);
  return vec4<f32>(vec3<f32>(c), 1.0);
}
"#.into()
    }

    pub fn validate(graph: &MaterialGraph) -> Result<()> {
        if graph.output_surface().is_none() {
            bail!("material graph sem OutputSurface");
        }
        if graph.nodes.is_empty() {
            bail!("material graph vazio");
        }
        Ok(())
    }

    pub fn preview_constants(graph: &MaterialGraph) -> (Vec3, Vec3, Vec4) {
        let base = graph.evaluate_constant_vec3(graph.output_base_color, Vec3::ONE);
        let emi = graph.evaluate_constant_vec3(graph.output_emissive, Vec3::ZERO);
        let surf = graph.output_surface.and_then(|id| graph.nodes.get(id as usize)).and_then(|n| match n.output {
            NodeValue::Vec4(v) => Some(v),
            NodeValue::Vec3(v) => Some(v.extend(1.5)),
            NodeValue::Float(v) => Some(Vec4::new(v, 0.0, 0.0, 1.5)),
            NodeValue::Texture(_) => None,
        }).unwrap_or(Vec4::new(0.5, 0.0, 0.0, 1.5));
        (base, emi, surf)
    }
}
