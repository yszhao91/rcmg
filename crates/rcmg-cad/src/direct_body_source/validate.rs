//! 来源验证复用原拓扑、参数曲线、多边形及实体审计内核。

use alloc::{boxed::Box, vec::Vec};
use rcmg_core::XYZ;
use rcmg_mesh::{PlanarPolygonVertex, PolygonTriangulationOptions, triangulate_planar_polygon};
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeOrientation, ExactBRepValidationOptions, ParametricCurve2D,
    SurfaceGeometry, validate_exact_brep,
};

use super::{DirectBodyPlane, DirectBodySourceError as Error};
mod geometry;
mod policy;
mod solid_components;

pub(super) fn tolerance(value: f32) -> Result<(), Error> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(Error::InvalidTolerance)
    }
}

pub(super) fn plane(value: DirectBodyPlane) -> Result<(), Error> {
    let u = xyz(value.u_axis);
    let v = xyz(value.v_axis);
    if value
        .origin
        .into_iter()
        .chain(value.u_axis)
        .chain(value.v_axis)
        .any(|n| !n.is_finite())
        || !u.cross(v).length().is_finite()
        || u.cross(v).length() <= 0.0
    {
        return Err(Error::InvalidTopology("平面坐标架无效"));
    }
    Ok(())
}

pub(super) fn brep(topology: &BRepTopology, precision: f32) -> Result<(), Error> {
    validate(topology, precision, None, false)
}

pub(super) fn with_roots(
    topology: &BRepTopology,
    precision: f32,
    roots: &rcmg_topo::exact_validation::ExactBRepRootOwnership,
) -> Result<(), Error> {
    validate(topology, precision, Some(roots), false)
}

/// 仅显式v3采用受限解析家族；旧v1/v2准入正文仍沿原分支。
pub(super) fn analytic_with_roots(
    topology: &BRepTopology,
    precision: f32,
    roots: &rcmg_topo::exact_validation::ExactBRepRootOwnership,
) -> Result<(), Error> {
    validate(topology, precision, Some(roots), true)
}

fn validate(
    topology: &BRepTopology,
    precision: f32,
    roots: Option<&rcmg_topo::exact_validation::ExactBRepRootOwnership>,
    analytic: bool,
) -> Result<(), Error> {
    tolerance(precision)?;
    topology
        .validate()
        .map_err(|_| Error::InvalidTopology("拓扑或参数曲线引用无效"))?;
    if roots.is_none() && topology.faces.is_empty() {
        return Err(Error::InvalidTopology("来源没有平面面"));
    }
    // 显式roots的合法空作者保留Entity；部分损坏表仍由引用/根/精确验证拒绝。
    for (index, vertex) in topology.vertices.iter().enumerate() {
        if vertex.id.0 != index
            || !finite(vertex.point)
            || !vertex.tolerance.is_finite()
            || vertex.tolerance < 0.0
        {
            return Err(Error::InvalidTopology("顶点索引、坐标或容差无效"));
        }
    }
    if !analytic {
        for (index, edge) in topology.edges.iter().enumerate() {
            let CurveGeometry::Line { start, end } = edge.curve else {
                return Err(Error::UnsupportedGeometry("边不是Line"));
            };
            if edge.id.0 != index
                || !finite(start)
                || !finite(end)
                || !edge.parameter_range.0.is_finite()
                || !edge.parameter_range.1.is_finite()
            {
                return Err(Error::InvalidTopology("直线边数值或索引无效"));
            }
        }
    }
    if topology
        .loops
        .iter()
        .enumerate()
        .any(|(index, value)| value.id.0 != index)
        || topology
            .shells
            .iter()
            .enumerate()
            .any(|(index, value)| value.id.0 != index)
    {
        return Err(Error::InvalidTopology("环或壳的稠密索引无效"));
    }
    if !analytic {
        for curve in &topology.pcurves {
            if !matches!(curve.curve, ParametricCurve2D::Line { .. }) {
                return Err(Error::UnsupportedGeometry("参数曲线不是Line"));
            }
        }
    }
    let mut report = validate_exact_brep(
        topology,
        ExactBRepValidationOptions {
            parameter_tolerance: precision,
            require_pcurves: true,
            reject_orphans: true,
            allow_nonmanifold: false,
        },
    );
    if let Some(roots) = roots {
        for issue in &mut report.issues {
            if issue.kind == rcmg_topo::ExactBRepValidationIssueKind::Orphan
                && roots.is_root(issue.entity)
            {
                issue.severity = rcmg_topo::ExactValidationSeverity::Warning;
            }
        }
    } else {
        policy::top_level_open_shells(topology, &mut report);
    }
    if !report.is_valid() {
        return Err(Error::TopologyValidation(Box::new(report)));
    }
    if analytic {
        super::analytic::validate_geometry(topology, precision)?;
    } else {
        geometry::line_plane(topology, precision)?;
        for (index, face) in topology.faces.iter().enumerate() {
            let SurfaceGeometry::Plane(surface) = face.surface else {
                return Err(Error::UnsupportedGeometry("面不是Plane"));
            };
            if face.id.0 != index {
                return Err(Error::InvalidTopology("面稠密索引无效"));
            }
            plane(DirectBodyPlane {
                origin: point(surface.origin),
                u_axis: point(surface.u_axis),
                v_axis: point(surface.v_axis),
            })?;
            let parameter_tolerance =
                crate::exact_planar_pcurve::PlanarCoordinates::try_new(surface, precision)
                    .map_err(Error::PlanarCoordinates)?
                    .parameter_tolerance()
                    .map_err(Error::PlanarCoordinates)?;
            let ring = |loop_id: rcmg_topo::LoopId| {
                topology.loops[loop_id.0]
                    .edges
                    .iter()
                    .map(|occurrence| {
                        let edge = &topology.edges[occurrence.edge_id.0];
                        let projected = crate::exact_planar_pcurve::project_planar_curve(
                            &edge.curve,
                            edge.parameter_range,
                            surface,
                            precision,
                        )
                        .map_err(|_| Error::InvalidTopology("平面边无法精确投影"))?;
                        let ParametricCurve2D::Line { origin, direction } = projected else {
                            return Err(Error::UnsupportedGeometry("平面投影不是Line"));
                        };
                        let parameter = match occurrence.orientation {
                            EdgeOrientation::Forward => edge.parameter_range.0,
                            EdgeOrientation::Reversed => edge.parameter_range.1,
                        };
                        Ok(PlanarPolygonVertex {
                            point: [
                                f64::from(origin[0])
                                    + f64::from(direction[0]) * f64::from(parameter),
                                f64::from(origin[1])
                                    + f64::from(direction[1]) * f64::from(parameter),
                            ],
                            payload: (),
                        })
                    })
                    .collect::<Result<Vec<_>, Error>>()
            };
            let outer = ring(face.outer_loop)?;
            let holes = face
                .inner_loops
                .iter()
                .map(|id| ring(*id))
                .collect::<Result<Vec<_>, _>>()?;
            triangulate_planar_polygon(
                &outer,
                &holes,
                PolygonTriangulationOptions {
                    distance_tolerance: f64::from(parameter_tolerance),
                },
            )
            .map_err(Error::Polygon)?;
        }
    }
    solid_components::audit(
        topology,
        precision,
        roots.is_some_and(|ownership| {
            ownership
                .roots()
                .iter()
                .any(|root| !matches!(root, rcmg_topo::ExactTopologyEntity::Solid(_)))
        }),
    )?;
    Ok(())
}

pub(super) fn xyz(value: [f32; 3]) -> XYZ<f32> {
    XYZ::new(value[0], value[1], value[2])
}
pub(super) fn point(value: XYZ<f32>) -> [f32; 3] {
    [value.x, value.y, value.z]
}
fn finite(value: XYZ<f32>) -> bool {
    [value.x, value.y, value.z].iter().all(|n| n.is_finite())
}
