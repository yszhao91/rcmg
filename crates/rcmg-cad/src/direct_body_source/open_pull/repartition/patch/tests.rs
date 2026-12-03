//! typed seam控制整个开放patch；覆盖Frame镜像/非单位skew/原环及Face sense，不改闭体工具。
use super::*;
use crate::direct_body_source::{DirectBodyPlane, PlanarFaceRequest, create_planar_face};
fn source(mirror: bool, reverse_loop: bool, reverse_face: bool) -> DirectBodySource {
    let mut n = 0;
    let mut source = create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [10., 20., 30.],
                u_axis: [2., 0., 0.],
                v_axis: if mirror { [-1., -3., 0.] } else { [1., 3., 0.] },
            },
            outer: &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
            holes: &[],
            tolerance: 1e-5,
        },
        &mut || {
            n += 1;
            alloc::format!("patch-{n}")
        },
    )
    .unwrap();
    source.faces[0].reversed = reverse_face;
    if reverse_loop {
        let id = source.faces[0].outer_loop.clone();
        let ring = source.loops.iter_mut().find(|l| l.id == id).unwrap();
        ring.edges.reverse();
        for e in &mut ring.edges {
            e.reversed = !e.reversed;
        }
        for p in source.pcurves.iter_mut().filter(|p| p.loop_id == id) {
            p.edge_index = ring.edges.len() - 1 - p.edge_index;
        }
    }
    source.to_brep().unwrap();
    source
}
#[test]
fn all_base_seams_certify_one_patch_parity_under_frame_loop_and_face_changes() {
    for mirror in [false, true] {
        for reverse_loop in [false, true] {
            for reverse_face in [false, true] {
                let source = source(mirror, reverse_loop, reverse_face);
                let before = source.clone();
                let decoded = source.to_brep().unwrap();
                let prepared = profile::from_face::<rcmg_mesh::CertifiedF32Boundary>(
                    &source,
                    &decoded.topology,
                    FaceId(0),
                )
                .unwrap();
                for distance in [0.5, -0.5] {
                    let tool = extrude::build::<rcmg_mesh::CertifiedF32Boundary>(
                        &prepared,
                        decoded.topology.faces[0].orientation,
                        distance,
                        source.tolerance,
                    )
                    .unwrap();
                    let data = project::Inputs::new(&decoded, &prepared, &tool).unwrap();
                    let orientation = derive(&data, FaceId(0), &tool).unwrap();
                    // 独立二值真值：反原环改变有向边界；Face翻转同时进入真实闭工具构造。
                    assert_eq!(orientation.reverse, reverse_loop ^ (distance < 0.));
                    for row in &tool.edges {
                        let old = decoded.index[&row.source_name].index;
                        let expected =
                            effective_pair(&decoded.topology, FaceId(0), EdgeId(old)).unwrap();
                        let mut actual =
                            effective_pair(&tool.topology, row.side_face, row.base_edge).unwrap();
                        if orientation.reverse {
                            actual.reverse();
                        }
                        assert_eq!(
                            actual.map(|v| data.key(1, v)),
                            expected.map(project::Key::Original)
                        );
                    }
                    let top = tool.regions[0].top_face;
                    let top_to_base = tool
                        .edges
                        .iter()
                        .map(|e| (e.top_start_vertex, e.base_start_vertex))
                        .collect::<BTreeMap<_, _>>();
                    for row in &tool.edges {
                        let old = decoded.index[&row.source_name].index;
                        let expected =
                            effective_pair(&decoded.topology, FaceId(0), EdgeId(old)).unwrap();
                        let mut actual = effective_pair(&tool.topology, top, row.top_edge).unwrap();
                        if orientation.reverse {
                            actual.reverse();
                        }
                        assert_eq!(
                            actual.map(|v| data.key(1, top_to_base[&v])),
                            expected.map(project::Key::Original)
                        );
                    }
                }
                assert_eq!(source, before);
            }
        }
    }
}
#[test]
fn inconsistent_base_seam_directions_cannot_be_repaired_by_per_face_guesses() {
    let source = source(false, false, false);
    let decoded = source.to_brep().unwrap();
    let prepared = profile::from_face::<rcmg_mesh::CertifiedF32Boundary>(
        &source,
        &decoded.topology,
        FaceId(0),
    )
    .unwrap();
    let mut tool = extrude::build::<rcmg_mesh::CertifiedF32Boundary>(
        &prepared,
        FaceOrientation::Forward,
        -0.5,
        source.tolerance,
    )
    .unwrap();
    let first = tool.edges[0].side_face;
    tool.topology.faces[first.0].orientation = FaceOrientation::Forward;
    let data = project::Inputs::new(&decoded, &prepared, &tool).unwrap();
    assert!(matches!(
        derive(&data, FaceId(0), &tool),
        Err(Error::InvalidTopology(_))
    ));
}
