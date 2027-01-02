use dc_world::{Street, StreetGraph};
use godot::prelude::*;
use std::collections::HashMap;

/// Reads the same centrelines as the street map. Junction positions survive
/// renumbering when the importer adds streets elsewhere in the neighbourhood.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct DcUrbanCourse {
    graph: Option<StreetGraph>,
    base: Base<RefCounted>,
}

fn point(p: &[f32; 3]) -> Vector3 {
    Vector3::new(p[0], p[1], p[2])
}

fn oriented(road: &Street, from: u32) -> Vec<Vector3> {
    let mut line: Vec<_> = road.points.iter().map(point).collect();
    if from != road.start_node {
        line.reverse();
    }
    line
}

#[godot_api]
impl DcUrbanCourse {
    #[func]
    fn open(&mut self, bytes: PackedByteArray) -> bool {
        self.graph = StreetGraph::decode(bytes.as_slice()).ok();
        self.graph.is_some()
    }

    #[func]
    fn trace(&self, corners: PackedVector2Array) -> VarDictionary {
        let Some(graph) = &self.graph else {
            return VarDictionary::new();
        };
        let mut nodes = HashMap::new();
        let mut arms: HashMap<u32, Vec<&Street>> = HashMap::new();
        for s in &graph.streets {
            if s.points.len() < 2 {
                continue;
            }
            for (id, p) in [
                (s.start_node, s.points[0]),
                (s.end_node, s.points[s.points.len() - 1]),
            ] {
                nodes.insert(id, Vector2::new(p[0], p[2]));
                arms.entry(id).or_default().push(s);
            }
        }
        let mut ring = Vec::new();
        for corner in corners.as_slice() {
            let Some((&id, _)) = nodes
                .iter()
                .filter(|(_, p)| p.distance_squared_to(*corner) < 0.04)
                .min_by_key(|(id, p)| (p.distance_squared_to(*corner).to_bits(), **id))
            else {
                return VarDictionary::new();
            };
            ring.push(id);
        }
        if ring.len() < 3 {
            return VarDictionary::new();
        }
        let mut path = Vec::new();
        let mut exits = Array::<VarDictionary>::new();
        for (i, &id) in ring.iter().enumerate() {
            let next = ring[(i + 1) % ring.len()];
            let prev = ring[(i + ring.len() - 1) % ring.len()];
            let connected = |s: &Street, n| s.start_node == n || s.end_node == n;
            let Some(road) = arms[&id].iter().find(|s| connected(s, next)) else {
                return VarDictionary::new();
            };
            let mut line = oriented(road, id);
            line.pop();
            for other in &arms[&id] {
                if connected(other, next) || connected(other, prev) {
                    continue;
                }
                let branch: PackedVector3Array = oriented(other, id).into_iter().collect();
                exits.push(&vdict!{"index"=>path.len() as i64,"branch"=>&branch,"width"=>other.width_m,"road"=>road.width_m});
            }
            path.extend(line);
        }
        path.push(path[0]);
        let points: PackedVector3Array = path.into_iter().collect();
        vdict! {"points"=>&points,"exits"=>&exits}
    }
}
