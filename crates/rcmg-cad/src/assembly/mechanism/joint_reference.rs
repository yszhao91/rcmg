//! 从当前组件位姿捕获运动副广义坐标。

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec::Vec,
};

use super::{
    ComponentPose, Joint, JointFrame, JointKind, MechanismError, NativeJointRelationKind,
    kinematics, nonlinear,
};

/// 单关节参考捕获的数值结果，坐标顺序遵循对应 `JointKind`。
#[derive(Debug, Clone, PartialEq)]
pub struct JointCoordinateCapture {
    /// 按运动副坐标顺序捕获的数值。
    pub values: Vec<f64>,
    /// 非线性求解执行的迭代次数。
    pub iterations: usize,
    /// 捕获求解是否达到给定容差。
    pub converged: bool,
    /// 捕获结果的最大闭合残差。
    pub maximum_residual: f64,
}

/// 使用统一闭合残差和非线性最小二乘反求当前运动副坐标。
pub fn capture_joint_coordinates(
    mut parent: ComponentPose,
    mut child: ComponentPose,
    parent_frame: JointFrame,
    child_frame: JointFrame,
    kind: NativeJointRelationKind,
    tolerance: f64,
    max_iterations: usize,
) -> Result<JointCoordinateCapture, MechanismError> {
    parent.fixed = true;
    child.fixed = true;
    let (joint_kind, coordinate_ids) = definition(kind);
    let joint = Joint {
        id: "reference_capture".into(),
        name: "reference_capture".into(),
        parent: parent_frame,
        child: child_frame,
        kind: joint_kind,
        enabled: true,
    };
    let indices = coordinate_ids
        .iter()
        .enumerate()
        .map(|(index, id)| (id.clone(), index))
        .collect::<BTreeMap<_, _>>();
    let components = [parent, child];
    let joints = [joint];
    let residual = |values: &[f64]| {
        kinematics::closure_residuals(&components, &joints, values, &indices, tolerance)
            .map_err(MechanismError::InvalidDefinition)
            .map_err(|error| error.to_string())
    };
    if coordinate_ids.is_empty() {
        let values = Vec::new();
        let residuals = residual(&values).map_err(MechanismError::InvalidDefinition)?;
        let maximum_residual = maximum(&residuals);
        return Ok(JointCoordinateCapture {
            values,
            iterations: 0,
            converged: maximum_residual <= tolerance,
            maximum_residual,
        });
    }
    let initial = alloc::vec![0.0; coordinate_ids.len()];
    let outcome = nonlinear::solve(
        &initial,
        tolerance,
        max_iterations,
        residual,
        |values, base| nonlinear::jacobian(values, base, &residual),
    )
    .map_err(MechanismError::InvalidDefinition)?;
    let residuals = residual(&outcome.values).map_err(MechanismError::InvalidDefinition)?;
    Ok(JointCoordinateCapture {
        maximum_residual: maximum(&residuals),
        values: outcome.values,
        iterations: outcome.iterations,
        converged: outcome.converged,
    })
}

fn definition(kind: NativeJointRelationKind) -> (JointKind, Vec<String>) {
    let ids = |values: &[&str]| {
        values
            .iter()
            .map(|value| (*value).into())
            .collect::<Vec<_>>()
    };
    match kind {
        NativeJointRelationKind::Fixed => (JointKind::Fixed, Vec::new()),
        NativeJointRelationKind::Revolute => (
            JointKind::Revolute {
                angle: "angle".into(),
            },
            ids(&["angle"]),
        ),
        NativeJointRelationKind::Prismatic => (
            JointKind::Prismatic {
                displacement: "displacement".into(),
            },
            ids(&["displacement"]),
        ),
        NativeJointRelationKind::Cylindrical => (
            JointKind::Cylindrical {
                angle: "angle".into(),
                displacement: "displacement".into(),
            },
            ids(&["angle", "displacement"]),
        ),
        NativeJointRelationKind::Planar => (
            JointKind::Planar {
                x: "x".into(),
                y: "y".into(),
                angle: "angle".into(),
            },
            ids(&["x", "y", "angle"]),
        ),
        NativeJointRelationKind::Spherical => (
            JointKind::Spherical {
                rx: "rx".into(),
                ry: "ry".into(),
                rz: "rz".into(),
            },
            ids(&["rx", "ry", "rz"]),
        ),
        NativeJointRelationKind::Universal => (
            JointKind::Universal {
                input_angle: "input_angle".into(),
                output_angle: "output_angle".into(),
            },
            ids(&["input_angle", "output_angle"]),
        ),
        NativeJointRelationKind::Helical => (
            JointKind::Helical {
                angle: "angle".into(),
                displacement: "displacement".into(),
            },
            ids(&["angle", "displacement"]),
        ),
    }
}

fn maximum(values: &[f64]) -> f64 {
    values.iter().map(|value| value.abs()).fold(0.0, f64::max)
}
