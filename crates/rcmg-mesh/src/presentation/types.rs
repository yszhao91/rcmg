//! 原显示数据/选项/错误合同。
use alloc::vec::Vec;
use core::fmt;
/// 视口派生数据的角度阈值。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshPresentationOptions {
    /// 邻接分析前合并重合顶点的距离容差。
    pub weld_tolerance: f64,
    /// 小于该夹角的相邻面共享平滑法线，单位为度。
    pub smooth_angle_degrees: f32,
    /// 大于等于该夹角的相邻面输出为可见特征边，单位为度。
    pub feature_angle_degrees: f32,
    /// 是否修复普通导入网格中不一致的三角形绕序。
    ///
    /// 精确 B-Rep 网格的面方向具有拓扑语义，必须关闭此项。
    pub repair_winding: bool,
}

impl Default for MeshPresentationOptions {
    fn default() -> Self {
        Self {
            weld_tolerance: 1.0e-5,
            smooth_angle_degrees: 60.0,
            feature_angle_degrees: 20.0,
            repair_winding: true,
        }
    }
}

/// 可追溯到源三角形的专业显示派生数据。
#[derive(Debug, Clone, PartialEq)]
pub struct MeshPresentation {
    /// 保持源索引身份的渲染顶点。
    pub vertices: Vec<[f32; 3]>,
    /// 每个连通分量内绕序一致、闭合分量朝外的三角形。
    pub oriented_triangles: Vec<[usize; 3]>,
    /// 每个输出三角形对应的源三角形索引；焊接后退化的源三角形不会进入输出。
    pub triangle_sources: Vec<usize>,
    /// 每个三角形三个角点的单位法线。
    pub corner_normals: Vec<[[f32; 3]; 3]>,
    /// 边界、非流形边和超过特征角的无向边。
    pub feature_edges: Vec<[usize; 2]>,
}

/// 视口网格分析错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshPresentationError {
    /// 输入网格为空或索引、坐标、三角形无效。
    InvalidMesh,
    /// 平滑角或特征角不是 `0..=180` 范围内的有限数。
    InvalidOptions,
}

impl fmt::Display for MeshPresentationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMesh => formatter.write_str("视口三角网格无效"),
            Self::InvalidOptions => formatter.write_str("视口网格角度参数无效"),
        }
    }
}
