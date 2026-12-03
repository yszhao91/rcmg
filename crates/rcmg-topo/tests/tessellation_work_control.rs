//! 公共受控入口：小输入证明共享回调、停止原因与原输出/几何错误。
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::tessellation::{
    TessellationWorkError, tessellate_brep, tessellate_brep_with_work, tessellate_face_with_work,
};
use rcmg_topo::{
    BRepTopology, CurveGeometry, FaceId, LoopId, OrientedEdge, SurfaceGeometry, TessellationOptions,
};

fn ring(brep: &mut BRepTopology, xy: &[[f32; 2]], outer: bool) -> LoopId {
    let points = xy
        .iter()
        .map(|p| XYZ::new(p[0], p[1], 0.))
        .collect::<Vec<_>>();
    let ids = points
        .iter()
        .map(|p| brep.add_vertex(*p))
        .collect::<Vec<_>>();
    let ring = brep.add_loop(outer);
    for index in 0..points.len() {
        let next = (index + 1) % points.len();
        let edge = brep.add_edge(
            ids[index],
            ids[next],
            CurveGeometry::Line {
                start: points[index],
                end: points[next],
            },
            (0., 1.),
        );
        brep.loops[ring.0].add_edge(OrientedEdge::forward(edge));
    }
    ring
}
fn faces(with_hole: bool) -> BRepTopology {
    let mut brep = BRepTopology::new();
    for left in [0., 8.] {
        let outer = ring(
            &mut brep,
            &[[left, 0.], [left + 4., 0.], [left + 4., 4.], [left, 4.]],
            true,
        );
        let face = brep.add_face(
            SurfaceGeometry::Plane(PlaneSurface::new(
                XYZ::ZERO,
                XYZ::new(1., 0., 0.),
                XYZ::new(0., 1., 0.),
            )),
            outer,
        );
        if with_hole {
            let hole = ring(
                &mut brep,
                &[
                    [left + 1., 1.],
                    [left + 1., 2.],
                    [left + 2., 2.],
                    [left + 2., 1.],
                ],
                false,
            );
            brep.faces[face.0].add_inner_loop(hole);
        }
    }
    brep
}

#[test]
fn controlled_faces_and_holes_keep_exact_legacy_output() {
    for with_hole in [false, true] {
        let brep = faces(with_hole);
        let old = tessellate_brep(&brep, TessellationOptions::default()).unwrap();
        let mut observed = 0usize;
        let new = tessellate_brep_with_work(&brep, TessellationOptions::default(), &mut |amount| {
            observed += amount;
            Ok::<_, ()>(())
        })
        .unwrap();
        assert_eq!(old.vertices, new.vertices);
        assert_eq!(old.triangles, new.triangles);
        assert_eq!(old.triangle_faces, new.triangle_faces);
        assert!(observed > 4);
        assert_eq!(new.triangles.len(), if with_hole { 16 } else { 4 });
        let area = new
            .triangles
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| new.vertices[i]);
                ((f64::from(b.x) - f64::from(a.x)) * (f64::from(c.y) - f64::from(a.y))
                    - (f64::from(b.y) - f64::from(a.y)) * (f64::from(c.x) - f64::from(a.x)))
                .abs()
                    * 0.5
            })
            .sum::<f64>();
        assert_eq!(area, if with_hole { 30.0 } else { 32.0 });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Stop {
    admitted: usize,
}

#[test]
fn one_callback_limit_is_shared_across_faces_and_never_publishes_prefix() {
    let brep = faces(false);
    let mut one_face_work = 0usize;
    tessellate_face_with_work(&brep, FaceId(0), TessellationOptions::default(), &mut |n| {
        one_face_work += n;
        Ok::<_, Stop>(())
    })
    .unwrap();
    let mut admitted = 0usize;
    let error = tessellate_brep_with_work(&brep, TessellationOptions::default(), &mut |n| {
        if admitted
            .checked_add(n)
            .is_none_or(|total| total > one_face_work)
        {
            return Err(Stop { admitted });
        }
        admitted += n;
        Ok(())
    })
    .unwrap_err();
    assert_eq!(admitted, one_face_work);
    assert_eq!(
        error,
        TessellationWorkError::Stopped {
            face_id: Some(FaceId(1)),
            cause: Stop { admitted }
        }
    );
}

#[test]
fn zero_limit_and_exact_one_face_boundary_are_deterministic() {
    let brep = faces(false);
    let error = tessellate_face_with_work(
        &brep,
        FaceId(0),
        TessellationOptions::default(),
        &mut |_| Err(Stop { admitted: 0 }),
    )
    .unwrap_err();
    assert_eq!(
        error,
        TessellationWorkError::Stopped {
            face_id: Some(FaceId(0)),
            cause: Stop { admitted: 0 }
        }
    );
    let mut calls = 0usize;
    let mut stopped = false;
    let _ = tessellate_brep_with_work(&brep, TessellationOptions::default(), &mut |_| {
        assert!(!stopped, "停止后不能恢复/重试几何内核");
        calls += 1;
        if calls == 4 {
            stopped = true;
            Err(Stop { admitted: 3 })
        } else {
            Ok(())
        }
    })
    .unwrap_err();
    assert!(stopped);
    assert_eq!(calls, 4);
}

#[test]
fn ordinary_geometry_errors_keep_original_nested_reason() {
    let mut brep = faces(false);
    brep.loops[0].edges.clear();
    let old = tessellate_brep(&brep, TessellationOptions::default()).unwrap_err();
    let new = tessellate_brep_with_work(&brep, TessellationOptions::default(), &mut |_| {
        Ok::<_, Stop>(())
    })
    .unwrap_err();
    assert_eq!(new, TessellationWorkError::Geometry(old));
}
