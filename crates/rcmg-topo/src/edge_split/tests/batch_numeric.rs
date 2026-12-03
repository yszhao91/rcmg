// 独立审查待运行回归片段：放在原edge_split::tests子模块中注册。
// 未编译/运行；不把源码断言算实际Rust失败。只用原/新公开入口。
use super::batch_fixture::{budget, witness};
use crate::*;
use rcmg_core::XYZ;

fn native_line(range: (f32, f32)) -> (BRepTopology, EdgeId) {
    let mut topology = BRepTopology::new();
    let a = topology.add_vertex(XYZ::new(range.0, 0., 0.));
    let b = topology.add_vertex(XYZ::new(range.1, 0., 0.));
    let edge = topology.add_edge(
        a,
        b,
        CurveGeometry::Line {
            start: XYZ::ZERO,
            end: XYZ::new(1., 0., 0.),
        },
        range,
    );
    topology.validate().unwrap();
    (topology, edge)
}

#[test]
fn tiny_off_curve_new_vertex_must_be_rejected_without_original_writes() {
    let (mut topology, edge) = native_line((0., 1.));
    let before = witness(&topology);
    let cuts = [EdgeSplitVertexPoint {
        parameter: 0.5,
        vertex: EdgeSplitVertex::New(0),
    }];
    let result = split_brep_edges(
        &mut topology,
        &[EdgeSplitRequest {
            edge,
            points: &cuts,
        }],
        &[XYZ::new(0.5, 1e-25, 0.)],
        1e-30,
        budget(),
    );
    assert_eq!(
        result,
        Err(EdgeSplitBatchError::Input(
            EdgeSplitError::InvalidSplitPoint
        ))
    );
    assert_eq!(witness(&topology), before);
}

#[test]
fn tiny_off_curve_existing_vertex_must_not_be_welded_as_exact_shared_id() {
    let (mut topology, edge) = native_line((0., 1.));
    let wrong = topology.add_vertex(XYZ::new(0.5, 1e-25, 0.));
    let before = witness(&topology);
    let cuts = [EdgeSplitVertexPoint {
        parameter: 0.5,
        vertex: EdgeSplitVertex::Existing(wrong),
    }];
    let result = split_brep_edges(
        &mut topology,
        &[EdgeSplitRequest {
            edge,
            points: &cuts,
        }],
        &[],
        1e-30,
        budget(),
    );
    assert_eq!(
        result,
        Err(EdgeSplitBatchError::Input(
            EdgeSplitError::InvalidSplitPoint
        ))
    );
    assert_eq!(witness(&topology), before);
}

#[test]
fn legacy_safe_entry_must_not_publish_the_same_underflowed_off_curve_cut() {
    let (mut topology, edge) = native_line((0., 1.));
    let before = witness(&topology);
    let points = [EdgeSplitPoint {
        parameter: 0.5,
        point: XYZ::new(0.5, 1e-25, 0.),
    }];
    assert_eq!(
        split_brep_edge(&mut topology, edge, &points, 1e-30),
        Err(EdgeSplitError::InvalidSplitPoint)
    );
    assert_eq!(witness(&topology), before);
}

#[test]
fn unsorted_native_parameters_with_equal_rounded_fraction_keep_source_direction() {
    for descending in [false, true] {
        let range = if descending {
            (1e10, -1e10)
        } else {
            (-1e10, 1e10)
        };
        let (mut topology, edge) = native_line(range);
        let parameters = if descending { [0., 1.] } else { [1., 0.] };
        let cuts = [
            EdgeSplitVertexPoint {
                parameter: parameters[0],
                vertex: EdgeSplitVertex::New(0),
            },
            EdgeSplitVertexPoint {
                parameter: parameters[1],
                vertex: EdgeSplitVertex::New(1),
            },
        ];
        let points = parameters.map(|t| XYZ::new(t, 0., 0.));
        let result = split_brep_edges(
            &mut topology,
            &[EdgeSplitRequest {
                edge,
                points: &cuts,
            }],
            &points,
            1e-5,
            budget(),
        )
        .unwrap();
        let ranges: alloc::vec::Vec<_> = result.mappings[0]
            .split
            .edges
            .iter()
            .map(|edge| topology.edges[edge.0].parameter_range)
            .collect();
        let expected = if descending {
            alloc::vec![(1e10, 1.), (1., 0.), (0., -1e10)]
        } else {
            alloc::vec![(-1e10, 0.), (0., 1.), (1., 1e10)]
        };
        assert_eq!(ranges, expected);
        // legacy适配器已按native参数方向排序；与新批入口必须同几何顺序。
        let (mut legacy, edge) = native_line(range);
        let legacy_points = parameters.map(|parameter| EdgeSplitPoint {
            parameter,
            point: XYZ::new(parameter, 0., 0.),
        });
        let old = split_brep_edge(&mut legacy, edge, &legacy_points, 1e-5).unwrap();
        let old_ranges: alloc::vec::Vec<_> = old
            .edges
            .iter()
            .map(|edge| legacy.edges[edge.0].parameter_range)
            .collect();
        assert_eq!(old_ranges, expected);
    }
}
