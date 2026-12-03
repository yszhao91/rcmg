//! 变换只使用既有矩阵类型；在公开 f32 边界验证可表达性。
use super::super::PointCloudError;
use rcmg_core::{FloatScalar, Mat3, Mat4, XYZ, XYZW};

pub(super) fn transform_point<T: FloatScalar>(transform: &Mat4<T>, point: XYZ<T>) -> XYZ<T> {
    XYZ::new(
        transform.x_axis.x * point.x
            + transform.y_axis.x * point.y
            + transform.z_axis.x * point.z
            + transform.w_axis.x,
        transform.x_axis.y * point.x
            + transform.y_axis.y * point.y
            + transform.z_axis.y * point.z
            + transform.w_axis.y,
        transform.x_axis.z * point.x
            + transform.y_axis.z * point.y
            + transform.z_axis.z * point.z
            + transform.w_axis.z,
    )
}

pub(super) fn from_rotation_translation(rotation: Mat3<f64>, translation: XYZ<f64>) -> Mat4<f64> {
    let column = |p: XYZ<f64>| XYZW::new(p.x, p.y, p.z, 0.0);
    Mat4::from_cols(
        column(rotation.x_axis),
        column(rotation.y_axis),
        column(rotation.z_axis),
        XYZW::new(translation.x, translation.y, translation.z, 1.0),
    )
}

pub(super) fn narrow(transform: Mat4<f64>) -> Result<Mat4<f32>, PointCloudError> {
    let axes = [
        transform.x_axis,
        transform.y_axis,
        transform.z_axis,
        transform.w_axis,
    ];
    if axes
        .iter()
        .flat_map(|p| [p.x, p.y, p.z, p.w])
        .any(|v| !(v as f32).is_finite())
    {
        return Err(PointCloudError::NumericalFailure);
    }
    let [x, y, z, w] = axes.map(|p| XYZW::new(p.x as f32, p.y as f32, p.z as f32, p.w as f32));
    Ok(Mat4::from_cols(x, y, z, w))
}

pub(super) fn promote(transform: Mat4<f32>) -> Mat4<f64> {
    let [x, y, z, w] = [
        transform.x_axis,
        transform.y_axis,
        transform.z_axis,
        transform.w_axis,
    ]
    .map(|p| {
        XYZW::new(
            f64::from(p.x),
            f64::from(p.y),
            f64::from(p.z),
            f64::from(p.w),
        )
    });
    Mat4::from_cols(x, y, z, w)
}
