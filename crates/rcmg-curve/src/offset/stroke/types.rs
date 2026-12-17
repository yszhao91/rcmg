use alloc::vec::Vec;
use rcmg_geometry::Polygon2;

/// 外角连接；内角重叠由同一材料域并集消解。
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case", deny_unknown_fields)
)]
pub enum OffsetJoin {
    /// 尖长/半宽比上限，有限且至少1；超限采用Square截角。
    Miter {
        /// 无量纲尖长比上限。
        limit: f64,
    },
    /// 连接两条等距边的端点。
    Bevel,
    /// 距原角半宽处、垂直角平分线的截角。
    Square,
    /// 按显式弦高离散的圆角，不是解析圆弧。
    Round,
}
/// 开放路径端帽；闭合笔划忽略端帽。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffsetCap {
    /// 不超出端点。
    Butt,
    /// 沿切线延长半宽。
    Square,
    /// 半圆。
    Round,
}
/// 笔划构造选项；坐标、半宽、弦高均使用m。
#[derive(Debug, Clone, Copy)]
pub struct StrokeOptions {
    /// 外角连接。
    pub join: OffsetJoin,
    /// 开放端帽。
    pub cap: OffsetCap,
    /// 圆弧离散的最大弦高，有限正值；不是固定分段数。
    pub arc_tolerance_m: f64,
    /// 单条输入路径顶点上限，包含重复点。
    pub max_input_vertices: usize,
    /// 累计构造顶点上限（含闭合辅助点），不是净边界顶点数。
    pub max_generated_vertices: usize,
    /// 输入扫描、边段/角点及生成顶点的累计工作上限。
    pub max_work: usize,
}
impl Default for StrokeOptions {
    fn default() -> Self {
        Self {
            join: OffsetJoin::Miter { limit: 2. },
            cap: OffsetCap::Butt,
            arc_tolerance_m: 1e-3,
            max_input_vertices: 100_000,
            max_generated_vertices: 100_000,
            max_work: 10_000_000,
        }
    }
}
/// 本次路径快照中的来源；连续重复点忽略但不重排原索引。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrokePieceSource {
    /// 原始起点下标；跳过连续重复点时属于实际非零段起点。
    Edge(usize),
    /// 原始拐点下标。
    Join(usize),
    /// 原始首/末有效端点下标。
    Cap(usize),
}
/// 有向生成轮廓；可自交或含负绕数补片，须按Positive裁剪，不是净材料。
#[derive(Debug, Clone, PartialEq)]
pub struct StrokePiece {
    /// 原生f64直边环，末点不重复首点。
    pub polygon: Polygon2<f64>,
    /// 与polygon.vertices等长，第i项属于i到(i+1)%n；区分原边/连接/端帽。
    pub sources: Vec<StrokePieceSource>,
}
/// 原子构造结果；最终材料并集由Topo负责。
#[derive(Debug, Clone, PartialEq)]
pub struct StrokeGeometry {
    /// 开放笔划一条、闭线笔划两条有向轮廓；单侧材料偏移为一条。
    pub pieces: Vec<StrokePiece>,
    /// 实际累计构造工作。
    pub work_units: usize,
}
/// 失败不返回部分生成片，也不修改输入。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrokeError {
    /// 非有限数据、非正半宽/弦高或非法尖长比。
    InvalidInput,
    /// 输入、生成容量或工作超限。
    BudgetExceeded,
    /// 所需几何在当前f64坐标域内不可表示。
    NumericResolution,
    /// 调用方取消。
    Cancelled,
}
impl core::fmt::Display for StrokeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "笔划构造失败: {self:?}")
    }
}
#[cfg(feature = "std")]
impl std::error::Error for StrokeError {}
