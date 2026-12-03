//! 原Boolean消费者的Plane Arc重投影：不以模拟首次Union代替第二次Difference。
use super::*;
use crate::direct_body_source::{DirectBodySource, pull_solid_face};
use rcmg_topo::ParametricCurve2D;

#[test]
fn fitted_planar_arc_uv_is_repaired_without_changing_any_occurrence_or_topology() {
    let source = source();
    let mut topology = source.to_brep().unwrap().topology;
    let original = format!("{topology:?}");
    let mut changed = 0;
    for pcurve in &mut topology.pcurves {
        if matches!(
            topology.faces[pcurve.face_id.0].surface,
            SurfaceGeometry::Plane(_)
        ) && matches!(
            topology.edges[pcurve.edge_id.0].curve,
            CurveGeometry::CircularArc { .. }
        ) {
            let ParametricCurve2D::EllipseArc { center, .. } = &mut pcurve.curve else {
                panic!("原合法圆柱的Plane Arc必须是精确EllipseArc投影")
            };
            center[0] += 0.125;
            changed += 1;
        }
    }
    assert!(changed > 0);
    assert_ne!(format!("{topology:?}"), original);
    family(&mut topology, source.tolerance, true).unwrap();
    assert_eq!(
        format!("{topology:?}"),
        original,
        "只恢复原UV值：所有native域、槽、边、环、面、顶点及Line/侧壁UV均逐字段相同"
    );
}

#[test]
fn actual_second_difference_keeps_all_planar_arcs_on_the_unique_projector() {
    let original = source();
    let decoded = original.to_brep().unwrap();
    let top = decoded
        .topology
        .faces
        .iter()
        .position(
            |face| matches!(face.surface, SurfaceGeometry::Plane(plane) if plane.origin.z == 1.),
        )
        .unwrap();
    let before = serde_json::to_vec(&original).unwrap();
    let mut n = 0;
    let mut allocate = || {
        n += 1;
        format!("reprojection-consumer-{n}")
    };
    let first = pull_solid_face(&original, &original.faces[top].id, 0.5, &mut allocate).unwrap();
    assert_eq!(serde_json::to_vec(&original).unwrap(), before);
    let [face] = first.primary_faces.as_slice() else {
        panic!("第一次真实Union必须给出唯一顶面")
    };
    let bytes = serde_json::to_vec(&first.source).unwrap();
    let loaded: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    let second = pull_solid_face(&loaded, face, -0.25, &mut allocate).unwrap();
    assert_eq!(serde_json::to_vec(&loaded).unwrap(), bytes);
    assert_eq!(second.source.solids[0].id, original.solids[0].id);
    assert_eq!(second.source.shells[0].id, original.shells[0].id);
    let decoded = second.source.to_brep().unwrap();
    let mut arcs = 0;
    let mut sides = 0;
    for pcurve in &decoded.topology.pcurves {
        let edge = &decoded.topology.edges[pcurve.edge_id.0];
        match decoded.topology.faces[pcurve.face_id.0].surface {
            SurfaceGeometry::Plane(plane)
                if matches!(edge.curve, CurveGeometry::CircularArc { .. }) =>
            {
                let expected = crate::exact_planar_pcurve::project_planar_curve(
                    &edge.curve,
                    edge.parameter_range,
                    plane,
                    second.source.tolerance,
                )
                .unwrap();
                assert_eq!(pcurve.curve, expected);
                assert_eq!(pcurve.parameter_range, edge.parameter_range);
                arcs += 1;
            }
            SurfaceGeometry::CurveExtrusion { .. } => sides += 1,
            _ => {}
        }
    }
    assert!(
        arcs > 0 && sides > 0,
        "真实第二Difference同时验证封盖圆弧与原解析侧壁"
    );
    let roundtrip = serde_json::to_vec(&second.source).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&roundtrip).unwrap();
    reopened.to_brep().unwrap();
    assert_eq!(serde_json::to_vec(&reopened).unwrap(), roundtrip);
}

fn actual_step3_tool_with_anchored_wall() -> (rcmg_topo::BRepTopology, usize, f32, String) {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/direct_circle_writer_eightmix_step3_height1_5.json"
    ))
    .unwrap();
    let before = serde_json::to_vec(&source).unwrap();
    let decoded = source.to_brep().unwrap();
    assert_eq!(source.faces[17].id, "negative-writer-3-279");
    let prepared = crate::direct_body_source::profile::from_face::<rcmg_mesh::MetricBoundary>(
        &source,
        &decoded.topology,
        rcmg_topo::FaceId(17),
    )
    .unwrap();
    let mut tool = crate::direct_body_source::extrude::build::<rcmg_mesh::MetricBoundary>(
        &prepared,
        decoded.topology.faces[17].orientation,
        0.125,
        source.tolerance,
    )
    .unwrap();
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    let edge = tool.edges[1].base_edge;
    let face = tool.edges[1].side_face;
    let at = tool
        .topology
        .pcurves
        .iter()
        .position(|p| p.face_id == face && p.edge_id == edge)
        .unwrap();
    let original = format!("{:?}", tool.topology);
    let p = &mut tool.topology.pcurves[at];
    assert_eq!(p.parameter_range.1.to_bits(), 0x40490fd8);
    assert_eq!(
        p.curve,
        ParametricCurve2D::Line {
            origin: [0., 0.],
            direction: [1., 0.]
        }
    );
    // R17真实拒绝表示：native不变，只有端点锚定的UV末端多4ULP。
    p.curve = ParametricCurve2D::AdaptivePolyline {
        parameters: alloc::vec![p.parameter_range.0, p.parameter_range.1],
        points: alloc::vec![
            [p.parameter_range.0, 0.],
            [f32::from_bits(p.parameter_range.1.to_bits() + 4), 0.]
        ],
        max_deviation: f32::from_bits(0x35800000),
    };
    (tool.topology, at, source.tolerance, original)
}

#[test]
fn actual_anchored_circular_wall_uses_whole_projection_before_writer() {
    let (mut topology, _, tolerance, original) = actual_step3_tool_with_anchored_wall();
    assert!(matches!(
        DirectBodySource::from_analytic_brep(&topology, tolerance, &mut || panic!(
            "未通过原strict wall准入不能申请ID"
        )),
        Err(Error::UnsupportedGeometry("圆弧拉伸侧壁只接受Line参数边"))
    ));
    family(&mut topology, tolerance, true).unwrap();
    assert_eq!(
        format!("{topology:?}"),
        original,
        "只还原UV表示，完整拓扑/native/槽保持"
    );
    let mut n = 0;
    let encoded = DirectBodySource::from_analytic_brep(&topology, tolerance, &mut || {
        n += 1;
        format!("actual-wall-canonical-{n}")
    })
    .unwrap();
    let bytes = serde_json::to_vec(&encoded).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    reopened.to_brep().unwrap();
    assert_eq!(serde_json::to_vec(&reopened).unwrap(), bytes);
}

#[test]
fn different_wall_coefficients_keep_original_unsupported_pcurve_rejection() {
    let (mut topology, at, tolerance, _) = actual_step3_tool_with_anchored_wall();
    let face = topology.pcurves[at].face_id;
    let SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::CircularArc { radius, .. },
        ..
    } = &mut topology.faces[face.0].surface
    else {
        unreachable!()
    };
    *radius *= 2.;
    let before = format!("{topology:?}");
    family(&mut topology, tolerance, true).unwrap();
    assert_eq!(
        format!("{topology:?}"),
        before,
        "未知系数不能靠两端点拟合重写"
    );
    assert!(matches!(
        DirectBodySource::from_analytic_brep(&topology, tolerance, &mut || panic!(
            "不同系数不得分配作者ID"
        )),
        Err(Error::UnsupportedGeometry("圆弧拉伸侧壁只接受Line参数边"))
    ));
}
