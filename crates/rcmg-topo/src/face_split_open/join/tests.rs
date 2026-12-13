//! 连接边界分量不等于生成新面；同事务下一条交线才完成实际分区。
use super::*;
use crate::{CurveGeometry, SurfaceGeometry};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;

fn edge(t: &mut BRepTopology, a: VertexId, b: VertexId) -> FaceSplitOccurrence {
    let p = t.vertices[a.0].point;
    let q = t.vertices[b.0].point;
    let id = t.add_edge(a, b, CurveGeometry::Line { start: p, end: q }, (0., 1.));
    FaceSplitOccurrence {
        edge: OrientedEdge::forward(id),
        pcurve: ParametricCurve2D::Line {
            origin: [p.x, p.y],
            direction: [q.x - p.x, q.y - p.y],
        },
        parameter_range: (0., 1.),
    }
}
fn ring(t: &mut BRepTopology, points: [[f32; 2]; 4], outer: bool) -> LoopId {
    let vertices = points.map(|p| t.add_vertex(XYZ::new(p[0], p[1], 0.)));
    let id = t.add_loop(outer);
    let occurrences = (0..4)
        .map(|i| edge(t, vertices[i], vertices[(i + 1) % 4]))
        .map(|o| LoopOccurrence {
            edge: o.edge,
            pcurve: o.pcurve,
            parameter_range: o.parameter_range,
        })
        .collect::<Vec<_>>();
    t.loops[id.0].edges = occurrences.iter().map(|o| o.edge).collect();
    add_pcurves(t, FaceId(0), id, occurrences);
    id
}
fn fixture() -> BRepTopology {
    let mut t = BRepTopology::new();
    let outer = ring(&mut t, [[0., 0.], [8., 0.], [8., 8.], [0., 8.]], true);
    let hole = ring(&mut t, [[2., 2.], [2., 6.], [6., 6.], [6., 2.]], false);
    let f = t.add_face(
        SurfaceGeometry::Plane(PlaneSurface {
            origin: XYZ::new(0., 0., 0.),
            u_axis: XYZ::new(1., 0., 0.),
            v_axis: XYZ::new(0., 1., 0.),
        }),
        outer,
    );
    t.faces[f.0].inner_loops.push(hole);
    t.validate().unwrap();
    t
}
fn area(t: &BRepTopology, id: LoopId) -> f32 {
    t.loops[id.0]
        .edges
        .iter()
        .map(|o| {
            let (a, b) = endpoints(t, *o).unwrap();
            let p = t.vertices[a.0].point;
            let q = t.vertices[b.0].point;
            (p.x * q.y - p.y * q.x) * 0.5
        })
        .sum()
}

#[test]
fn outer_hole_join_retains_one_face_then_next_chain_splits_two_equal_regions() {
    let mut t = fixture();
    let chain = [edge(&mut t, VertexId(0), VertexId(4))];
    let result =
        join_brep_face_boundary_loops_in_place(&mut t, FaceId(0), LoopId(0), LoopId(1), &chain, 16)
            .unwrap();
    assert_eq!(result.retained_loop, LoopId(0));
    assert_eq!(t.faces.len(), 1);
    assert!(t.faces[0].inner_loops.is_empty());
    assert_eq!(area(&t, LoopId(0)), 48.);
    assert_eq!(
        t.loops[0]
            .edges
            .iter()
            .filter(|e| e.edge_id == chain[0].edge.edge_id)
            .count(),
        2
    );
    t.validate().unwrap();
    let next = [edge(&mut t, VertexId(2), VertexId(6))];
    let split = crate::split_brep_face_by_open_chain(&mut t, FaceId(0), &next, &[]).unwrap();
    assert_eq!(t.faces.len(), 2);
    assert_eq!(area(&t, split.first_outer_loop), 24.);
    assert_eq!(area(&t, split.second_outer_loop), 24.);
    t.validate().unwrap();
}

#[test]
fn reversed_outer_join_and_inner_inner_join_keep_loop_roles() {
    let mut t = fixture();
    let chain = [edge(&mut t, VertexId(4), VertexId(0))];
    let result =
        join_brep_face_boundary_loops_in_place(&mut t, FaceId(0), LoopId(1), LoopId(0), &chain, 16)
            .unwrap();
    assert_eq!(result.retained_loop, t.faces[0].outer_loop);
    assert_eq!(area(&t, result.retained_loop), 48.);
    t.validate().unwrap();
    let mut t = fixture();
    let second = ring(&mut t, [[7., 2.], [7., 3.], [7.5, 3.], [7.5, 2.]], false);
    t.faces[0].inner_loops.push(second);
    let chain = [edge(&mut t, VertexId(7), VertexId(8))];
    let result =
        join_brep_face_boundary_loops_in_place(&mut t, FaceId(0), LoopId(1), second, &chain, 16)
            .unwrap();
    assert_eq!(t.faces[0].outer_loop, LoopId(0));
    assert_eq!(t.faces[0].inner_loops, alloc::vec![LoopId(1)]);
    assert_eq!(area(&t, result.retained_loop), -16.5);
    t.validate().unwrap();
}

#[test]
fn capacity_or_same_loop_rejection_does_not_mutate_candidate() {
    let mut t = fixture();
    let chain = [edge(&mut t, VertexId(0), VertexId(4))];
    let before = t.clone();
    assert_eq!(
        join_brep_face_boundary_loops_in_place(&mut t, FaceId(0), LoopId(0), LoopId(1), &chain, 1),
        Err(FaceBoundaryJoinError::Capacity)
    );
    assert!(
        join_brep_face_boundary_loops_in_place(&mut t, FaceId(0), LoopId(0), LoopId(0), &chain, 16)
            .is_err()
    );
    // 原BRep表项不提供PartialEq；比较完整数据快照，覆盖几何、关联和pcurve而非只看数量。
    assert_eq!(alloc::format!("{t:?}"), alloc::format!("{before:?}"));
}
