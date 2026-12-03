//! 布尔结果面片的二流形检查与边连通分量提取。

extern crate alloc;

use alloc::{vec, vec::Vec};
use rcmg_topo::{BRepTopology, EdgeId, EdgeOrientation, FaceId, FaceOrientation};

use crate::FragmentRebuildError;

/// 验证每条非退化边的二流形使用关系，并返回闭壳面分量。
pub(crate) fn closed_face_components(
    topology: &BRepTopology,
) -> Result<Vec<Vec<FaceId>>, FragmentRebuildError> {
    let uses = collect_edge_uses(topology)?;
    Ok(face_components(topology, &uses))
}

fn collect_edge_uses(
    topology: &BRepTopology,
) -> Result<Vec<Vec<(FaceId, EdgeOrientation)>>, FragmentRebuildError> {
    let mut uses = vec![Vec::new(); topology.edges.len()];
    for face in &topology.faces {
        let mut loops = Vec::with_capacity(1 + face.inner_loops.len());
        loops.push(face.outer_loop);
        loops.extend_from_slice(&face.inner_loops);
        for loop_id in loops {
            for edge_use in &topology.loops[loop_id.0].edges {
                let orientation = if face.orientation == FaceOrientation::Reversed {
                    reverse_orientation(edge_use.orientation)
                } else {
                    edge_use.orientation
                };
                uses[edge_use.edge_id.0].push((face.id, orientation));
            }
        }
    }
    for (index, edge_uses) in uses.iter().enumerate() {
        if topology.edges[index].degenerate {
            continue;
        }
        let edge_id = EdgeId(index);
        if edge_uses.len() != 2 {
            return Err(FragmentRebuildError::OpenOrNonManifoldEdge(edge_id));
        }
        if edge_uses[0].1 == edge_uses[1].1 {
            return Err(FragmentRebuildError::InconsistentEdgeOrientation(edge_id));
        }
    }
    Ok(uses)
}

const fn reverse_orientation(orientation: EdgeOrientation) -> EdgeOrientation {
    match orientation {
        EdgeOrientation::Forward => EdgeOrientation::Reversed,
        EdgeOrientation::Reversed => EdgeOrientation::Forward,
    }
}

fn face_components(
    topology: &BRepTopology,
    uses: &[Vec<(FaceId, EdgeOrientation)>],
) -> Vec<Vec<FaceId>> {
    let mut visited = vec![false; topology.faces.len()];
    let mut components = Vec::new();
    for seed in 0..topology.faces.len() {
        if visited[seed] {
            continue;
        }
        visited[seed] = true;
        let mut stack = vec![FaceId(seed)];
        let mut component = Vec::new();
        while let Some(face_id) = stack.pop() {
            component.push(face_id);
            for edge_uses in uses {
                if edge_uses.iter().any(|edge_use| edge_use.0 == face_id) {
                    for adjacent in edge_uses {
                        if !visited[adjacent.0.0] {
                            visited[adjacent.0.0] = true;
                            stack.push(adjacent.0);
                        }
                    }
                }
            }
        }
        components.push(component);
    }
    components
}
