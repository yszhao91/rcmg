//! 产品create接收任意外/内输入绕向，规范方向仍由唯一公共Adapter表达。
use super::*;
use rcmg_topo::{BRepTopology, FaceId};

fn pcurve_endpoints(topology: &BRepTopology) {
    for pcurve in &topology.pcurves {
        let edge = &topology.edges[pcurve.edge_id.0];
        assert!(edge.parameter_range.0 < edge.parameter_range.1);
        assert_eq!(pcurve.parameter_range, edge.parameter_range);
        for (parameter, vertex) in [
            (edge.parameter_range.0, edge.start_vertex),
            (edge.parameter_range.1, edge.end_vertex),
        ] {
            let uv = pcurve.curve.evaluate(parameter).unwrap();
            let actual = crate::exact_surface_differential::evaluate_surface_point(
                &topology.faces[pcurve.face_id.0].surface,
                uv,
            )
            .unwrap();
            assert_eq!(
                actual, topology.vertices[vertex.0].point,
                "pcurve的native正向端点必须与原Edge一致"
            );
        }
    }
}

#[test]
fn create_outer_and_hole_all_input_windings_share_area_native_pcurves_and_signed_extrusion_volume()
{
    for outer_reverse in [false, true] {
        for hole_reverse in [false, true] {
            let mut outer = square();
            let mut inner = hole();
            if outer_reverse {
                outer.reverse();
            }
            if hole_reverse {
                inner.reverse();
            }
            let mut allocate = allocator();
            let source = create_planar_face(
                PlanarFaceRequest {
                    plane: plane(),
                    outer: &outer,
                    holes: &[inner],
                    tolerance: 1e-5,
                },
                &mut allocate,
            )
            .unwrap();
            let frozen = source.clone();
            let decoded = source.to_brep().unwrap();
            pcurve_endpoints(&decoded.topology);
            assert_eq!(decoded.topology.faces[0].inner_loops.len(), 1);
            let area = crate::exact_face_area::measure_face_area(
                &decoded.topology,
                FaceId(0),
                Default::default(),
            )
            .unwrap();
            near(area, 12.);
            for distance in [2., -2.] {
                let result =
                    extrude_open_face(&source, &source.faces[0].id, distance, &mut allocate)
                        .unwrap();
                let topology = result.source.to_brep().unwrap().topology;
                pcurve_endpoints(&topology);
                let audit = crate::audit_exact_solid(
                    &topology,
                    crate::ExactSolidAuditOptions::for_feature_result(&topology),
                );
                assert!(
                    audit.is_valid(),
                    "outer_reverse={outer_reverse} hole_reverse={hole_reverse} distance={distance}: {:?}",
                    audit.issues
                );
                let mass = audit.mass_properties.unwrap();
                near(mass.volume, 24.);
                near(mass.centroid[0], 10. + distance * 0.5);
                assert_eq!(source, frozen);
            }
        }
    }
}
