//! 胶囊网格的共享结果与约束类型。

use alloc::vec::Vec;
use core::fmt;
/// 带解析法线与环绕 UV 的胶囊体网格顶点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CapsuleMeshVertex {
    /// 顶点位置。
    pub position: [f32; 3],
    /// 单位外法线。
    pub normal: [f32; 3],
    /// 胶囊表面的标准化环绕与弧长坐标。
    pub uv: [f32; 2],
}

/// 胶囊体索引三角网格；绕序从外侧观察为逆时针。
#[derive(Debug, Clone, PartialEq)]
pub struct CapsuleMesh {
    /// 顶点属性。
    pub vertices: Vec<CapsuleMeshVertex>,
    /// 三角形顶点索引。
    pub triangles: Vec<[u32; 3]>,
}

/// 胶囊网格的分配与细分预算。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapsuleMeshLimits {
    /// 单圈最少/最多径向分段数。
    pub max_radial_segments: usize,
    /// 单个半球最多纬线分段数。
    pub max_hemisphere_segments: usize,
    /// 输出顶点上限。
    pub max_vertices: usize,
    /// 输出三角形上限。
    pub max_triangles: usize,
}

impl Default for CapsuleMeshLimits {
    fn default() -> Self {
        Self {
            max_radial_segments: 256,
            max_hemisphere_segments: 128,
            max_vertices: 131_074,
            max_triangles: 131_072,
        }
    }
}

/// 胶囊网格输入、细分或预算错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapsuleMeshError {
    /// 端点坐标须有限，半径须有限且大于零。
    InvalidCapsule,
    /// 径向细分至少为 3，半球细分至少为 1，且不得超过上限。
    InvalidTessellation,
    /// 计算出的网格超过顶点或三角形预算。
    OutputLimit,
    /// 主机无法为网格分配所需容量。
    Allocation,
    /// 计算结果无法用有限 f32 表示。
    NonFiniteOutput,
}

impl fmt::Display for CapsuleMeshError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidCapsule => "胶囊体端点必须有限且半径必须为正有限数",
            Self::InvalidTessellation => "胶囊体径向分段至少为3、半球分段至少为1且不得超过上限",
            Self::OutputLimit => "胶囊体网格超过顶点或三角形预算",
            Self::Allocation => "胶囊体网格分配失败",
            Self::NonFiniteOutput => "胶囊体网格无法用有限单精度坐标表示",
        };
        formatter.write_str(message)
    }
}
