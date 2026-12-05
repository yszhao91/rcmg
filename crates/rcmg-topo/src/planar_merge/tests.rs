//! 两个有明确原生XY参数的邻面；测试拓扑/根/谱系，不复制生产投影算法。
use super::*;
use crate::*;
use alloc::format;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;

mod collapsed;

struct XY;
impl PlanarBRepProjection for XY {
    type Error = &'static str;
    fn project(
        &mut self,
        curve: &CurveGeometry,
        range: (f32, f32),
        plane: PlaneSurface<f32>,
    ) -> Result<ParametricCurve2D, Self::Error> {
        assert_eq!(plane, PlaneSurface::xy());
        assert_eq!(range, (0., 1.));
        let CurveGeometry::Line { start, end } = curve else {
            return Err("fixture only");
        };
        Ok(ParametricCurve2D::Line {
            origin: [start.x, start.y],
            direction: [end.x - start.x, end.y - start.y],
        })
    }
    fn parameter_tolerance(&mut self, _: PlaneSurface<f32>) -> Result<f32, Self::Error> {
        Ok(1e-6)
    }
    fn reframe(
        &mut self,
        curve: &ParametricCurve2D,
        source: PlaneSurface<f32>,
        target: PlaneSurface<f32>,
    ) -> Result<ParametricCurve2D, Self::Error> {
        if source == target {
            Ok(curve.clone())
        } else {
            Err("fixture only")
        }
    }
}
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
    .map(|p| XYZ::new(p[0], p[1], p[2]));
    let v = p.map(|p| t.add_vertex(p));
    for [a, b] in [[1, 2], [2, 3], [3, 0], [0, 1], [1, 4], [4, 5], [5, 2]] {
        t.add_edge(
            v[a],
            v[b],
            CurveGeometry::Line {
                start: p[a],
                end: p[b],
            },
            (0., 1.),
        );
    }
    for ring in [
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
        let l = t.add_loop(true);
        t.loops[l.0].edges = ring.clone();
        let face = t.add_face(SurfaceGeometry::Plane(PlaneSurface::xy()), l);
        for (i, e) in ring.into_iter().enumerate() {
            let edge = &t.edges[e.edge_id.0];
            t.pcurves.push(BRepPCurve {
                face_id: face,
                loop_id: l,
                edge_index: i,
                edge_id: e.edge_id,
                curve: XY
                    .project(&edge.curve, edge.parameter_range, PlaneSurface::xy())
                    .unwrap(),
                parameter_range: edge.parameter_range,
            });
        }
    }
    t
}
fn options() -> PlanarBRepMergeOptions {
    PlanarBRepMergeOptions {
        max_entries: 4096,
        root_policy: exact_validation::ExactBRepRootPolicy::RequireSolidOwner,
    }
}

#[test]
fn same_frame_merge_retains_native_pcurves_without_reprojecting_supports() {
    struct RetainedOnly;
    impl PlanarBRepProjection for RetainedOnly {
        type Error = &'static str;
        fn project(
            &mut self,
            _: &CurveGeometry,
            _: (f32, f32),
            _: PlaneSurface<f32>,
        ) -> Result<ParametricCurve2D, Self::Error> {
            Err("已认证的同框pcurve不能被支撑重投影替换")
        }
        fn parameter_tolerance(&mut self, _: PlaneSurface<f32>) -> Result<f32, Self::Error> {
            Ok(1e-6)
        }
        fn reframe(
            &mut self,
            _: &ParametricCurve2D,
            _: PlaneSurface<f32>,
            _: PlaneSurface<f32>,
        ) -> Result<ParametricCurve2D, Self::Error> {
            Err("同框不应变换")
        }
    }
    let source = pair();
    let result = merge_planar_brep_faces(
        &source,
        &[
            ExactTopologyEntity::Face(FaceId(0)),
            ExactTopologyEntity::Face(FaceId(1)),
        ],
        &[EdgeId(0)],
        options(),
        &mut RetainedOnly,
    )
    .unwrap();
    for previous in &source.pcurves {
        let Some(edge) = result.unchanged.edges[previous.edge_id.0] else {
            continue;
        };
        let current = result
            .topology
            .pcurves
            .iter()
            .find(|p| p.edge_id == edge)
            .unwrap();
        assert_eq!(current.curve, previous.curve);
        assert_eq!(current.parameter_range, previous.parameter_range);
    }
}
#[test]
fn face_roots_coalesce_and_many_to_one_is_not_unchanged_identity() {
    let t = pair();
    let before = format!("{t:?}");
    let r = merge_planar_brep_faces(
        &t,
        &[
            ExactTopologyEntity::Face(FaceId(0)),
            ExactTopologyEntity::Face(FaceId(1)),
        ],
        &[EdgeId(0)],
        options(),
        &mut XY,
    )
    .unwrap();
    assert_eq!(format!("{t:?}"), before);
    assert_eq!(r.topology.faces.len(), 1);
    assert_eq!(r.topology.edges.len(), 6);
    assert_eq!(r.face_origins, vec![vec![FaceId(0), FaceId(1)]]);
    assert_eq!(r.unchanged.faces, vec![None, None]);
    assert_eq!(r.unchanged.edges[0], None);
    assert!(r.unchanged.vertices.iter().all(Option::is_some));
    assert_eq!(r.roots, vec![ExactTopologyEntity::Face(FaceId(0))]);
    assert!(r.topology.planar_partition_edges().iter().all(|v| !v));
}
#[test]
fn shell_ownership_and_unrelated_point_are_preserved() {
    let mut t = pair();
    let shell = t.add_shell(false);
    t.shells[shell.0].faces = vec![FaceId(0), FaceId(1)];
    let point = t.add_vertex(XYZ::new(7., 8., 9.));
    let r = merge_planar_brep_faces(
        &t,
        &[
            ExactTopologyEntity::Shell(shell),
            ExactTopologyEntity::Vertex(point),
        ],
        &[EdgeId(0)],
        options(),
        &mut XY,
    )
    .unwrap();
    assert_eq!(r.topology.shells.len(), 1);
    assert!(!r.topology.shells[0].closed);
    assert_eq!(r.topology.shells[0].faces, vec![FaceId(0)]);
    assert!(r.unchanged.vertices[point.0].is_some());
    assert_eq!(r.roots.len(), 2);
}
#[test]
fn boundary_edge_missing_root_and_budget_reject_atomically() {
    let t = pair();
    let before = format!("{t:?}");
    let roots = [
        ExactTopologyEntity::Face(FaceId(0)),
        ExactTopologyEntity::Face(FaceId(1)),
    ];
    for (selection, roots, budget) in [
        (&[EdgeId(1)][..], &roots[..], 4096),
        (&[EdgeId(0)][..], &roots[..1], 4096),
        (&[EdgeId(0)][..], &roots[..], 1),
    ] {
        assert!(
            merge_planar_brep_faces(
                &t,
                roots,
                selection,
                PlanarBRepMergeOptions {
                    max_entries: budget,
                    ..options()
                },
                &mut XY
            )
            .is_err()
        );
        assert_eq!(format!("{t:?}"), before);
    }
}
