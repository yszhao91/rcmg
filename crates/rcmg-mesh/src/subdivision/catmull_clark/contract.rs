//! Catmull–Clark的索引多边形、预算和可审计错误合同。
use alloc::vec::Vec;
use core::fmt;

/// 位置与有向面环的原数据，默认f32，可承载f64；不自带流形/有效性证书。
/// 各操作按自身合同校验；不隐含UV、材质或另一分析网格作者。
#[derive(Debug, Clone, PartialEq)]
pub struct IndexedPolygonMesh<T = f32> {
    /// 有限的三维位置。
    pub vertices: Vec<[T; 3]>,
    /// 原面角顶点索引；细分等操作另要求至少三角、互异及相邻边反向。
    pub faces: Vec<Vec<usize>>,
}

/// 单次细分请求。
#[derive(Debug, Clone, Copy)]
pub struct CatmullClarkOptions {
    /// 细分轮数；边界采用3/4、1/8、1/8规则。
    pub iterations: usize,
}

/// 调用方显式提供的内存/工作规模限制；不是毫秒时限。
#[derive(Debug, Clone, Copy)]
pub struct CatmullClarkLimits {
    /// 输入顶点上限。
    pub max_input_vertices: usize,
    /// 输入多边形上限。
    pub max_input_faces: usize,
    /// 输入面角总数上限，防止单面无限增长。
    pub max_input_corners: usize,
    /// 每级输出顶点上限。
    pub max_output_vertices: usize,
    /// 每级输出四边形上限。
    pub max_output_faces: usize,
    /// 每级输出面角总数上限。
    pub max_output_corners: usize,
    /// 最大轮数。
    pub max_iterations: usize,
}

impl Default for CatmullClarkLimits {
    fn default() -> Self {
        Self {
            max_input_vertices: 4096,
            max_input_faces: 8192,
            max_input_corners: 32768,
            max_output_vertices: 65536,
            max_output_faces: 131072,
            max_output_corners: 524288,
            max_iterations: 3,
        }
    }
}

/// 超预算的具体资源，不把面数误当面角/内存总量。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatmullClarkBudget {
    /// 输入位置。
    InputVertices,
    /// 输入面。
    InputFaces,
    /// 输入面角。
    InputCorners,
    /// 输出位置。
    OutputVertices,
    /// 输出面。
    OutputFaces,
    /// 输出面角。
    OutputCorners,
}

/// 输入、拓扑或预算失败；不会返回部分细分的网格。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatmullClarkError {
    /// 资源上限为零。
    InvalidLimits,
    /// 轮数为零或超限。
    InvalidIterations,
    /// 输入或预测输出超过限制。
    BudgetExceeded {
        /// 资源类别。
        resource: CatmullClarkBudget,
        /// 请求量。
        requested: usize,
        /// 允许量。
        maximum: usize,
    },
    /// 面索引、重复顶点、退化面积或重复环；不是几何自交检测器。
    InvalidFace {
        /// 面索引。
        face: usize,
    },
    /// 两侧面方向不一致或一条边属于超过两个面。
    InvalidEdge {
        /// 边的较小端点。
        first: usize,
        /// 较大端点。
        second: usize,
    },
    /// 顶点一环不连通或边界不是单一扇形。
    NonManifoldVertex {
        /// 顶点索引。
        vertex: usize,
    },
    /// 输入或结果坐标非有限。
    NonFiniteVertex {
        /// 顶点索引。
        vertex: usize,
    },
    /// 旧半边输入的面环或链接损坏。
    InvalidHalfedgeTopology,
    /// 规模算术溢出。
    SizeOverflow,
}

impl fmt::Display for CatmullClarkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLimits => f.write_str("细分预算必须为正数"),
            Self::InvalidIterations => f.write_str("细分轮数超出预算"),
            Self::BudgetExceeded {
                resource,
                requested,
                maximum,
            } => write!(f, "细分{resource:?}请求{requested}超过预算{maximum}"),
            Self::InvalidFace { face } => write!(f, "多边形面{face}无效或重复"),
            Self::InvalidEdge { first, second } => {
                write!(f, "边({first},{second})方向错误或非流形")
            }
            Self::NonManifoldVertex { vertex } => write!(f, "顶点{vertex}邻域不是流形扇形"),
            Self::NonFiniteVertex { vertex } => write!(f, "顶点{vertex}坐标非有限"),
            Self::InvalidHalfedgeTopology => f.write_str("半边面环或链接损坏"),
            Self::SizeOverflow => f.write_str("细分规模发生整数溢出"),
        }
    }
}
impl core::error::Error for CatmullClarkError {}

/// 输出规模摘要。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatmullClarkReport {
    /// 输入顶点数。
    pub input_vertices: usize,
    /// 输入多边形数。
    pub input_faces: usize,
    /// 输出顶点数。
    pub output_vertices: usize,
    /// 输出四边形数。
    pub output_faces: usize,
    /// 已完成轮数。
    pub iterations: usize,
}

/// 完整结果；失败时不修改输入。
#[derive(Debug, Clone, PartialEq)]
pub struct CatmullClarkResult {
    /// 位置和定向拓扑，不包含属性插值。
    pub mesh: IndexedPolygonMesh,
    /// 本次工作规模。
    pub report: CatmullClarkReport,
}
