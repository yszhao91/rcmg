//! 圆角轮廓使用的局部三维向量运算。

use rcmg_core::XYZ;

pub(super) const VECTOR_EPSILON: f32 = 1.0e-6;

pub(super) fn dot(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

pub(super) fn cross(a: XYZ<f32>, b: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

pub(super) fn length(v: XYZ<f32>) -> f32 {
    dot(v, v).sqrt()
}

pub(super) fn normalize(v: XYZ<f32>) -> XYZ<f32> {
    let norm = length(v);
    if norm > VECTOR_EPSILON { v * (1.0 / norm) } else { v }
}

pub(super) fn is_finite(point: XYZ<f32>) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

pub(super) fn rotate_around_axis(
    vector: XYZ<f32>,
    axis: XYZ<f32>,
    angle: f32,
) -> XYZ<f32> {
    let cosine = angle.cos();
    let sine = angle.sin();
    vector * cosine
        + cross(axis, vector) * sine
        + axis * dot(axis, vector) * (1.0 - cosine)
}
