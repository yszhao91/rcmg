//! 带拓扑和特征保护的索引三角网格简化。

mod qem;
mod quadric;
mod topology;
pub(crate) mod weld;

use alloc::vec::Vec;
use core::fmt;

/// 可供渲染和缓存使用的索引三角网格。
#[derive(Debug, Clone, PartialEq)]
pub struct IndexedTriangleMesh {
    /// 三维顶点。
    pub vertices: Vec<[f32; 3]>,
    /// 顶点索引三角形。
    pub triangles: Vec<[usize; 3]>,
}

/// QEM 简化参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshSimplificationOptions {
    /// 目标三角形数量。
    pub target_triangle_count: usize,
    /// 允许的最大几何距离误差。
    pub maximum_error: f64,
    /// 输入顶点焊接距离。
    pub weld_tolerance: f64,
    /// 是否保护开放边界。
    pub preserve_boundaries: bool,
    /// 大于该夹角的边作为锐边保护，单位为度。
    pub feature_angle_degrees: f64,
    /// 最大边折叠次数。
    pub maximum_collapses: usize,
}
impl Default for MeshSimplificationOptions {
    fn default() -> Self {
        Self {
            target_triangle_count: 1,
            maximum_error: f64::INFINITY,
            weld_tolerance: 1.0e-7,
            preserve_boundaries: true,
            feature_angle_degrees: 35.0,
            maximum_collapses: 1_000_000,
        }
    }
}

/// 简化过程的可审计统计。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshSimplificationReport {
    /// 输入网格的确定性内容指纹。
    pub source_fingerprint: u64,
    /// 输入三角形数量。
    pub original_triangle_count: usize,
    /// 输出三角形数量。
    pub result_triangle_count: usize,
    /// 成功折叠次数。
    pub collapse_count: usize,
    /// 已接受折叠的最大估计距离误差。
    pub maximum_accepted_error: f64,
    /// 是否达到目标三角形数量。
    pub target_reached: bool,
}

/// 简化结果及统计证书。
#[derive(Debug, Clone, PartialEq)]
pub struct MeshSimplificationResult {
    /// 简化后的网格。
    pub mesh: IndexedTriangleMesh,
    /// 简化报告。
    pub report: MeshSimplificationReport,
}

/// 网格简化错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshSimplificationError {
    /// 输入索引、坐标或三角形无效。
    InvalidMesh,
    /// 参数不满足有限性或范围约束。
    InvalidOptions,
}
impl fmt::Display for MeshSimplificationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMesh => write!(f, "索引三角网格无效"),
            Self::InvalidOptions => write!(f, "网格简化参数无效"),
        }
    }
}

/// 使用确定性 QEM 边折叠简化网格。
pub fn simplify_indexed_triangle_mesh(
    mesh: &IndexedTriangleMesh,
    options: MeshSimplificationOptions,
) -> Result<MeshSimplificationResult, MeshSimplificationError> {
    qem::simplify(mesh, options)
}

/// 计算与顶点位模式和三角形索引顺序相关的确定性 FNV-1a 指纹。
pub fn mesh_content_fingerprint(mesh: &IndexedTriangleMesh) -> u64 {
    let mut hash = 0xcbf29ce484222325_u64;
    for value in &mesh.vertices {
        for component in value {
            for byte in component.to_bits().to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x100000001b3);
            }
        }
    }
    for triangle in &mesh.triangles {
        for index in triangle {
            for byte in (*index as u64).to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x100000001b3);
            }
        }
    }
    hash
}
