//! 原生Line方向是有限非零参数系数；世界长度/trim可表示性由几何消费者判定。
use super::{PCurveError, ParametricCurve2D};

#[test]
fn actual_short_line_from_quarter_to_quarter_plus_one_ten_thousandth_is_valid() {
    // 原产品输入f32(.2501)-f32(.25)，位模式由独立Fraction oracle确认。
    let end = f32::from_bits(0x3e800d1b);
    let delta = f32::from_bits(0x38d1b000);
    assert_eq!(end - 0.25, delta);
    assert!(delta > 1e-5);
    assert!(delta * delta <= f32::EPSILON);
    for (origin, direction, expected) in [
        ([0.25, 0.25], [delta, 0.], [end, 0.25]),
        ([end, 0.25], [-delta, 0.], [0.25, 0.25]),
        ([0.25, 0.25], [0., -delta], [0.25, 0.25 - delta]),
    ] {
        let line = ParametricCurve2D::Line { origin, direction };
        assert_eq!(line.validate(), Ok(()));
        assert_eq!(line.evaluate(0.), Ok(origin));
        assert_eq!(line.evaluate(1.), Ok(expected));
    }
}

#[test]
fn nonzero_subnormal_and_small_normal_directions_survive_squared_norm_underflow() {
    let tiny = f32::from_bits(1);
    for direction in [[tiny, 0.], [-tiny, 0.], [0., tiny], [f32::MIN_POSITIVE, 0.]] {
        assert_eq!(
            direction[0] * direction[0] + direction[1] * direction[1],
            0.
        );
        let line = ParametricCurve2D::Line {
            origin: [0.; 2],
            direction,
        };
        assert_eq!(line.validate(), Ok(()));
        assert_eq!(line.evaluate(1.), Ok(direction));
    }
    let line = ParametricCurve2D::Line {
        origin: [0.; 2],
        direction: [tiny, 0.],
    };
    // 求值保持原f32算序；半最小subnormal ties-to-even为零，不据此改整个参数支撑。
    assert_eq!(line.evaluate(0.5), Ok([0.; 2]));
}

#[test]
fn both_signed_zero_components_are_degenerate() {
    for x in [0., -0.] {
        for y in [0., -0.] {
            let line = ParametricCurve2D::Line {
                origin: [1., 2.],
                direction: [x, y],
            };
            assert_eq!(line.validate(), Err(PCurveError::DegenerateAxis));
            assert_eq!(line.evaluate(0.), Err(PCurveError::DegenerateAxis));
        }
    }
}

#[test]
fn nonfinite_origin_direction_and_parameter_remain_rejected() {
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        for slot in 0..4 {
            let mut values = [0., 0., 0.0001, 0.];
            values[slot] = value;
            let line = ParametricCurve2D::Line {
                origin: [values[0], values[1]],
                direction: [values[2], values[3]],
            };
            assert_eq!(line.validate(), Err(PCurveError::NonFiniteData));
            assert_eq!(line.evaluate(1.), Err(PCurveError::NonFiniteData));
        }
        let line = ParametricCurve2D::Line {
            origin: [0.; 2],
            direction: [0.0001, 0.],
        };
        assert_eq!(line.evaluate(value), Err(PCurveError::NonFiniteData));
    }
}

#[test]
fn valid_parameter_support_does_not_claim_world_endpoint_separation() {
    let line = ParametricCurve2D::Line {
        origin: [1_000_000., 0.],
        direction: [0.0001, 0.],
    };
    assert_eq!(line.validate(), Ok(()));
    assert_eq!(line.evaluate(0.), line.evaluate(1.));
    // 这里仅断言既有求值精度边界；产品世界塌缩负控必须保持且继续拒绝作者提交。
}

#[test]
fn ellipse_axes_have_no_unrelated_world_length_floor_and_invalid_axes_still_fail() {
    // UV轴不是统一的世界长度；无量纲EPS平方不能否决可表示的非零轴。
    for scale in [1e-4, 1e-10, 1e-30, f32::MIN_POSITIVE] {
        let ellipse = ParametricCurve2D::EllipseArc {
            center: [0.; 2],
            axis_u: [scale, 0.],
            axis_v: [0., 1.],
        };
        assert_eq!(ellipse.validate(), Ok(()));
        assert_eq!(ellipse.evaluate(0.0), Ok([scale, 0.0]));
    }
    for axis in [[0.0; 2], [-0.0; 2]] {
        let ellipse = ParametricCurve2D::EllipseArc {
            center: [0.; 2],
            axis_u: axis,
            axis_v: [0., 1.],
        };
        assert_eq!(ellipse.validate(), Err(PCurveError::DegenerateAxis));
    }
    for value in [f32::NAN, f32::INFINITY] {
        let ellipse = ParametricCurve2D::EllipseArc {
            center: [0.; 2],
            axis_u: [value, 0.],
            axis_v: [0., 1.],
        };
        assert_eq!(ellipse.validate(), Err(PCurveError::NonFiniteData));
    }
}
