//! 商业发行主动驱动时律矩阵。

use rcmg_cad::assembly::{
    MotionLaw, TableExtrapolation, TableInterpolation, TimeSample, evaluate_motion_law,
};

#[test]
fn commercial_driver_law_matrix_is_finite_and_deterministic() {
    let laws = [
        MotionLaw::Position { value: 3.0 },
        MotionLaw::ConstantVelocity {
            initial: 1.0,
            velocity: 2.0,
            start_time: 0.0,
        },
        MotionLaw::ConstantAcceleration {
            initial: 1.0,
            initial_velocity: 2.0,
            acceleration: 3.0,
            start_time: 0.0,
        },
        MotionLaw::Trapezoidal {
            start: 0.0,
            distance: 1.0,
            start_time: 0.0,
            acceleration_time: 0.2,
            cruise_time: 0.6,
            deceleration_time: 0.2,
        },
        MotionLaw::QuinticSCurve {
            start: 0.0,
            distance: 1.0,
            start_time: 0.0,
            duration: 1.0,
        },
        MotionLaw::Harmonic {
            offset: 1.0,
            amplitude: 0.5,
            angular_frequency: 2.0,
            phase: 0.1,
        },
        MotionLaw::Table {
            samples: vec![
                TimeSample {
                    time: 0.0,
                    value: 0.0,
                    in_tangent: 0.0,
                    out_tangent: 1.0,
                },
                TimeSample {
                    time: 1.0,
                    value: 1.0,
                    in_tangent: 1.0,
                    out_tangent: 0.0,
                },
            ],
            extrapolation: TableExtrapolation::Hold,
            interpolation: TableInterpolation::CubicHermite,
        },
        MotionLaw::Step {
            before: 0.0,
            after: 1.0,
            event_time: 0.5,
        },
        MotionLaw::Pulse {
            base: 0.0,
            amplitude: 1.0,
            start_time: 0.25,
            duration: 0.5,
        },
    ];
    for law in laws {
        let first = evaluate_motion_law(&law, 0.4).expect("合法时律必须可求值");
        let second = evaluate_motion_law(&law, 0.4).expect("重复求值必须成功");
        assert_eq!(first, second);
        assert!(
            first.position.is_finite()
                && first.velocity.is_finite()
                && first.acceleration.is_finite()
        );
    }
}
