//! 开放壳有向扫掠证书；实际Face sense及原生UV共用公共坐标器。
use super::super::validate;
use super::*;
use crate::exact_planar_pcurve::{PlanarCoordinates, project_planar_curve};
use rcmg_topo::{
    BRepTopology, ExactParameterFaceDomain, ExactParameterLoop, FaceOrientation, LoopId,
    OrientedPCurveSegment, PCurveDomainOptions, SurfaceGeometry,
};

mod finite_sweep;
mod linear_domain;

/// 与提交共用的结构/原生面域资格；没有给定距离时不作全壳支撑半空间判定。
pub(in crate::direct_body_source) fn certify_open_shell_face_context(
    topology: &BRepTopology,
    selected: FaceId,
    tolerance: f32,
) -> Result<(), Error> {
    prepare(topology, selected, tolerance).map(|_| ())
}

/// 保留原公共支撑证书语义；未给定扫掠时仍审核整个壳。
pub fn certify_open_shell_face_pull(
    topology: &BRepTopology,
    selected: FaceId,
    tolerance: f32,
) -> Result<(), Error> {
    prepare_with_support::<false>(topology, selected, tolerance, true).map(|_| ())
}

mod context;
pub(super) use context::Context;

pub(super) fn prepare(
    topology: &BRepTopology,
    selected: FaceId,
    tolerance: f32,
) -> Result<Context<'_>, Error> {
    prepare_with_support::<true>(topology, selected, tolerance, false)
}

fn prepare_with_support<const F32_BOUNDARY: bool>(
    topology: &BRepTopology,
    selected: FaceId,
    tolerance: f32,
    supporting: bool,
) -> Result<Context<'_>, Error> {
    validate::tolerance(tolerance)?;
    if !topology.solids.is_empty()
        || topology.shells.len() != 1
        || topology.shells[0].closed
        || topology.faces.len() < 2
        || topology.shells[0].faces.len() != topology.faces.len()
        || !topology.shells[0].faces.contains(&selected)
    {
        return Err(Error::NotSingleOpenShell);
    }
    let face = topology
        .faces
        .get(selected.0)
        .ok_or(Error::InvalidTopology("目标面位置无效"))?;
    let SurfaceGeometry::Plane(plane) = face.surface else {
        return Err(Error::UnsupportedGeometry("目标面不是Plane"));
    };
    if topology
        .faces
        .iter()
        .any(|face| !matches!(face.surface, SurfaceGeometry::Plane(_)))
        || topology
            .edges
            .iter()
            .any(|edge| !matches!(edge.curve, rcmg_topo::CurveGeometry::Line { .. }))
    {
        return Err(Error::UnsupportedGeometry(
            "开放壳有向扫掠证书仅支持Line/Plane来源",
        ));
    }
    let edge_count = |face: &rcmg_topo::BRepFace| -> Result<usize, Error> {
        core::iter::once(face.outer_loop)
            .chain(face.inner_loops.iter().copied())
            .try_fold(0usize, |count, id| {
                let ring = topology
                    .loops
                    .get(id.0)
                    .ok_or(Error::InvalidTopology("来源环无效"))?;
                Ok(count.saturating_add(ring.edges.len()))
            })
    };
    let target_edges = edge_count(face)?;
    let all_edges = topology.faces.iter().try_fold(0usize, |count, face| {
        Ok::<_, Error>(count.saturating_add(edge_count(face)?))
    })?;
    if target_edges.saturating_mul(all_edges) > 1_048_576 {
        return Err(Error::OpenShellPullUnsupported(
            "选面与同壳边界候选对超过1048576资格预算",
        ));
    }
    let frame = PlanarCoordinates::try_new(plane, tolerance).map_err(Error::PlanarCoordinates)?;
    let sign = if face.orientation == FaceOrientation::Reversed {
        -1.
    } else {
        1.
    };
    let normal = frame.normal() * sign;
    let signed = |point| signed_distance(point, plane.origin, normal);
    if supporting
        && topology.vertices.iter().any(|vertex| {
            let distance = signed(vertex.point);
            !distance.is_finite() || distance > f64::from(tolerance)
        })
    {
        return Err(Error::OpenShellPullUnsupported(
            "其它原表面未完全位于选面背侧",
        ));
    }
    let options = PCurveDomainOptions {
        tolerance: frame
            .parameter_tolerance()
            .map_err(Error::PlanarCoordinates)?,
        max_depth: 12,
    };
    let native_domain = ExactParameterFaceDomain::from_topology(topology, selected)
        .map_err(|_| Error::InvalidTopology("目标面参数域无效"))?;
    let mut boundary_work = 0usize;
    let domain = if F32_BOUNDARY {
        linear_domain::build(topology, selected, &frame, tolerance, &mut boundary_work)?
    } else {
        native_domain
            .tessellate(options)
            .map_err(|_| Error::InvalidTopology("目标面参数域无法解析"))?
    };
    for face in &topology.faces {
        if face.id == selected {
            continue;
        }
        let loops = core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied());
        let mut coplanar = true;
        for id in loops {
            let ring = topology
                .loops
                .get(id.0)
                .ok_or(Error::InvalidTopology("来源环无效"))?;
            for occurrence in &ring.edges {
                let edge = topology
                    .edges
                    .get(occurrence.edge_id.0)
                    .ok_or(Error::InvalidTopology("来源边无效"))?;
                for id in [edge.start_vertex, edge.end_vertex] {
                    let point = topology
                        .vertices
                        .get(id.0)
                        .ok_or(Error::InvalidTopology("来源端点无效"))?
                        .point;
                    if signed(point).abs() > f64::from(tolerance) {
                        coplanar = false;
                    }
                }
            }
        }
        if !coplanar {
            continue;
        }
        let project = |id: LoopId| -> Result<ExactParameterLoop, Error> {
            let ring = topology
                .loops
                .get(id.0)
                .ok_or(Error::InvalidTopology("来源环无效"))?;
            Ok(ExactParameterLoop {
                segments: ring
                    .edges
                    .iter()
                    .map(|occurrence| {
                        let edge = topology
                            .edges
                            .get(occurrence.edge_id.0)
                            .ok_or(Error::InvalidTopology("来源边无效"))?;
                        Ok(OrientedPCurveSegment {
                            curve: project_planar_curve(
                                &edge.curve,
                                edge.parameter_range,
                                plane,
                                tolerance,
                            )
                            .map_err(Error::PlanarCoordinates)?,
                            parameter_range: edge.parameter_range,
                            reversed: occurrence.orientation
                                == rcmg_topo::EdgeOrientation::Reversed,
                        })
                    })
                    .collect::<Result<Vec<_>, Error>>()?,
            })
        };
        let other = ExactParameterFaceDomain {
            outer: project(face.outer_loop)?,
            holes: face
                .inner_loops
                .iter()
                .map(|id| project(*id))
                .collect::<Result<Vec<_>, _>>()?,
        };
        let other = if F32_BOUNDARY {
            linear_domain::build(topology, face.id, &frame, tolerance, &mut boundary_work)?
        } else {
            other
                .tessellate(options)
                .map_err(|_| Error::InvalidTopology("共面来源域无效"))?
        };
        // Source路径已完整decode并通过上方整个工作拓扑Line/Plane、Frame与原native投影门。
        // 这里只认证同一实际给定f32离散域；真重叠仍拒，裸BRep公共入口保持原Metric。
        let overlaps = if F32_BOUNDARY {
            domain
                .interiors_overlap_f32_boundary(&other)
                .map_err(Error::ParameterF32Overlap)?
        } else {
            domain
                .interiors_overlap(&other)
                .map_err(Error::ParameterOverlap)?
        };
        if overlaps {
            return Err(Error::OpenShellPullUnsupported(
                "共面来源具有正面积重叠，不能把重叠当共享边",
            ));
        }
    }
    Ok(Context {
        topology,
        selected,
        tolerance,
        linear: (plane.origin, normal),
    })
}

fn signed_distance(
    point: rcmg_core::XYZ<f32>,
    origin: rcmg_core::XYZ<f32>,
    normal: rcmg_core::XYZ<f32>,
) -> f64 {
    rcmg_core::XYZ::new(
        f64::from(point.x) - f64::from(origin.x),
        f64::from(point.y) - f64::from(origin.y),
        f64::from(point.z) - f64::from(origin.z),
    )
    .dot(rcmg_core::XYZ::new(
        f64::from(normal.x),
        f64::from(normal.y),
        f64::from(normal.z),
    ))
}

#[cfg(all(test, feature = "std", feature = "serde_json"))]
#[path = "eligibility/f32_boundary_tests.rs"]
mod f32_boundary_tests;
