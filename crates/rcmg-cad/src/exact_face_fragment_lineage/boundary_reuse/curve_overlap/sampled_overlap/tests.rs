use rcmg_topo::ParametricCurve2D;

use crate::exact_face_fragment_lineage::BoundaryIntersectionCurveSide;

use super::super::certify_parameter_curve_overlap;
use super::{certify_sampled_overlap, nearest_parameter};

#[test]
fn nearest_search_preserves_an_exact_endpoint_sample() {
    let curve = polyline(
        vec![20.0, 60.0, 100.0],
        vec![[0.0, 0.0], [0.5, 1.0], [1.0, 0.0]],
    );

    assert_eq!(
        nearest_parameter(
            &curve,
            (20.0, 100.0),
            [0.0, 0.0],
            0.0,
            BoundaryIntersectionCurveSide::Source,
        )
        .expect("端点搜索不应求值失败"),
        Some(20.0)
    );
}

#[test]
fn rejected_affine_fast_path_falls_back_to_strict_short_interval_certificate() {
    let first = ParametricCurve2D::Line {
        origin: [0.0, 0.0],
        direction: [0.001, 5.0e-6],
    };
    let second = ParametricCurve2D::Line {
        origin: [0.0, 0.0],
        direction: [0.001, 0.0],
    };

    let overlap =
        certify_parameter_curve_overlap(&first, (0.0, 0.1), &second, (0.0, 0.1), 0.0, 1.0e-6)
            .expect("短区间后备认证不应求值失败")
            .expect("整段位于原容差带内时应认证为同一边界区间");

    assert_eq!(overlap.first, (0.0, 0.1));
    assert_eq!(overlap.second, (0.0, 0.1));
}

#[test]
fn nonlinear_polylines_with_affine_parameter_relation_share_full_interval() {
    let first = polyline(
        vec![0.0, 0.5, 1.0],
        vec![[0.0, 0.0], [0.5, 1.0], [1.0, 0.0]],
    );
    let second = polyline(
        vec![2.0, 3.0, 4.0],
        vec![[0.0, 0.0], [0.5, 1.0], [1.0, 0.0]],
    );

    let overlap = certify_sampled_overlap(&first, (0.0, 1.0), &second, (2.0, 4.0), 0.0, 1.0e-5)
        .expect("通用重合认证不应求值失败")
        .expect("同一非线性参数折线应被认证");

    assert!((overlap.first.0 - 0.0).abs() <= 1.0e-5);
    assert!((overlap.first.1 - 1.0).abs() <= 1.0e-5);
    assert!((overlap.second.0 - 2.0).abs() <= 1.0e-5);
    assert!((overlap.second.1 - 4.0).abs() <= 1.0e-5);
    assert!(!overlap.reversed);
}

#[test]
fn short_polyline_inside_long_line_uses_exact_piecewise_nearest_parameters() {
    let start = 6.190_843_f32;
    let end = f32::from_bits(start.to_bits() + 4);
    let first = polyline(vec![start, end], vec![[2.0e-7, 0.0], [6.0e-7, 0.0]]);
    let second = ParametricCurve2D::Line {
        origin: [0.0, 0.0],
        direction: [1.0, 0.0],
    };

    let overlap = certify_sampled_overlap(&first, (start, end), &second, (0.0, 1.0), 0.0, 1.0e-7)
        .expect("分段精确最近点不应求值失败")
        .expect("长边内部的短重合段应获得完整参数映射");

    assert_eq!(overlap.first, (start, end));
    assert!((overlap.second.0 - 2.0e-7).abs() <= 1.0e-7);
    assert!((overlap.second.1 - 6.0e-7).abs() <= 1.0e-7);
}

#[test]
fn endpoint_matches_without_interior_overlap_are_rejected() {
    let first = polyline(
        vec![0.0, 0.5, 1.0],
        vec![[0.0, 0.0], [0.5, 1.0], [1.0, 0.0]],
    );
    let second = polyline(
        vec![0.0, 0.5, 1.0],
        vec![[0.0, 0.0], [0.5, -1.0], [1.0, 0.0]],
    );

    assert_eq!(
        certify_sampled_overlap(&first, (0.0, 1.0), &second, (0.0, 1.0), 0.0, 1.0e-5)
            .expect("通用重合认证不应求值失败"),
        None
    );
}

fn polyline(parameters: Vec<f32>, points: Vec<[f32; 2]>) -> ParametricCurve2D {
    ParametricCurve2D::AdaptivePolyline {
        parameters,
        points,
        max_deviation: 1.0e-7,
    }
}
