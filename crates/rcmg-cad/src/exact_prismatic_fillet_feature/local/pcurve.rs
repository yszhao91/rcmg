//! 圆柱圆角面的连续周期参数环构造。

use rcmg_core::XYZ;
use rcmg_surface::CylindricalSurface;
use rcmg_topo::{BRepPCurve, BRepTopology, EdgeId, FaceId, LoopId, ParametricCurve2D, VertexId};

use crate::{
    ExactAnalyticSurface, ExactFeatureError, exact_parameter_geometry::unwrap_periodic_near,
};

use super::super::{kernel, kernel_display};

/// 使用同一周期窗口构造圆角面的四边参数环，避免跨圆柱接缝时产生伪自交。
pub(in crate::exact_prismatic_fillet_feature) fn populate_blend_pcurves(
    topology: &mut BRepTopology,
    face_id: FaceId,
    loop_id: LoopId,
    cylinder: CylindricalSurface<f32>,
    edges: [EdgeId; 4],
    vertices: [VertexId; 4],
    tolerance: f32,
) -> Result<(), ExactFeatureError> {
    let surface = ExactAnalyticSurface::Cylinder(cylinder);
    let points = vertices.map(|vertex| topology.vertices[vertex.0].point);
    let (first_start, first_end) =
        stable_rail_parameters(surface, cylinder, [points[0], points[1]], tolerance)?;
    let (mut second_start, mut second_end) =
        stable_rail_parameters(surface, cylinder, [points[2], points[3]], tolerance)?;
    second_start[0] = unwrap_periodic_near(second_start[0], first_start[0], core::f32::consts::TAU);
    second_end[0] = unwrap_periodic_near(second_end[0], first_end[0], core::f32::consts::TAU);
    let points = [
        (first_start, first_end),
        (first_end, second_end),
        (second_start, second_end),
        (second_start, first_start),
    ];
    topology.pcurves.retain(|pcurve| pcurve.face_id != face_id);
    for (edge_id, (start, end)) in edges.into_iter().zip(points) {
        let edge_index = topology.loops[loop_id.0]
            .edges
            .iter()
            .position(|occurrence| occurrence.edge_id == edge_id)
            .ok_or_else(|| {
                kernel(
                    "FILLET_BLEND_PCURVE",
                    "圆角参数曲线对应边不在目标面环中",
                )
            })?;
        let parameter_range = topology.edges[edge_id.0].parameter_range;
        topology.add_pcurve(BRepPCurve {
            face_id,
            loop_id,
            edge_index,
            edge_id,
            curve: parameter_line(start, end, parameter_range)?,
            parameter_range,
        });
    }
    Ok(())
}

/// 轴向 rail 在解析圆柱上必须共享恒定环向参数。
fn stable_rail_parameters(
    surface: ExactAnalyticSurface,
    cylinder: CylindricalSurface<f32>,
    points: [XYZ<f32>; 2],
    tolerance: f32,
) -> Result<([f32; 2], [f32; 2]), ExactFeatureError> {
    if !tolerance.is_finite()
        || tolerance <= 0.0
        || points
            .iter()
            .any(|point| !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite())
    {
        return Err(ExactFeatureError::InvalidInput);
    }
    let start = surface
        .project(points[0], tolerance)
        .map_err(|error| kernel_display("FILLET_BLEND_PCURVE", error))?;
    let mut end = surface
        .project(points[1], tolerance)
        .map_err(|error| kernel_display("FILLET_BLEND_PCURVE", error))?;
    end[0] = unwrap_periodic_near(end[0], start[0], core::f32::consts::TAU);
    let mut u = (start[0] + end[0]) * 0.5;
    let mut axial = [start[1], end[1]];
    let mut best = rail_residual(cylinder, u, axial, points);

    for _ in 0..5 {
        let first_point = cylinder.evaluate(u, axial[0]);
        let second_point = cylinder.evaluate(u, axial[1]);
        let first_residual = points[0] - first_point;
        let second_residual = points[1] - second_point;
        let first_u = cylinder.derivative_u(u, axial[0]);
        let second_u = cylinder.derivative_u(u, axial[1]);
        let denominator = first_u.dot(first_u) + second_u.dot(second_u);
        if denominator <= f32::EPSILON {
            break;
        }
        let delta_u = (first_residual.dot(first_u) + second_residual.dot(second_u)) / denominator;
        let delta_axial = [
            first_residual.dot(cylinder.axis),
            second_residual.dot(cylinder.axis),
        ];
        let mut scale = 1.0_f32;
        let mut accepted = None;
        for _ in 0..3 {
            let candidate_u = u + delta_u * scale;
            let candidate_axial = [
                axial[0] + delta_axial[0] * scale,
                axial[1] + delta_axial[1] * scale,
            ];
            let residual = rail_residual(cylinder, candidate_u, candidate_axial, points);
            if residual < best {
                accepted = Some((candidate_u, candidate_axial, residual));
                break;
            }
            scale *= 0.5;
        }
        let Some((candidate_u, candidate_axial, residual)) = accepted else {
            break;
        };
        u = candidate_u;
        axial = candidate_axial;
        best = residual;
    }

    let mut u_step = f32::EPSILON * u.abs().max(1.0) * 0.5;
    let mut axial_steps = axial.map(|value| f32::EPSILON * value.abs().max(1.0) * 0.5);
    for _ in 0..6 {
        for offset in [-u_step, u_step] {
            let candidate = u + offset;
            let residual = rail_residual(cylinder, candidate, axial, points);
            if residual < best {
                u = candidate;
                best = residual;
            }
        }
        for index in 0..2 {
            for offset in [-axial_steps[index], axial_steps[index]] {
                let mut candidate = axial;
                candidate[index] += offset;
                let residual = rail_residual(cylinder, u, candidate, points);
                if residual < best {
                    axial = candidate;
                    best = residual;
                }
            }
        }
        u_step *= 2.0;
        axial_steps = axial_steps.map(|step| step * 2.0);
    }
    if !u.is_finite() || axial.iter().any(|value| !value.is_finite()) || !best.is_finite() {
        return Err(kernel(
            "FILLET_BLEND_RAIL_PARAMETER",
            "圆柱轴向 rail 参数精化产生非有限结果",
        ));
    }
    if best > tolerance {
        return Err(kernel_display(
            "FILLET_BLEND_RAIL_RESIDUAL",
            format_args!(
                "恒定 U 圆柱 rail 没有通过三维残差门禁：residual={best:e}, tolerance={tolerance:e}"
            ),
        ));
    }
    Ok(([u, axial[0]], [u, axial[1]]))
}

fn rail_residual(
    cylinder: CylindricalSurface<f32>,
    u: f32,
    axial: [f32; 2],
    points: [XYZ<f32>; 2],
) -> f32 {
    (cylinder.evaluate(u, axial[0]) - points[0])
        .length()
        .max((cylinder.evaluate(u, axial[1]) - points[1]).length())
}

fn parameter_line(
    start: [f32; 2],
    end: [f32; 2],
    range: (f32, f32),
) -> Result<ParametricCurve2D, ExactFeatureError> {
    let span = range.1 - range.0;
    if span.abs() <= f32::EPSILON {
        return Err(kernel("FILLET_BLEND_PCURVE", "圆角边参数范围退化"));
    }
    let direction = [(end[0] - start[0]) / span, (end[1] - start[1]) / span];
    Ok(ParametricCurve2D::Line {
        origin: [
            start[0] - direction[0] * range.0,
            start[1] - direction[1] * range.0,
        ],
        direction,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f32 = 1.0e-5;

    #[test]
    fn rotated_axial_rail_passes_constant_u_residual_gate() {
        let cylinder =
            CylindricalSurface::new(XYZ::new(17.0, -11.0, 23.0), XYZ::new(1.0, 2.0, 3.0), 3.0);
        let points = [cylinder.evaluate(0.73, -4.0), cylinder.evaluate(0.73, 37.0)];
        let (start, end) = stable_rail_parameters(
            ExactAnalyticSurface::Cylinder(cylinder),
            cylinder,
            points,
            TOLERANCE,
        )
        .expect("刚体旋转后的轴向 rail 应保持恒定 U");

        assert_eq!(start[0], end[0]);
        assert!(rail_residual(cylinder, start[0], [start[1], end[1]], points) <= TOLERANCE);
    }

    #[test]
    fn non_axial_rail_is_rejected_by_constant_u_residual_gate() {
        let cylinder =
            CylindricalSurface::new(XYZ::new(-9.0, 14.0, 6.0), XYZ::new(-2.0, 1.0, 4.0), 5.0);
        let points = [cylinder.evaluate(0.2, 1.0), cylinder.evaluate(0.8, 12.0)];
        let error = stable_rail_parameters(
            ExactAnalyticSurface::Cylinder(cylinder),
            cylinder,
            points,
            TOLERANCE,
        )
        .expect_err("环向参数变化的非轴向 rail 不得伪造成恒定 U");

        match error {
            ExactFeatureError::Kernel { code, message } => {
                assert_eq!(code, "FILLET_BLEND_RAIL_RESIDUAL");
                assert!(message.contains("residual="));
                assert!(message.contains("tolerance="));
            }
            other => panic!("应返回结构化 rail 残差错误，实际为 {other:?}"),
        }
    }
}
