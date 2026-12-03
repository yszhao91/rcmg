use alloc::vec;
use rcmg_topo::ParametricCurve2D;

use super::{BoundedParameterOverlap, certify_nurbs_ellipse_overlap};

#[test]
fn full_nurbs_circle_maps_to_an_ellipse_boundary_fragment() {
    let source = cubic_circle();
    let boundary = ellipse();

    let result = certify_nurbs_ellipse_overlap(
        &source,
        (0.0, 16.0),
        &boundary,
        (0.2, 0.7),
        1.0e-5,
    );

    let BoundedParameterOverlap::Certified(overlap) = result else {
        panic!("完整圆与边界子弧应形成证书");
    };
    assert!((overlap.second.0 - 0.2).abs() <= 1.0e-6);
    assert!((overlap.second.1 - 0.7).abs() <= 1.0e-6);
    assert!(!overlap.reversed);
}

#[test]
fn hidden_off_ellipse_excursion_is_rejected() {
    let mut source = cubic_circle();
    let ParametricCurve2D::Nurbs { control_points, .. } = &mut source else {
        unreachable!();
    };
    control_points[1][0] += 0.25;
    control_points[2][0] -= 0.25;

    let result = certify_nurbs_ellipse_overlap(
        &source,
        (0.0, 16.0),
        &ellipse(),
        (0.0, 1.0),
        1.0e-5,
    );

    assert!(matches!(result, BoundedParameterOverlap::Rejected));
}

fn cubic_circle() -> ParametricCurve2D {
    let segment_count = 16_usize;
    let sweep = core::f32::consts::TAU / segment_count as f32;
    let factor = 4.0 / 3.0 * (sweep * 0.25).tan();
    let mut control_points = Vec::with_capacity(segment_count * 3 + 1);
    let mut knots = vec![0.0; 4];
    for index in 0..segment_count {
        let start_angle = index as f32 * sweep;
        let end_angle = (index + 1) as f32 * sweep;
        let start = [start_angle.cos(), start_angle.sin()];
        let end = [end_angle.cos(), end_angle.sin()];
        if index == 0 {
            control_points.push(start);
        }
        control_points.extend([
            [start[0] - start[1] * factor, start[1] + start[0] * factor],
            [end[0] + end[1] * factor, end[1] - end[0] * factor],
            end,
        ]);
        if index + 1 < segment_count {
            knots.extend([index as f32 + 1.0; 3]);
        }
    }
    knots.extend([segment_count as f32; 4]);
    ParametricCurve2D::Nurbs {
        degree: 3,
        weights: vec![1.0; control_points.len()],
        control_points,
        knots,
    }
}

fn ellipse() -> ParametricCurve2D {
    ParametricCurve2D::EllipseArc {
        center: [0.0, 0.0],
        axis_u: [1.0, 0.0],
        axis_v: [0.0, 1.0],
    }
}
