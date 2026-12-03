//! 整段原生圆边界的On适配；未知或部分覆盖仍由原唯一面域裁剪器处理。
use super::*;
mod coverage;
use crate::exact_face_fragment_lineage::boundary_reuse::{
    certify_circular_arc_overlap, native_angular_overlap,
};
use crate::exact_intersection_curve_brep::brep_curve;
use rcmg_topo::{BRepTopology, CurveGeometry, FaceId, SurfaceGeometry};

const MAX_BOUNDARY_OCCURRENCES: usize = 4096;

/// 参数域来自同一份拓扑/Face准备结果；只消除已被原生边完整覆盖的一侧重复裁剪。
///
/// 不把折线近边带变成解析On：三维圆系数、完整有界证书及二维投影系数都须一致。
pub(crate) fn trim_intersection_curve_on_native_faces(
    curve: &ExactIntersectionCurve3,
    range: (f32, f32),
    first: (&BRepTopology, FaceId, &TessellatedParameterFace),
    second: (&BRepTopology, FaceId, &TessellatedParameterFace),
    options: ExactIntersectionTrimOptions,
    physical_tolerance: f32,
) -> Result<Vec<ExactIntersectionInterval>, ExactIntersectionTrimError> {
    validate(range, options)?;
    let first_geometry = &first
        .0
        .faces
        .get(first.1.0)
        .ok_or(ExactIntersectionTrimError::Projection(
            ExactSurfaceParameterError::UnsupportedSurface,
        ))?
        .surface;
    let second_geometry = &second
        .0
        .faces
        .get(second.1.0)
        .ok_or(ExactIntersectionTrimError::Projection(
            ExactSurfaceParameterError::UnsupportedSurface,
        ))?
        .surface;
    let first_on = boundary_covers(
        curve,
        range,
        first.0,
        first.1,
        first_geometry,
        options,
        physical_tolerance,
    );
    let second_on = boundary_covers(
        curve,
        range,
        second.0,
        second.1,
        second_geometry,
        options,
        physical_tolerance,
    );
    match (first_on, second_on) {
        (true, true) => Ok(alloc::vec![ExactIntersectionInterval {
            start: range.0,
            end: range.1,
        }]),
        (true, false) => single_face::trim_intersection_curve_on_face_geometry(
            curve,
            range,
            second_geometry,
            second.2,
            options,
            physical_tolerance,
        ),
        (false, true) => single_face::trim_intersection_curve_on_face_geometry(
            curve,
            range,
            first_geometry,
            first.2,
            options,
            physical_tolerance,
        ),
        (false, false) => trim_intersection_curve_on_face_geometries(
            curve,
            range,
            first_geometry,
            first.2,
            second_geometry,
            second.2,
            options,
        ),
    }
}

fn boundary_covers(
    curve: &ExactIntersectionCurve3,
    range: (f32, f32),
    topology: &BRepTopology,
    face_id: FaceId,
    geometry: &SurfaceGeometry,
    options: ExactIntersectionTrimOptions,
    physical_tolerance: f32,
) -> bool {
    // 首个证明家族只借用同原生角坐标；不同参考轴、反向参数或多圈保持原处理。
    if !matches!(geometry, SurfaceGeometry::Plane(_))
        || !matches!(curve, ExactIntersectionCurve3::Circle(_))
        || range.1 <= range.0
        || range.1 - range.0 > core::f32::consts::TAU
    {
        return false;
    }
    let Some(face) = topology.faces.get(face_id.0) else {
        return false;
    };
    let mut count = 0_usize;
    for id in core::iter::once(&face.outer_loop).chain(&face.inner_loops) {
        let Some(item) = topology.loops.get(id.0) else {
            return false;
        };
        let Some(total) = count.checked_add(item.edges.len()) else {
            return false;
        };
        count = total;
        if count > MAX_BOUNDARY_OCCURRENCES {
            return false;
        }
    }
    let Ok((native, native_range)) = brep_curve(curve, range) else {
        return false;
    };
    if native_range != range {
        return false;
    }
    let mut projected = None;
    let mut intervals = Vec::new();
    for id in core::iter::once(&face.outer_loop).chain(&face.inner_loops) {
        let item = &topology.loops[id.0];
        for (slot, occurrence) in item.edges.iter().enumerate() {
            let Some(edge) = topology.edges.get(occurrence.edge_id.0) else {
                return false;
            };
            if !same_native_circle(&native, &edge.curve) {
                continue;
            }
            // 首个同系数边才消费原投影；失败仍回原裁剪，成功值只在本次判定借用。
            if projected.is_none() {
                projected =
                    boundary_projection(&native, range, geometry, options.surface_tolerance);
            }
            let Some(projected) = &projected else {
                return false;
            };
            let Some(pcurve) = topology.pcurve(face_id, *id, slot) else {
                return false;
            };
            if pcurve.parameter_range != edge.parameter_range || &pcurve.curve != projected {
                continue;
            }
            let Some(overlap) = native_angular_overlap(range, edge.parameter_range) else {
                continue;
            };
            if overlap.first != overlap.second {
                continue;
            }
            if certify_circular_arc_overlap(
                &native,
                overlap.first,
                &edge.curve,
                overlap.second,
                options.geometric_tolerance,
            )
            .is_ok()
            {
                intervals.push(coverage::Span {
                    range: overlap.first,
                    loop_id: *id,
                    slot,
                    edge_id: occurrence.edge_id,
                });
            }
        }
    }
    coverage::covers(topology, &native, range, &mut intervals, physical_tolerance)
}

fn same_native_circle(first: &CurveGeometry, second: &CurveGeometry) -> bool {
    match (first, second) {
        (
            CurveGeometry::CircularArc {
                center: a,
                normal: an,
                reference_direction: ax,
                radius: ar,
                ..
            },
            CurveGeometry::CircularArc {
                center: b,
                normal: bn,
                reference_direction: bx,
                radius: br,
                ..
            },
        ) => a == b && an == bn && ax == bx && ar == br,
        _ => false,
    }
}

/// 只有原精确平面投影器可授予本片的二维整段系数见证。
/// 通用投影器在其它周期面上可能以九样本拟合出Line，枚举类型不代表证明来源。
fn boundary_projection(
    curve: &CurveGeometry,
    range: (f32, f32),
    geometry: &SurfaceGeometry,
    tolerance: f32,
) -> Option<rcmg_topo::ParametricCurve2D> {
    let SurfaceGeometry::Plane(plane) = geometry else {
        return None;
    };
    crate::exact_planar_pcurve::project_planar_curve(curve, range, *plane, tolerance).ok()
}

#[cfg(test)]
mod projection_provenance_tests {
    use super::*;
    use rcmg_core::XYZ;
    use rcmg_surface::{CylindricalSurface, PlaneSurface};

    fn circle(center: XYZ<f32>, range: (f32, f32)) -> CurveGeometry {
        CurveGeometry::CircularArc {
            center,
            normal: XYZ::new(0., 0., 1.),
            reference_direction: XYZ::new(1., 0., 0.),
            radius: 6.,
            start_angle: range.0,
            end_angle: range.1,
        }
    }

    #[test]
    fn planar_boundary_uses_original_exact_projection_coefficients() {
        let range = (0., core::f32::consts::TAU);
        let center = XYZ::new(4., 0., 1.);
        let curve = circle(center, range);
        let plane = PlaneSurface {
            origin: center,
            ..PlaneSurface::xy()
        };
        let expected =
            crate::exact_planar_pcurve::project_planar_curve(&curve, range, plane, 1e-5).unwrap();
        assert_eq!(
            boundary_projection(&curve, range, &SurfaceGeometry::Plane(plane), 1e-5),
            Some(expected)
        );
    }

    #[test]
    fn sampled_periodic_line_and_unselected_extrusion_do_not_grant_boundary_on() {
        let range = (-core::f32::consts::FRAC_PI_2, core::f32::consts::PI * 1.5);
        let curve = circle(XYZ::new(0., 0., 12.), range);
        let cylinder =
            SurfaceGeometry::Cylinder(CylindricalSurface::new(XYZ::ZERO, XYZ::new(0., 0., 1.), 6.));
        let sampled = crate::exact_intersection_pcurve::projected_pcurve_parameterized(
            &curve,
            range,
            FaceParameterization::from_geometry(&cylinder).unwrap(),
            crate::IntersectionMaterializeOptions::default(),
        )
        .unwrap();
        assert!(matches!(sampled, rcmg_topo::ParametricCurve2D::Line { .. }));
        assert!(boundary_projection(&curve, range, &cylinder, 1e-5).is_none());
        let extrusion = SurfaceGeometry::CurveExtrusion {
            profile: circle(XYZ::ZERO, range),
            direction: XYZ::new(0., 0., 12.),
        };
        assert!(boundary_projection(&curve, range, &extrusion, 1e-5).is_none());
    }
}
