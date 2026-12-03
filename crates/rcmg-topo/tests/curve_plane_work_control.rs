//! 同一公开入口的Before/After合同：停止必须先于深层精度失败，原成功/错误不改。
use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;
use rcmg_surface::PlaneSurface;
use rcmg_topo::tessellation::{
    TessellationWorkError, tessellate_brep, tessellate_brep_with_work, tessellate_face,
    tessellate_face_with_work,
};
use rcmg_topo::{
    BRepTopology, CurveGeometry, FaceId, OrientedEdge, SurfaceGeometry, TessellationError,
    TessellationOptions,
};

fn arch() -> BRepTopology {
    let mut brep = BRepTopology::new();
    let first = XYZ::ZERO;
    let last = XYZ::new(2.0, 0.0, 0.0);
    let curve = CurveGeometry::Nurbs(NurbsCurve::new(
        vec![first, XYZ::new(1.0, 1.0, 0.0), last],
        vec![1.0; 3],
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        2,
    ));
    let a = brep.add_vertex(first);
    let b = brep.add_vertex(last);
    let edges = [
        brep.add_edge(a, b, curve, (0.0, 1.0)),
        brep.add_edge(
            b,
            a,
            CurveGeometry::Line {
                start: last,
                end: first,
            },
            (0.0, 1.0),
        ),
    ];
    let ring = brep.add_loop(true);
    for edge in edges {
        brep.loops[ring.0].add_edge(OrientedEdge::forward(edge));
    }
    for _ in 0..2 {
        brep.add_face(
            SurfaceGeometry::Plane(PlaneSurface::new(
                XYZ::ZERO,
                XYZ::new(1.0, 0.0, 0.0),
                XYZ::new(0.0, 1.0, 0.0),
            )),
            ring,
        );
    }
    brep
}

#[derive(Debug, PartialEq, Eq)]
struct Stop(usize);

#[test]
fn plane_curve_can_stop_before_precision_failure() {
    let mut calls = 0;
    let mut admitted = 0usize;
    let mut stopped = false;
    let error = tessellate_face_with_work(
        &arch(),
        FaceId(0),
        TessellationOptions {
            chord_tolerance: 1.0e-4,
            max_curve_depth: 0,
        },
        &mut |amount| {
            assert!(!stopped, "原停止原因不得进入恢复重试");
            calls += 1;
            if admitted.checked_add(amount).is_none_or(|total| total > 1) {
                stopped = true;
                return Err(Stop(admitted));
            }
            admitted += amount;
            Ok(())
        },
    )
    .unwrap_err();
    assert_eq!(
        error,
        TessellationWorkError::Stopped {
            face_id: Some(FaceId(0)),
            cause: Stop(1),
        }
    );
    assert!(stopped);
    assert_eq!((calls, admitted), (2, 1));
}

#[test]
fn ordinary_geometry_failure_remains_precision_limit() {
    let options = TessellationOptions {
        chord_tolerance: 1.0e-4,
        max_curve_depth: 0,
    };
    let brep = arch();
    assert_eq!(
        tessellate_face(&brep, FaceId(0), options),
        Err(TessellationError::PrecisionLimit)
    );
    assert_eq!(
        tessellate_face_with_work(&brep, FaceId(0), options, &mut |_| Ok::<_, Stop>(())),
        Err(TessellationWorkError::Geometry(
            TessellationError::PrecisionLimit
        )),
    );
}

#[test]
fn plane_nurbs_and_line_keep_exact_legacy_mesh_and_face_sources() {
    let brep = arch();
    let options = TessellationOptions {
        chord_tolerance: 0.2,
        max_curve_depth: 1,
    };
    let old = tessellate_brep(&brep, options).unwrap();
    let mut observed = 0usize;
    let new = tessellate_brep_with_work(&brep, options, &mut |amount| {
        observed = observed.checked_add(amount).expect("本夹具累计量有界");
        Ok::<_, Stop>(())
    })
    .unwrap();
    let bits = |vertices: &[XYZ<f32>]| {
        vertices
            .iter()
            .map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()])
            .collect::<Vec<_>>()
    };
    assert_eq!(bits(&old.vertices), bits(&new.vertices));
    assert_eq!(old.triangles, new.triangles);
    assert_eq!(old.triangle_faces, new.triangle_faces);
    assert_eq!(new.triangles.len(), 2);
    assert_eq!(new.triangle_faces, [FaceId(0), FaceId(1)]);
    let expected = [[0.0_f32, 0.0, 0.0], [1.0, 0.5, 0.0], [2.0, 0.0, 0.0]]
        .map(|point| point.map(f32::to_bits));
    assert!(
        bits(&new.vertices)
            .iter()
            .all(|point| expected.contains(point))
    );
    eprintln!(
        "R2_PLANE_OUTPUT vertices={:?}; triangles={:?}; faces={:?}",
        bits(&new.vertices),
        new.triangles,
        new.triangle_faces
    );
    assert!(observed > 4);
}
