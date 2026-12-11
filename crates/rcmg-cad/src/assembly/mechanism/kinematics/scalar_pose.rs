//! 可微标量上的刚体位姿和四元数运算。

use alloc::{string::String, string::ToString};
use core::array;

use rcmg_traits::DifferentiableScalar;

use super::super::{JointFrame, RigidPose};

#[derive(Debug, Clone)]
pub(super) struct ScalarPose<S> {
    pub translation: [S; 3],
    pub rotation: [S; 4],
}

impl<S: DifferentiableScalar> ScalarPose<S> {
    pub fn identity() -> Self {
        Self {
            translation: array::from_fn(|_| S::constant(0.0)),
            rotation: [
                S::constant(0.0),
                S::constant(0.0),
                S::constant(0.0),
                S::constant(1.0),
            ],
        }
    }

    pub fn from_rigid(value: RigidPose) -> Self {
        Self {
            translation: value.translation.map(S::constant),
            rotation: value.rotation.map(S::constant),
        }
    }
}

impl ScalarPose<f64> {
    pub fn into_rigid(self) -> RigidPose {
        RigidPose {
            translation: self.translation,
            rotation: self.rotation,
        }
    }
}

pub(super) fn translation<S: DifferentiableScalar>(value: [S; 3]) -> ScalarPose<S> {
    ScalarPose {
        translation: value,
        rotation: [
            S::constant(0.0),
            S::constant(0.0),
            S::constant(0.0),
            S::constant(1.0),
        ],
    }
}

pub(super) fn rotation<S: DifferentiableScalar>(axis: [f64; 3], angle: S) -> ScalarPose<S> {
    let half = angle * S::constant(0.5);
    let sine = half.clone().sin();
    ScalarPose {
        translation: array::from_fn(|_| S::constant(0.0)),
        rotation: [
            S::constant(axis[0]) * sine.clone(),
            S::constant(axis[1]) * sine.clone(),
            S::constant(axis[2]) * sine,
            half.cos(),
        ],
    }
}

pub(super) fn compose<S: DifferentiableScalar>(
    left: &ScalarPose<S>,
    right: &ScalarPose<S>,
) -> ScalarPose<S> {
    ScalarPose {
        translation: add3(
            left.translation.clone(),
            rotate(left.rotation.clone(), right.translation.clone()),
        ),
        rotation: quaternion_mul(left.rotation.clone(), right.rotation.clone()),
    }
}

pub(super) fn inverse<S: DifferentiableScalar>(
    value: &ScalarPose<S>,
    tolerance: f64,
) -> Result<ScalarPose<S>, String> {
    let rotation = quaternion_normalize(
        [
            -value.rotation[0].clone(),
            -value.rotation[1].clone(),
            -value.rotation[2].clone(),
            value.rotation[3].clone(),
        ],
        tolerance,
    )?;
    let negative = array::from_fn(|index| -value.translation[index].clone());
    Ok(ScalarPose {
        translation: rotate(rotation.clone(), negative),
        rotation,
    })
}

pub(super) fn frame_pose<S: DifferentiableScalar>(
    frame: &JointFrame,
    tolerance: f64,
) -> Result<ScalarPose<S>, String> {
    if frame.scale <= 0 {
        return Err(alloc::format!(
            "关节坐标架 {} 的定点缩放必须为正",
            frame.reference
        ));
    }
    let scale = frame.scale as f64;
    let origin = frame.origin.map(|value| S::constant(value as f64 / scale));
    let first_x = normalize3(
        frame.x_axis.map(|value| S::constant(value as f64 / scale)),
        tolerance,
    )?;
    let z = normalize3(
        frame.z_axis.map(|value| S::constant(value as f64 / scale)),
        tolerance,
    )?;
    let y = normalize3(cross3(z.clone(), first_x.clone()), tolerance)?;
    let x = normalize3(cross3(y.clone(), z.clone()), tolerance)?;
    Ok(ScalarPose {
        translation: origin,
        rotation: quaternion_from_basis(x, y, z, tolerance)?,
    })
}

pub(super) fn closure<S: DifferentiableScalar>(
    expected: &ScalarPose<S>,
    actual: &ScalarPose<S>,
    tolerance: f64,
) -> Result<[S; 6], String> {
    let translation = sub3(expected.translation.clone(), actual.translation.clone());
    let rotation = rotation_vector(
        expected.rotation.clone(),
        actual.rotation.clone(),
        tolerance,
    )?;
    Ok([
        translation[0].clone(),
        translation[1].clone(),
        translation[2].clone(),
        rotation[0].clone(),
        rotation[1].clone(),
        rotation[2].clone(),
    ])
}

fn rotate<S: DifferentiableScalar>(quaternion: [S; 4], vector: [S; 3]) -> [S; 3] {
    let axis = [
        quaternion[0].clone(),
        quaternion[1].clone(),
        quaternion[2].clone(),
    ];
    let first = cross3(axis.clone(), vector.clone());
    let second = cross3(axis, first.clone());
    add3(
        vector,
        add3(
            scale3(first, S::constant(2.0) * quaternion[3].clone()),
            scale3(second, S::constant(2.0)),
        ),
    )
}

fn quaternion_mul<S: DifferentiableScalar>(left: [S; 4], right: [S; 4]) -> [S; 4] {
    [
        left[3].clone() * right[0].clone()
            + left[0].clone() * right[3].clone()
            + left[1].clone() * right[2].clone()
            - left[2].clone() * right[1].clone(),
        left[3].clone() * right[1].clone() - left[0].clone() * right[2].clone()
            + left[1].clone() * right[3].clone()
            + left[2].clone() * right[0].clone(),
        left[3].clone() * right[2].clone() + left[0].clone() * right[1].clone()
            - left[1].clone() * right[0].clone()
            + left[2].clone() * right[3].clone(),
        left[3].clone() * right[3].clone()
            - left[0].clone() * right[0].clone()
            - left[1].clone() * right[1].clone()
            - left[2].clone() * right[2].clone(),
    ]
}

fn quaternion_normalize<S: DifferentiableScalar>(
    value: [S; 4],
    tolerance: f64,
) -> Result<[S; 4], String> {
    let norm = dot4(value.clone(), value.clone()).sqrt();
    if !norm.value().is_finite() || norm.value() <= tolerance {
        return Err("刚体旋转四元数无效".to_string());
    }
    Ok(array::from_fn(|index| value[index].clone() / norm.clone()))
}

fn quaternion_from_basis<S: DifferentiableScalar>(
    x: [S; 3],
    y: [S; 3],
    z: [S; 3],
    tolerance: f64,
) -> Result<[S; 4], String> {
    let trace = x[0].clone() + y[1].clone() + z[2].clone();
    let quaternion = if trace.value() > 0.0 {
        let scale = (trace + S::constant(1.0)).sqrt() * S::constant(2.0);
        [
            (y[2].clone() - z[1].clone()) / scale.clone(),
            (z[0].clone() - x[2].clone()) / scale.clone(),
            (x[1].clone() - y[0].clone()) / scale.clone(),
            scale * S::constant(0.25),
        ]
    } else if x[0].value() > y[1].value() && x[0].value() > z[2].value() {
        let scale = (S::constant(1.0) + x[0].clone() - y[1].clone() - z[2].clone()).sqrt()
            * S::constant(2.0);
        [
            scale.clone() * S::constant(0.25),
            (y[0].clone() + x[1].clone()) / scale.clone(),
            (z[0].clone() + x[2].clone()) / scale.clone(),
            (y[2].clone() - z[1].clone()) / scale,
        ]
    } else if y[1].value() > z[2].value() {
        let scale = (S::constant(1.0) + y[1].clone() - x[0].clone() - z[2].clone()).sqrt()
            * S::constant(2.0);
        [
            (y[0].clone() + x[1].clone()) / scale.clone(),
            scale.clone() * S::constant(0.25),
            (z[1].clone() + y[2].clone()) / scale.clone(),
            (z[0].clone() - x[2].clone()) / scale,
        ]
    } else {
        let scale = (S::constant(1.0) + z[2].clone() - x[0].clone() - y[1].clone()).sqrt()
            * S::constant(2.0);
        [
            (z[0].clone() + x[2].clone()) / scale.clone(),
            (z[1].clone() + y[2].clone()) / scale.clone(),
            scale.clone() * S::constant(0.25),
            (x[1].clone() - y[0].clone()) / scale,
        ]
    };
    quaternion_normalize(quaternion, tolerance)
}

fn rotation_vector<S: DifferentiableScalar>(
    expected: [S; 4],
    actual: [S; 4],
    tolerance: f64,
) -> Result<[S; 3], String> {
    let expected = quaternion_normalize(expected, tolerance)?;
    let actual = quaternion_normalize(actual, tolerance)?;
    let inverse_expected = [
        -expected[0].clone(),
        -expected[1].clone(),
        -expected[2].clone(),
        expected[3].clone(),
    ];
    let mut delta = quaternion_normalize(quaternion_mul(inverse_expected, actual), tolerance)?;
    if delta[3].value() < 0.0 {
        delta = delta.map(|value| -value);
    }
    let length = (delta[0].clone() * delta[0].clone()
        + delta[1].clone() * delta[1].clone()
        + delta[2].clone() * delta[2].clone())
    .sqrt();
    if length.value() <= tolerance {
        return Ok(array::from_fn(|_| S::constant(0.0)));
    }
    let angle = length.clone().atan2(delta[3].clone()) * S::constant(2.0);
    Ok(array::from_fn(|index| {
        delta[index].clone() * angle.clone() / length.clone()
    }))
}

fn normalize3<S: DifferentiableScalar>(value: [S; 3], tolerance: f64) -> Result<[S; 3], String> {
    let norm = dot3(value.clone(), value.clone()).sqrt();
    if !norm.value().is_finite() || norm.value() <= tolerance {
        return Err("关节坐标架轴向量无效".to_string());
    }
    Ok(array::from_fn(|index| value[index].clone() / norm.clone()))
}

fn dot3<S: DifferentiableScalar>(left: [S; 3], right: [S; 3]) -> S {
    left[0].clone() * right[0].clone()
        + left[1].clone() * right[1].clone()
        + left[2].clone() * right[2].clone()
}
fn dot4<S: DifferentiableScalar>(left: [S; 4], right: [S; 4]) -> S {
    left[0].clone() * right[0].clone()
        + left[1].clone() * right[1].clone()
        + left[2].clone() * right[2].clone()
        + left[3].clone() * right[3].clone()
}
fn cross3<S: DifferentiableScalar>(left: [S; 3], right: [S; 3]) -> [S; 3] {
    [
        left[1].clone() * right[2].clone() - left[2].clone() * right[1].clone(),
        left[2].clone() * right[0].clone() - left[0].clone() * right[2].clone(),
        left[0].clone() * right[1].clone() - left[1].clone() * right[0].clone(),
    ]
}
fn add3<S: DifferentiableScalar>(left: [S; 3], right: [S; 3]) -> [S; 3] {
    array::from_fn(|index| left[index].clone() + right[index].clone())
}
fn sub3<S: DifferentiableScalar>(left: [S; 3], right: [S; 3]) -> [S; 3] {
    array::from_fn(|index| left[index].clone() - right[index].clone())
}
fn scale3<S: DifferentiableScalar>(value: [S; 3], scale: S) -> [S; 3] {
    array::from_fn(|index| value[index].clone() * scale.clone())
}
