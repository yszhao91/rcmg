//! 规范曲线Owner的结构准入、原生参数及独立多项式oracle。
use rcmg_core::XYZ;
use rcmg_curve::{CurveControl, CurveEditError, ParametricCurve};

#[test]
fn checked_edits_reject_malformed_layout_and_unsupported_signed_output() {
    assert_eq!(
        spline(vec![]).split_at(0.5),
        Err(CurveEditError::DegenerateCurve)
    );
    let curve = ParametricCurve::RationalQuadratic {
        start: p(0.0, 0.0),
        control: p(1.0, 2.0),
        end: p(2.0, 0.0),
        weight: -0.5,
    };
    assert!(curve.is_valid());
    assert_eq!(
        curve.split_at(0.5),
        Err(CurveEditError::UnsupportedSignedWeights)
    );
}

#[test]
fn homogeneous_weight_scale_does_not_change_split_geometry() {
    for scale in [1.0_f32, 1.0e-20] {
        let curve = ParametricCurve::BSpline {
            degree: 1,
            control_points: vec![p(0.0, 0.0), p(2.0, 0.0)],
            knots: vec![0.0, 0.0, 1.0, 1.0],
            weights: vec![scale, scale],
            closed: false,
        };
        let (left, right) = curve.split_at(0.5).expect("正权分割合法");
        assert!(left.is_valid() && right.is_valid());
        // 不能调用旧带权重分母截断的point_at充当oracle；直接检查真实控制点。
        assert!(
            matches!(left,ParametricCurve::BSpline{control_points,..} if control_points==vec![p(0.0,0.0),p(1.0,0.0)])
        );
        assert!(
            matches!(right,ParametricCurve::BSpline{control_points,..} if control_points==vec![p(1.0,0.0),p(2.0,0.0)])
        );
    }
}

fn p(x: f32, y: f32) -> XYZ<f32> {
    XYZ::new(x, y, 0.0)
}
fn spline(knots: Vec<f32>) -> ParametricCurve {
    ParametricCurve::BSpline {
        degree: 1,
        control_points: vec![p(0.0, 0.0), p(2.0, 0.0)],
        knots,
        weights: vec![1.0, 1.0],
        closed: false,
    }
}

#[test]
fn mathematical_domain_accepts_small_and_constant_geometry_without_solver_scale() {
    for size in [0.0, 1.0e-9, 1.0e-4, 1.0, 1000.0] {
        let line = ParametricCurve::Line {
            start: p(0.0, 0.0),
            end: p(size, 0.0),
        };
        assert!(line.is_valid());
        assert_eq!(line.domain(), (0.0, 1.0));
        assert_eq!(line.point_at(0.5), p(size * 0.5, 0.0));
        assert_eq!(line.jet(0.5).first, p(size, 0.0));
    }
}

#[test]
fn native_knots_require_all_finite_monotone_and_nonempty_domain() {
    assert!(!spline(vec![2.0, 2.0, 7.0, f32::INFINITY]).is_valid());
    assert!(!spline(vec![2.0, 2.0, 2.0, 2.0]).is_valid());
    assert!(!spline(vec![2.0, 3.0, 2.0, 7.0]).is_valid());
    assert!(!spline(vec![]).is_valid());
    let curve = spline(vec![2.0, 2.0, 7.0, 7.0]);
    assert!(curve.is_valid());
    assert_eq!(curve.domain(), (2.0, 7.0));
    assert_eq!(curve.point_at(4.5), p(1.0, 0.0));
}

#[test]
fn rational_quadratic_has_explicit_pole_free_closed_domain() {
    for weight in [-2.0, -1.0, f32::NEG_INFINITY, f32::NAN] {
        let curve = ParametricCurve::RationalQuadratic {
            start: p(0.0, 0.0),
            control: p(1.0, 2.0),
            end: p(2.0, 0.0),
            weight,
        };
        assert!(!curve.is_valid());
    }
    for weight in [-0.5, 0.0, 0.5, 1.0, 2.0] {
        let curve = ParametricCurve::RationalQuadratic {
            start: p(0.0, 0.0),
            control: p(1.0, 2.0),
            end: p(2.0, 0.0),
            weight,
        };
        assert!(curve.is_valid());
        let expected = p(1.0, 2.0 * weight / (1.0 + weight));
        assert!((curve.point_at(0.5) - expected).length() < 1.0e-6);
    }
}

#[test]
fn bezier_jet_and_control_selection_follow_native_polynomial_and_world_point_contract() {
    let curve = ParametricCurve::Bezier {
        control_points: vec![p(0.0, 0.0), p(1.0, 2.0), p(2.0, 0.0)],
    };
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let jet = curve.jet(t);
        assert_eq!(jet.point, p(2.0 * t, 4.0 * t * (1.0 - t)));
        assert_eq!(jet.first, p(2.0, 4.0 - 8.0 * t));
        assert_eq!(jet.second, p(0.0, -8.0));
    }
    assert!(curve.control_point(CurveControl::Control(3)).is_none());
    let ellipse = ParametricCurve::Ellipse {
        center: p(10.0, 20.0),
        major: p(3.0, 0.0),
        minor: p(0.0, 2.0),
    };
    assert_eq!(
        ellipse.control_point(CurveControl::Major),
        Some(p(13.0, 20.0))
    );
    assert_eq!(ellipse.domain(), (0.0, core::f32::consts::TAU));
}
