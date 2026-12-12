//! 真实g2/g8控点与独立dyadic自交oracle；不改原closest、采样/精化/残差阈值。
use super::*;
use alloc::vec;
use rcmg_core::XYZ;
fn p(x: f32, y: f32) -> XYZ<f32> {
    XYZ::new(x, y, 0.)
}
#[test]
fn actual_gear_zero_tangent_flanks_have_no_self_hit_in_either_parameter_direction() {
    // 原public headless输出geometry_2的完整f32系数；g8是反向镜像，同一数学证据。
    let controls = [
        p(f32::from_bits(0x41608ad5), f32::from_bits(0xbfa85903)),
        p(f32::from_bits(0x41608ad5), f32::from_bits(0xbfa85903)),
        p(f32::from_bits(0x41621914), f32::from_bits(0xbfa98011)),
        p(f32::from_bits(0x41652c28), f32::from_bits(0xbfa6cc7d)),
    ];
    for mirror in [false, true] {
        let mut points = controls
            .iter()
            .map(|v| p(v.x, if mirror { -v.y } else { v.y }))
            .collect::<Vec<_>>();
        if mirror {
            points.reverse();
        }
        let curve = ParametricCurve::Bezier {
            control_points: points.clone(),
        };
        assert!(!requires_search(&curve));
        assert!(
            curve
                .self_intersections(1.0e-4)
                .unwrap()
                .intersections
                .is_empty()
        );
        points.reverse();
        assert!(
            ParametricCurve::Bezier {
                control_points: points
            }
            .self_intersections(1.0e-4)
            .unwrap()
            .intersections
            .is_empty()
        );
    }
}
#[test]
fn backtracking_bezier_keeps_real_self_intersection_and_closed_unknown_keeps_search() {
    // Bx=39t-78t²+48t³，By=9t(1-t)：t=1/4、3/4同点(45/8,27/16)。
    let curve = ParametricCurve::Bezier {
        control_points: vec![p(0., 0.), p(13., 3.), p(0., 3.), p(9., 0.)],
    };
    assert!(requires_search(&curve));
    let a = curve.point_at(0.25);
    let b = curve.point_at(0.75);
    assert_eq!(a, p(45. / 8., 27. / 16.));
    assert_eq!(b, a);
    let hits = curve.self_intersections(1.0e-5).unwrap().intersections;
    assert!(
        hits.iter().any(|h| (h.t1 - 0.25).abs() < 1.0e-4
            && (h.t2.unwrap() - 0.75).abs() < 1.0e-4
            && (h.point - a).length() < 1.0e-4),
        "{hits:?}"
    );
    let closed = ParametricCurve::Bezier {
        control_points: vec![p(0., 0.), p(1., 1.), p(-1., 1.), p(0., 0.)],
    };
    assert!(requires_search(&closed));
    let constant = ParametricCurve::Bezier {
        control_points: vec![p(1., 2.); 4],
    };
    assert!(requires_search(&constant));
}
