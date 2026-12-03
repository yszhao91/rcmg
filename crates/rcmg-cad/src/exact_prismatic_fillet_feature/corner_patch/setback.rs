//! 两条相邻直边的等半径 G1 setback/transition 角补片。

extern crate alloc;

mod g1_patch;
mod pcurve;
mod transition;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, FaceId};

use crate::ExactFeatureError;

use super::super::corner_network::CornerNode;
use super::super::{adjacent_faces, kernel, kernel_display};
use super::EdgePatch;
use super::continuity::{FaceSeam, evaluate_common_edge_continuity};

pub(super) use g1_patch::execute_two_edge_g1_setback;

/// 由角点网络解析出的不可变 setback 拓扑协议。
struct SetbackPlan {
    closure_edge: EdgeId,
    closure_axis: XYZ<f32>,
    outer_faces: [FaceId; 2],
}

impl SetbackPlan {
    fn analyze(
        topology: &BRepTopology,
        node: &CornerNode,
        tolerance: f32,
    ) -> Result<Self, ExactFeatureError> {
        let closure_edge = node
            .closure_edge
            .ok_or_else(|| kernel("FILLET_CORNER_SETBACK_EDGE", "setback 缺少未选闭合边"))?;
        let edge = topology
            .edges
            .get(closure_edge.0)
            .ok_or(ExactFeatureError::InvalidInput)?;
        if !matches!(edge.curve, CurveGeometry::Line { .. }) {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_EDGE",
                "setback 未选闭合边必须是直线",
            ));
        }
        let far_vertex = if edge.start_vertex == node.vertex {
            edge.end_vertex
        } else if edge.end_vertex == node.vertex {
            edge.start_vertex
        } else {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_EDGE",
                "setback 未选闭合边不关联目标角点",
            ));
        };
        let corner = topology.vertices[node.vertex.0].point;
        let span = topology.vertices[far_vertex.0].point - corner;
        if span.length() <= tolerance {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_LENGTH",
                "setback 未选闭合边长度退化",
            ));
        }
        let mut outer_faces = adjacent_faces(topology, closure_edge);
        outer_faces.sort_by_key(|face| face.0);
        let outer_faces: [FaceId; 2] = outer_faces.try_into().map_err(|_| {
            kernel(
                "FILLET_CORNER_SETBACK_INCIDENCE",
                "setback 未选闭合边必须恰好邻接两张外侧支撑面",
            )
        })?;
        if outer_faces
            .iter()
            .any(|face| !node.support_faces.contains(face))
        {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_INCIDENCE",
                "setback 外侧面不属于角点支撑面集合",
            ));
        }
        Ok(Self {
            closure_edge,
            closure_axis: span.normalize(),
            outer_faces,
        })
    }
}

fn certify_existing_g1_seams(
    topology: &BRepTopology,
    patches: &[EdgePatch],
    sphere_face: FaceId,
    tolerance: f32,
) -> Result<(f32, f32), ExactFeatureError> {
    const ANGULAR_TOLERANCE: f32 = 1.0e-3;
    let seams = patches
        .iter()
        .flat_map(|patch| {
            patch
                .side_rails
                .into_iter()
                .zip(patch.side_faces)
                .map(|(edge, support)| FaceSeam {
                    edge,
                    faces: [patch.cylinder.face, support],
                })
        })
        .chain(patches.iter().map(|patch| FaceSeam {
            edge: patch.common_arc,
            faces: [sphere_face, patch.cylinder.face],
        }))
        .collect::<Vec<_>>();
    let mut maximum_position = 0.0_f32;
    let mut maximum_angle = 0.0_f32;
    for seam in seams {
        let report = evaluate_common_edge_continuity(topology, seam)?;
        maximum_position = maximum_position.max(report.max_position_residual());
        maximum_angle = maximum_angle.max(report.max_normal_angle());
        if !report.is_g1(tolerance, ANGULAR_TOLERANCE) {
            return Err(kernel_display(
                "FILLET_CORNER_EXISTING_SEAM_G1",
                format_args!(
                    "圆柱/支撑面或球面/圆柱公共边不满足 G1：position={:e}, angle={:e}",
                    report.max_position_residual(),
                    report.max_normal_angle(),
                ),
            ));
        }
    }
    Ok((maximum_position, maximum_angle))
}

fn unique_side_rail(patches: &[EdgePatch], face: FaceId) -> Result<EdgeId, ExactFeatureError> {
    let candidates = patches
        .iter()
        .flat_map(|patch| patch.side_faces.into_iter().zip(patch.side_rails))
        .filter_map(|(candidate, rail)| (candidate == face).then_some(rail))
        .collect::<Vec<_>>();
    if candidates.len() == 1 {
        Ok(candidates[0])
    } else {
        Err(kernel(
            "FILLET_CORNER_SETBACK_RAIL",
            "setback 外侧支撑面必须恰好对应一条圆柱切向边",
        ))
    }
}
