use std::collections::{BTreeMap, HashMap};

use glam::{Mat4, Quat, Vec3};

#[derive(Clone, Debug)]
pub struct SceneNode {
    pub id: u64,
    pub name: String,
    pub parent: Option<u64>,
    pub children: Vec<u64>,
    pub local_translation: Vec3,
    pub local_rotation: Quat,
    pub local_scale: Vec3,
    pub world_transform: Mat4,
    pub visible: bool,
    pub entity_index: Option<usize>,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct SceneGraph {
    pub nodes: BTreeMap<u64, SceneNode>,
    pub roots: Vec<u64>,
    next_id: u64,
}

impl SceneGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create_node(&mut self, name: impl Into<String>, parent: Option<u64>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let node = SceneNode {
            id,
            name: name.into(),
            parent,
            children: Vec::new(),
            local_translation: Vec3::ZERO,
            local_rotation: Quat::IDENTITY,
            local_scale: Vec3::ONE,
            world_transform: Mat4::IDENTITY,
            visible: true,
            entity_index: None,
            tags: Vec::new(),
        };
        self.nodes.insert(id, node);
        if let Some(parent_id) = parent {
            if let Some(parent_node) = self.nodes.get_mut(&parent_id) {
                parent_node.children.push(id);
            }
        } else {
            self.roots.push(id);
        }
        id
    }

    pub fn set_entity_binding(&mut self, node_id: u64, entity_index: usize) {
        if let Some(node) = self.nodes.get_mut(&node_id) {
            node.entity_index = Some(entity_index);
        }
    }

    pub fn set_local_transform(&mut self, node_id: u64, translation: Vec3, rotation: Quat, scale: Vec3) {
        if let Some(node) = self.nodes.get_mut(&node_id) {
            node.local_translation = translation;
            node.local_rotation = rotation;
            node.local_scale = scale;
        }
    }

    pub fn update_world_transforms(&mut self) {
        let roots = self.roots.clone();
        for root in roots {
            self.update_subtree(root, Mat4::IDENTITY);
        }
    }

    fn update_subtree(&mut self, node_id: u64, parent_world: Mat4) {
        let children = {
            let node = self.nodes.get_mut(&node_id).expect("node inválido");
            let local = Mat4::from_scale_rotation_translation(node.local_scale, node.local_rotation, node.local_translation);
            node.world_transform = parent_world * local;
            node.children.clone()
        };
        let world = self.nodes.get(&node_id).unwrap().world_transform;
        for child in children {
            self.update_subtree(child, world);
        }
    }

    pub fn visible_nodes(&self) -> impl Iterator<Item = &SceneNode> {
        self.nodes.values().filter(|n| n.visible)
    }

    pub fn collect_tag_map(&self) -> HashMap<String, Vec<u64>> {
        let mut map: HashMap<String, Vec<u64>> = HashMap::new();
        for node in self.nodes.values() {
            for tag in &node.tags {
                map.entry(tag.clone()).or_default().push(node.id);
            }
        }
        map
    }

    pub fn procedural_city_hierarchy() -> Self {
        let mut graph = Self::new();
        let city = graph.create_node("CityRoot", None);
        let district_a = graph.create_node("District_A", Some(city));
        let district_b = graph.create_node("District_B", Some(city));
        for x in 0..4 {
            for z in 0..4 {
                let block = if (x + z) % 2 == 0 { district_a } else { district_b };
                let node = graph.create_node(format!("Building_{}_{}", x, z), Some(block));
                graph.set_local_transform(
                    node,
                    Vec3::new(x as f32 * 6.0 - 10.0, 0.0, z as f32 * 6.0 - 10.0),
                    Quat::from_rotation_y((x as f32 * 0.2 + z as f32 * 0.3).sin()),
                    Vec3::new(1.0, 2.0 + ((x * z + 1) % 4) as f32, 1.0),
                );
            }
        }
        graph.update_world_transforms();
        graph
    }
}
