//! 实体边过渡算法的数据合同。

use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 一个连续逻辑边链及其两侧语义面索引。
#[derive(Debug, Clone, PartialEq)]
pub struct MeshBlendEdge {
    /// 构成逻辑边链的焊接网格边。
    pub segments: Vec<[usize; 2]>,
    /// 两侧语义面在 `semantic_faces` 中的索引。
    pub adjacent_faces: [usize; 2],
    /// 边链是否闭合。
    pub closed: bool,
}

/// 一个语义面包含的三角形索引。
#[derive(Debug, Clone, PartialEq)]
pub struct MeshBlendSemanticFace {
    /// 输入 `faces` 中属于该语义面的三角形索引。
    pub triangles: Vec<usize>,
}

/// 从三角网格解析出的稳定边目录和语义选择。
#[derive(Debug, Clone, PartialEq)]
pub struct MeshBlendSelection {
    /// 按无向顶点对字典序排列的稳定边目录。
    pub edge_catalog: Vec<[usize; 2]>,
    /// 合并共面相邻三角形后的语义面。
    pub semantic_faces: Vec<MeshBlendSemanticFace>,
    /// 由选中目录项组成的连续逻辑边链。
    pub selected_edges: Vec<MeshBlendEdge>,
}

/// 边过渡截面。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MeshBlendProfile {
    /// 两侧距离可独立控制的平面倒角。
    Chamfer {
        /// 从第一侧语义面边界回退的距离。
        distance_a: f32,
        /// 从第二侧语义面边界回退的距离。
        distance_b: f32,
    },
    /// 恒定半径圆角及横向离散段数。
    Fillet {
        /// 圆角半径。
        radius: f32,
        /// 横截面离散段数。
        segments: usize,
    },
}

/// 实体边过渡参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshBlendParams {
    /// 过渡截面定义。
    pub profile: MeshBlendProfile,
    /// 数值退化判断容差。
    pub tolerance: f32,
}

/// 实体边过渡结果。
#[derive(Debug, Clone, PartialEq)]
pub struct MeshBlendResult {
    /// 输出焊接顶点。
    pub vertices: Vec<XYZ<f32>>,
    /// 输出三角形。
    pub faces: Vec<[usize; 3]>,
    /// 新生成的过渡三角形数量。
    pub blend_triangle_count: usize,
}

/// 实体边过渡失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeshBlendError {
    /// 参数无效。
    InvalidParameter,
    /// 输入索引或语义面引用无效。
    InvalidReference,
    /// 选定边不是两个语义面之间的流形边。
    NonManifoldSelection,
    /// 偏移距离超过局部几何允许范围或产生退化。
    OffsetDegenerate,
}

impl core::fmt::Display for MeshBlendError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidParameter => write!(formatter, "边过渡参数无效"),
            Self::InvalidReference => write!(formatter, "边过渡拓扑引用无效"),
            Self::NonManifoldSelection => write!(formatter, "选定边不是双侧流形语义边"),
            Self::OffsetDegenerate => write!(formatter, "边过渡偏移产生退化几何"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for MeshBlendError {}
