//! 有理三角 setback 补片的边曲线和 canonical PCurve 装配。

extern crate alloc;

use alloc::vec;
use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;
use rcmg_surface::TriangularBezierBoundary;
use rcmg_topo::{
    BRepPCurve, BRepTopology, CurveGeometry, EdgeId, FaceId, LoopId, ParametricCurve2D,
};

use crate::ExactFeatureError;

use super::super::super::kernel;
use super::super::continuity::{
    BoundaryDirection, TriangularBoundarySeam, certify_triangular_boundary_positions,
};

pub(super) fn add_cubic_bezier_edge(
    topology: &mut BRepTopology,
    start: rcmg_topo::VertexId,
    end: rcmg_topo::VertexId,
    controls: [XYZ<f32>; 4],
    weights: [f32; 4],
    reversed: bool,
) -> EdgeId {
    let mut controls = controls.to_vec();
    let mut weights = weights.to_vec();
    if reversed {
        controls.reverse();
        weights.reverse();
    }
    topology.add_edge(
        start,
        end,
        CurveGeometry::Nurbs(NurbsCurve::new(
            controls,
            weights,
            vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            3,
        )),
        (0.0, 1.0),
    )
}

pub(super) fn populate_and_certify(
    topology: &mut BRepTopology,
    face: FaceId,
    loop_id: LoopId,
    connectors: [EdgeId; 2],
    arc: EdgeId,
    tolerance: f32,
) -> Result<f32, ExactFeatureError> {
    topology.pcurves.retain(|pcurve| pcurve.face_id != face);
    for (edge_index, occurrence) in topology.loops[loop_id.0]
        .edges
        .clone()
        .into_iter()
        .enumerate()
    {
        let curve = if occurrence.edge_id == connectors[0] {
            ParametricCurve2D::Line {
                origin: [0.0, 1.0],
                direction: [0.0, -1.0],
            }
        } else if occurrence.edge_id == connectors[1] {
            ParametricCurve2D::Line {
                origin: [1.0, 0.0],
                direction: [-1.0, 0.0],
            }
        } else if occurrence.edge_id == arc {
            ParametricCurve2D::Line {
                origin: [0.0, 1.0],
                direction: [1.0, -1.0],
            }
        } else {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_G1_PCURVE",
                "三角补片边界环包含协议外边",
            ));
        };
        topology.add_pcurve(BRepPCurve {
            face_id: face,
            loop_id,
            edge_index,
            edge_id: occurrence.edge_id,
            curve,
            parameter_range: (0.0, 1.0),
        });
    }
    let report = certify_triangular_boundary_positions(
        topology,
        face,
        [
            TriangularBoundarySeam {
                edge: connectors[0],
                boundary: TriangularBezierBoundary::UZero,
                direction: BoundaryDirection::Reverse,
            },
            TriangularBoundarySeam {
                edge: connectors[1],
                boundary: TriangularBezierBoundary::VZero,
                direction: BoundaryDirection::Reverse,
            },
            TriangularBoundarySeam {
                edge: arc,
                boundary: TriangularBezierBoundary::WZero,
                direction: BoundaryDirection::Forward,
            },
        ],
        tolerance,
    )?;
    Ok(report
        .maximum_control_residual
        .max(report.maximum_weight_residual))
}
