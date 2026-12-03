//! 显式seed并集与严格roots交叉验收；不改原Source准入或收留未seed孤儿。
use super::*;
use crate::{
    BRepPCurve, CurveGeometry, FaceId, OrientedEdge, ParametricCurve2D, SurfaceGeometry, VertexId,
};
use alloc::{format, vec};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
fn source() -> (BRepTopology, FaceId, VertexId) {
    let mut t = BRepTopology::new();
    let v = [[0., 0.], [2., 0.], [0., 2.]].map(|p| t.add_vertex(XYZ::new(p[0], p[1], 0.)));
    let l = t.add_loop(true);
    let f = t.add_face(
        SurfaceGeometry::Plane(PlaneSurface {
            origin: XYZ::new(0., 0., 0.),
            u_axis: XYZ::new(1., 0., 0.),
            v_axis: XYZ::new(0., 1., 0.),
        }),
        l,
    );
    for at in 0..3 {
        let b = (at + 1) % 3;
        let a = t.vertices[v[at].0].point;
        let z = t.vertices[v[b].0].point;
        let e = t.add_edge(
            v[at],
            v[b],
            CurveGeometry::Line { start: a, end: z },
            (0., 1.),
        );
        t.loops[l.0].add_edge(OrientedEdge::forward(e));
        t.add_pcurve(BRepPCurve {
            face_id: f,
            loop_id: l,
            edge_index: at,
            edge_id: e,
            curve: ParametricCurve2D::Line {
                origin: [a.x, a.y],
                direction: [z.x - a.x, z.y - a.y],
            },
            parameter_range: (0., 1.),
        });
    }
    let point = t.add_vertex(XYZ::new(7., 8., 9.));
    t.add_vertex(XYZ::new(10., 11., 12.));
    (t, f, point)
}
#[test]
fn overlapping_duplicate_seeds_keep_only_explicit_closure_with_separate_mapped_inputs_and_maximal_roots()
 {
    use ExactTopologyEntity as E;
    let (t, face, point) = source();
    let seeds = [
        E::Face(face),
        E::Edge(crate::EdgeId(0)),
        E::Vertex(point),
        E::Face(face),
    ];
    assert!(
        extract_exact_brep_from_roots(&t, &seeds, ExactBRepRootPolicy::RequireSolidOwner, 4096)
            .is_err()
    );
    let result =
        extract_exact_brep_from_seeds(&t, &seeds, ExactBRepRootPolicy::RequireSolidOwner, 4096)
            .unwrap();
    assert_eq!(result.report.mapped_inputs.len(), 4);
    assert_eq!(
        result.report.mapped_inputs[0],
        result.report.mapped_inputs[3]
    );
    assert_eq!(result.report.roots.len(), 2);
    assert!(result.report.roots.contains(&E::Face(FaceId(0))));
    assert!(result.report.roots.contains(&E::Vertex(VertexId(3))));
    assert_eq!(result.topology.vertices.len(), 4);
    assert_eq!(result.report.map.vertices[point.0], Some(VertexId(3)));
    assert_eq!(
        result.report.map.vertices[4], None,
        "未seed孤儿不能自动收留"
    );
    let strict = extract_exact_brep_from_roots(
        &result.topology,
        &result.report.roots,
        ExactBRepRootPolicy::RequireSolidOwner,
        4096,
    )
    .unwrap();
    assert_eq!(
        format!("{:?}", strict.topology),
        format!("{:?}", result.topology)
    );
}
#[test]
fn seeds_preserve_original_container_and_point_but_invalid_seed_and_budget_leave_source_unchanged()
{
    use ExactTopologyEntity as E;
    let (mut t, face, point) = source();
    let shell = t.add_shell(false);
    t.shells[shell.0].add_face(face);
    let before = format!("{t:?}");
    let seeds = [E::Shell(shell), E::Face(face), E::Vertex(point)];
    let next =
        extract_exact_brep_from_seeds(&t, &seeds, ExactBRepRootPolicy::RequireSolidOwner, 4096)
            .unwrap();
    assert_eq!(next.topology.shells.len(), 1);
    assert_eq!(next.report.map.shells[shell.0], Some(shell));
    assert!(next.report.roots.contains(&E::Shell(shell)));
    for seeds in [
        vec![E::Face(FaceId(999))],
        vec![E::Model],
        vec![E::PCurve(0)],
    ] {
        assert!(
            compact_exact_brep_from_seeds(
                &mut t,
                &seeds,
                ExactBRepRootPolicy::RequireSolidOwner,
                4096
            )
            .is_err()
        );
        assert_eq!(format!("{t:?}"), before);
    }
    assert_eq!(
        compact_exact_brep_from_seeds(&mut t, &seeds, ExactBRepRootPolicy::RequireSolidOwner, 1)
            .unwrap_err(),
        ExactCompactionError::Budget
    );
    assert_eq!(format!("{t:?}"), before);
}
