//! 独立原Edge/trim oracle；孔桥、共线点清理及Face翻向不能破坏来源。
use super::*;
use crate::{BRepTopology, CurveGeometry};
use crate::{
    FaceOrientation, OrientedEdge, SurfaceGeometry,
    tessellation::{TessellationOptions, tessellate_brep},
};
use alloc::{collections::BTreeMap, vec};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;

fn ring(topology: &mut BRepTopology, coordinates: &[[f32; 2]], outer: bool) -> crate::LoopId {
    let points = coordinates
        .iter()
        .map(|p| XYZ::new(p[0], p[1], 0.))
        .collect::<Vec<_>>();
    let vertices = points
        .iter()
        .map(|&p| topology.add_vertex(p))
        .collect::<Vec<_>>();
    let loop_id = topology.add_loop(outer);
    for i in 0..points.len() {
        let j = (i + 1) % points.len();
        // 让实际native trim为2..4，不靠0..1默认重建来源。
        let d = (points[j] - points[i]) * 0.5;
        let start = points[i] - d * 2.;
        let end = start + d;
        let edge = topology.add_edge(
            vertices[i],
            vertices[j],
            CurveGeometry::Line { start, end },
            (2., 4.),
        );
        topology.loops[loop_id.0].add_edge(OrientedEdge::forward(edge));
    }
    loop_id
}

#[test]
fn plane_line_contours_keep_hole_and_collinear_edge_identity_without_diagonal() {
    for reversed in [false, true] {
        let mut brep = BRepTopology::new();
        let outer = ring(
            &mut brep,
            &[[0., 0.], [2., 0.], [4., 0.], [4., 4.], [0., 4.]],
            true,
        );
        let hole = ring(&mut brep, &[[1., 1.], [1., 2.], [2., 2.], [2., 1.]], false);
        let face = brep.add_face(
            SurfaceGeometry::Plane(PlaneSurface::new(
                XYZ::ZERO,
                XYZ::new(1., 0., 0.),
                XYZ::new(0., 1., 0.),
            )),
            outer,
        );
        brep.faces[face.0].inner_loops.push(hole);
        if reversed {
            brep.faces[face.0].orientation = FaceOrientation::Reversed;
        }
        let plain = tessellate_brep(&brep, TessellationOptions::default()).unwrap();
        let derived = tessellate_brep_with_contours(&brep, TessellationOptions::default()).unwrap();
        assert_eq!(derived.mesh.vertices, plain.vertices);
        assert_eq!(derived.mesh.triangles, plain.triangles);
        assert_eq!(derived.mesh.triangle_faces, plain.triangle_faces);
        assert_eq!(derived.boundaries.len(), plain.triangles.len());
        let (_, masks) = tessellate_brep_with_contour_masks::<rcmg_mesh::MetricBoundary>(
            &brep,
            TessellationOptions::default(),
        )
        .unwrap();
        assert_eq!(
            masks,
            derived
                .boundaries
                .iter()
                .map(|v| v.as_ref().unwrap().side_mask())
                .collect::<Vec<_>>()
        );
        let mut counts = BTreeMap::new();
        let mut internal = 0;
        let mut composite = 0;
        for boundary in derived.boundaries {
            let boundary = boundary.expect("Plane全部Line应有明确来源");
            for side in boundary.sides {
                if side.is_empty() {
                    internal += 1;
                }
                if side.len() > 1 {
                    composite += 1;
                }
                for span in side {
                    assert!(span.edge.0 < 9);
                    assert!(span.parameter_range == (2., 4.) || span.parameter_range == (4., 2.));
                    *counts.entry(span.edge.0).or_insert(0) += 1;
                }
            }
        }
        assert_eq!(counts, (0..9).map(|id| (id, 1)).collect());
        assert_eq!(composite, 0, "主线保留不同来源的共线边：两段各有独立显示侧");
        assert!(internal >= 2, "真实孔桥和内部对角不应成为轮廓");
    }
}

#[test]
fn triangle_boundary_reverse_inverts_order_and_native_direction() {
    let span = |edge, a, b| TessellatedBoundarySpan {
        edge: EdgeId(edge),
        parameter_range: (a, b),
    };
    let mut boundary = TessellatedTriangleBoundary {
        sides: [
            vec![span(0, 2., 4.), span(1, 2., 4.)],
            vec![span(2, 2., 4.)],
            vec![],
        ],
    };
    assert_eq!(boundary.side_mask(), 3);
    boundary.reverse();
    assert_eq!(boundary.side_mask(), 5);
    assert_eq!(boundary.sides[0], vec![span(1, 4., 2.), span(0, 4., 2.)]);
    assert_eq!(boundary.sides[2], vec![span(2, 4., 2.)]);
    boundary.reverse();
    assert_eq!(boundary.sides[0], vec![span(0, 2., 4.), span(1, 2., 4.)]);
}
