//! 同一公有入口的原输出、面内停止、错误与跨面共享合同；不直接设置内部工作状态。
use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;
use rcmg_surface::NurbsSurface;
use rcmg_topo::tessellation::{
    TessellationWorkError, tessellate_brep, tessellate_brep_with_work, tessellate_face,
    tessellate_face_with_work,
};
use rcmg_topo::{
    BRepPCurve, BRepTopology, CurveGeometry, FaceId, FaceOrientation, OrientedEdge,
    ParametricCurve2D, SurfaceGeometry, TessellationError, TessellationOptions,
};

fn options() -> TessellationOptions {
    TessellationOptions {
        chord_tolerance: 0.2,
        max_curve_depth: 1,
    }
}

// 单位权二次×一次Bezier面：S(u,v)=[u,v,2u(1-u)]；原真实NURBS求值器负责计算。
fn arch_faces() -> BRepTopology {
    let mut brep = BRepTopology::new();
    let p = [
        XYZ::ZERO,
        XYZ::new(1., 0., 0.),
        XYZ::new(1., 1., 0.),
        XYZ::new(0., 1., 0.),
    ];
    let vertices = p.map(|point| brep.add_vertex(point));
    let knots = vec![0., 0., 0., 1., 1., 1.];
    let arch = |y| {
        CurveGeometry::Nurbs(NurbsCurve::new(
            vec![
                XYZ::new(0., y, 0.),
                XYZ::new(0.5, y, 1.),
                XYZ::new(1., y, 0.),
            ],
            vec![1.; 3],
            knots.clone(),
            2,
        ))
    };
    let curves = [
        arch(0.),
        CurveGeometry::Line {
            start: p[1],
            end: p[2],
        },
        arch(1.),
        CurveGeometry::Line {
            start: p[0],
            end: p[3],
        },
    ];
    let native_vertices = [(0, 1), (1, 2), (3, 2), (0, 3)];
    let edges = core::array::from_fn::<_, 4, _>(|i| {
        let (a, b) = native_vertices[i];
        brep.add_edge(vertices[a], vertices[b], curves[i].clone(), (0., 1.))
    });
    let ring = brep.add_loop(true);
    brep.loops[ring.0].edges.extend([
        OrientedEdge::forward(edges[0]),
        OrientedEdge::forward(edges[1]),
        OrientedEdge::reversed(edges[2]),
        OrientedEdge::reversed(edges[3]),
    ]);
    let surface = NurbsSurface::new(
        vec![
            vec![p[0], p[3]],
            vec![XYZ::new(0.5, 0., 1.), XYZ::new(0.5, 1., 1.)],
            vec![p[1], p[2]],
        ],
        knots,
        vec![0., 0., 1., 1.],
        2,
        1,
    );
    for index in 0..2 {
        let face = brep.add_face(SurfaceGeometry::Nurbs(surface.clone()), ring);
        if index == 1 {
            brep.faces[face.0].orientation = FaceOrientation::Reversed;
        }
        let uv = [
            ([0., 0.], [1., 0.]),
            ([1., 0.], [0., 1.]),
            ([0., 1.], [1., 0.]),
            ([0., 0.], [0., 1.]),
        ];
        for (edge_index, (origin, direction)) in uv.into_iter().enumerate() {
            brep.add_pcurve(BRepPCurve {
                face_id: face,
                loop_id: ring,
                edge_index,
                edge_id: edges[edge_index],
                curve: ParametricCurve2D::Line { origin, direction },
                parameter_range: (0., 1.),
            });
        }
    }
    brep
}

fn bits(points: &[XYZ<f32>]) -> Vec<[u32; 3]> {
    points
        .iter()
        .map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()])
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
enum Cause {
    Cancelled,
    WorkCountOverflow,
}

#[test]
fn nurbs_grid_can_stop_inside_face_with_original_owned_cause() {
    for variant in 0..2 {
        let mut cause = Some(if variant == 0 {
            Cause::Cancelled
        } else {
            Cause::WorkCountOverflow
        });
        let mut calls = 0usize;
        let mut admitted = 0usize;
        let mut stopped = false;
        let error = tessellate_face_with_work(&arch_faces(), FaceId(0), options(), &mut |amount| {
            assert!(!stopped, "停止后不能进入其它求值/输出或恢复重试");
            calls += 1;
            if calls == 3 {
                stopped = true;
                return Err(cause.take().unwrap());
            }
            admitted = admitted.checked_add(amount).unwrap();
            Ok(())
        })
        .unwrap_err();
        assert_eq!(
            error,
            TessellationWorkError::Stopped {
                face_id: Some(FaceId(0)),
                cause: if variant == 0 {
                    Cause::Cancelled
                } else {
                    Cause::WorkCountOverflow
                }
            }
        );
        assert!(stopped && cause.is_none());
        assert_eq!(calls, 3);
        assert!(admitted > 0);
    }
}

#[test]
fn nurbs_grid_keeps_all_dyadic_output_bits_and_brep_orientation_sources() {
    let brep = arch_faces();
    let old = tessellate_brep(&brep, options()).unwrap();
    let mut observed = 0usize;
    let new = tessellate_brep_with_work(&brep, options(), &mut |amount| {
        observed = observed.checked_add(amount).unwrap();
        Ok::<_, Cause>(())
    })
    .unwrap();
    let p = [
        XYZ::new(0., 0., 0.),
        XYZ::new(0., 0.5, 0.),
        XYZ::new(0., 1., 0.),
        XYZ::new(0.5, 0., 0.5),
        XYZ::new(0.5, 0.5, 0.5),
        XYZ::new(0.5, 1., 0.5),
        XYZ::new(1., 0., 0.),
        XYZ::new(1., 0.5, 0.),
        XYZ::new(1., 1., 0.),
    ];
    let indices = [
        [0, 3, 4],
        [0, 4, 1],
        [1, 4, 5],
        [1, 5, 2],
        [3, 6, 7],
        [3, 7, 4],
        [4, 7, 8],
        [4, 8, 5],
    ];
    let forward = indices.map(|t| t.map(|i| p[i]));
    let expected = forward
        .into_iter()
        .chain(forward.map(|[a, b, c]| [a, c, b]))
        .flatten()
        .collect::<Vec<_>>();
    assert_eq!(bits(&old.vertices), bits(&expected));
    assert_eq!(bits(&new.vertices), bits(&expected));
    assert_eq!(old.triangles, new.triangles);
    assert_eq!(old.triangle_faces, new.triangle_faces);
    assert_eq!(
        new.triangles,
        (0..16)
            .map(|i| [i * 3, i * 3 + 1, i * 3 + 2])
            .collect::<Vec<_>>()
    );
    assert_eq!(
        new.triangle_faces,
        [vec![FaceId(0); 8], vec![FaceId(1); 8]].concat()
    );
    assert!(observed > 0);
    eprintln!(
        "R3_NURBS_OUTPUT vertices={:?}; triangles={:?}; faces={:?}",
        bits(&new.vertices),
        new.triangles,
        new.triangle_faces
    );
}

#[test]
fn nurbs_grid_ordinary_layout_error_keeps_original_geometry_classification() {
    let mut brep = arch_faces();
    let SurfaceGeometry::Nurbs(surface) = &mut brep.faces[0].surface else {
        unreachable!()
    };
    surface.u_knots.clear();
    let expected = TessellationError::InvalidTopology("NURBS 曲面布局无效");
    assert_eq!(
        tessellate_face(&brep, FaceId(0), options()),
        Err(expected.clone())
    );
    let mut calls = 0;
    let error = tessellate_face_with_work(&brep, FaceId(0), options(), &mut |_| {
        calls += 1;
        Ok::<_, Cause>(())
    })
    .unwrap_err();
    assert_eq!(error, TessellationWorkError::Geometry(expected));
    assert_eq!(calls, 1, "布局错误仍先于新增grid工作检查点");
}

#[test]
fn nurbs_grid_callback_accumulates_across_faces_without_publishing_prefix() {
    let brep = arch_faces();
    let mut first_face = 0usize;
    tessellate_face_with_work(&brep, FaceId(0), options(), &mut |amount| {
        first_face = first_face.checked_add(amount).unwrap();
        Ok::<_, Cause>(())
    })
    .unwrap();
    let mut admitted = 0usize;
    let mut stopped = false;
    let error = tessellate_brep_with_work(&brep, options(), &mut |amount| {
        assert!(!stopped);
        if admitted
            .checked_add(amount)
            .is_none_or(|sum| sum > first_face)
        {
            stopped = true;
            return Err(Cause::Cancelled);
        }
        admitted += amount;
        Ok(())
    })
    .unwrap_err();
    assert_eq!(admitted, first_face);
    assert_eq!(
        error,
        TessellationWorkError::Stopped {
            face_id: Some(FaceId(1)),
            cause: Cause::Cancelled,
        }
    );
}
