//! 空间折线等截面扫掠。领域层仅装配精确面及拓扑，不从显示网格反推实体。
mod assembly;
mod limits;
mod patch;
mod plan;
mod profile;

use super::{ExactSweepResult, SweptElement, source};
use alloc::{format, vec::Vec};
use rcmg_core::{XY, XYZ};
use rcmg_curve::offset::stroke::OffsetJoin;
use rcmg_geometry::Polygon2;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, FaceId, OrientedEdge, SurfaceGeometry, VertexId,
};

/// 逐折点选择偏移连接或相切中心线弯道。
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    feature = "std",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case", deny_unknown_fields)
)]
pub enum SweepCorner {
    /// 保留折点。凸侧应用偏移连接，凹侧求交；圆角绕原折点旋转。
    Join(OffsetJoin),
    /// 两侧直线各裁去 R tan(θ/2)，再绕弯道圆心转动整个截面。
    Fillet {
        /// 路径中心线半径（m），须大于向圆心侧的最大截面偏距。
        radius_m: f64,
    },
}

/// 开放空间折线扫掠输入。借用数据仅在调用期间有效。
pub struct ExactPolylineSweepRequest<'a> {
    /// 以线路中心为原点的局部截面（m），首环为外环，随后为孔。直边且不重复首点。
    pub profile: &'a [Polygon2<f64>],
    /// 有序路径点（m），相邻点不得重合，不接受返折和闭合。
    pub path_m: &'a [XYZ<f64>],
    /// 第一站横向参考轴（无量纲），投影至法平面后归一。Y 取切向叉乘 X。
    pub profile_x: XYZ<f64>,
    /// 全程一种或为每个内点提供一种接法，依输入顺序。
    pub corners: &'a [SweepCorner],
    /// 路径稳定来源标识，用于输出拓扑命名。
    pub path_source: &'a str,
    /// 几何容差（m，至少 1e-9），转入现有 f32 拓扑无法满足时失败。
    pub tolerance_m: f64,
}

type ResultOf<T> = Result<T, &'static str>;
type Point = XYZ<f64>;
type Local = XY<f64>;
type P = XYZ<f32>;

/// 沿任意方向的开放空间折线构造单个带通孔的解析 B-Rep。
/// 直段与切角用平面，圆角与弯道用旋转面。支持非共面连续拐点和逐点混用策略。
/// 每次至多 2048 个路径点、100000 个展开截面顶点、400 万次远段投影检查。
/// 非局部包络无法证明分离时保守拒绝。超限、折返或内轨倒退时无部分输出。
pub fn sweep_exact_polyline(request: ExactPolylineSweepRequest<'_>) -> ResultOf<ExactSweepResult> {
    let plan = plan::plan(&request)?;
    let section = profile::prepare(request.profile, &plan, request.tolerance_m)?;
    let pieces = plan::evaluate(&request, &plan, &section)?;
    limits::separate(&pieces, request.tolerance_m)?;
    assembly::build(&request, &section, &pieces)
}

fn narrow(p: Point, tol: f64) -> ResultOf<P> {
    let q = P::new(p.x as f32, p.y as f32, p.z as f32);
    let delta = p - Point::new(q.x.into(), q.y.into(), q.z.into());
    if !delta.length().is_finite() || delta.length() > tol {
        return Err("空间折线坐标超出 B-Rep 精度，请移至局部坐标系");
    }
    Ok(q)
}
