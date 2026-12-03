//! 抽壳内部向量运算。

use rcmg_core::{FloatScalar, XYZ};

pub(super) fn dot<T: FloatScalar>(a: XYZ<T>, b: XYZ<T>) -> T {
    a.x * b.x + a.y * b.y + a.z * b.z
}

pub(super) fn cross<T: FloatScalar>(a: XYZ<T>, b: XYZ<T>) -> XYZ<T> {
    XYZ {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

pub(super) fn length<T: FloatScalar>(vector: XYZ<T>) -> T {
    dot(vector, vector).sqrt()
}

pub(super) fn normalize<T: FloatScalar>(vector: XYZ<T>) -> Option<XYZ<T>> {
    let norm = length(vector);
    (norm > T::ZERO).then(|| vector / norm)
}

pub(super) fn zero<T: FloatScalar>() -> XYZ<T> {
    XYZ { x: T::ZERO, y: T::ZERO, z: T::ZERO }
}
