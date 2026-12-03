//! 异框装配只扩显式参数域；旧严格入口、旧身份与整trim/近层/预算负控同时保留。
use super::*;
use rcmg_surface::PlaneSurface;

fn fixture() -> (
    BRepTopology,
    Vec<PlanarBRepRegion>,
    Vec<PlanarBRepRegionFrame>,
    Vec<FaceId>,
) {
    let mut t = BRepTopology::new();
    let left = square(&mut t, [0., 0.], 1., 0.);
    let old_left = add_face(&mut t, &left, 0.);
    let right = square(&mut t, [3., 0.], 1., 0.);
    let mut right = reversed(&right);
    // 该映射在fixture已知的XY平面上精确为u=4-x,v=y；不是生产反投影算法。
    for use_ in &mut right {
        let ParametricCurve2D::Line { origin, direction } = &mut use_.pcurve else {
            panic!()
        };
        origin[0] = 4. - origin[0];
        direction[0] = -direction[0];
    }
    let old_right = add_face(&mut t, &right, 0.);
    let mirror = PlaneSurface {
        origin: XYZ::new(4., 0., 0.),
        u_axis: XYZ::new(-1., 0., 0.),
        v_axis: XYZ::new(0., 1., 0.),
    };
    t.faces[old_right.0].surface = SurfaceGeometry::Plane(mirror);
    t.faces[old_right.0].orientation = FaceOrientation::Reversed;
    let SurfaceGeometry::Plane(xy) = plane(0.) else {
        panic!()
    };
    (
        t,
        vec![
            PlanarBRepRegion {
                outer: left,
                inner: vec![],
            },
            PlanarBRepRegion {
                outer: right,
                inner: vec![],
            },
        ],
        vec![
            PlanarBRepRegionFrame {
                plane: xy,
                orientation: FaceOrientation::Forward,
            },
            PlanarBRepRegionFrame {
                plane: mirror,
                orientation: FaceOrientation::Reversed,
            },
        ],
        vec![old_left, old_right],
    )
}
fn unchanged(t: &BRepTopology, old: &BRepTopology) {
    assert_eq!(t.pcurves, old.pcurves);
    assert_eq!(t.loops.len(), old.loops.len());
    assert_eq!(t.faces.len(), old.faces.len());
    assert_eq!(t.edges.len(), old.edges.len());
    assert_eq!(t.vertices.len(), old.vertices.len());
    for (a, b) in t.loops.iter().zip(&old.loops) {
        assert_eq!(a.edges, b.edges);
        assert_eq!(a.is_outer, b.is_outer);
        assert_eq!(a.id, b.id);
    }
    for (a, b) in t.faces.iter().zip(&old.faces) {
        assert_eq!(a.outer_loop, b.outer_loop);
        assert_eq!(a.inner_loops, b.inner_loops);
        assert_eq!(a.orientation, b.orientation);
        assert_eq!(a.id, b.id);
        match (&a.surface, &b.surface) {
            (SurfaceGeometry::Plane(a), SurfaceGeometry::Plane(b)) => assert_eq!(a, b),
            _ => panic!(),
        }
    }
    for (a, b) in t.vertices.iter().zip(&old.vertices) {
        assert_eq!(
            [
                a.point.x.to_bits(),
                a.point.y.to_bits(),
                a.point.z.to_bits()
            ],
            [
                b.point.x.to_bits(),
                b.point.y.to_bits(),
                b.point.z.to_bits()
            ]
        );
    }
}
#[test]
fn reflected_frame_with_opposite_sense_reuses_every_original_native_occurrence() {
    let (mut t, regions, frames, old) = fixture();
    let before = t.clone();
    assert!(matches!(
        assemble_planar_brep_regions_in_place(
            &mut t,
            &plane(0.),
            FaceOrientation::Forward,
            &old,
            &regions,
            4096
        ),
        Err(PlanarBRepRegionError::InvalidTopology)
    ));
    unchanged(&t, &before);
    let report = assemble_planar_brep_regions_with_frames_in_place(
        &mut t, &old, &regions, &frames, 4096, 1e-5,
    )
    .unwrap();
    assert_eq!(report.faces, old);
    assert!(report.created_faces.is_empty());
    assert!(report.created_loops.is_empty());
    unchanged(&t, &before);
}
#[test]
fn wrong_native_line_whole_trim_near_layer_sense_and_budget_are_atomic_rejections() {
    let (base, regions, frames, old) = fixture();
    for case in 0..4 {
        let mut t = base.clone();
        let mut regions = regions.clone();
        let mut frames = frames.clone();
        let mut maximum = 4096;
        match case {
            0 => {
                let ParametricCurve2D::Line { direction, .. } = &mut regions[1].outer[0].pcurve
                else {
                    panic!()
                };
                direction[1] += 0.125;
            }
            1 => frames[1].plane.origin.z = f32::from_bits((127 - 20) << 23),
            2 => frames[1].orientation = FaceOrientation::Forward,
            _ => maximum = exact_brep_entry_count(&t).unwrap() - 1,
        }
        let error = assemble_planar_brep_regions_with_frames_in_place(
            &mut t, &old, &regions, &frames, maximum, 1e-5,
        )
        .unwrap_err();
        assert_eq!(
            error,
            match case {
                0 => PlanarBRepRegionError::InvalidPCurve,
                3 => PlanarBRepRegionError::Budget,
                _ => PlanarBRepRegionError::InvalidTopology,
            }
        );
        unchanged(&t, &base);
    }
}
