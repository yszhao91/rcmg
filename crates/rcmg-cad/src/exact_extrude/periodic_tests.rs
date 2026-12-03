//! 周期侧面的真实拓扑/缝pcurve/有向实体回归，不把渲染片分组冒充Face合并。
use super::*;
use alloc::{format, vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, EdgeOrientation, SurfaceGeometry, evaluate_curve};

fn circle(count: usize, radius: f32, normal: f32) -> ExactProfileLoop {
    let curve = CurveGeometry::CircularArc {
        center: XYZ::new(0., 0., 0.),
        normal: XYZ::new(0., 0., normal),
        reference_direction: XYZ::new(1., 0., 0.),
        radius,
        start_angle: 0.,
        end_angle: core::f32::consts::TAU,
    };
    let angles = (0..=count)
        .map(|i| {
            if i == count {
                core::f32::consts::TAU
            } else {
                core::f32::consts::TAU * (i as f32) / (count as f32)
            }
        })
        .collect::<Vec<_>>();
    let points = angles[..count]
        .iter()
        .map(|&t| evaluate_curve(&curve, t))
        .collect::<Vec<_>>();
    ExactProfileLoop {
        source_name: format!("circle-{radius}"),
        edges: (0..count)
            .map(|i| ExactProfileEdge {
                source_name: format!("circle-{radius}/{i}"),
                start: points[i],
                end: points[(i + 1) % count],
                curve: curve.clone(),
                parameter_range: (angles[i], angles[i + 1]),
            })
            .collect(),
    }
}
fn build(
    outer: ExactProfileLoop,
    holes: Vec<ExactProfileLoop>,
    direction: XYZ<f32>,
) -> ExactExtrudeResult {
    extrude_exact_regions(
        &[ExactProfileRegion {
            source_name: "periodic".into(),
            outer,
            holes,
        }],
        XYZ::new(0., 0., 0.),
        XYZ::new(1., 0., 0.),
        XYZ::new(0., 1., 0.),
        direction,
        1e-5,
    )
    .unwrap()
}
fn volume(result: &ExactExtrudeResult) -> f64 {
    let mesh = rcmg_topo::tessellate_brep(
        &result.topology,
        rcmg_topo::TessellationOptions::for_viewport_extent(8.),
    )
    .unwrap();
    assert!(
        mesh.triangle_faces
            .iter()
            .all(|f| result.topology.faces.get(f.0).is_some())
    );
    let wide = |p: XYZ<f32>| XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z));
    mesh.triangles
        .iter()
        .map(|indices| {
            let [a, b, c] = indices.map(|i| wide(mesh.vertices[i]));
            a.dot(b.cross(c)) / 6.
        })
        .sum()
}
fn check_wall(result: &ExactExtrudeResult, face: rcmg_topo::FaceId, segments: usize) {
    let t = &result.topology;
    let f = &t.faces[face.0];
    let uses = &t.loops[f.outer_loop.0].edges;
    assert_eq!(uses.len(), 2 * segments + 2);
    let seams = uses
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let same = uses
                .iter()
                .enumerate()
                .filter(|(_, other)| other.edge_id == e.edge_id)
                .map(|(j, _)| j)
                .collect::<Vec<_>>();
            (same.len() == 2 && i == same[0]).then_some(same)
        })
        .collect::<Vec<_>>();
    assert_eq!(seams.len(), 1);
    let indices = &seams[0];
    assert_ne!(uses[indices[0]].orientation, uses[indices[1]].orientation);
    let uv = indices
        .iter()
        .map(|&i| {
            let row = t.pcurve(face, f.outer_loop, i).unwrap();
            let rcmg_topo::ParametricCurve2D::Line { origin, direction } = row.curve else {
                panic!("缝必须为真实原生参数Line")
            };
            assert_eq!(direction, [0., 1.]);
            origin[0]
        })
        .collect::<Vec<_>>();
    assert_eq!((uv[0] - uv[1]).abs(), core::f32::consts::TAU);
    assert!(matches!(
        t.edges[uses[indices[0]].edge_id.0].curve,
        CurveGeometry::Line { .. }
    ));
}

#[test]
fn complete_circle_any_segment_count_has_one_real_side_and_two_caps_with_native_seam() {
    for count in [3, 4, 8, 12] {
        for normal in [1., -1.] {
            for z in [3., -3.] {
                let result = build(circle(count, 2., normal), vec![], XYZ::new(0.25, 0.5, z));
                let t = &result.topology;
                t.validate().unwrap();
                assert_eq!(
                    (t.vertices.len(), t.edges.len(), t.faces.len()),
                    (2 * count, 2 * count + 1, 3)
                );
                assert_eq!(t.shells[0].faces.len(), 3);
                let side = result.edges[0].side_face;
                assert!(result.edges.iter().all(|row| row.side_face == side));
                assert_eq!(
                    result
                        .edges
                        .iter()
                        .filter(|row| row.vertical_start_edge.is_some())
                        .count(),
                    1
                );
                assert!(
                    matches!(&t.faces[side.0].surface,SurfaceGeometry::CurveExtrusion {direction,..} if *direction==XYZ::new(0.25,0.5,z))
                );
                check_wall(&result, side, count);
                let report = rcmg_topo::validate_exact_brep(
                    t,
                    rcmg_topo::ExactBRepValidationOptions {
                        parameter_tolerance: 1e-5,
                        reject_orphans: true,
                        ..Default::default()
                    },
                );
                assert!(report.is_valid(), "{:?}", report.issues);
                assert!((volume(&result) - core::f64::consts::PI * 4. * 3.).abs() < 0.2);
            }
        }
    }
}

#[test]
fn outer_and_hole_keep_two_distinct_periodic_walls_and_correct_oriented_material() {
    let result = build(
        circle(8, 2., 1.),
        vec![circle(8, 1., 1.)],
        XYZ::new(0., 0., 3.),
    );
    assert_eq!(result.topology.faces.len(), 4);
    let sides = result
        .edges
        .iter()
        .map(|r| r.side_face)
        .collect::<alloc::collections::BTreeSet<_>>();
    assert_eq!(sides.len(), 2);
    for side in sides {
        check_wall(&result, side, 8);
    }
    assert!((volume(&result) - core::f64::consts::PI * 3. * 3.).abs() < 0.2);
}

#[test]
fn partial_circle_or_distinct_native_carriers_do_not_gain_periodic_side_identity() {
    let full = circle(8, 2., 1.);
    assert!(periodic::certify(&full.edges).is_some());
    assert!(periodic::certify(&full.edges[..4]).is_none());
    let mut altered = full.clone();
    let CurveGeometry::CircularArc { radius, .. } = &mut altered.edges[3].curve else {
        unreachable!()
    };
    *radius = 3.;
    assert!(periodic::certify(&altered.edges).is_none());
    let mut altered = full.clone();
    altered.edges[3].parameter_range.0 =
        f32::from_bits(altered.edges[3].parameter_range.0.to_bits() + 1);
    assert!(periodic::certify(&altered.edges).is_none());
    let rectangle = ExactProfileLoop {
        source_name: "box".into(),
        edges: [
            ([0., 0., 0.], [2., 0., 0.]),
            ([2., 0., 0.], [2., 1., 0.]),
            ([2., 1., 0.], [0., 1., 0.]),
            ([0., 1., 0.], [0., 0., 0.]),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (a, b))| {
            let a = XYZ::new(a[0], a[1], a[2]);
            let b = XYZ::new(b[0], b[1], b[2]);
            ExactProfileEdge {
                source_name: format!("box/{i}"),
                start: a,
                end: b,
                curve: CurveGeometry::Line { start: a, end: b },
                parameter_range: (0., 1.),
            }
        })
        .collect(),
    };
    let result = build(rectangle, vec![], XYZ::new(0., 0., 3.));
    assert_eq!(result.topology.faces.len(), 6);
    assert!(result.edges.iter().all(|r| r.vertical_start_edge.is_some()));
    assert!(
        result
            .topology
            .loops
            .iter()
            .flat_map(|l| &l.edges)
            .any(|e| e.orientation == EdgeOrientation::Forward)
    );
}
