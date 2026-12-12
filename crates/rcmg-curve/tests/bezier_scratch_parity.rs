//! 栈工作区不能改变原有f32/f64运算顺序，高阶仍走同一个归约算法。
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
use rcmg_traits::DifferentiableScalar;

fn original<T: DifferentiableScalar>(points: &[XYZ<T>], t: T) -> XYZ<T> {
    let mut work = points.to_vec();
    for level in 1..work.len() {
        for i in 0..work.len() - level {
            work[i] =
                work[i].clone() * (T::constant(1.) - t.clone()) + work[i + 1].clone() * t.clone();
        }
    }
    work[0].clone()
}
fn derivative<T: DifferentiableScalar>(points: &[XYZ<T>]) -> Vec<XYZ<T>> {
    points
        .windows(2)
        .map(|p| (p[1].clone() - p[0].clone()) * T::constant((points.len() - 1) as f64))
        .collect()
}
fn verify<T: DifferentiableScalar + PartialEq + core::fmt::Debug>() {
    for count in 2..=12 {
        for seed in [3u64, 194, 0x91fcb] {
            let mut state = seed;
            let points: Vec<XYZ<T>> = (0..count)
                .map(|_| {
                    let mut value = || {
                        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                        T::constant(((state >> 32) as i32 as f64) / 100_000_000.)
                    };
                    XYZ::new(value(), value(), value())
                })
                .collect();
            let first = derivative(&points);
            let second = derivative(&first);
            let curve = ParametricCurve::Bezier {
                control_points: points.clone(),
            };
            for i in 0..=256 {
                let t = T::constant(i as f64 / 256.);
                let jet = curve.jet(t.clone());
                assert_eq!(jet.point, original(&points, t.clone()));
                assert_eq!(curve.point_at(t.clone()), jet.point);
                assert_eq!(jet.first, original(&first, t.clone()));
                let d2 = if second.is_empty() {
                    XYZ::new(T::constant(0.), T::constant(0.), T::constant(0.))
                } else {
                    original(&second, t)
                };
                assert_eq!(jet.second, d2);
            }
        }
    }
}
#[test]
fn f32_and_f64_original_operation_order_is_preserved_through_degree_eleven() {
    verify::<f32>();
    verify::<f64>();
}
#[test]
fn cubic_point_and_derivatives_match_independent_bernstein_form() {
    let p = [
        XYZ::new(-2., 3., 1.),
        XYZ::new(7., 2., -1.),
        XYZ::new(-4., 5., 6.),
        XYZ::new(1., -2., 4.),
    ];
    let curve = ParametricCurve::<f64>::Bezier {
        control_points: p.to_vec(),
    };
    for i in 0..=256 {
        let t = i as f64 / 256.;
        let u = 1. - t;
        let jet = curve.jet(t);
        let expected = p[0] * (u * u * u)
            + p[1] * (3. * u * u * t)
            + p[2] * (3. * u * t * t)
            + p[3] * (t * t * t);
        let first = (p[1] - p[0]) * (3. * u * u)
            + (p[2] - p[1]) * (6. * u * t)
            + (p[3] - p[2]) * (3. * t * t);
        let second = (p[2] - p[1] * 2. + p[0]) * (6. * u) + (p[3] - p[2] * 2. + p[1]) * (6. * t);
        for (actual, oracle) in [
            (jet.point, expected),
            (jet.first, first),
            (jet.second, second),
        ] {
            assert!((actual - oracle).length() < 1.0e-12);
        }
    }
}
