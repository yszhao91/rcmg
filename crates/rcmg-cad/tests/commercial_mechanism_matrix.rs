//! 商业发行机构传动和驱动时律矩阵。

use core::f64::consts::PI;

use rcmg_cad::assembly::{
    CamProfile, CoordinateKind, Driver, GearMesh, GeneralizedCoordinate, MechanismEvaluation,
    MechanismSolver, MechanismSystem, MotionLaw, Transmission, TransmissionKind,
};

const EPSILON: f64 = 2.0e-7;

fn coordinate(id: &str, kind: CoordinateKind) -> GeneralizedCoordinate {
    GeneralizedCoordinate {
        id: id.into(),
        kind,
        position: 0.0,
        velocity: 0.0,
        acceleration: 0.0,
        effective_mass: 1.0,
    }
}

fn driver(id: &str, coordinate_id: &str, law: MotionLaw) -> Driver {
    Driver {
        id: id.into(),
        coordinate_id: coordinate_id.into(),
        enabled: true,
        law,
    }
}

fn system(
    coordinates: Vec<GeneralizedCoordinate>,
    drivers: Vec<Driver>,
    kind: TransmissionKind,
) -> MechanismSystem {
    MechanismSystem {
        component_poses: Vec::new(),
        component_mass_properties: Vec::new(),
        coordinates,
        joints: Vec::new(),
        transmissions: vec![Transmission {
            id: "relation".into(),
            name: "商业机构矩阵".into(),
            enabled: true,
            kind,
        }],
        drivers,
        contacts: Vec::new(),
        loads: Vec::new(),
    }
}

fn state<'a>(result: &'a MechanismEvaluation, id: &str) -> &'a GeneralizedCoordinate {
    result
        .coordinates
        .iter()
        .find(|coordinate| coordinate.id == id)
        .unwrap_or_else(|| panic!("机构坐标不存在: {id}"))
}

fn assert_close(actual: f64, expected: f64, label: &str) {
    assert!(
        (actual - expected).abs() <= EPSILON,
        "{label}: actual={actual}, expected={expected}"
    );
}

fn verify_affine_relation(
    name: &str,
    kind: TransmissionKind,
    output_kind: CoordinateKind,
    ratio: f64,
    offset: f64,
) {
    let result = MechanismSolver::default()
        .evaluate(
            &system(
                vec![
                    coordinate("input", CoordinateKind::Angular),
                    coordinate("output", output_kind),
                ],
                vec![driver(
                    "input_driver",
                    "input",
                    MotionLaw::ConstantAcceleration {
                        initial: 0.0,
                        initial_velocity: 1.5,
                        acceleration: 0.5,
                        start_time: 0.0,
                    },
                )],
                kind,
            ),
            2.0,
        )
        .unwrap_or_else(|error| panic!("{name} 求解失败: {error}"));
    assert!(result.converged, "{name} 未收敛");
    let output = state(&result, "output");
    assert_close(output.position, 4.0 * ratio + offset, name);
    assert_close(output.velocity, 2.5 * ratio, name);
    assert_close(output.acceleration, 0.5 * ratio, name);
    assert!(result.transmission_residuals[0].residual <= 1.0e-8);
}

#[test]
fn commercial_transmission_matrix_propagates_complete_motion_state() {
    let cases = [
        (
            "外啮合齿轮",
            TransmissionKind::Gear {
                input_angle: "input".into(),
                output_angle: "output".into(),
                input_teeth: 20,
                output_teeth: 60,
                mesh: GearMesh::External,
                phase: 0.1,
                backlash: 0.0,
            },
            CoordinateKind::Angular,
            -1.0 / 3.0,
            0.1,
        ),
        (
            "内啮合齿轮",
            TransmissionKind::Gear {
                input_angle: "input".into(),
                output_angle: "output".into(),
                input_teeth: 24,
                output_teeth: 48,
                mesh: GearMesh::Internal,
                phase: -0.2,
                backlash: 0.0,
            },
            CoordinateKind::Angular,
            0.5,
            -0.2,
        ),
        (
            "齿条齿轮",
            TransmissionKind::RackPinion {
                angle: "input".into(),
                displacement: "output".into(),
                pitch_radius: 0.05,
                direction: -1.0,
                offset: 0.02,
                backlash: 0.0,
            },
            CoordinateKind::Linear,
            -0.05,
            0.02,
        ),
        (
            "右旋丝杠",
            TransmissionKind::Screw {
                angle: "input".into(),
                displacement: "output".into(),
                lead: 0.01,
                right_handed: true,
                offset: 0.001,
                backlash: 0.0,
            },
            CoordinateKind::Linear,
            0.01 / (2.0 * PI),
            0.001,
        ),
        (
            "开放皮带",
            TransmissionKind::Belt {
                driver_angle: "input".into(),
                driven_angle: "output".into(),
                driver_radius: 0.04,
                driven_radius: 0.08,
                crossed: false,
                phase: 0.3,
                center_distance: 1.0,
                nominal_length: 2.38,
                preload: 0.01,
                slip_ratio: 0.02,
            },
            CoordinateKind::Angular,
            0.49,
            0.3,
        ),
        (
            "交叉皮带",
            TransmissionKind::Belt {
                driver_angle: "input".into(),
                driven_angle: "output".into(),
                driver_radius: 0.04,
                driven_radius: 0.08,
                crossed: true,
                phase: -0.1,
                center_distance: 1.0,
                nominal_length: 2.39,
                preload: 0.01,
                slip_ratio: 0.0,
            },
            CoordinateKind::Angular,
            -0.5,
            -0.1,
        ),
        (
            "链传动",
            TransmissionKind::Chain {
                driver_angle: "input".into(),
                driven_angle: "output".into(),
                driver_teeth: 18,
                driven_teeth: 54,
                reverse: false,
                phase: 0.0,
                pitch: 0.0127,
                link_count: Some(96),
                slack: 0.0,
            },
            CoordinateKind::Angular,
            1.0 / 3.0,
            0.0,
        ),
        (
            "反向链传动",
            TransmissionKind::Chain {
                driver_angle: "input".into(),
                driven_angle: "output".into(),
                driver_teeth: 18,
                driven_teeth: 36,
                reverse: true,
                phase: 0.2,
                pitch: 0.0127,
                link_count: None,
                slack: 0.0,
            },
            CoordinateKind::Angular,
            -0.5,
            0.2,
        ),
        (
            "线性耦合",
            TransmissionKind::LinearCoupler {
                input: "input".into(),
                output: "output".into(),
                ratio: 2.5,
                offset: -0.4,
            },
            CoordinateKind::Linear,
            2.5,
            -0.4,
        ),
    ];
    for (name, kind, output_kind, ratio, offset) in cases {
        verify_affine_relation(name, kind, output_kind, ratio, offset);
    }
}

#[test]
fn universal_joint_and_cam_include_nonlinear_velocity_and_acceleration() {
    let shaft_angle = 0.4_f64;
    let result = MechanismSolver::default()
        .evaluate(
            &system(
                vec![
                    coordinate("input", CoordinateKind::Angular),
                    coordinate("output", CoordinateKind::Angular),
                ],
                vec![driver(
                    "driver",
                    "input",
                    MotionLaw::ConstantAcceleration {
                        initial: 0.2,
                        initial_velocity: 0.7,
                        acceleration: 0.3,
                        start_time: 0.0,
                    },
                )],
                TransmissionKind::Universal {
                    input_angle: "input".into(),
                    output_angle: "output".into(),
                    shaft_angle,
                    phase: 0.1,
                },
            ),
            0.4,
        )
        .expect("万向节必须可求值");
    let input = state(&result, "input");
    let output = state(&result, "output");
    let denominator = 1.0 - input.position.sin().powi(2) * shaft_angle.sin().powi(2);
    let ratio = shaft_angle.cos() / denominator;
    let derivative = 2.0
        * shaft_angle.cos()
        * input.position.sin()
        * input.position.cos()
        * shaft_angle.sin().powi(2)
        / denominator.powi(2);
    assert_close(output.velocity, ratio * input.velocity, "万向节速度");
    assert_close(
        output.acceleration,
        ratio * input.acceleration + derivative * input.velocity.powi(2),
        "万向节加速度",
    );

    let cam = MechanismSolver::default()
        .evaluate(
            &system(
                vec![
                    coordinate("input", CoordinateKind::Angular),
                    coordinate("output", CoordinateKind::Linear),
                ],
                vec![driver(
                    "driver",
                    "input",
                    MotionLaw::ConstantVelocity {
                        initial: PI / 4.0,
                        velocity: 0.6,
                        start_time: 0.0,
                    },
                )],
                TransmissionKind::CamFollower {
                    cam_angle: "input".into(),
                    follower: "output".into(),
                    profile: CamProfile::Harmonic {
                        base: 0.01,
                        lift: 0.02,
                        start_angle: 0.0,
                        sweep_angle: PI,
                    },
                    offset: 0.0,
                },
            ),
            0.0,
        )
        .expect("凸轮必须可求值");
    let follower = state(&cam, "output");
    let derivative = 0.01 * (PI / 4.0).sin();
    assert_close(
        follower.position,
        0.01 + 0.01 * (1.0 - (PI / 4.0).cos()),
        "凸轮位移",
    );
    assert_close(follower.velocity, derivative * 0.6, "凸轮速度");
    assert_close(
        follower.acceleration,
        derivative * 0.6_f64.powi(2),
        "凸轮加速度",
    );
}

#[test]
fn planetary_and_differential_preserve_multi_input_motion() {
    let primary = MotionLaw::ConstantAcceleration {
        initial: 0.0,
        initial_velocity: 2.0,
        acceleration: 0.4,
        start_time: 0.0,
    };
    let secondary = MotionLaw::ConstantAcceleration {
        initial: 1.0,
        initial_velocity: -0.5,
        acceleration: 0.2,
        start_time: 0.0,
    };
    let evaluate = |kind, output: &str| {
        let result = MechanismSolver::default()
            .evaluate(
                &system(
                    vec![
                        coordinate("primary", CoordinateKind::Angular),
                        coordinate("secondary", CoordinateKind::Angular),
                        coordinate(output, CoordinateKind::Angular),
                    ],
                    vec![
                        driver("primary_driver", "primary", primary.clone()),
                        driver("secondary_driver", "secondary", secondary.clone()),
                    ],
                    kind,
                ),
                1.0,
            )
            .expect("多输入传动必须可求值");
        state(&result, output).clone()
    };
    let carrier = evaluate(
        TransmissionKind::Planetary {
            sun_angle: "primary".into(),
            ring_angle: "secondary".into(),
            carrier_angle: "carrier".into(),
            sun_teeth: 20,
            ring_teeth: 60,
            phase: 0.1,
        },
        "carrier",
    );
    assert_close(carrier.position, 1.1, "行星架位移");
    assert_close(carrier.velocity, 0.375, "行星架速度");
    assert_close(carrier.acceleration, 0.25, "行星架加速度");

    let right = evaluate(
        TransmissionKind::Differential {
            input_angle: "primary".into(),
            left_output_angle: "secondary".into(),
            right_output_angle: "right".into(),
            final_drive_ratio: 0.25,
            phase: -0.1,
        },
        "right",
    );
    assert_close(right.position, 0.3, "差速器右输出位移");
    assert_close(right.velocity, 1.5, "差速器右输出速度");
    assert_close(right.acceleration, 0.0, "差速器右输出加速度");
}
