//! 单角点倒角轮廓构造。

use alloc::vec::Vec;
use rcmg_core::{RcmgError, Result, XYZ};

use super::frame::{CornerFrame, cross, normalize};
use super::model::ChamferParams;

/// 在前驱点、角点和后继点定义的三维局部平面内构造倒角。
pub fn chamfer_edge(
    previous: XYZ<f32>,
    corner: XYZ<f32>,
    next: XYZ<f32>,
    params: &ChamferParams,
) -> Result<Vec<XYZ<f32>>> {
    let resolved = params.resolve()?;
    let frame = CornerFrame::new(previous, corner, next)?;
    if resolved.first_distance >= frame.incoming_length
        || resolved.second_distance >= frame.outgoing_length
    {
        return Err(RcmgError::InvalidGeometry("倒角距离超出相邻边范围".into()));
    }

    let mut start = frame.corner - frame.incoming * resolved.first_distance;
    let mut end = frame.corner + frame.outgoing * resolved.second_distance;
    if resolved.offset != 0.0 {
        let line_direction = normalize(end - start)
            .ok_or_else(|| RcmgError::InvalidGeometry("倒角线发生退化".into()))?;
        let line_normal = normalize(cross(frame.plane_normal, line_direction))
            .ok_or_else(|| RcmgError::InvalidGeometry("倒角偏移方向不确定".into()))?;
        start += line_normal * resolved.offset;
        end += line_normal * resolved.offset;
    }

    let mut output = Vec::with_capacity(params.segments + 3);
    output.push(frame.previous);
    for index in 0..=params.segments {
        let parameter = index as f32 / params.segments as f32;
        output.push(start + (end - start) * parameter);
    }
    output.push(frame.next);
    Ok(output)
}
