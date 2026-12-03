//! 配合参考坐标与运动相位的统一计算。

use core::fmt;
use rcmg_core::XYZ;
use rcmg_geometry::CoordinateSystem;

use super::{
    AdvancedMate, MateConstraint, MateReferenceState, MateType, MechanicalMate, StandardMate,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// 配合参考状态捕获或求值错误。
pub struct MateReferenceError(pub &'static str);

impl fmt::Display for MateReferenceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

impl std::error::Error for MateReferenceError {}

impl MateReferenceState {
    /// 从创建配合时的组件位姿捕获参考坐标架与标量相位。
    pub(crate) fn capture(
        mate: &MateConstraint,
        frames: &[CoordinateSystem],
    ) -> Result<Self, MateReferenceError> {
        if frames.len() != mate.entities.len() {
            return Err(MateReferenceError("配合实体与参考位姿数量不一致"));
        }
        let mut state = Self::default();
        if matches!(
            &mate.mate_type,
            MateType::Standard(StandardMate::Lock | StandardMate::Fixed)
        ) {
            let [first, second, ..] = frames else {
                return Err(MateReferenceError("锁定配合至少需要两个参考位姿"));
            };
            state.relative_frame = Some(relative_frame(*first, *second));
        }
        state.scalar_offset = evaluate_mate_scalar_relation(&mate.mate_type, frames)?;
        Ok(state)
    }
}

/// 计算需要保存参考零点的标量运动关系。
pub fn evaluate_mate_scalar_relation(
    mate_type: &MateType,
    frames: &[CoordinateSystem],
) -> Result<Option<f32>, MateReferenceError> {
    let [first, second, ..] = frames else {
        return Err(MateReferenceError("标量运动关系至少需要两个组件位姿"));
    };
    let value = match mate_type {
        MateType::Advanced(AdvancedMate::LinearCoupler { ratio }) => {
            finite(*ratio, "线性耦合比必须为有限数值")?;
            first.origin.dot(normalized(first.x_axis)?)
                - *ratio * second.origin.dot(normalized(second.x_axis)?)
        }
        MateType::Mechanical(MechanicalMate::Gear { ratio, reverse }) => {
            finite(*ratio, "齿轮传动比必须为有限数值")?;
            let sign = if *reverse { -1.0 } else { 1.0 };
            signed_axis_angle(*second, second.z_axis)?
                - sign * *ratio * signed_axis_angle(*first, first.z_axis)?
        }
        MateType::Mechanical(MechanicalMate::Screw { pitch, right_handed }) => {
            finite(*pitch, "螺距必须为有限数值")?;
            let axis = frames.get(2).map_or(first.x_axis, |frame| frame.z_axis);
            let axis = normalized(axis)?;
            let angle = signed_axis_angle(*second, axis)? - signed_axis_angle(*first, axis)?;
            let handedness = if *right_handed { 1.0 } else { -1.0 };
            (second.origin - first.origin).dot(axis)
                - handedness * angle * *pitch / (2.0 * core::f32::consts::PI)
        }
        MateType::Mechanical(MechanicalMate::RackPinion {
            pitch_diameter,
            reverse,
        }) => {
            finite(*pitch_diameter, "齿条齿轮节圆直径必须为有限数值")?;
            let sign = if *reverse { -1.0 } else { 1.0 };
            let displacement =
                (second.origin - first.origin).dot(normalized(second.x_axis)?);
            displacement
                - sign * 0.5 * *pitch_diameter * signed_axis_angle(*first, first.z_axis)?
        }
        _ => return Ok(None),
    };
    finite(value, "配合参考相位计算产生非有限数值")?;
    Ok(Some(value))
}

fn relative_frame(first: CoordinateSystem, second: CoordinateSystem) -> CoordinateSystem {
    let to_local = |value: XYZ<f32>| {
        XYZ::new(
            value.dot(first.x_axis),
            value.dot(first.y_axis),
            value.dot(first.z_axis),
        )
    };
    CoordinateSystem {
        origin: to_local(second.origin - first.origin),
        x_axis: to_local(second.x_axis),
        y_axis: to_local(second.y_axis),
        z_axis: to_local(second.z_axis),
    }
}

fn signed_axis_angle(
    frame: CoordinateSystem,
    axis: XYZ<f32>,
) -> Result<f32, MateReferenceError> {
    let axis = normalized(axis)?;
    let (u, v) = perpendicular_basis(axis)?;
    let projected = normalized(frame.x_axis - axis * frame.x_axis.dot(axis))?;
    Ok(projected.dot(v).atan2(projected.dot(u)))
}

fn perpendicular_basis(
    direction: XYZ<f32>,
) -> Result<(XYZ<f32>, XYZ<f32>), MateReferenceError> {
    let seed = if direction.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    let first = normalized(direction.cross(seed))?;
    Ok((first, normalized(direction.cross(first))?))
}

fn normalized(value: XYZ<f32>) -> Result<XYZ<f32>, MateReferenceError> {
    if !value.x.is_finite() || !value.y.is_finite() || !value.z.is_finite()
        || value.length() <= 1.0e-7
    {
        return Err(MateReferenceError("配合参考方向退化或包含非有限数值"));
    }
    Ok(value.normalize())
}

fn finite(value: f32, message: &'static str) -> Result<(), MateReferenceError> {
    value.is_finite().then_some(()).ok_or(MateReferenceError(message))
}
