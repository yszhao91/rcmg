//! 原Source消费：支撑声明规范化不改变native裁剪、Plane投影或命名。
use super::*;
use crate::direct_body_source::{
    DirectBodyPlane, PlanarCircleRequest, create_planar_circle, extrude_open_face, identity,
};
use alloc::{format, string::String};
use rcmg_topo::CurveGeometry;

fn source() -> super::super::DirectBodySource {
    let mut n = 0;
    let mut allocate = || {
        n += 1;
        format!("canonical-circle-{n}")
    };
    let circle = create_planar_circle(
        PlanarCircleRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            center: [0., 0.],
            radius: 2.,
            tolerance: 1e-5,
        },
        &mut allocate,
    )
    .unwrap();
    extrude_open_face(&circle, &circle.faces[0].id, 1., &mut allocate)
        .unwrap()
        .source
}

#[test]
fn native_trim_normalization_preserves_original_topology_pcurves_ids_and_codec() {
    let source = source();
    let before = format!("{source:?}");
    let mut topology = source.to_brep().unwrap().topology;
    let original = format!("{topology:?}");
    for edge in &mut topology.edges {
        if let CurveGeometry::CircularArc {
            start_angle,
            end_angle,
            ..
        } = &mut edge.curve
        {
            *start_angle = edge.parameter_range.0;
            *end_angle = edge.parameter_range.1;
        }
    }
    let plane_projections = topology
        .pcurves
        .iter()
        .filter_map(|p| {
            let SurfaceGeometry::Plane(plane) = topology.faces[p.face_id.0].surface else {
                return None;
            };
            let edge = &topology.edges[p.edge_id.0];
            if matches!(edge.curve, CurveGeometry::CircularArc { .. }) {
                Some(
                    crate::exact_planar_pcurve::project_planar_curve(
                        &edge.curve,
                        edge.parameter_range,
                        plane,
                        source.tolerance,
                    )
                    .unwrap(),
                )
            } else {
                None
            }
        })
        .collect::<alloc::vec::Vec<_>>();
    family(&mut topology, source.tolerance, true).unwrap();
    assert_eq!(
        format!("{topology:?}"),
        original,
        "完整拓扑/UV/native域逐字段恢复原值"
    );
    let after = topology
        .pcurves
        .iter()
        .filter_map(|p| {
            let SurfaceGeometry::Plane(plane) = topology.faces[p.face_id.0].surface else {
                return None;
            };
            let edge = &topology.edges[p.edge_id.0];
            if matches!(edge.curve, CurveGeometry::CircularArc { .. }) {
                Some(
                    crate::exact_planar_pcurve::project_planar_curve(
                        &edge.curve,
                        edge.parameter_range,
                        plane,
                        source.tolerance,
                    )
                    .unwrap(),
                )
            } else {
                None
            }
        })
        .collect::<alloc::vec::Vec<_>>();
    assert!(!after.is_empty());
    assert_eq!(
        after, plane_projections,
        "Plane唯一精确投影不消费声明角，无需重建"
    );
    let next = identity::encode(
        &source,
        &topology,
        &identity::old_slots(&source).unwrap(),
        &mut || -> String { panic!("同槽同支撑不应新分ID") },
    )
    .unwrap();
    next.to_brep().unwrap();
    assert_eq!(format!("{next:?}"), before);
    assert_eq!(format!("{source:?}"), before);
}

#[test]
fn unsupported_native_or_profile_coverage_never_partially_normalizes() {
    for failure in 0..4 {
        let source = source();
        let mut topology = source.to_brep().unwrap().topology;
        let arc = topology
            .edges
            .iter()
            .position(|e| matches!(e.curve, CurveGeometry::CircularArc { .. }))
            .unwrap();
        let range = topology.edges[arc].parameter_range;
        let CurveGeometry::CircularArc {
            start_angle,
            end_angle,
            ..
        } = &mut topology.edges[arc].curve
        else {
            unreachable!()
        };
        *start_angle = range.0;
        *end_angle = range.1;
        match failure {
            0 => {
                topology.edges[arc].parameter_range.0 = -f32::EPSILON;
                let CurveGeometry::CircularArc { start_angle, .. } = &mut topology.edges[arc].curve
                else {
                    unreachable!()
                };
                *start_angle = -f32::EPSILON;
            }
            1 => {
                topology.edges[arc].parameter_range.1 = core::f32::consts::TAU + 1.;
                let CurveGeometry::CircularArc { end_angle, .. } = &mut topology.edges[arc].curve
                else {
                    unreachable!()
                };
                *end_angle = core::f32::consts::TAU + 1.;
            }
            2 => {
                let CurveGeometry::CircularArc { end_angle, .. } = &mut topology.edges[arc].curve
                else {
                    unreachable!()
                };
                *end_angle = range.1 * 0.5;
            }
            _ => {
                let face = topology
                    .faces
                    .iter_mut()
                    .find(|f| matches!(f.surface, SurfaceGeometry::CurveExtrusion { .. }))
                    .unwrap();
                let SurfaceGeometry::CurveExtrusion {
                    profile: CurveGeometry::CircularArc { end_angle, .. },
                    ..
                } = &mut face.surface
                else {
                    unreachable!()
                };
                *end_angle = core::f32::consts::FRAC_PI_2 * 0.5;
            }
        }
        let before = format!("{topology:?}");
        assert!(matches!(
            family(&mut topology, source.tolerance, true),
            Err(Error::UnsupportedGeometry(_))
        ));
        assert_eq!(format!("{topology:?}"), before, "前置拒绝不部分修改声明");
    }
}

#[test]
fn legacy_plane_family_does_not_silently_gain_circular_extrusion_support() {
    let source = source();
    let mut topology = source.to_brep().unwrap().topology;
    assert!(matches!(
        family(&mut topology, source.tolerance, false),
        Err(Error::UnsupportedGeometry(_))
    ));
    assert!(
        super::super::DirectBodySource::from_brep(&topology, source.tolerance, &mut || panic!(
            "旧Line/Plane准入不能分ID"
        ))
        .is_err()
    );
}

mod reprojection;
