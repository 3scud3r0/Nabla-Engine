#[derive(Clone, Debug)]
pub struct FrameGraphNode {
    pub name: &'static str,
    pub reads: Vec<&'static str>,
    pub writes: Vec<&'static str>,
}

#[derive(Clone, Debug, Default)]
pub struct FrameGraph {
    pub nodes: Vec<FrameGraphNode>,
}

impl FrameGraph {
    pub fn add_node(
        &mut self,
        name: &'static str,
        reads: &[&'static str],
        writes: &[&'static str],
    ) {
        self.nodes.push(FrameGraphNode {
            name,
            reads: reads.to_vec(),
            writes: writes.to_vec(),
        });
    }

    pub fn default_renderer_graph() -> Self {
        let mut graph = Self::default();
        graph.add_node(
            "external_ingest",
            &["ipc_stream", "shared_memory"],
            &["debug_state", "external_primitives"],
        );
        graph.add_node(
            "procedural_virtual_texture",
            &["camera", "vt_feedback"],
            &["procedural_material", "vt_page_table"],
        );
        graph.add_node(
            "fluid_sim_compute",
            &["external_primitives", "camera"],
            &["fluid_sdf"],
        );
        graph.add_node(
            "hardware_ray_query",
            &["camera", "depth", "normal", "material"],
            &["ray_query_lighting"],
        );
        graph.add_node(
            "meshlet_cull",
            &["camera", "meshlets", "instances"],
            &["visible_meshlets", "indirect_args"],
        );
        graph.add_node(
            "gbuffer",
            &["camera", "visible_meshlets", "materials", "fluid_sdf"],
            &["depth", "normal", "albedo", "material", "motion"],
        );
        graph.add_node(
            "screen_space_gi",
            &["depth", "normal", "albedo", "material"],
            &["ssgi"],
        );
        graph.add_node(
            "restir_direct",
            &["depth", "normal", "albedo", "material", "probe_grid"],
            &["direct_light"],
        );
        graph.add_node("probe_inject", &["direct_light", "ssgi"], &["probe_grid"]);
        graph.add_node(
            "temporal_reproject",
            &["direct_light", "motion", "radiance_prev", "moments_prev"],
            &["radiance", "moments"],
        );
        graph.add_node(
            "svgf",
            &["radiance", "moments", "normal", "depth"],
            &["svgf"],
        );
        graph.add_node("taa", &["svgf", "motion", "taa_prev"], &["taa"]);
        graph.add_node("composite", &["taa", "debug_state"], &["surface"]);
        graph
    }
}
