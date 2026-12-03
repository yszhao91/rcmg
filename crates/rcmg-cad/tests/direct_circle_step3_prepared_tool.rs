//! 真实step3经公共挤出器建工具；原1e-6顶点预算下四墙双顺序整段回归。
#![cfg(feature = "std")]
use rcmg_cad::api::modeling::direct::DirectBodySource;
use rcmg_cad::exact_face_pair_intersection::{
    ExactFacePairIntersectionOptions, intersect_analytic_face_pair,
};
use rcmg_cad::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion, extrude_exact_regions};
use rcmg_core::XYZ;
use rcmg_topo::{EdgeOrientation, FaceId, FaceOrientation, SurfaceGeometry};

#[test]
fn actual_step3_public_tool_base_exposes_native_coverage_budget_and_facepairs() {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "fixtures/direct_circle_writer_eightmix_step3_height1_5.json"
    ))
    .unwrap();
    let original = serde_json::to_vec(&source).unwrap();
    let decoded = source.to_brep().unwrap();
    let cap = &decoded.topology.faces[17];
    assert_eq!(source.faces[17].id, "negative-writer-3-279");
    assert_eq!(cap.orientation, FaceOrientation::Forward);
    let SurfaceGeometry::Plane(plane) = cap.surface else {
        panic!("真实cap必须Plane")
    };
    assert_eq!(plane.origin, XYZ::new(4., 0., 1.5));
    assert_eq!(plane.u_axis, XYZ::new(1., 0., 0.));
    assert_eq!(plane.v_axis, XYZ::new(0., 1., 0.));
    assert!(cap.inner_loops.is_empty());
    let ring = &decoded.topology.loops[cap.outer_loop.0];
    assert_eq!(ring.edges.len(), 4);
    let edges = ring
        .edges
        .iter()
        .map(|use_| {
            assert_eq!(use_.orientation, EdgeOrientation::Forward);
            let edge = &decoded.topology.edges[use_.edge_id.0];
            ExactProfileEdge {
                source_name: source.edges[edge.id.0].id.clone(),
                start: decoded.topology.vertices[edge.start_vertex.0].point,
                end: decoded.topology.vertices[edge.end_vertex.0].point,
                curve: edge.curve.clone(),
                parameter_range: edge.parameter_range,
            }
        })
        .collect();
    let region = ExactProfileRegion {
        source_name: source.faces[17].id.clone(),
        outer: ExactProfileLoop {
            source_name: source.loops[cap.outer_loop.0].id.clone(),
            edges,
        },
        holes: vec![],
    };
    let mut tool = extrude_exact_regions(
        &[region],
        plane.origin,
        plane.u_axis,
        plane.v_axis,
        XYZ::new(0., 0., 0.125),
        source.tolerance,
    )
    .unwrap();
    // 同原作者canonical::family：Plane只借唯一公共投影器，不复制参数算法。
    for pc in &mut tool.topology.pcurves {
        if let SurfaceGeometry::Plane(frame) = tool.topology.faces[pc.face_id.0].surface {
            let edge = &tool.topology.edges[pc.edge_id.0];
            pc.curve = rcmg_cad::exact_planar_pcurve::project_planar_curve(
                &edge.curve,
                edge.parameter_range,
                frame,
                source.tolerance,
            )
            .unwrap();
        }
    }
    let base = tool.regions[0].base_face;
    let face = &tool.topology.faces[base.0];
    assert_eq!(base, FaceId(4));
    eprintln!("XOR_STEP3_TOOL_BASE face={face:?}");
    for (slot, use_) in tool.topology.loops[face.outer_loop.0]
        .edges
        .iter()
        .enumerate()
    {
        let edge = &tool.topology.edges[use_.edge_id.0];
        let a = &tool.topology.vertices[edge.start_vertex.0];
        let b = &tool.topology.vertices[edge.end_vertex.0];
        assert_eq!(a.tolerance, 1e-6, "必须保公共挤出器真实顶点预算");
        assert_eq!(b.tolerance, 1e-6, "不得扩大工具顶点预算使whole测试虚绿");
        let pc = tool.topology.pcurve(base, face.outer_loop, slot).unwrap();
        eprintln!(
            "XOR_STEP3_TOOL_EDGE slot={slot} use={use_:?} edge={edge:?} start={a:?} end={b:?} pcurve={pc:?}"
        );
    }
    let options = ExactFacePairIntersectionOptions {
        geometric_tolerance: source.tolerance,
        ..Default::default()
    };
    let mut checked = 0;
    for wall in &decoded.topology.faces[13..17] {
        for reverse in [false, true] {
            let result = if reverse {
                intersect_analytic_face_pair(
                    &tool.topology,
                    base,
                    &decoded.topology,
                    wall.id,
                    options,
                )
            } else {
                intersect_analytic_face_pair(
                    &decoded.topology,
                    wall.id,
                    &tool.topology,
                    base,
                    options,
                )
            };
            eprintln!(
                "XOR_STEP3_TOOL_PAIR wall={:?} reverse={reverse} result={result:?}",
                wall.id
            );
            assert!(result.is_ok(), "诊断仍须保真实公共求交错误: {result:?}");
            let result = result.unwrap();
            assert_eq!(
                result.curves.len(),
                1,
                "真实工具底面不得使原wall被反投影抖动拆成多段: {:?}/{reverse}/{result:?}",
                wall.id
            );
            let interval = result.curves[0].interval;
            assert!(
                ((interval.end - interval.start).abs() - core::f32::consts::FRAC_PI_2).abs()
                    <= source.tolerance,
                "真实四分之一跨度须保原sourceTol: {:?}/{reverse}/{interval:?}",
                wall.id
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 8);
    assert_eq!(serde_json::to_vec(&source).unwrap(), original);
}
