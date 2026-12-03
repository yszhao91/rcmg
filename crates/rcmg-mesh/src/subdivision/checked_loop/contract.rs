//! Loop细分的稳定选项、资源预算、结果和失败类型。

use crate::simplification::IndexedTriangleMesh;
use core::fmt;

/// Loop 细分迭代次数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoopSubdivisionOptions {
    /// 每次迭代将每个三角面细分为四个三角面。
    pub iterations: usize,
}

/// 输入、输出和迭代的资源预算。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoopSubdivisionLimits {
    /// 输入顶点上限。
    pub max_input_vertices: usize,
    /// 输入三角形上限。
    pub max_input_triangles: usize,
    /// 输出顶点上限。
    pub max_output_vertices: usize,
    /// 输出三角形上限。
    pub max_output_triangles: usize,
    /// 最大细分轮数。
    pub max_iterations: usize,
}

impl Default for LoopSubdivisionLimits {
    fn default() -> Self {
        Self {
            max_input_vertices: 4096,
            max_input_triangles: 8192,
            max_output_vertices: 65_536,
            max_output_triangles: 131_072,
            max_iterations: 3,
        }
    }
}

/// 细分结果规模摘要。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoopSubdivisionReport {
    /// 输入顶点数。
    pub input_vertices: usize,
    /// 输入三角形数。
    pub input_triangles: usize,
    /// 输出顶点数。
    pub output_vertices: usize,
    /// 输出三角形数。
    pub output_triangles: usize,
    /// 已执行的迭代次数。
    pub iterations: usize,
}

/// Loop 细分后的索引网格及摘要。
#[derive(Debug, Clone, PartialEq)]
pub struct LoopSubdivisionResult {
    /// 细分后的网格。
    pub mesh: IndexedTriangleMesh,
    /// 本次细分的输入和输出规模。
    pub report: LoopSubdivisionReport,
}

/// 输入、拓扑、参数或工作预算不符合 Loop 细分合同。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopSubdivisionError {
    /// 资源上限不能为零。
    InvalidLimits,
    /// 迭代次数必须在 `1..=max_iterations` 内。
    InvalidIterations,
    /// 输入顶点超过限制。
    InputVertexBudget {
        /// 实际顶点数。
        requested: usize,
        /// 允许的顶点数。
        maximum: usize,
    },
    /// 输入三角形超过限制。
    InputTriangleBudget {
        /// 实际三角形数。
        requested: usize,
        /// 允许的三角形数。
        maximum: usize,
    },
    /// 传统半边输入包含非三角形面。
    NonTriangleFace {
        /// 非三角形面的索引。
        face: usize,
        /// 该面的顶点数。
        vertex_count: usize,
    },
    /// 半边面环、所属面或顶点引用损坏。
    InvalidHalfedgeTopology,
    /// 输出顶点超过限制。
    OutputVertexBudget {
        /// 预计输出顶点数。
        requested: usize,
        /// 允许的输出顶点数。
        maximum: usize,
    },
    /// 输出三角形超过限制。
    OutputTriangleBudget {
        /// 预计输出三角形数。
        requested: usize,
        /// 允许的输出三角形数。
        maximum: usize,
    },
    /// 顶点坐标包含非有限数。
    NonFiniteVertex {
        /// 坐标无效的顶点索引。
        vertex: usize,
    },
    /// 三角面索引越界。
    IndexOutOfBounds {
        /// 引用无效索引的三角形。
        triangle: usize,
        /// 越界顶点索引。
        vertex: usize,
    },
    /// 三角面重复使用了同一个顶点索引。
    RepeatedTriangleVertex {
        /// 重复引用顶点的三角形。
        triangle: usize,
    },
    /// 三角面的三个点共线或重合。
    DegenerateTriangle {
        /// 零面积三角形索引。
        triangle: usize,
    },
    /// 输入包含重复三角面。
    DuplicateTriangle {
        /// 第一次出现后再次重复的三角形索引。
        triangle: usize,
    },
    /// 一条无向边被三个或更多三角面使用。
    NonManifoldEdge {
        /// 边的较小顶点索引。
        first: usize,
        /// 边的较大顶点索引。
        second: usize,
    },
    /// 两个相邻三角面沿共享边使用了相同方向。
    InconsistentWinding {
        /// 共享边的较小顶点索引。
        first: usize,
        /// 共享边的较大顶点索引。
        second: usize,
    },
    /// 顶点邻域不是单一流形扇形。
    NonManifoldVertex {
        /// 邻域不构成单一扇形的顶点索引。
        vertex: usize,
    },
    /// 计算网格规模时发生整数溢出。
    SizeOverflow,
    /// 细分计算生成了非有限坐标。
    NonFiniteResult {
        /// 计算结果无效的输出顶点索引。
        vertex: usize,
    },
}

impl fmt::Display for LoopSubdivisionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLimits => formatter.write_str("细分资源预算必须为正数"),
            Self::InvalidIterations => formatter.write_str("细分迭代次数超出预算"),
            Self::InputVertexBudget { requested, maximum } => {
                write!(formatter, "输入顶点数{requested}超过预算{maximum}")
            }
            Self::InputTriangleBudget { requested, maximum } => {
                write!(formatter, "输入三角形数{requested}超过预算{maximum}")
            }
            Self::NonTriangleFace { face, vertex_count } => {
                write!(formatter, "面{face}有{vertex_count}个顶点，Loop要求三角面")
            }
            Self::InvalidHalfedgeTopology => formatter.write_str("输入半边面环或索引损坏"),
            Self::OutputVertexBudget { requested, maximum } => {
                write!(formatter, "输出顶点数{requested}超过预算{maximum}")
            }
            Self::OutputTriangleBudget { requested, maximum } => {
                write!(formatter, "输出三角形数{requested}超过预算{maximum}")
            }
            Self::NonFiniteVertex { vertex } => write!(formatter, "顶点{vertex}坐标不是有限数"),
            Self::IndexOutOfBounds { triangle, vertex } => {
                write!(formatter, "三角形{triangle}引用了越界顶点{vertex}")
            }
            Self::RepeatedTriangleVertex { triangle } => {
                write!(formatter, "三角形{triangle}重复引用顶点")
            }
            Self::DegenerateTriangle { triangle } => write!(formatter, "三角形{triangle}几何退化"),
            Self::DuplicateTriangle { triangle } => write!(formatter, "三角形{triangle}重复"),
            Self::NonManifoldEdge { first, second } => {
                write!(formatter, "边({first}, {second})不是二流形边")
            }
            Self::InconsistentWinding { first, second } => {
                write!(formatter, "边({first}, {second})两侧面方向不一致")
            }
            Self::NonManifoldVertex { vertex } => write!(formatter, "顶点{vertex}邻域不是流形扇形"),
            Self::SizeOverflow => formatter.write_str("细分输出规模发生整数溢出"),
            Self::NonFiniteResult { vertex } => write!(formatter, "细分输出顶点{vertex}不是有限数"),
        }
    }
}

impl core::error::Error for LoopSubdivisionError {}
