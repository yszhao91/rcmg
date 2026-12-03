//! 闭合多边形圆角。

use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::{FilletError, FilletParams, fillet_edge};

/// 对闭合多边形的全部顶点应用同一圆角参数。
pub fn fillet_polygon(
    vertices: &[XYZ<f32>],
    params: &FilletParams,
) -> Result<Vec<XYZ<f32>>, FilletError> {
    if vertices.len() < 3 {
        return Err(FilletError::InvalidGeometry);
    }

    let mut output = Vec::new();
    for index in 0..vertices.len() {
        let profile = fillet_edge(
            vertices[(index + vertices.len() - 1) % vertices.len()],
            vertices[index],
            vertices[(index + 1) % vertices.len()],
            params,
        )?;
        output.extend(profile[1..profile.len() - 1].iter().copied());
    }
    Ok(output)
}
