//! 极小尺度及数值资格的公开入口正负控，不认证真实曲线求值误差。
use super::batch_fixture::{budget, line, witness};
use crate::*;
use rcmg_core::XYZ;

fn power(exponent: i32) -> f32 {
    f32::from_bits(((exponent + 127) as u32) << 23)
}

fn one_line(length: f32) -> BRepTopology {
    let mut t = BRepTopology::new();
    line(&mut t, XYZ::ZERO, XYZ::new(length, 0.0, 0.0));
    t
}

#[test]
fn tiny_real_extent_and_distinct_cuts_are_preserved() {
    let length = power(-80);
    let mut t = one_line(length);
    let cuts = [
        EdgeSplitVertexPoint {
            parameter: 0.75,
            vertex: EdgeSplitVertex::New(0),
        },
        EdgeSplitVertexPoint {
            parameter: 0.25,
            vertex: EdgeSplitVertex::New(1),
        },
    ];
    let r = split_brep_edges(
        &mut t,
        &[EdgeSplitRequest {
            edge: EdgeId(0),
            points: &cuts,
        }],
        &[
            XYZ::new(length * 0.75, 0.0, 0.0),
            XYZ::new(length * 0.25, 0.0, 0.0),
        ],
        power(-100),
        budget(),
    )
    .unwrap();
    assert_eq!(r.mappings[0].split.edges.len(), 3);
    assert_eq!(t.edges[0].parameter_range, (0.0, 0.25));
    t.validate().unwrap();
}

#[test]
fn small_within_residual_is_accepted_for_new_and_existing_vertices() {
    for existing in [false, true] {
        let mut t = one_line(1.0);
        let position = XYZ::new(0.5, power(-110), 0.0);
        let mut new_points = alloc::vec::Vec::new();
        let vertex = if existing {
            let id = t.add_vertex(position);
            t.vertices[id.0].tolerance = power(-100);
            EdgeSplitVertex::Existing(id)
        } else {
            new_points.push(position);
            EdgeSplitVertex::New(0)
        };
        let cut = [EdgeSplitVertexPoint {
            parameter: 0.5,
            vertex,
        }];
        let r = split_brep_edges(
            &mut t,
            &[EdgeSplitRequest {
                edge: EdgeId(0),
                points: &cut,
            }],
            &new_points,
            power(-100),
            budget(),
        )
        .unwrap();
        assert_eq!(r.mappings[0].split.edges.len(), 2);
        assert_eq!(r.new_vertices.len(), usize::from(!existing));
    }
}

#[test]
fn uncertain_threshold_rejects_atomically_in_both_vertex_modes_and_legacy() {
    for existing in [false, true] {
        let mut t = one_line(1.0);
        let tolerance = power(-100);
        let position = XYZ::new(0.5, tolerance, 0.0);
        let mut new_points = alloc::vec::Vec::new();
        let vertex = if existing {
            let id = t.add_vertex(position);
            t.vertices[id.0].tolerance = tolerance;
            EdgeSplitVertex::Existing(id)
        } else {
            new_points.push(position);
            EdgeSplitVertex::New(0)
        };
        let before = witness(&t);
        let cut = [EdgeSplitVertexPoint {
            parameter: 0.5,
            vertex,
        }];
        assert_eq!(
            split_brep_edges(
                &mut t,
                &[EdgeSplitRequest {
                    edge: EdgeId(0),
                    points: &cut
                }],
                &new_points,
                tolerance,
                budget()
            ),
            Err(EdgeSplitBatchError::UncertainDistance)
        );
        assert_eq!(witness(&t), before);
    }
    let mut t = one_line(1.0);
    let before = witness(&t);
    assert_eq!(
        split_brep_edge(
            &mut t,
            EdgeId(0),
            &[EdgeSplitPoint {
                parameter: 0.5,
                point: XYZ::new(0.5, power(-100), 0.0)
            }],
            power(-100)
        ),
        Err(EdgeSplitError::InvalidSplitPoint)
    );
    assert_eq!(witness(&t), before);
}

#[test]
fn exact_existing_point_with_zero_vertex_tolerance_is_not_rejected() {
    let mut t = one_line(1.0);
    let mid = t.add_vertex(XYZ::new(0.5, 0.0, 0.0));
    t.vertices[mid.0].tolerance = 0.0;
    let cuts = [EdgeSplitVertexPoint {
        parameter: 0.5,
        vertex: EdgeSplitVertex::Existing(mid),
    }];
    let r = split_brep_edges(
        &mut t,
        &[EdgeSplitRequest {
            edge: EdgeId(0),
            points: &cuts,
        }],
        &[],
        1e-5,
        budget(),
    )
    .unwrap();
    assert_eq!(r.mappings[0].split.vertices, alloc::vec![mid]);
    assert!(r.new_vertices.is_empty());
    assert_eq!(t.vertices[mid.0].tolerance.to_bits(), 0.0_f32.to_bits());
}
