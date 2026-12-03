//! 小型公开数据构造/核对；不包含另一套求交、组面或并边算法。
use rcmg_cad::api::analysis::measurement::{ExactFaceAreaOptions, measure_face_area};
pub use rcmg_cad::api::modeling::direct::*;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{BRepTopology, CurveGeometry, FaceId, OrientedEdge, SurfaceGeometry};

pub fn xy() -> DirectBodyPlane {
    DirectBodyPlane {
        origin: [0.; 3],
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
    }
}
pub fn ids() -> impl FnMut() -> String {
    let mut n = 0;
    move || {
        n += 1;
        format!("overlap_case_{n}")
    }
}
pub fn face(
    low: [f32; 2],
    high: [f32; 2],
    holes: &[Vec<[f32; 2]>],
    a: &mut impl FnMut() -> String,
) -> DirectBodySource {
    create_planar_face(
        PlanarFaceRequest {
            plane: xy(),
            outer: &[low, [high[0], low[1]], high, [low[0], high[1]]],
            holes,
            tolerance: 1e-5,
        },
        a,
    )
    .unwrap()
}
pub fn request(
    s: &DirectBodySource,
    p: [[f32; 2]; 2],
    root: bool,
    a: &mut impl FnMut() -> String,
) -> Result<DirectBodyLineEditResult, DirectBodyLineError> {
    if root {
        let endpoint = |uv: [f32; 2]| {
            s.vertices
                .iter()
                .find(|v| v.position == [uv[0], uv[1], 0.])
                .map(|v| v.id.as_str())
        };
        insert_planar_root_line(
            s,
            DirectBodyRootLineRequest {
                plane: xy(),
                start: p[0],
                end: p[1],
                endpoint_vertices: [endpoint(p[0]), endpoint(p[1])],
            },
            Default::default(),
            a,
        )
    } else {
        insert_planar_face_line(s, &s.faces[0].id, p[0], p[1], Default::default(), a)
    }
}
pub fn changed(
    s: &DirectBodySource,
    p: [[f32; 2]; 2],
    root: bool,
    a: &mut impl FnMut() -> String,
) -> DirectBodyLineChange {
    let frozen = serde_json::to_vec(s).unwrap();
    let result = request(s, p, root, a).unwrap();
    assert_eq!(serde_json::to_vec(s).unwrap(), frozen);
    let DirectBodyLineEditResult::Changed(edit) = result else {
        panic!("需要真切点/覆盖变化，不能NoOp")
    };
    let result = *edit;
    for (id, uv) in result.endpoint_vertices.iter().zip(p) {
        assert_eq!(
            result
                .source
                .vertices
                .iter()
                .find(|v| &v.id == id)
                .unwrap()
                .position,
            [uv[0], uv[1], 0.]
        );
    }
    result
}
pub fn noop(s: &DirectBodySource, p: [[f32; 2]; 2], root: bool) {
    let frozen = serde_json::to_vec(s).unwrap();
    for q in [p, [p[1], p[0]]] {
        assert!(matches!(
            request(s, q, root, &mut || panic!("NoOp不得索要ID")).unwrap(),
            DirectBodyLineEditResult::NoOp
        ));
        assert_eq!(serde_json::to_vec(s).unwrap(), frozen);
    }
}
pub fn check(
    old: &DirectBodySource,
    new: &DirectBodySource,
    counts: (usize, usize, usize),
    material: f64,
) {
    assert_eq!(
        (new.vertices.len(), new.edges.len(), new.faces.len()),
        counts
    );
    for v in &old.vertices {
        let next = new.vertices.iter().find(|n| n.id == v.id).unwrap();
        assert_eq!(v, next);
        assert_eq!(
            v.position.map(f32::to_bits),
            next.position.map(f32::to_bits)
        );
    }
    for e in &old.edges {
        if let Some(next) = new.edges.iter().find(|n| n.id == e.id) {
            assert_eq!(e, next);
        }
    }
    let d = new.to_brep().unwrap();
    let area = (0..d.topology.faces.len())
        .map(|i| {
            measure_face_area(&d.topology, FaceId(i), ExactFaceAreaOptions::default()).unwrap()
        })
        .sum::<f64>();
    assert!((area - material).abs() < 1e-9, "{area} != {material}");
    let bytes = serde_json::to_vec(new).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(serde_json::to_vec(&reopened).unwrap(), bytes);
    reopened.to_brep().unwrap();
}
pub fn retained_except(old: &DirectBodySource, new: &DirectBodySource, cut: &[&str]) {
    for edge in &old.edges {
        if !cut.contains(&edge.id.as_str()) {
            assert_eq!(new.edges.iter().find(|e| e.id == edge.id), Some(edge));
        }
    }
}
pub fn atoms(s: &DirectBodySource, expected: &[[f32; 2]]) -> Vec<String> {
    let point = |id: &str| s.vertices.iter().find(|v| v.id == id).unwrap().position;
    let mut rows = s
        .edges
        .iter()
        .filter_map(|e| {
            let a = point(&e.start_vertex);
            let b = point(&e.end_vertex);
            (a[1] == 0. && b[1] == 0. && a[2] == 0. && b[2] == 0.)
                .then(|| ([a[0].min(b[0]), a[0].max(b[0])], e.id.clone()))
        })
        .collect::<Vec<_>>();
    rows.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]).then(a.0[1].total_cmp(&b.0[1])));
    assert_eq!(rows.iter().map(|r| r.0).collect::<Vec<_>>(), expected);
    rows.into_iter().map(|r| r.1).collect()
}
pub fn children(edit: &DirectBodyLineChange, parent: &str, count: usize) -> Vec<String> {
    assert!(
        !edit.source.edges.iter().any(|e| e.id == parent),
        "被切父不能偷保第一child持久ID"
    );
    let m = edit
        .evolution
        .modified
        .iter()
        .find(|m| m.source.kind == DirectBodyElementKind::Edge && m.source.id == parent)
        .unwrap();
    assert_eq!(m.results.len(), count);
    let ids = m
        .results
        .iter()
        .map(|r| {
            assert_eq!(r.kind, DirectBodyElementKind::Edge);
            r.id.clone()
        })
        .collect::<Vec<_>>();
    assert_eq!(
        ids.iter().collect::<std::collections::BTreeSet<_>>().len(),
        count
    );
    for id in &ids {
        assert!(edit.source.edges.iter().any(|e| &e.id == id));
    }
    ids
}
pub fn native_reversed_bottom(a: &mut impl FnMut() -> String) -> DirectBodySource {
    // 公共BRep构造同一矩形；底边carrier x=6-1.5t、trim[2,4]，反向EdgeUse闭合原环。
    let mut t = BRepTopology::new();
    let points = [[0., 0., 0.], [3., 0., 0.], [3., 2., 0.], [0., 2., 0.]];
    let v = points.map(|p| t.add_vertex(XYZ::new(p[0], p[1], p[2])));
    let bottom = t.add_edge(
        v[1],
        v[0],
        CurveGeometry::Line {
            start: XYZ::new(6., 0., 0.),
            end: XYZ::new(4.5, 0., 0.),
        },
        (2., 4.),
    );
    let mut uses = vec![OrientedEdge::reversed(bottom)];
    for (i, j) in [(1, 2), (2, 3), (3, 0)] {
        let start = t.vertices[v[i].0].point;
        let end = t.vertices[v[j].0].point;
        uses.push(OrientedEdge::forward(t.add_edge(
            v[i],
            v[j],
            CurveGeometry::Line { start, end },
            (0., 1.),
        )));
    }
    let ring = t.add_loop(true);
    t.loops[ring.0].edges = uses;
    let origin = XYZ::new(0., 0., 0.);
    let u = XYZ::new(1., 0., 0.);
    let v = XYZ::new(0., 1., 0.);
    let f = t.add_face(
        SurfaceGeometry::Plane(PlaneSurface {
            origin,
            u_axis: u,
            v_axis: v,
        }),
        ring,
    );
    let shell = t.add_shell(false);
    t.shells[shell.0].add_face(f);
    rcmg_cad::populate_planar_face_pcurves(&mut t, f, origin, u, v, 1e-5).unwrap();
    DirectBodySource::from_brep(&t, 1e-5, a).unwrap()
}
