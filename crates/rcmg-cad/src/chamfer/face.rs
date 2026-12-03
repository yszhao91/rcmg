//! 闭合面轮廓倒角。

use alloc::vec::Vec;
use rcmg_core::{RcmgError, Result, XYZ};

use super::{ChamferParams, chamfer_edge};

/// 对闭合面轮廓的每个顶点执行倒角。
pub fn face_chamfer(
    face_vertices: &[XYZ<f32>],
    params: &ChamferParams,
) -> Result<Vec<XYZ<f32>>> {
    if face_vertices.len() < 3 {
        return Err(RcmgError::InvalidInput("面轮廓至少需要三个顶点".into()));
    }
    let mut output = Vec::new();
    for index in 0..face_vertices.len() {
        let profile = chamfer_edge(
            face_vertices[(index + face_vertices.len() - 1) % face_vertices.len()],
            face_vertices[index],
            face_vertices[(index + 1) % face_vertices.len()],
            params,
        )?;
        output.extend(profile[1..profile.len() - 1].iter().copied());
    }
    Ok(output)
}
