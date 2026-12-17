//! 开放平面折线的等截面扫掠。偏距连接归 Curve，净环归 Topo，封口归 Mesh。
mod section;
pub(crate) use section::normalized;
mod stations;

use super::SweepResult;
use alloc::vec::Vec;
use rcmg_core::{XY, XYZ};
use rcmg_curve::offset::stroke::OffsetJoin;
use rcmg_geometry::Polygon2;

/// 离散扫掠失败时不返回部分实体。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinedSweepError {
    /// 非有限输入、零长段、折返、角点数量或参数不符。
    InvalidPath,
    /// 需要一块无接触、自交或嵌套岛的连通材料。
    InvalidProfile,
    /// 偏移轨道在直段上倒退、相交或自接触。
    OverlappingPath,
    /// 距离小于米制分辨率或当前数值域不可表示。
    NumericResolution,
    /// 输入、展开或拓扑工作量超限。
    BudgetExceeded,
}
impl core::fmt::Display for JoinedSweepError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "折线路径扫掠失败 {self:?}")
    }
}
#[cfg(feature = "std")]
impl std::error::Error for JoinedSweepError {}

const EPS_M: f64 = 1e-9;
const MAX_STATIONS_X_SECTION: usize = 1_000_000;

/// 沿 XZ 平面开放折线（m）扫掠直边截面，返回两端平封的焊接三角网格。
/// 截面首环为外环，其余为通孔，不重复首点。局部 x 沿路径右法向，y 沿世界 +Y，
/// 正反绕序均可。joins 传一种全程样式或按内点依次指定。Round 绕原折点转动
/// 各凸侧轨道，最外轨弦高不超过 arc_tolerance_m（m），凹侧求交，不改变路线。
/// Miter 超限转 Square。拒绝包络自交，不做裁剪并集或解析 B-Rep 修复。
/// 拓扑分辨率 1e-9 m，截面和路径各至多 10 万点，展开站数乘截面点数至多 100 万。
pub fn sweep_polyline_region(
    profile: &[Polygon2<f64>],
    path_m: &[XY<f64>],
    joins: &[OffsetJoin],
    arc_tolerance_m: f64,
) -> Result<SweepResult<f64>, JoinedSweepError> {
    let section = section::Section::new(profile)?;
    let stations = stations::build(path_m, joins, arc_tolerance_m, &section)?;
    let mut mesh = SweepResult {
        vertices: Vec::new(),
        indices: Vec::new(),
    };
    let mut prev = Vec::new();
    for (index, station) in stations.iter().enumerate() {
        let mut next = Vec::with_capacity(section.points.len());
        for (i, p) in section.points.iter().enumerate() {
            let xz = station.at(p.x);
            let point = XYZ::new(xz.x, p.y, xz.y);
            // 内侧交点及轴线固定。扇区只展开凸侧，相邻条带共用顶点。
            if index > 0
                && stations[index - 1].origin == station.origin
                && stations[index - 1].at(p.x) == xz
            {
                next.push(prev[i]);
            } else {
                if !point.x.is_finite() || !point.z.is_finite() {
                    return Err(JoinedSweepError::NumericResolution);
                }
                next.push(mesh.vertices.len());
                mesh.vertices.push(point);
            }
        }
        if index == 0 {
            for &[a, b, c] in &section.cap {
                mesh.indices.extend([a, c, b]);
            }
        } else {
            for &[i, j] in &section.edges {
                let [a, b, c, d] = [prev[i], prev[j], next[i], next[j]];
                if a != c {
                    mesh.indices.extend([a, b, c]);
                }
                if b != d {
                    mesh.indices.extend([b, d, c]);
                }
            }
        }
        prev = next;
    }
    for triangle in section.cap {
        mesh.indices.extend(triangle.map(|i| prev[i]));
    }
    for tri in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| mesh.vertices[i]);
        let area2 = (b - a).cross(c - a).length_squared();
        if !area2.is_finite() || area2 <= 0. {
            return Err(JoinedSweepError::NumericResolution);
        }
    }
    Ok(mesh)
}
