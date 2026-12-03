//! 纯线、原生Arc、合法空作者及显式闭Shell根；不生成占位三角作者。
use super::*;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, ExactTopologyEntity as Root};

#[test]
fn last_line_erasure_roundtrips_legal_v2_empty_author_without_allocating_or_dropping_entity() {
    let mut t = BRepTopology::new();
    let a = t.add_vertex(XYZ::new(0., 0., 0.));
    let b = t.add_vertex(XYZ::new(2., 0., 0.));
    let e = t.add_edge(
        a,
        b,
        CurveGeometry::Line {
            start: t.vertices[a.0].point,
            end: t.vertices[b.0].point,
        },
        (0., 1.),
    );
    let before =
        DirectBodySource::from_brep_with_roots(&t, 1e-5, &[Root::Edge(e)], &mut allocator())
            .unwrap();
    let result = erase_body_edges(
        &before,
        &[&before.edges[0].id],
        Default::default(),
        &mut || panic!("纯线无新ID"),
    )
    .unwrap();
    assert!(result.source.vertices.is_empty() && result.source.edges.is_empty());
    assert_eq!(result.source.roots, Some(vec![]));
    assert_eq!(result.source.version, DIRECT_BODY_SOURCE_VERSION);
    fixture::roundtrip(&result.source);
    let mut legacy = result.source.clone();
    legacy.version = 1;
    legacy.roots = None;
    assert!(
        legacy.to_brep().is_err(),
        "旧v1无面数据不能由空作者政策偷偷升级"
    );
}

#[test]
fn native_arc_erase_keeps_other_native_line_and_unrelated_isolated_vertex_and_removes_only_unused_support()
 {
    let mut t = BRepTopology::new();
    let curve = CurveGeometry::CircularArc {
        center: XYZ::new(0., 0., 0.),
        normal: XYZ::new(0., 0., 1.),
        reference_direction: XYZ::new(1., 0., 0.),
        radius: 1.,
        start_angle: 0.,
        end_angle: core::f32::consts::TAU,
    };
    let a = t.add_vertex(rcmg_topo::evaluate_curve(&curve, 0.));
    let b = t.add_vertex(rcmg_topo::evaluate_curve(
        &curve,
        core::f32::consts::FRAC_PI_2,
    ));
    t.add_edge(a, b, curve, (0., core::f32::consts::FRAC_PI_2));
    let c = t.add_vertex(XYZ::new(2., 0., 0.));
    let d = t.add_vertex(XYZ::new(3., 0., 0.));
    t.add_edge(
        c,
        d,
        CurveGeometry::Line {
            start: t.vertices[c.0].point,
            end: t.vertices[d.0].point,
        },
        (0., 1.),
    );
    t.add_vertex(XYZ::new(5., 5., 5.));
    let before = DirectBodySource::from_analytic_brep(&t, 1e-5, &mut allocator()).unwrap();
    let point = before.vertices[4].clone();
    let line = before.edges[1].clone();
    let result = erase_body_edges(
        &before,
        &[&before.edges[0].id],
        Default::default(),
        &mut || panic!("Arc散边不造ID"),
    )
    .unwrap();
    assert_eq!(result.source.edges, vec![line]);
    assert!(result.source.vertices.contains(&point));
    assert_eq!(result.source.analytic_curves, Some(vec![]));
    assert_eq!(result.source.version, ANALYTIC_DIRECT_BODY_SOURCE_VERSION);
    fixture::roundtrip(&result.source);
}

#[test]
fn explicit_closed_surface_root_stays_closed_while_default_root_policy_and_v1_guard_remain_strict()
{
    let mut allocate = allocator();
    let (solid, _) = unit(&mut allocate);
    let mut t = solid.to_brep().unwrap().topology;
    t.solids.clear();
    assert!(rcmg_topo::exact_validation::infer_exact_brep_roots(&t).is_err());
    let before = DirectBodySource::from_brep_with_roots(
        &t,
        1e-5,
        &[Root::Shell(rcmg_topo::ShellId(0))],
        &mut allocate,
    )
    .unwrap();
    assert!(before.shells[0].closed);
    fixture::roundtrip(&before);
    let mut legacy = before.clone();
    legacy.version = 1;
    legacy.roots = None;
    assert!(legacy.to_brep().is_err());
    let result = erase_body_edges(
        &before,
        &[&before.edges[0].id],
        Default::default(),
        &mut || panic!("开壳不造ID"),
    )
    .unwrap();
    assert!(!result.source.shells[0].closed);
    assert_eq!(result.source.shells[0].id, before.shells[0].id);
    fixture::roundtrip(&result.source);
}

#[test]
fn native_arc_boundary_erase_invalidates_disk_then_remaining_arcs_erase_to_legal_v3_empty() {
    let mut t = BRepTopology::new();
    let curve = CurveGeometry::CircularArc {
        center: XYZ::new(0., 0., 0.),
        normal: XYZ::new(0., 0., 1.),
        reference_direction: XYZ::new(1., 0., 0.),
        radius: 1.,
        start_angle: 0.,
        end_angle: core::f32::consts::TAU,
    };
    let vertices = core::array::from_fn::<_, 4, _>(|i| {
        t.add_vertex(rcmg_topo::evaluate_curve(
            &curve,
            i as f32 * core::f32::consts::FRAC_PI_2,
        ))
    });
    let ring = t.add_loop(true);
    for i in 0..4 {
        let e = t.add_edge(
            vertices[i],
            vertices[(i + 1) % 4],
            curve.clone(),
            (
                i as f32 * core::f32::consts::FRAC_PI_2,
                (i + 1) as f32 * core::f32::consts::FRAC_PI_2,
            ),
        );
        t.loops[ring.0]
            .edges
            .push(rcmg_topo::OrientedEdge::forward(e));
    }
    let f = t.add_face(
        rcmg_topo::SurfaceGeometry::Plane(rcmg_surface::PlaneSurface::xy()),
        ring,
    );
    crate::exact_planar_pcurve::populate_planar_face_pcurves(
        &mut t,
        f,
        XYZ::new(0., 0., 0.),
        XYZ::new(1., 0., 0.),
        XYZ::new(0., 1., 0.),
        1e-5,
    )
    .unwrap();
    let before = DirectBodySource::from_analytic_brep(&t, 1e-5, &mut allocator()).unwrap();
    let result = erase_body_edges(
        &before,
        &[&before.edges[0].id],
        Default::default(),
        &mut || panic!("曲边退面不造身份"),
    )
    .unwrap();
    assert!(result.source.faces.is_empty());
    assert_eq!(result.source.edges, before.edges[1..]);
    assert_eq!(result.source.analytic_curves, before.analytic_curves);
    assert_eq!(result.source.version, ANALYTIC_DIRECT_BODY_SOURCE_VERSION);
    fixture::roundtrip(&result.source);
    let refs = result
        .source
        .edges
        .iter()
        .map(|e| e.id.as_str())
        .collect::<Vec<_>>();
    let empty = erase_body_edges(&result.source, &refs, Default::default(), &mut || {
        panic!("剩余Arc删除不造身份")
    })
    .unwrap();
    assert!(empty.source.vertices.is_empty() && empty.source.edges.is_empty());
    assert_eq!(empty.source.roots, Some(vec![]));
    assert_eq!(empty.source.analytic_curves, Some(vec![]));
    fixture::roundtrip(&empty.source);
}

#[test]
fn standalone_closed_wire_erasure_keeps_open_edges_and_never_manufactures_a_face() {
    let before = fixture::grid(1, 1, None);
    let mut t = before.to_brep().unwrap().topology;
    t.faces.clear();
    t.shells.clear();
    t.pcurves.clear();
    let wire = DirectBodySource::from_brep_with_roots(
        &t,
        1e-5,
        &[Root::Loop(rcmg_topo::LoopId(0))],
        &mut allocator(),
    )
    .unwrap();
    let result = erase_body_edges(&wire, &[&wire.edges[0].id], Default::default(), &mut || {
        panic!("线框删线不造面")
    })
    .unwrap();
    assert!(result.source.loops.is_empty() && result.source.faces.is_empty());
    assert_eq!(result.source.edges.len(), 3);
    assert_eq!(result.source.roots.as_ref().unwrap().len(), 3);
    fixture::roundtrip(&result.source);
}

#[test]
fn multiple_face_roots_erase_one_boundary_keeps_unrelated_face_identity_and_open_lines() {
    let before = fixture::grid(2, 1, None);
    let mut t = before.to_brep().unwrap().topology;
    t.shells.clear();
    let source = DirectBodySource::from_brep_with_roots(
        &t,
        1e-5,
        &[
            Root::Face(rcmg_topo::FaceId(0)),
            Root::Face(rcmg_topo::FaceId(1)),
        ],
        &mut allocator(),
    )
    .unwrap();
    let uses = fixture::incidences(&source);
    let edge = uses.iter().find(|(_, f)| f.as_slice() == [0]).unwrap().0;
    let result = erase_body_edges(&source, &[edge], Default::default(), &mut || {
        panic!("多根删边不造无关身份")
    })
    .unwrap();
    assert_eq!(result.source.faces, vec![source.faces[1].clone()]);
    assert_eq!(result.source.edges.len(), source.edges.len() - 1);
    assert!(result.source.shells.is_empty());
    fixture::roundtrip(&result.source);
}
