//! 同一Source的三维Line作者；平面关系仅在后台获证后委托原Region/兼容内核。
use super::super::{DecodedDirectBody, DirectBodyElementRef, DirectBodySource};
use super::{
    DirectBodyLineBudget as Budget, DirectBodyLineEditResult, DirectBodyLineError as Error,
};
use alloc::string::String;
use rcmg_core::XYZ;
use rcmg_topo::{EdgeId, FaceId, VertexId};
use serde::{Deserialize, Serialize};
mod endpoints;
mod face_point;
mod native_uv;
mod planar;
mod publish;
mod relations;
mod surfaces;

/// 原生点来源见证，不是可注入的拓扑证明；必须与同位置ElementRef绑定重核。
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum DirectBodySpatialLineParameter {
    /// 当前真实Edge carrier的原生参数。
    Edge(f32),
    /// 当前真实Face参数化的原UV。
    Face([f32; 2]),
}
/// 三维两点始终使用来源局部长度单位；不接受外部可伪造的native或拓扑证书。
pub struct DirectBodySpatialLineRequest<'a> {
    /// 原Source局部XYZ，按输入首尾顺序保留。
    pub points: [[f32; 3]; 2],
    /// 只能声明当前Source中的来源。Vertex锁原点；Edge/Face重新核carrier/trim/残差。
    /// Face不授权整条chord属于曲面；外occurrence参考只能传局部XYZ而不能传其ID。
    pub endpoint_references: [Option<&'a DirectBodyElementRef>; 2],
    /// 本源native参数必须绑定同位置引用种类；Vertex不得传参数。
    pub endpoint_parameters: [Option<DirectBodySpatialLineParameter>; 2],
    /// 原源读取/真实影响/输出端口预算，不因使用三维入口扩大额度。
    pub budget: Budget,
}
struct Endpoints {
    points: [XYZ<f32>; 2],
    vertices: [Option<VertexId>; 2],
    native: [Option<NativePoint>; 2],
    domains: alloc::collections::BTreeMap<FaceId, rcmg_topo::TessellatedParameterFace>,
}
#[derive(Clone, Copy)]
enum NativePoint {
    Edge(EdgeId, f32),
    Face(FaceId, [f32; 2]),
}
/// 插入真实三维直段，复用原Source/roots/native/稳定命名；不创建Plane、第二entity或Sketch。
/// 已有Plane能力在本入口内部委托原核，不因输入是XYZ退回disjoint-only。
/// 当前空间分支支持获证无旧边内部事件及真实共享旧端点；其它影响明确拒绝，不能跳过。
/// 全部可预知资格/输出预算/几何错误先于持久ID申请；宿主仍负责唯一事务/历史。
pub fn insert_spatial_line(
    source: &DirectBodySource,
    request: DirectBodySpatialLineRequest<'_>,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyLineEditResult, Error> {
    super::input::check_source_budget(source, request.budget)?;
    if request.points.iter().flatten().any(|v| !v.is_finite()) {
        return Err(Error::NonFiniteInput);
    }
    let decoded = source.to_brep()?;
    let mut endpoints = endpoints::prepare(source, &decoded, &request)?;
    super::input::certify_length(endpoints.points, source.tolerance)?;
    let lines = decoded
        .topology
        .edges
        .iter()
        .filter_map(|e| matches!(e.curve, rcmg_topo::CurveGeometry::Line { .. }).then_some(e.id))
        .collect::<alloc::vec::Vec<_>>();
    // 精确整边NoOp先于其它关系/编辑额度，保持既有重复笔顺序及0ID。
    if super::input::duplicate(&decoded, &lines, endpoints.points) {
        return Ok(DirectBodyLineEditResult::NoOp);
    }
    if let Some(result) = planar::apply(source, &decoded, &endpoints, request.budget, allocator)? {
        return Ok(result);
    }
    relations::certify(&decoded, &mut endpoints, request.budget)?;
    surfaces::certify(source, &decoded, &mut endpoints)?;
    publish::apply(source, decoded, endpoints, request.budget, allocator)
}
#[cfg(test)]
mod tests;

#[cfg(test)]
mod native_tests;

#[cfg(test)]
mod continuation_tests;
