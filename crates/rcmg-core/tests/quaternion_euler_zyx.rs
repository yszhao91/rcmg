//! 用独立 Rx/Ry/Rz 矩阵 oracle 验证公开 ZYX 反解及真实 TRS 消费链。

#[path = "support/affine_oracle.rs"]
mod oracle;

use oracle::*;
use rcmg_core::Quat;

fn check_angles(angles: [f64; 3]) {
    let [roll, pitch, yaw] = angles;
    let result = Quat::from_euler(roll, pitch, yaw)
        .try_to_euler_zyx()
        .unwrap();
    assert_relative_equal(
        euler_matrix([result.x, result.y, result.z], [1.0; 3], [0.0; 3]),
        euler_matrix(angles, [1.0; 3], [0.0; 3]),
        1e-12,
    );
    let [roll, pitch, yaw] = angles.map(|v| v as f32);
    let result = Quat::from_euler(roll, pitch, yaw)
        .try_to_euler_zyx()
        .unwrap();
    assert_relative_equal(
        euler_matrix(
            [result.x, result.y, result.z].map(f64::from),
            [1.0; 3],
            [0.0; 3],
        ),
        euler_matrix([roll, pitch, yaw].map(f64::from), [1.0; 3], [0.0; 3]),
        3e-6,
    );
    assert!(result.y.abs() <= core::f32::consts::FRAC_PI_2 + f32::EPSILON);
}

#[test]
fn euler_grid_and_folded_pitch_match_independent_axis_matrices() {
    for roll in [-3.0, -1.2, 0.0, 0.8, 3.0] {
        for pitch in [-3.1, -1.8, -0.7, 0.0, 1.2, 1.8, 3.1] {
            for yaw in [-3.1, -0.9, 0.0, 1.3, 3.1] {
                check_angles([roll, pitch, yaw]);
            }
        }
    }
}

#[test]
fn both_gimbal_neighborhoods_preserve_rotation_without_epsilon_collapse() {
    for sign in [-1.0, 1.0] {
        for distance in [0.0, 1e-1, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-9, 1e-12] {
            for direction in [-1.0, 1.0] {
                for roll in [-2.7, 0.0, 1.2] {
                    check_angles([
                        roll,
                        sign * core::f64::consts::FRAC_PI_2 + direction * distance,
                        2.4,
                    ]);
                }
            }
        }
    }
}

#[test]
fn exact_gimbal_fixes_free_roll_for_both_quaternion_signs() {
    for pitch_sign in [-1.0, 1.0] {
        for sign in [-1.0, 1.0] {
            let result = Quat::from_xyzw(0.0_f64, pitch_sign * sign, 0.0, sign)
                .try_to_euler_zyx()
                .unwrap();
            assert_eq!(result.x, 0.0);
            assert_relative_equal(
                euler_matrix([result.x, result.y, result.z], [1.0; 3], [0.0; 3]),
                euler_matrix(
                    [0.0, pitch_sign * core::f64::consts::FRAC_PI_2, 0.0],
                    [1.0; 3],
                    [0.0; 3],
                ),
                1e-12,
            );
        }
    }
}

#[test]
fn finite_nonunit_quaternions_are_scale_invariant_even_at_extreme_magnitudes() {
    let angles = [0.8, -0.45, 2.1];
    let expected = euler_matrix(angles, [1.0; 3], [0.0; 3]);
    let q = Quat::from_euler(angles[0], angles[1], angles[2]);
    for scale in [-1e300, 1e-300] {
        let result = Quat::from_xyzw(q.x * scale, q.y * scale, q.z * scale, q.w * scale)
            .try_to_euler_zyx()
            .unwrap();
        assert_relative_equal(
            euler_matrix([result.x, result.y, result.z], [1.0; 3], [0.0; 3]),
            expected,
            1e-12,
        );
    }
    let q = Quat::from_euler(angles[0] as f32, angles[1] as f32, angles[2] as f32);
    for scale in [-1e30, 1e-30] {
        let result = Quat::from_xyzw(q.x * scale, q.y * scale, q.z * scale, q.w * scale)
            .try_to_euler_zyx()
            .unwrap();
        assert_relative_equal(
            euler_matrix(
                [result.x, result.y, result.z].map(f64::from),
                [1.0; 3],
                [0.0; 3],
            ),
            expected,
            3e-6,
        );
    }
    let tiny = f32::from_bits(1);
    let result = Quat::from_xyzw(0.0, tiny, 0.0, tiny)
        .try_to_euler_zyx()
        .unwrap();
    assert_relative_equal(
        euler_matrix(
            [result.x, result.y, result.z].map(f64::from),
            [1.0; 3],
            [0.0; 3],
        ),
        euler_matrix([0.0, core::f64::consts::FRAC_PI_2, 0.0], [1.0; 3], [0.0; 3]),
        3e-6,
    );
}

#[test]
fn zero_and_each_nonfinite_component_are_rejected() {
    assert!(Quat::<f32>::default().try_to_euler_zyx().is_none());
    assert!(Quat::<f64>::default().try_to_euler_zyx().is_none());
    for index in 0..4 {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut q = [0.0, 0.0, 0.0, 1.0];
            q[index] = value;
            assert!(
                Quat::from_xyzw(q[0], q[1], q[2], q[3])
                    .try_to_euler_zyx()
                    .is_none()
            );
            let q = q.map(|v| v as f32);
            assert!(
                Quat::from_xyzw(q[0], q[1], q[2], q[3])
                    .try_to_euler_zyx()
                    .is_none()
            );
        }
    }
}

#[test]
fn mirrored_nonuniform_matrix_roundtrips_through_checked_trs_and_euler() {
    for pitch in [
        -core::f64::consts::FRAC_PI_2,
        0.7,
        core::f64::consts::FRAC_PI_2,
    ] {
        let expected = euler_matrix([0.2, pitch, 2.3], [-2.0, 3.0, 4.0], [10.0, -20.0, 30.0]);
        let input = matrix64(expected);
        let (scale, rotation, translation) =
            input.try_to_scale_rotation_translation(1e-12).unwrap();
        let euler = rotation.try_to_euler_zyx().unwrap();
        assert_relative_equal(
            euler_matrix(
                [euler.x, euler.y, euler.z],
                [scale.x, scale.y, scale.z],
                [translation.x, translation.y, translation.z],
            ),
            columns64(input),
            2e-12,
        );
        let input = matrix32(expected);
        let (scale, rotation, translation) = input.try_to_scale_rotation_translation(1e-5).unwrap();
        let euler = rotation.try_to_euler_zyx().unwrap();
        assert_relative_equal(
            euler_matrix(
                [euler.x, euler.y, euler.z].map(f64::from),
                [scale.x, scale.y, scale.z].map(f64::from),
                [translation.x, translation.y, translation.z].map(f64::from),
            ),
            columns32(input),
            2e-5,
        );
    }
}
