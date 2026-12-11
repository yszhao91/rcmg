//! 单次网格变形的容量与原子失败合同；复用原索引网格，不增第二网格作者。
use crate::MeshNormalError;
use core::fmt;

/// 输入规模/单步粒度，不是墙钟或峰值字节预算。
#[derive(Debug, Clone, Copy)]
pub struct MeshDisplacementLimits {
    /// 输入顶点上限，输出同数且保序。
    pub max_vertices: usize,
    /// 输入面上限。
    pub max_faces: usize,
    /// 全部面的面角总上限。
    pub max_corners: usize,
    /// 单面面角上限；同时限制法向计算的取消检查间隔。
    pub max_face_corners: usize,
}
impl Default for MeshDisplacementLimits {
    fn default() -> Self {
        Self {
            max_vertices: 1_000_000,
            max_faces: 2_000_000,
            max_corners: 8_000_000,
            max_face_corners: 4096,
        }
    }
}
/// 被超出的具体容量。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshDisplacementBudget {
    /// 输入/输出顶点数。
    Vertices,
    /// 输入面数。
    Faces,
    /// 累计面角。
    Corners,
    /// 单面面角。
    FaceCorners,
}
/// 失败不返回部分网格；下标始终是原输入下标。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshDisplacementError {
    /// 距离非有限。
    InvalidDistance,
    /// 当前原生计算支持可无损扩宽至f64的浮点标量。
    UnsupportedScalarPrecision,
    /// 资源超限。
    BudgetExceeded {
        /// 资源类别。
        resource: MeshDisplacementBudget,
        /// 实际请求。
        requested: usize,
        /// 上限。
        maximum: usize,
    },
    /// 规模加法溢出。
    SizeOverflow,
    /// 原坐标非有限或无法无损扩宽。
    InvalidVertex {
        /// 原顶点下标。
        vertex: usize,
    },
    /// 面不足三角或重复引用同一顶点。
    InvalidFace {
        /// 原面下标。
        face: usize,
    },
    /// 面角引用越界。
    InvalidIndex {
        /// 原面下标。
        face: usize,
        /// 原面角下标。
        corner: usize,
        /// 被引用的原顶点下标。
        vertex: usize,
    },
    /// 原面没有可用的Newell方向。
    FaceNormal {
        /// 原面下标。
        face: usize,
        /// 原失败原因。
        reason: MeshNormalError,
    },
    /// 相邻面单位法向相消，没有唯一平均位移方向。
    AmbiguousVertexNormal {
        /// 原顶点下标。
        vertex: usize,
    },
    /// 输出超出原标量范围。
    NumericRange {
        /// 原顶点下标。
        vertex: usize,
    },
    /// 非零请求在原标量中完全无位移。
    NumericResolution {
        /// 原顶点下标。
        vertex: usize,
    },
    /// 调用方取消。
    Cancelled,
    /// 分配失败。
    Allocation,
}
impl fmt::Display for MeshDisplacementError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "网格法向顶点变形失败：{self:?}")
    }
}
impl core::error::Error for MeshDisplacementError {}
