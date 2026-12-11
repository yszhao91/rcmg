//! Mesh有向面的Newell平均法向；原三角化与顶点位移共用，不等同认证平面/曲面求解。
use core::fmt;
use rcmg_core::{XYZ, reduction::sum};

/// 多边形法向估计失败，不将无方向结果当作零单位向量。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshNormalError {
    /// 不足三个输入顶点。
    InsufficientVertices,
    /// 输入含NaN或无穷。
    NonFiniteInput,
    /// 局部坐标差或运算无法用f64表示。
    NumericRange,
    /// 计算的有向面积向量为零，不能取得单位方向；不是精确退化证书。
    ZeroAreaEstimate,
}
impl fmt::Display for MeshNormalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "多边形法向估计失败：{self:?}")
    }
}
impl core::error::Error for MeshNormalError {}

/// 原点序的Newell单位法向估计；输入同一坐标系/长度单位（Xor为m），输出无量纲。
///
/// 不修改/焊接输入，非平面环给出有向面积的平均方向，不声称平面或材料有效性。
/// 以首点为局部原点并消除尺度，复用Core补偿和/检查归一化；O(n)、无分配。
/// 本函数不检测自交，不给近退化环的精确符号或连续误差证书；CAD材料判定仍归认证Geometry/Topo。
pub fn polygon_unit_normal(points: &[[f64; 3]]) -> Result<[f64; 3], MeshNormalError> {
    if points.len() < 3 {
        return Err(MeshNormalError::InsufficientVertices);
    }
    let origin = points[0];
    let mut scale = 0_f64;
    for p in points {
        if p.iter().any(|v| !v.is_finite()) {
            return Err(MeshNormalError::NonFiniteInput);
        }
        for axis in 0..3 {
            let delta = p[axis] - origin[axis];
            if !delta.is_finite() {
                return Err(MeshNormalError::NumericRange);
            }
            scale = scale.max(delta.abs());
        }
    }
    if scale == 0. {
        return Err(MeshNormalError::ZeroAreaEstimate);
    }
    let components = core::array::from_fn(|axis| {
        let i = (axis + 1) % 3;
        let j = (axis + 2) % 3;
        sum(points
            .iter()
            .zip(points.iter().cycle().skip(1))
            .map(|(a, b)| {
                let ai = (a[i] - origin[i]) / scale;
                let bi = (b[i] - origin[i]) / scale;
                let aj = (a[j] - origin[j]) / scale;
                let bj = (b[j] - origin[j]) / scale;
                (ai - bi) * (aj + bj)
            }))
    });
    let [x, y, z] = components;
    let unit = XYZ::new(x, y, z)
        .try_normalize()
        .ok_or(MeshNormalError::ZeroAreaEstimate)?;
    Ok([unit.x, unit.y, unit.z])
}
