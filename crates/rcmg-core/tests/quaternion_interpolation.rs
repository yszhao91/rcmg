//! 保留公开入口，使用独立轴角公式验证旋转插值的端点、弧线和单位长度。

use rcmg_core::Quat;

// oracle只用f64轴角公式；不调用生产Quat的插值、构造或归一化算法。
fn axis_rotation(axis: [f64; 3], angle: f64) -> Quat<f32> {
    let half = angle / 2.0;
    Quat::from_xyzw(
        (axis[0] * half.sin()) as f32,
        (axis[1] * half.sin()) as f32,
        (axis[2] * half.sin()) as f32,
        half.cos() as f32,
    )
}

fn assert_rotation(actual: Quat<f32>, expected: Quat<f32>, context: &str) {
    let actual = [actual.x, actual.y, actual.z, actual.w];
    let expected = [expected.x, expected.y, expected.z, expected.w];
    let norm: f64 = actual.iter().map(|&v| f64::from(v).powi(2)).sum();
    assert!((norm - 1.0).abs() < 4e-6, "{context}: norm²={norm}");
    // q与-q是同一旋转，比较两个符号中的最小分量误差。
    let error = [1.0, -1.0]
        .map(|sign| {
            actual
                .iter()
                .zip(expected)
                .map(|(&a, b)| (f64::from(a) - sign * f64::from(b)).abs())
                .fold(0.0_f64, f64::max)
        })
        .into_iter()
        .fold(f64::INFINITY, f64::min);
    assert!(error < 3e-6, "{context}: component error={error}");
}

#[test]
fn preserves_unit_endpoints() {
    let start = Quat::IDENTITY;
    let end = axis_rotation([0.0, 0.0, 1.0], core::f64::consts::FRAC_PI_2);
    for t in [0.0, 1.0] {
        let expected = if t == 0.0 { start } else { end };
        assert_rotation(start.slerp_simd(end, t), expected, "兼容入口端点");
        assert_rotation(start.slerp(end, t), expected, "原通用入口端点");
    }
}

#[test]
fn camera_and_joint_paths_match_independent_axis_angle_oracle() {
    check_axis_paths(Quat::slerp_simd);
}

#[test]
fn original_generic_kernel_passes_the_same_independent_oracle() {
    check_axis_paths(Quat::slerp);
}

fn check_axis_paths(interpolate: fn(Quat<f32>, Quat<f32>, f32) -> Quat<f32>) {
    let diagonal = 1.0 / 3.0_f64.sqrt();
    for axis in [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [diagonal; 3]] {
        for delta in [-2.8, -1.57, -0.01, 0.001, 0.75, 1.57, 3.12] {
            let start = axis_rotation(axis, 0.35);
            let end = axis_rotation(axis, 0.35 + delta);
            for t in [0.0, 0.125, 0.25, 0.5, 0.75, 0.875, 1.0] {
                let expected = axis_rotation(axis, 0.35 + delta * f64::from(t));
                assert_rotation(interpolate(start, end, t), expected, "相机/关节轴角路径");
            }
        }
    }
}

#[test]
fn equivalent_signs_take_the_same_shortest_path() {
    let start = axis_rotation([1.0, 0.0, 0.0], 0.2);
    for delta in [0.0, 1e-5, 0.01, 1.8] {
        let end = axis_rotation([1.0, 0.0, 0.0], 0.2 + delta);
        let opposite = Quat::from_xyzw(-end.x, -end.y, -end.z, -end.w);
        for t in [0.0, 0.2, 0.5, 0.9, 1.0] {
            let expected = axis_rotation([1.0, 0.0, 0.0], 0.2 + delta * f64::from(t));
            assert_rotation(start.slerp_simd(opposite, t), expected, "反号/近重合");
            assert_rotation(start.slerp(opposite, t), expected, "原通用反号/近重合");
        }
    }
}

#[test]
fn non_coaxial_orientations_follow_a_known_four_dimensional_great_circle() {
    // 两个手算正交单位基：a=(1,1,1,1)/2，b=(1,-1,1,-1)/2。
    // q(u)=a*cos(u)+b*sin(u)，不调用生产乘法或球面插值求期望值。
    let point = |u: f64| {
        let positive = ((u.cos() + u.sin()) / 2.0) as f32;
        let negative = ((u.cos() - u.sin()) / 2.0) as f32;
        Quat::from_xyzw(positive, negative, positive, negative)
    };
    let start = point(-0.4);
    let end = point(0.9);
    for t in [0.0, 0.2, 0.5, 0.8, 1.0] {
        let expected = point(-0.4 + 1.3 * f64::from(t));
        assert_rotation(start.slerp_simd(end, t), expected, "四维大圆兼容入口");
        assert_rotation(start.slerp(end, t), expected, "四维大圆通用内核");
    }
}

#[test]
#[ignore = "显式运行同配置CPU计时；不作为速度合格门槛"]
fn profile_public_interpolation_entries() {
    use std::{hint::black_box, time::Instant};

    let inputs: Vec<_> = (0..10_000)
        .map(|i| {
            let axis = if i % 2 == 0 {
                [0.0, 1.0, 0.0]
            } else {
                [0.0, 0.0, 1.0]
            };
            let angle = f64::from(i % 180 + 1) * 0.015;
            (
                axis_rotation(axis, 0.15),
                axis_rotation(axis, angle),
                (i % 101) as f32 / 100.0,
            )
        })
        .collect();
    for round in 0..7 {
        for simd in [false, true] {
            let begin = Instant::now();
            let mut checksum = 0.0_f32;
            for &(start, end, t) in black_box(&inputs) {
                let q = if simd {
                    start.slerp_simd(end, t)
                } else {
                    start.slerp(end, t)
                };
                checksum += black_box(q).w;
            }
            println!(
                "round={round} simd_alias={simd} n={} ms={:.6} checksum={checksum}",
                inputs.len(),
                begin.elapsed().as_secs_f64() * 1000.0
            );
        }
    }
}
