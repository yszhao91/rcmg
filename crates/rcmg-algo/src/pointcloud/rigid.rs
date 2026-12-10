//! 原矩阵类型之间的精度/齐次坐标边界，不另实现矩阵乘法或旋转。
use super::PointCloudError;
use rcmg_core::{FloatScalar, Mat3, Mat4, XYZ, XYZW};

pub(super) fn transform_point<T: FloatScalar>(m: &Mat4<T>, p: XYZ<T>) -> XYZ<T> {
    let q = *m * XYZW::new(p.x, p.y, p.z, T::ONE);
    XYZ::new(q.x, q.y, q.z)
}
pub(super) fn from_rotation_translation(r: Mat3<f64>, t: XYZ<f64>) -> Mat4<f64> {
    let column = |p: XYZ<f64>| XYZW::new(p.x, p.y, p.z, 0.);
    Mat4::from_cols(
        column(r.x_axis),
        column(r.y_axis),
        column(r.z_axis),
        XYZW::new(t.x, t.y, t.z, 1.),
    )
}
pub(super) fn promote<T: FloatScalar + Into<f64>>(m: Mat4<T>) -> Mat4<f64> {
    let [x, y, z, w] = [m.x_axis, m.y_axis, m.z_axis, m.w_axis]
        .map(|p| XYZW::new(p.x.into(), p.y.into(), p.z.into(), p.w.into()));
    Mat4::from_cols(x, y, z, w)
}
pub(super) fn cast_output<T: FloatScalar + Into<f64>>(
    m: Mat4<f64>,
) -> Result<Mat4<T>, PointCloudError> {
    let axes = [m.x_axis, m.y_axis, m.z_axis, m.w_axis].map(|p| {
        XYZW::new(
            T::from_f64(p.x),
            T::from_f64(p.y),
            T::from_f64(p.z),
            T::from_f64(p.w),
        )
    });
    if axes
        .iter()
        .flat_map(|p| [p.x, p.y, p.z, p.w])
        .any(|v| !Into::<f64>::into(v).is_finite())
    {
        return Err(PointCloudError::NumericalFailure);
    }
    let [x, y, z, w] = axes;
    Ok(Mat4::from_cols(x, y, z, w))
}
pub(super) fn validate_rigid(m: &Mat4<f64>, epsilon: f64) -> Result<(), PointCloudError> {
    let axes = [m.x_axis, m.y_axis, m.z_axis, m.w_axis];
    if axes
        .iter()
        .flat_map(|p| [p.x, p.y, p.z, p.w])
        .any(|v| !v.is_finite())
        || [m.x_axis.w, m.y_axis.w, m.z_axis.w, m.w_axis.w] != [0., 0., 0., 1.]
    {
        return Err(PointCloudError::InvalidTransform);
    }
    let [x, y, z] = [m.x_axis, m.y_axis, m.z_axis].map(|p| XYZ::new(p.x, p.y, p.z));
    let r = Mat3::from_cols(x, y, z);
    let tolerance = 64. * epsilon;
    if [
        x.dot(x) - 1.,
        y.dot(y) - 1.,
        z.dot(z) - 1.,
        x.dot(y),
        x.dot(z),
        y.dot(z),
        r.determinant() - 1.,
    ]
    .iter()
    .any(|x| x.abs() > tolerance)
    {
        return Err(PointCloudError::InvalidTransform);
    }
    Ok(())
}
