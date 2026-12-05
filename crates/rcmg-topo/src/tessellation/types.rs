//! 网格化公共参数、来源映射和错误合同。

extern crate alloc;
use crate::FaceId;
use alloc::{boxed::Box, vec::Vec};
use rcmg_core::XYZ;
use rcmg_mesh::PolygonTriangulationError;

/// 可确定比较且按浮点坐标显示的失败路径 UV 证据。
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TessellationUvPoint {
    bits: [u32; 2],
}

impl TessellationUvPoint {
    pub(crate) fn new(point: [f32; 2]) -> Self {
        Self {
            bits: point.map(f32::to_bits),
        }
    }

    /// 恢复诊断坐标，不参与正常网格化热路径。
    pub fn coordinates(self) -> [f32; 2] {
        self.bits.map(f32::from_bits)
    }
}

impl core::fmt::Debug for TessellationUvPoint {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.coordinates().fmt(formatter)
    }
}

/// 网格化误差和递归预算。
#[derive(Debug, Clone, Copy)]
pub struct TessellationOptions {
    /// 几何离散的弦高误差目标。
    /// 不包含输出 f32 坐标表示与求值运算的绝对误差认证；部分既有非仿射
    /// 路径达到深度上限仍返回网格，该未达精度状态的显式错误合同尚待补齐。
    pub chord_tolerance: f32,
    /// 单段自适应细分最大深度。
    pub max_curve_depth: usize,
}
impl Default for TessellationOptions {
    fn default() -> Self {
        Self {
            chord_tolerance: 1.0e-3,
            max_curve_depth: 12,
        }
    }
}
impl TessellationOptions {
    /// 根据模型尺度生成视口预算；精密导出仍使用显式误差或默认选项。
    pub fn for_viewport_extent(extent: f32) -> Self {
        let extent = if extent.is_finite() && extent > 1.0e-6 {
            extent
        } else {
            1.0
        };
        Self {
            chord_tolerance: (extent * 5.0e-4).clamp(1.0e-4, 5.0e-2),
            max_curve_depth: 10,
        }
    }
}

/// 带精确面来源的派生网格，锐边两侧允许重复顶点。
#[derive(Debug, Clone, Default)]
pub struct TessellatedBRep {
    /// 面局部顶点，允许锐边两侧重复。
    pub vertices: Vec<XYZ<f32>>,
    /// 三角形的顶点索引。
    pub triangles: Vec<[usize; 3]>,
    /// 与三角形一一对应，不因退化清理发生错位。
    pub triangle_faces: Vec<FaceId>,
    /// 稀疏记录原始修剪边与三角边的身份；不为内部三角边分配占位项。
    pub triangle_edge_sources: Vec<TessellatedTriangleEdgeSource>,
}

/// 一条网格三角边对应的作者拓扑边来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TessellatedTriangleEdgeSource {
    /// `TessellatedBRep::triangles`中的三角索引。
    pub triangle_index: usize,
    /// 三角局部边：0代表0-1，1代表1-2，2代表2-0。
    pub side: u8,
    /// 来源B-Rep中的稳定拓扑边身份。
    pub edge_id: crate::EdgeId,
}

/// 网格化失败类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TessellationError {
    /// 平面退化边界仍须验证原生pcurve；保留具体参数域错误，不伪装为空孔。
    ParameterDomain(crate::PCurveDomainError),
    /// 原几何误差检查仍超目标，但细分深度用尽或参数已无法继续二分。
    PrecisionLimit,
    /// 拓扑引用越界或环不闭合。
    InvalidTopology(&'static str),
    /// 当前曲面尚无网格化实现。
    UnsupportedSurface(&'static str),
    /// 修剪环或整片几何无效。
    InvalidTrim(&'static str),
    /// 统一多边形内核拒绝了已离散的修剪域。
    InvalidPolygonTrim {
        /// 保留内核的精确失败分类，禁止调用层退化成模糊文本。
        reason: PolygonTriangulationError,
        /// 清理后的外环顶点数。
        outer_vertex_count: usize,
        /// 清理后的各孔环顶点数。
        hole_vertex_counts: Vec<usize>,
        /// 清理后的外环 UV，仅在失败路径携带以支持确定性复现。
        outer_points: Vec<TessellationUvPoint>,
        /// 清理后的孔环 UV，仅在失败路径携带以支持确定性复现。
        hole_points: Vec<Vec<TessellationUvPoint>>,
    },
    /// 整体 B-Rep 网格化失败时保留具体来源面。
    Face {
        /// 失败面的稳定拓扑索引。
        face_id: FaceId,
        /// 面级网格化的原始错误。
        source: Box<TessellationError>,
    },
}
