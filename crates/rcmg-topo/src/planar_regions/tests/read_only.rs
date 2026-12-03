//! 只读规划与唯一正式追加逐字段等价；错误与成功均不写原拓扑。
use super::*;

fn frame(z: f32) -> PlanarBRepRegionFrame {
    let SurfaceGeometry::Plane(plane) = plane(z) else {
        panic!()
    };
    PlanarBRepRegionFrame {
        plane,
        orientation: FaceOrientation::Forward,
    }
}

#[test]
fn read_only_plan_matches_reuse_and_new_append_without_writing_any_source_table() {
    let mut topology = BRepTopology::new();
    let mut outer = square(&mut topology, [-2., -2.], 4., 0.);
    let old = add_face(&mut topology, &outer, 0.);
    let hole = square(&mut topology, [-1., -1.], 2., 0.);
    outer.rotate_left(1);
    let before = format!("{topology:?}");
    let frames = [frame(0.)];
    let unchanged = [PlanarBRepRegion {
        outer: outer.clone(),
        inner: vec![],
    }];
    let reused =
        plan_planar_brep_regions_with_frames(&topology, &[old], &unchanged, &frames, 4096, 1.0e-5)
            .unwrap();
    assert_eq!(reused.faces, vec![old]);
    assert!(reused.created_faces.is_empty() && reused.created_loops.is_empty());
    assert_eq!(format!("{topology:?}"), before);
    let regions = [PlanarBRepRegion {
        outer,
        inner: vec![reversed(&hole)],
    }];
    let planned =
        plan_planar_brep_regions_with_frames(&topology, &[old], &regions, &frames, 4096, 1.0e-5)
            .unwrap();
    assert_eq!(format!("{topology:?}"), before);
    assert_eq!(planned.created_faces, vec![FaceId(topology.faces.len())]);
    let old_vertices = format!("{:?}", topology.vertices);
    let old_edges = format!("{:?}", topology.edges);
    let actual = assemble_planar_brep_regions_with_frames_in_place(
        &mut topology,
        &[old],
        &regions,
        &frames,
        4096,
        1.0e-5,
    )
    .unwrap();
    assert_eq!(actual, planned);
    assert_eq!(format!("{:?}", topology.vertices), old_vertices);
    assert_eq!(format!("{:?}", topology.edges), old_edges);
}

#[test]
fn read_only_plan_preserves_typed_errors_and_does_not_author_hypothetical_ids() {
    let mut topology = BRepTopology::new();
    let outer = square(&mut topology, [0., 0.], 1., 0.);
    let old = add_face(&mut topology, &outer, 0.);
    let regions = [PlanarBRepRegion {
        outer,
        inner: vec![],
    }];
    let before = format!("{topology:?}");
    for (frames, limit, tolerance) in [
        (vec![frame(0.)], 4096, 0.),
        (vec![frame(0.)], 4096, f32::NAN),
        (vec![frame(0.)], 0, 1.0e-5),
        (vec![], 4096, 1.0e-5),
    ] {
        let read = plan_planar_brep_regions_with_frames(
            &topology,
            &[old],
            &regions,
            &frames,
            limit,
            tolerance,
        );
        let mut destination = topology.clone();
        let write = assemble_planar_brep_regions_with_frames_in_place(
            &mut destination,
            &[old],
            &regions,
            &frames,
            limit,
            tolerance,
        );
        assert!(read.is_err());
        assert_eq!(read, write);
        assert_eq!(format!("{topology:?}"), before);
        assert_eq!(format!("{destination:?}"), before);
    }
}
