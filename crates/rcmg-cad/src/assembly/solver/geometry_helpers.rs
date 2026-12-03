//! 装配求解共享的纯几何旋转辅助。

use rcmg_core::{Quat, XYZ};

pub(super) fn direction_rotation(from: XYZ<f32>, to: XYZ<f32>, factor: f32) -> Quat<f32> {
    let from = from.normalize();
    let to = to.normalize();
    let dot = from.dot(to).clamp(-1.0, 1.0);
    let angle = dot.acos();
    if angle <= 1.0e-7 {
        return Quat::identity();
    }
    let cross = from.cross(to);
    let axis = if cross.length() > 1.0e-7 {
        cross.normalize()
    } else {
        let seed = if from.x.abs() < 0.8 {
            XYZ::new(1.0, 0.0, 0.0)
        } else {
            XYZ::new(0.0, 1.0, 0.0)
        };
        from.cross(seed).normalize()
    };
    Quat::from_axis_angle(axis, angle * factor)
}
