//! 复用原batch夹具：spacing非零不等于关闭residual；默认Tol合同不改。
use super::batch_fixture::{budget, line, point, witness};
use crate::*;
use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

fn single(reverse: bool) -> BRepTopology {
    let mut t = BRepTopology::new();
    line(&mut t, XYZ::new(-0., 0., 0.), XYZ::new(1., 0., 0.));
    if reverse {
        t.edges[0].parameter_range = (1., 0.);
        let edge = &mut t.edges[0];
        core::mem::swap(&mut edge.start_vertex, &mut edge.end_vertex);
    }
    t
}
fn strict(
    t: &mut BRepTopology,
    id: EdgeId,
    cuts: &[EdgeSplitVertexPoint],
    points: &[XYZ<f32>],
    tol: f32,
) -> Result<EdgeSplitBatchResult, EdgeSplitBatchError> {
    split_brep_edges_with_spacing::<CertifiedLineSpacing>(
        t,
        &[EdgeSplitRequest {
            edge: id,
            points: cuts,
        }],
        points,
        tol,
        budget(),
    )
}
fn reject(
    t: &mut BRepTopology,
    cuts: &[EdgeSplitVertexPoint],
    points: &[XYZ<f32>],
    tol: f32,
    error: EdgeSplitBatchError,
) {
    let before = witness(t);
    assert_eq!(strict(t, EdgeId(0), cuts, points, tol), Err(error));
    assert_eq!(witness(t), before, "任意拒绝不得动原表、位型或容器身份");
}

#[test]
fn certified_micro_spacing_preserves_native_order_ids_and_a_second_split() {
    let a = 0.25;
    let b = a + 2_f32.powi(-20);
    let middle = (a + b) * 0.5;
    let cuts = [point(b, 0), point(a, 1)];
    let points = [XYZ::new(b, 0., 0.), XYZ::new(a, 0., 0.)];
    for reverse in [false, true] {
        let mut t = single(reverse);
        let original: Vec<_> = t
            .vertices
            .iter()
            .map(|v| {
                (
                    [
                        v.point.x.to_bits(),
                        v.point.y.to_bits(),
                        v.point.z.to_bits(),
                    ],
                    v.tolerance.to_bits(),
                )
            })
            .collect();
        let mut default = t.clone();
        let before = witness(&default);
        assert_eq!(
            split_brep_edges(
                &mut default,
                &[EdgeSplitRequest {
                    edge: EdgeId(0),
                    points: &cuts
                }],
                &points,
                1e-5,
                budget()
            ),
            Err(EdgeSplitBatchError::Input(
                EdgeSplitError::DuplicateParameter
            ))
        );
        assert_eq!(witness(&default), before);
        let r = strict(&mut t, EdgeId(0), &cuts, &points, 1e-5).unwrap();
        assert_eq!(r.mappings[0].source, EdgeId(0));
        assert_eq!(r.mappings[0].split.edges[0], EdgeId(0));
        assert_eq!(r.mappings[0].split.edges.len(), 3);
        let v = &r.new_vertices;
        assert_eq!(
            r.mappings[0].split.vertices,
            if reverse {
                vec![v[0], v[1]]
            } else {
                vec![v[1], v[0]]
            }
        );
        let middle_edge = r.mappings[0].split.edges[1];
        assert_eq!(
            t.edges[middle_edge.0].parameter_range,
            if reverse { (b, a) } else { (a, b) }
        );
        let second = strict(
            &mut t,
            middle_edge,
            &[point(middle, 0)],
            &[XYZ::new(middle, 0., 0.)],
            1e-5,
        )
        .unwrap();
        assert_eq!(second.mappings[0].split.edges[0], middle_edge);
        assert_eq!(
            t.edges[middle_edge.0].parameter_range,
            if reverse { (b, middle) } else { (a, middle) }
        );
        for (v, expected) in t.vertices.iter().zip(&original) {
            assert_eq!(
                (
                    [
                        v.point.x.to_bits(),
                        v.point.y.to_bits(),
                        v.point.z.to_bits()
                    ],
                    v.tolerance.to_bits()
                ),
                *expected
            );
        }
        t.validate().unwrap();
    }
}

#[test]
fn zero_global_tolerance_and_off_curve_residual_remain_atomic_rejections() {
    let mut t = single(false);
    let cuts = [point(0.5, 0)];
    reject(
        &mut t,
        &cuts,
        &[XYZ::new(0.5, 0., 0.)],
        0.,
        EdgeSplitBatchError::Input(EdgeSplitError::InvalidTolerance),
    );
    reject(
        &mut t,
        &cuts,
        &[XYZ::new(0.5, 2e-5, 0.)],
        1e-5,
        EdgeSplitBatchError::Input(EdgeSplitError::InvalidSplitPoint),
    );
    let id = t.add_vertex(XYZ::new(0.5, 2e-7, 0.));
    t.vertices[id.0].tolerance = 1e-7;
    let existing = [EdgeSplitVertexPoint {
        parameter: 0.5,
        vertex: EdgeSplitVertex::Existing(id),
    }];
    reject(
        &mut t,
        &existing,
        &[],
        1e-5,
        EdgeSplitBatchError::Input(EdgeSplitError::InvalidSplitPoint),
    );
}

#[test]
fn duplicate_native_identity_and_actual_zero_spacing_are_not_welded() {
    let mut t = single(false);
    let a = 0.25;
    let b = a + 2_f32.powi(-20);
    let duplicate = EdgeSplitBatchError::Input(EdgeSplitError::DuplicateParameter);
    reject(
        &mut t,
        &[point(a, 0), point(a, 1)],
        &[XYZ::new(a, 0., 0.), XYZ::new(a, 0., 0.)],
        1e-5,
        duplicate,
    );
    // 同新slot不能被两个不同真参数冒领，即使残差预算覆盖该微小差。
    reject(
        &mut t,
        &[point(a, 0), point(b, 0)],
        &[XYZ::new(a, 0., 0.)],
        1e-5,
        duplicate,
    );
    reject(
        &mut t,
        &[point(a, 0), point(b, 1)],
        &[XYZ::new(a, 0., 0.), XYZ::new(a, 0., 0.)],
        1e-5,
        duplicate,
    );
    // evaluated切点虽非零，实际stored点却坍在端点；residual Within不授予间距资格。
    reject(
        &mut t,
        &[point(2_f32.powi(-20), 0)],
        &[XYZ::ZERO],
        1e-5,
        EdgeSplitBatchError::Input(EdgeSplitError::InvalidSplitPoint),
    );
}

#[test]
fn certified_line_policy_does_not_claim_curved_geometry() {
    let (mut t, id) = super::circular_edge(1.);
    let cuts = [point(0.5, 0)];
    let p = [super::circle_point(1., 0.5)];
    let before = witness(&t);
    assert_eq!(
        strict(&mut t, id, &cuts, &p, 1e-5),
        Err(EdgeSplitBatchError::Input(
            EdgeSplitError::InvalidSplitPoint
        ))
    );
    assert_eq!(witness(&t), before);
    split_brep_edges(
        &mut t,
        &[EdgeSplitRequest {
            edge: id,
            points: &cuts,
        }],
        &p,
        1e-5,
        budget(),
    )
    .unwrap();
}

#[test]
fn stored_zero_or_invalid_whole_line_is_not_authorized_by_large_residual() {
    for mode in 0..4 {
        let mut t = single(false);
        let length = 2e-6;
        t.edges[0].curve = CurveGeometry::Line {
            start: XYZ::ZERO,
            end: XYZ::new(length, 0., 0.),
        };
        // 原curve的eval两端正非零、cut在内部；大残差预算不能把实际零wholeLine伪装为真边。
        for v in &mut t.vertices {
            v.point = XYZ::new(length * 0.5, 0., 0.);
            v.tolerance = 1e-4;
        }
        match mode {
            0 => {} // 不同VertexId，实际两个point恰同一点。
            1 => {
                t.edges[0].end_vertex = t.edges[0].start_vertex;
            }
            2 => {
                t.vertices[0].point.x = f32::NAN;
            }
            _ => {
                t.vertices[1].point.x = f32::INFINITY;
            }
        }
        reject(
            &mut t,
            &[point(0.25, 0)],
            &[XYZ::new(length * 0.25, 0., 0.)],
            1e-4,
            EdgeSplitBatchError::Input(EdgeSplitError::DegenerateRange),
        );
    }
}
