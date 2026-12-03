//! 原边/独立曲线公开入口的轻量装配；默认数值实现留在curve Owner。
use super::{TessellationError, TessellationOptions, curve};
use crate::{BRepTopology, EdgeId};
use alloc::vec::Vec;
use rcmg_core::XYZ;
/// 将一条精确 B-Rep 边离散为误差受控折线。
///
/// 该接口供选择、语义拓扑和显示缓存共用，调用方不需要理解曲线具体类型。
pub fn tessellate_edge(
    brep: &BRepTopology,
    edge_id: EdgeId,
    options: TessellationOptions,
) -> Result<Vec<XYZ<f32>>, TessellationError> {
    if !options.chord_tolerance.is_finite() || options.chord_tolerance <= 0.0 {
        return Err(TessellationError::InvalidTopology("弦高容差必须为正有限数"));
    }
    curve::sample_edge(brep, edge_id, options)
}

/// 将独立精确曲线在指定参数区间离散为误差受控折线。
///
/// 该接口供尚未物化为 B-Rep 边的特征输入复用，方向由参数区间端点顺序决定。
pub fn tessellate_curve(
    curve: &crate::CurveGeometry,
    parameter_range: (f32, f32),
    options: TessellationOptions,
) -> Result<Vec<XYZ<f32>>, TessellationError> {
    if !options.chord_tolerance.is_finite() || options.chord_tolerance <= 0.0 {
        return Err(TessellationError::InvalidTopology("弦高容差必须为正有限数"));
    }
    if !parameter_range.0.is_finite() || !parameter_range.1.is_finite() {
        return Err(TessellationError::InvalidTopology(
            "曲线参数区间必须为有限数",
        ));
    }
    curve::sample_curve(curve, parameter_range, options)
}

/// 已验证Line的严格存储端点投影；原native曲线/裁剪域保持不变，Arc继续走原入口。
pub fn tessellate_edge_with_boundary<P: rcmg_mesh::PolygonBoundaryPolicy>(
    brep: &BRepTopology,
    edge_id: EdgeId,
    options: TessellationOptions,
) -> Result<Vec<XYZ<f32>>, TessellationError> {
    if !options.chord_tolerance.is_finite() || options.chord_tolerance <= 0.0 {
        return Err(TessellationError::InvalidTopology("弦高容差必须为正有限数"));
    }
    curve::sample_oriented_edge_with_boundary::<P>(
        brep,
        &crate::OrientedEdge::forward(edge_id),
        options,
    )
}
