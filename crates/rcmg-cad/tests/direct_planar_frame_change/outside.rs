//! 新void外接面不能受dense Face顺序/镜像native参数架影响；原作者身份逐项保真。
use super::*;
use rcmg_topo::{ExactParameterFaceDomain, FaceOrientation, PCurveDomainOptions, SurfaceGeometry};
#[test]
fn outside_adjacent_region_has_same_effective_direction_after_reflected_face_order_is_swapped() {
    for case in cases()
        .into_iter()
        .filter(|case| case.name.ends_with("mirrored"))
    {
        for mirror_first in [false, true] {
            let f = fixture_with_order(&case, mirror_first);
            let original = f.source.clone();
            let mut source = f.source;
            let mut allocate = allocate("outside-frames");
            for (start, end) in [
                ([2., 0.], [3., 0.]),
                ([3., 0.], [3., 1.]),
                ([3., 1.], [2., 1.]),
            ] {
                let DirectBodyLineEditResult::Changed(change) = insert_planar_root_line(
                    &source,
                    DirectBodyRootLineRequest {
                        plane: case.base,
                        start,
                        end,
                        endpoint_vertices: [None, None],
                    },
                    Default::default(),
                    &mut allocate,
                )
                .unwrap_or_else(|e| {
                    panic!(
                        "{} mirror_first={mirror_first} {start:?}->{end:?}: {e:?}",
                        case.name
                    )
                }) else {
                    panic!()
                };
                source = reopen(&change.source);
            }
            assert_eq!(
                (
                    source.vertices.len(),
                    source.edges.len(),
                    source.faces.len()
                ),
                (14, 15, 4)
            );
            for row in &original.vertices {
                assert_eq!(source.vertices.iter().find(|v| v.id == row.id), Some(row));
            }
            for row in &original.edges {
                assert!(source.edges.contains(row));
            }
            for row in &original.faces {
                assert!(source.faces.contains(row));
            }
            for row in &original.loops {
                assert!(source.loops.contains(row));
            }
            for row in &original.pcurves {
                assert!(source.pcurves.contains(row));
            }
            preserve_remote(&original, &source, &f.remote);
            area(&source, 4. * case.area_scale);
            let decoded = source.to_brep().unwrap();
            let new = source
                .faces
                .iter()
                .position(|face| original.faces.iter().all(|old| old.id != face.id))
                .unwrap();
            let face = &decoded.topology.faces[new];
            let SurfaceGeometry::Plane(plane) = face.surface else {
                panic!()
            };
            let direction = plane.u_axis.cross(plane.v_axis)
                * if face.orientation == FaceOrientation::Forward {
                    1.
                } else {
                    -1.
                };
            let expected = xyz(case.base.u_axis).cross(xyz(case.base.v_axis));
            assert!(direction.dot(expected) > 0.);
            let domain =
                ExactParameterFaceDomain::from_topology(&decoded.topology, face.id).unwrap();
            assert!(
                domain
                    .outer
                    .signed_area_expansion(PCurveDomainOptions::default())
                    .unwrap()
                    .sign()
                    > 0,
                "新面使用本笔working Frame，不能因旧mirror Face排在前面就翻raw环"
            );
        }
    }
}
