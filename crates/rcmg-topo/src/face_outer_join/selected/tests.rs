//! 已有trace的多分隔环/周期双use保护；不在测试中重写行走算法。
use super::*;
use crate::{CurveGeometry, SurfaceGeometry};
use alloc::vec::Vec;
use rcmg_core::XYZ;

fn bands() -> (BRepTopology, Vec<EdgeId>, Vec<EdgeId>) {
    let mut t = BRepTopology::new();
    let angle = [
        0.,
        core::f32::consts::FRAC_PI_2,
        core::f32::consts::PI,
        3. * core::f32::consts::FRAC_PI_2,
        core::f32::consts::TAU,
    ];
    let curve = |z| CurveGeometry::CircularArc {
        center: XYZ::new(0., 0., z),
        normal: XYZ::new(0., 0., 1.),
        reference_direction: XYZ::new(1., 0., 0.),
        radius: 1.,
        start_angle: 0.,
        end_angle: angle[4],
    };
    let mut levels = Vec::new();
    let mut arcs = Vec::new();
    for z in [0., 1., 2.] {
        let points = angle[..4]
            .iter()
            .map(|&u| t.add_vertex(crate::evaluate_curve(&curve(z), u)))
            .collect::<Vec<_>>();
        let edges = (0..4)
            .map(|i| {
                t.add_edge(
                    points[i],
                    points[(i + 1) % 4],
                    curve(z),
                    (angle[i], angle[i + 1]),
                )
            })
            .collect::<Vec<_>>();
        levels.push(points);
        arcs.push(edges);
    }
    let mut seams = Vec::new();
    for i in 0..2 {
        let a = levels[i][0];
        let b = levels[i + 1][0];
        let start = t.vertices[a.0].point;
        let end = t.vertices[b.0].point;
        let seam = t.add_edge(a, b, CurveGeometry::Line { start, end }, (0., 1.));
        seams.push(seam);
        let l = t.add_loop(true);
        for &e in &arcs[i] {
            t.loops[l.0].add_edge(OrientedEdge::forward(e));
        }
        t.loops[l.0].add_edge(OrientedEdge::forward(seam));
        for &e in arcs[i + 1].iter().rev() {
            t.loops[l.0].add_edge(OrientedEdge::reversed(e));
        }
        t.loops[l.0].add_edge(OrientedEdge::reversed(seam));
        t.add_face(
            SurfaceGeometry::CurveExtrusion {
                profile: curve(i as f32),
                direction: XYZ::new(0., 0., 1.),
            },
            l,
        );
    }
    t.validate().unwrap();
    (t, arcs[1].clone(), seams)
}
#[test]
fn whole_shared_ring_splice_keeps_both_unselected_periodic_seams_and_source_occurrences() {
    for reverse in [false, true] {
        let (mut t, mid, seams) = bands();
        if reverse {
            for face in &mut t.faces {
                face.orientation = crate::FaceOrientation::Reversed;
            }
        }
        let before = alloc::format!("{t:?}");
        let result = splice_brep_selected_face_boundaries(
            &t,
            &[FaceId(0), FaceId(1)],
            &mid.into_iter().collect(),
            1000,
        )
        .unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].len(), 12);
        for seam in seams {
            let uses = result[0]
                .iter()
                .filter(|row| row.edge.edge_id == seam)
                .collect::<Vec<_>>();
            assert_eq!(uses.len(), 2);
            assert_ne!(uses[0].edge.orientation, uses[1].edge.orientation);
        }
        for row in &result[0] {
            assert_eq!(
                t.loops[row.loop_id.0].edges[row.edge_index].edge_id,
                row.edge.edge_id
            );
            assert!(t.faces[row.face.0].outer_loop == row.loop_id);
        }
        assert_eq!(alloc::format!("{t:?}"), before);
    }
}
#[test]
fn selected_boundary_splice_checks_budget_membership_wrong_seam_and_invalid_ports() {
    let (mut t, mid, seams) = bands();
    let selected = mid.into_iter().collect();
    assert_eq!(
        splice_brep_selected_face_boundaries(&t, &[FaceId(0), FaceId(1)], &selected, 0),
        Err(Error::Budget)
    );
    assert_eq!(
        splice_brep_selected_face_boundaries(&t, &[FaceId(0), FaceId(0)], &selected, 1000),
        Err(Error::InvalidTopology)
    );
    assert_eq!(
        splice_brep_selected_face_boundaries(
            &t,
            &[FaceId(0), FaceId(1)],
            &[seams[0]].into_iter().collect(),
            1000
        ),
        Err(Error::UnsupportedSeparator)
    );
    t.loops[0].edges[0].edge_id = EdgeId(999);
    assert_eq!(
        splice_brep_selected_face_boundaries(&t, &[FaceId(0), FaceId(1)], &selected, 1000),
        Err(Error::InvalidTopology)
    );
}
