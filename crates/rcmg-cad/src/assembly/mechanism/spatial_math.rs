//! 机构学内部使用的三维空间代数原语。
//!
//! 本模块是刚体质量、空间载荷和动力响应的唯一浮点三维运算所有者。

pub(super) fn add(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    core::array::from_fn(|index| left[index] + right[index])
}

pub(super) fn subtract(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    core::array::from_fn(|index| left[index] - right[index])
}

pub(super) fn scale(value: [f64; 3], factor: f64) -> [f64; 3] {
    value.map(|component| component * factor)
}

pub(super) fn dot(left: [f64; 3], right: [f64; 3]) -> f64 {
    (0..3).map(|index| left[index] * right[index]).sum()
}

pub(super) fn cross(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    [
        left[1] * right[2] - left[2] * right[1],
        left[2] * right[0] - left[0] * right[2],
        left[0] * right[1] - left[1] * right[0],
    ]
}

pub(super) fn rotation_matrix(value: [f64; 4]) -> [f64; 9] {
    let [x, y, z, w] = value;
    [
        1.0-2.0*(y*y+z*z), 2.0*(x*y-z*w), 2.0*(x*z+y*w),
        2.0*(x*y+z*w), 1.0-2.0*(x*x+z*z), 2.0*(y*z-x*w),
        2.0*(x*z-y*w), 2.0*(y*z+x*w), 1.0-2.0*(x*x+y*y),
    ]
}

pub(super) fn rotate(rotation: [f64; 4], point: [f64; 3]) -> [f64; 3] {
    let matrix = rotation_matrix(rotation);
    core::array::from_fn(|row| {
        (0..3).map(|column| matrix[row * 3 + column] * point[column]).sum()
    })
}

pub(super) fn rotate_tensor(tensor: [f64; 9], quaternion: [f64; 4]) -> [f64; 9] {
    let rotation = rotation_matrix(quaternion);
    core::array::from_fn(|index| {
        let row = index / 3;
        let column = index % 3;
        (0..3).flat_map(|first| (0..3).map(move |second| {
            rotation[row * 3 + first] * tensor[first * 3 + second]
                * rotation[column * 3 + second]
        })).sum()
    })
}

pub(super) fn tensor_vector(tensor: [f64; 9], vector: [f64; 3]) -> [f64; 3] {
    core::array::from_fn(|row| {
        (0..3).map(|column| tensor[row * 3 + column] * vector[column]).sum()
    })
}
