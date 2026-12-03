//! 公共填充使用同一原生trim/Curve支撑，轮廓逆行只落在LoopUse上。
use super::*;
use crate::{ExactProfileEdge, direct_body_source::DirectBodySource};
use alloc::{format, vec};
use rcmg_topo::{EdgeOrientation, evaluate_curve};

#[test]
fn fill_native_ascending_and_descending_ranges_keep_curve_support_and_pcurve_endpoints() {
    let points = [
        XYZ::new(0., 0., 0.),
        XYZ::new(1., 0., 0.),
        XYZ::new(1., 1., 0.),
        XYZ::new(0., 1., 0.),
    ];
    for reversed in [false, true] {
        let range = if reversed { (4., 2.) } else { (2., 4.) };
        let edges = (0..4)
            .map(|at| {
                let start = points[at];
                let end = points[(at + 1) % 4];
                let direction = (end - start) / (range.1 - range.0);
                let origin = start - direction * range.0;
                ExactProfileEdge {
                    source_name: format!("native-{at}"),
                    start,
                    end,
                    curve: rcmg_topo::CurveGeometry::Line {
                        start: origin,
                        end: origin + direction,
                    },
                    parameter_range: range,
                }
            })
            .collect::<Vec<_>>();
        let profile = ExactProfileLoop {
            source_name: "outer".into(),
            edges,
        };
        let result = fill_exact_planar_regions(
            &[ExactProfileRegion {
                source_name: "native-face".into(),
                outer: profile.clone(),
                holes: vec![],
            }],
            XYZ::new(0., 0., 0.),
            XYZ::new(1., 0., 0.),
            XYZ::new(0., 1., 0.),
            1e-5,
        )
        .unwrap();
        let topology = &result.topology;
        for (at, edge) in topology.edges.iter().enumerate() {
            assert_eq!(edge.parameter_range, (2., 4.));
            let (
                rcmg_topo::CurveGeometry::Line { start, end },
                rcmg_topo::CurveGeometry::Line {
                    start: old_start,
                    end: old_end,
                },
            ) = (&edge.curve, &profile.edges[at].curve)
            else {
                panic!("本例须保留原Line支撑");
            };
            assert_eq!(
                (start, end),
                (old_start, old_end),
                "不能反造另一份Curve支撑"
            );
            let occurrence = &topology.loops[0].edges[at];
            assert_eq!(
                occurrence.orientation,
                if reversed {
                    EdgeOrientation::Reversed
                } else {
                    EdgeOrientation::Forward
                }
            );
            let vertices = if reversed {
                [edge.end_vertex, edge.start_vertex]
            } else {
                [edge.start_vertex, edge.end_vertex]
            };
            assert_eq!(
                topology.vertices[vertices[0].0].point,
                profile.edges[at].start
            );
            assert_eq!(
                topology.vertices[vertices[1].0].point,
                profile.edges[at].end
            );
            let pcurve = topology
                .pcurve(FaceId(0), topology.faces[0].outer_loop, at)
                .unwrap();
            assert_eq!(pcurve.parameter_range, edge.parameter_range);
            for (parameter, vertex) in [(2., edge.start_vertex), (4., edge.end_vertex)] {
                let uv = pcurve.curve.evaluate(parameter).unwrap();
                let actual = XYZ::new(uv[0], uv[1], 0.);
                assert_eq!(actual, topology.vertices[vertex.0].point);
                assert_eq!(evaluate_curve(&edge.curve, parameter), actual);
            }
        }
        let mut serial = 0;
        let source = DirectBodySource::from_brep(topology, 1e-5, &mut || {
            serial += 1;
            format!("filled-{serial}")
        })
        .unwrap();
        source.to_brep().unwrap();
        let area =
            crate::exact_face_area::measure_face_area(topology, FaceId(0), Default::default())
                .unwrap();
        assert_eq!(area, 1.);
    }
}
