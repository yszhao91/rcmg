//! 区域真实净边界：复用trace已有native域/twin证书，不重新求交或按面积猜残枝。
use super::super::{
    PlanarArrangement, PlanarArrangementCurve, PlanarCurveInput, PlanarDiagnosticCode,
    validate_planar_arrangement,
};
use super::cycle_boundary::{input_domains, net_boundary};
use alloc::{vec, vec::Vec};
#[path = "region_boundaries/rings.rs"]
mod rings;
/// 一张原子有界区域的净外环与全部净孔洞；值为原图halfedge索引。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanarRegionBoundary {
    /// 外环，保持原图有向出现次序。
    pub outer: Vec<usize>,
    /// 全部孔洞；不删除独立的内层Region。
    pub inner: Vec<Vec<usize>>,
}
/// 原DCEL、原native参数域或显式关联预算不满足合同。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarRegionBoundaryError {
    /// 图/诊断/native/twin关系未获认证。
    Uncertified,
    /// 输入和输出边界访问量超出本事件预算。
    Budget,
}
/// 为同一次已认证排列的全部Face提取净边界；只移除同walk确证twin对。
/// mark缓存与来源域索引每事件各建一次，不逐环重扫整张halfedge表。
/// 此函数不生成BRep顶点或重建持久身份，半边仍须沿原TX split映射为真实EdgeUse。
pub fn planar_region_boundaries<I: Ord, C: PlanarArrangementCurve>(
    inputs: &[PlanarCurveInput<I, C>],
    graph: &PlanarArrangement<I>,
    max_entries: usize,
) -> Result<Vec<PlanarRegionBoundary>, PlanarRegionBoundaryError> {
    use PlanarRegionBoundaryError as Error;
    let mut count = inputs
        .len()
        .checked_add(graph.nodes.len())
        .and_then(|n| n.checked_add(graph.half_edges.len()))
        .and_then(|n| n.checked_add(graph.cycles.len()))
        .and_then(|n| n.checked_add(graph.faces.len()))
        .ok_or(Error::Budget)?;
    for n in graph
        .cycles
        .iter()
        .map(|c| c.half_edge_ids.len())
        .chain(graph.faces.iter().map(|f| f.inner_cycles.len()))
    {
        count = count.checked_add(n).ok_or(Error::Budget)?;
    }
    if count > max_entries {
        return Err(Error::Budget);
    }
    if graph
        .diagnostics
        .iter()
        .any(|d| d.code != PlanarDiagnosticCode::OpenComponent)
        || !validate_planar_arrangement(graph).is_valid()
    {
        return Err(Error::Uncertified);
    }
    let domains = input_domains(inputs);
    let mut marks = vec![usize::MAX; graph.half_edges.len()];
    let mut done = vec![false; graph.cycles.len()];
    let mut result = Vec::with_capacity(graph.faces.len());
    for (face_id, face) in graph.faces.iter().enumerate() {
        let mut loops = Vec::with_capacity(face.inner_cycles.len() + 1);
        for &cycle_id in core::iter::once(&face.outer_cycle).chain(&face.inner_cycles) {
            let cycle = graph.cycles.get(cycle_id).ok_or(Error::Uncertified)?;
            if done[cycle_id] || cycle.face != Some(face_id) {
                return Err(Error::Uncertified);
            }
            done[cycle_id] = true;
            let boundary =
                net_boundary(graph, &cycle.half_edge_ids, &mut marks, cycle_id, &domains)
                    .map_err(|_| Error::Uncertified)?;
            loops.extend(rings::split(graph, &boundary, &cycle.half_edge_ids)?);
        }
        let mut outer = None;
        let mut inner = Vec::new();
        for ring in loops {
            // 与原DCEL追环共享曲线积分Owner，只分解已认证的原弱行走，不新求交或面积阈值。
            let area = ring
                .iter()
                .map(|&at| super::cycles::edge_area(inputs, &graph.half_edges[at]))
                .sum::<f32>()
                * 0.5;
            if !area.is_finite() || area == 0. {
                return Err(Error::Uncertified);
            }
            if area > 0. {
                if outer.replace(ring).is_some() {
                    return Err(Error::Uncertified);
                }
            } else {
                inner.push(ring);
            }
        }
        let outer = outer.ok_or(Error::Uncertified)?;
        result.push(PlanarRegionBoundary { outer, inner });
    }
    Ok(result)
}

#[cfg(test)]
mod tests;
