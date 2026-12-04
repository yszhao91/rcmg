//! 独立支撑/使用关系负控；不以截图或面数替代边分类合同。
use super::*;
use crate::{CurveGeometry, EdgeId, LoopId, OrientedEdge};
use alloc::vec;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;

fn pair() -> BRepTopology {
    let mut t = BRepTopology::new();
    let p = [
        [0., 0., 0.],
        [1., 0., 0.],
        [1., 1., 0.],
        [0., 1., 0.],
        [2., 0., 0.],
        [2., 1., 0.],
    ]
    .map(|v| XYZ::new(v[0], v[1], v[2]));
    let vertices = p.map(|v| t.add_vertex(v));
    for [a, b] in [[1, 2], [2, 3], [3, 0], [0, 1], [1, 4], [4, 5], [5, 2]] {
        t.add_edge(
            vertices[a],
            vertices[b],
            CurveGeometry::Line {
                start: p[a],
                end: p[b],
            },
            (0., 1.),
        );
    }
    for edges in [
        vec![
            OrientedEdge::forward(EdgeId(0)),
            OrientedEdge::forward(EdgeId(1)),
            OrientedEdge::forward(EdgeId(2)),
            OrientedEdge::forward(EdgeId(3)),
        ],
        vec![
            OrientedEdge::reversed(EdgeId(0)),
            OrientedEdge::forward(EdgeId(4)),
            OrientedEdge::forward(EdgeId(5)),
            OrientedEdge::forward(EdgeId(6)),
        ],
    ] {
        let id = t.add_loop(true);
        t.loops[id.0].edges = edges;
        t.add_face(SurfaceGeometry::Plane(PlaneSurface::xy()), id);
    }
    t
}

#[test]
fn only_shared_coplanar_edge_is_partition_and_author_data_is_not_deleted() {
    let t = pair();
    assert_eq!(
        t.planar_partition_edges(),
        vec![true, false, false, false, false, false, false]
    );
    assert_eq!(
        (
            t.vertices.len(),
            t.edges.len(),
            t.loops.len(),
            t.faces.len()
        ),
        (6, 7, 2, 2)
    );
}

#[test]
fn exact_support_accepts_reparameterization_and_accounts_for_face_orientation() {
    let mut t = pair();
    let SurfaceGeometry::Plane(q) = &mut t.faces[1].surface else {
        unreachable!()
    };
    q.origin = XYZ::new(7., 8., 0.);
    q.u_axis = XYZ::new(-2., 0., 0.);
    q.v_axis = XYZ::new(0., -3., 0.);
    assert!(t.planar_partition_edges()[0]);
    let SurfaceGeometry::Plane(q) = &mut t.faces[1].surface else {
        unreachable!()
    };
    q.v_axis = -q.v_axis;
    t.faces[1].orientation = FaceOrientation::Reversed;
    t.loops[1].edges[0].orientation = EdgeOrientation::Forward;
    assert!(t.planar_partition_edges()[0]);
}

#[test]
fn even_subnormal_offset_or_tilt_remains_a_real_edge_without_epsilon_hiding() {
    for tilt in [false, true] {
        let mut t = pair();
        let SurfaceGeometry::Plane(q) = &mut t.faces[1].surface else {
            unreachable!()
        };
        if tilt {
            q.v_axis.z = f32::from_bits(1)
        } else {
            q.origin.z = f32::from_bits(1)
        }
        assert!(t.planar_partition_edges().iter().all(|&x| !x));
    }
}

#[test]
fn boundary_nonmanifold_same_direction_and_invalid_references_are_never_hidden() {
    let mut t = pair();
    t.faces.pop();
    assert!(t.planar_partition_edges().iter().all(|&x| !x));
    let mut t = pair();
    t.loops[1].edges[0].orientation = EdgeOrientation::Forward;
    assert!(!t.planar_partition_edges()[0]);
    let mut t = pair();
    t.add_face(SurfaceGeometry::Plane(PlaneSurface::xy()), LoopId(1));
    assert!(!t.planar_partition_edges()[0]);
    let mut t = pair();
    t.faces[1].outer_loop = LoopId(usize::MAX);
    assert!(t.planar_partition_edges().iter().all(|&x| !x));
}
