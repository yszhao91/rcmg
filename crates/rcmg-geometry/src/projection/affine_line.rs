//! 原f32系数上的整段仿射参数关系；复用唯一Expansion64，不比较舍入求值点或引入容差。
use crate::plane_frame_relation::{PlaneFrameRelationError, same_oriented_plane_support_f32};
use rcmg_core::XYZ;
use rcmg_scalar::Expansion64;

/// 参数关系的输入错误；有限但非同一参数化属于Ok(false)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarLineRelationError {
    /// 框架、UV或三维线含非有限原系数。
    NonFinite,
    /// 原平面两轴精确相关，不能确定原生二维域。
    DegenerateFrame,
    /// UV方向为零或原三维线两端重合，不能确定一维参数方向。
    DegenerateLine,
}

/// 验证`O+U*(uv_origin.x+uv_direction.x*t)+V*(uv_origin.y+uv_direction.y*t)`
/// 与`start+(end-start)*t`的常数/一次系数逐项精确相等，覆盖所有实数t。
/// 输入按原f32二进制实数解释；不认证裁剪、拓扑身份、TRS、像素或遮挡。
/// 有限f32最高二次乘积指数不会溢出/下溢f64展开式；不得泛化成任意f64输入。
pub fn planar_line_parameterization_matches_f32(
    frame: [XYZ<f32>; 3],
    uv: [[f32; 2]; 2],
    line: [XYZ<f32>; 2],
) -> Result<bool, PlanarLineRelationError> {
    if frame
        .iter()
        .chain(&line)
        .any(|p| ![p.x, p.y, p.z].into_iter().all(f32::is_finite))
        || uv.into_iter().flatten().any(|v| !v.is_finite())
    {
        return Err(PlanarLineRelationError::NonFinite);
    }
    match same_oriented_plane_support_f32(frame, frame) {
        Ok(true) => {}
        Ok(false) | Err(PlaneFrameRelationError::Degenerate) => {
            return Err(PlanarLineRelationError::DegenerateFrame);
        }
        Err(PlaneFrameRelationError::NonFinite) => return Err(PlanarLineRelationError::NonFinite),
    }
    if uv[1] == [0.; 2] || line[0] == line[1] {
        return Err(PlanarLineRelationError::DegenerateLine);
    }
    let frame = frame.map(|p| [p.x, p.y, p.z].map(f64::from));
    let line = line.map(|p| [p.x, p.y, p.z].map(f64::from));
    let scalar = |v: f32| Expansion64::scalar(f64::from(v));
    for axis in 0..3 {
        let u = Expansion64::scalar(frame[1][axis]);
        let v = Expansion64::scalar(frame[2][axis]);
        let origin = Expansion64::scalar(frame[0][axis])
            .add(&u.mul(&scalar(uv[0][0])))
            .add(&v.mul(&scalar(uv[0][1])));
        let direction = u.mul(&scalar(uv[1][0])).add(&v.mul(&scalar(uv[1][1])));
        if origin.sub(&Expansion64::scalar(line[0][axis])).sign() != 0
            || direction
                .sub(&Expansion64::difference(line[1][axis], line[0][axis]))
                .sign()
                != 0
        {
            return Ok(false);
        }
    }
    Ok(true)
}
#[cfg(test)]
mod tests;
