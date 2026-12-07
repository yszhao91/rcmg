//! 只构造有限测试作者数据，位置m；求值/微分/约束均由库Owner执行。
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;

pub(super) fn build(name: &str, scale_m: f32) -> Option<ParametricCurve> {
    let point = |x, y| XYZ::new(x * scale_m, y * scale_m, 0.0);
    let (degree, control_points, knots) = match name {
        "bspline-open" => (
            1,
            (0..4)
                .map(|i| point(-1.0 + 2.0 * i as f32 / 3.0, 0.0))
                .collect::<Vec<_>>(),
            (0..6).map(|i| i as f32).collect(),
        ),
        "bspline-repeated" => (
            3,
            [0.0, 0.2, 1.0, 0.8, -0.8, -1.0, 0.1, 0.0]
                .into_iter()
                .enumerate()
                .map(|(i, y)| point(-1.0 + 2.0 * i as f32 / 7.0, y))
                .collect(),
            vec![
                0.0, 0.0, 0.0, 0.0, 0.11, 0.37, 0.37, 0.83, 1.0, 1.0, 1.0, 1.0,
            ],
        ),
        "bspline-large" => (
            3,
            (0..64)
                .map(|i| {
                    let fraction = i as f32 / 63.0;
                    point(
                        -2.0 + 4.0 * fraction,
                        0.5 * (6.0 * core::f32::consts::PI * fraction).sin(),
                    )
                })
                .collect(),
            (0..68)
                .map(|i| {
                    if i <= 3 {
                        0.0
                    } else if i >= 64 {
                        1.0
                    } else {
                        (i - 3) as f32 / 61.0
                    }
                })
                .collect(),
        ),
        _ => return None,
    };
    Some(ParametricCurve::BSpline {
        degree,
        weights: vec![1.0; control_points.len()],
        control_points,
        knots,
        closed: false,
    })
}
