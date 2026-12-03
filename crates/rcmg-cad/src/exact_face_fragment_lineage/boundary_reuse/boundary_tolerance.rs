//! 仿射既有边界可消费的局部累计空间容差证书。

use rcmg_topo::{BRepEdge, BRepTopology, CurveGeometry};

use super::FaceFragmentLineageError;
use crate::exact_numeric_tolerance::accumulated_tolerance_budget;

/// 仅当两条空间曲线均为仿射直线、且整段端点由旧边界顶点容差覆盖时，
/// 返回可供本次边界复用消费的累计预算。
pub(super) fn certified_affine_boundary_tolerance(
    topology: &BRepTopology,
    source: &CurveGeometry,
    source_range: (f32, f32),
    boundary: &BRepEdge,
    boundary_range: (f32, f32),
    operation_tolerance: f32,
) -> Result<f32, FaceFragmentLineageError> {
    if !is_affine_line(source)
        || !is_affine_line(&boundary.curve)
        || !same_range(boundary.parameter_range, boundary_range)
    {
        return Ok(operation_tolerance);
    }
    let source_points = [
        rcmg_topo::evaluate_curve(source, source_range.0),
        rcmg_topo::evaluate_curve(source, source_range.1),
    ];
    let boundary_points = [
        rcmg_topo::evaluate_curve(&boundary.curve, boundary.parameter_range.0),
        rcmg_topo::evaluate_curve(&boundary.curve, boundary.parameter_range.1),
    ];
    let vertices = [
        topology
            .get_vertex(boundary.start_vertex)
            .ok_or(FaceFragmentLineageError::InvalidInput)?,
        topology
            .get_vertex(boundary.end_vertex)
            .ok_or(FaceFragmentLineageError::InvalidInput)?,
    ];
    let forward = endpoint_budgets(
        source_points,
        boundary_points,
        [vertices[0].tolerance, vertices[1].tolerance],
        operation_tolerance,
    );
    let reversed = endpoint_budgets(
        source_points,
        [boundary_points[1], boundary_points[0]],
        [vertices[1].tolerance, vertices[0].tolerance],
        operation_tolerance,
    );
    Ok(forward
        .into_iter()
        .chain(reversed)
        .min_by(|first, second| first.total_cmp(second))
        .unwrap_or(operation_tolerance))
}

fn endpoint_budgets(
    source: [rcmg_core::XYZ<f32>; 2],
    boundary: [rcmg_core::XYZ<f32>; 2],
    vertex_tolerances: [f32; 2],
    operation_tolerance: f32,
) -> Option<f32> {
    let mut maximum = operation_tolerance;
    for index in 0..2 {
        let budget = accumulated_tolerance_budget(
            vertex_tolerances[index],
            operation_tolerance,
            source[index],
            boundary[index],
        )?;
        if (source[index] - boundary[index]).length() > budget {
            return None;
        }
        maximum = maximum.max(budget);
    }
    Some(maximum)
}

fn is_affine_line(curve: &CurveGeometry) -> bool {
    match curve {
        CurveGeometry::Line { .. } => true,
        CurveGeometry::Nurbs(curve) => {
            curve.degree() == 1
                && curve.control_points().len() == 2
                && curve.weights().len() == 2
                && curve
                    .weights()
                    .iter()
                    .all(|weight| weight.is_finite() && *weight > 0.0)
                && (curve.weights()[0] - curve.weights()[1]).abs()
                    <= f32::EPSILON
                        * curve.weights()[0]
                            .abs()
                            .max(curve.weights()[1].abs())
                            .max(1.0)
        }
        CurveGeometry::Arc { .. }
        | CurveGeometry::CircularArc { .. }
        | CurveGeometry::SweepRail { .. }
        | CurveGeometry::LoftRail { .. } => false,
    }
}

fn same_range(first: (f32, f32), second: (f32, f32)) -> bool {
    (first.0.to_bits() == second.0.to_bits() && first.1.to_bits() == second.1.to_bits())
        || (first.0.to_bits() == second.1.to_bits()
            && first.1.to_bits() == second.0.to_bits())
}
