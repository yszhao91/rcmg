//! 扫掠律与局部截面的同一正交/相似变换。
use super::{ExactGeometryTransform, transform_curve};
use crate::{ExactOrthogonalTransform, ExactOrthogonalTransformError};
use alloc::boxed::Box;
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, SweepLaw};
pub(super) fn transform_sweep_law(
    law: &SweepLaw,
    t: ExactGeometryTransform,
) -> Result<SweepLaw, ExactOrthogonalTransformError> {
    Ok(SweepLaw {
        path: Box::new(transform_curve(law.path.as_ref(), t)?),
        path_parameter_range: law.path_parameter_range,
        initial_x_axis: t.direction(law.initial_x_axis),
        twist_radians: law.twist_radians * t.handedness(),
        start_scale: law.start_scale,
        end_scale: law.end_scale,
    })
}
pub(super) fn transform_sweep_profile(
    value: &CurveGeometry,
    t: ExactGeometryTransform,
) -> Result<CurveGeometry, ExactOrthogonalTransformError> {
    let local = ExactOrthogonalTransform::new(
        [[1.0, 0.0, 0.0], [0.0, t.handedness(), 0.0], [0.0, 0.0, 1.0]],
        XYZ::new(0.0, 0.0, 0.0),
    )?;
    transform_curve(value, ExactGeometryTransform::new(local, t.scale))
}
pub(super) fn sweep_point(v: XYZ<f32>, t: ExactGeometryTransform) -> XYZ<f32> {
    XYZ::new(v.x * t.scale, v.y * t.scale * t.handedness(), v.z * t.scale)
}
