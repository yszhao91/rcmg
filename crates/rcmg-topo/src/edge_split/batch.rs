//! 一次预检、一次候选和一次环/pcurve装配；不执行曲线求交。
pub(super) mod allocation;
mod cuts;
mod prepare;
mod remap;

use super::spacing::{EdgeSplitSpacingPolicy, ToleranceSpacing};
use super::types::*;
use crate::{BRepEdge, BRepPCurve, BRepTopology, BRepVertex, OrientedEdge};
use alloc::vec::Vec;
use rcmg_core::XYZ;

pub(super) struct PreparedBatch {
    replacements: Vec<Option<(usize, BRepEdge)>>,
    edges: Vec<BRepEdge>,
    vertices: Vec<BRepVertex>,
    loops: Vec<(usize, Vec<OrientedEdge>)>,
    pcurves: Option<Vec<BRepPCurve>>,
    result: EdgeSplitBatchResult,
}

impl PreparedBatch {
    fn reserve(&self, topology: &mut BRepTopology) -> Result<(), EdgeSplitBatchError> {
        allocation::reserve(&mut topology.vertices, self.vertices.len())?;
        allocation::reserve(&mut topology.edges, self.edges.len())?;
        Ok(())
    }

    // 预检已完成全部引用与映射；本段无Result或几何算法。
    fn publish(self, topology: &mut BRepTopology) -> EdgeSplitBatchResult {
        topology.vertices.extend(self.vertices);
        for (index, edge) in self.replacements.into_iter().flatten() {
            topology.edges[index] = edge;
        }
        topology.edges.extend(self.edges);
        for (index, edges) in self.loops {
            topology.loops[index].edges = edges;
        }
        if let Some(pcurves) = self.pcurves {
            topology.pcurves = pcurves;
        }
        self.result
    }
}

/// 原子批切已认证的内部参数/共同顶点，更新所有环与pcurve出现。
/// 只复核有限值、范围和曲线残差；调用方仍负责证明相交/重合和拓扑编辑合法。
/// 新点必须被引用；原边的端点事件由上层复用，不作为内部切点送入。
pub fn split_brep_edges(
    topology: &mut BRepTopology,
    requests: &[EdgeSplitRequest<'_>],
    new_points: &[XYZ<f32>],
    tolerance: f32,
    budget: EdgeSplitBudget,
) -> Result<EdgeSplitBatchResult, EdgeSplitBatchError> {
    split_brep_edges_with_spacing::<ToleranceSpacing>(
        topology, requests, new_points, tolerance, budget,
    )
}

/// 沿同一原子批切核选择静态间距语义；严格Line策略只放宽spacing，不放宽残差。
/// 调用方仍负责原来源/相交/共同端口的证书；原参数域与所有结构预算不变。
pub fn split_brep_edges_with_spacing<S: EdgeSplitSpacingPolicy>(
    topology: &mut BRepTopology,
    requests: &[EdgeSplitRequest<'_>],
    new_points: &[XYZ<f32>],
    tolerance: f32,
    budget: EdgeSplitBudget,
) -> Result<EdgeSplitBatchResult, EdgeSplitBatchError> {
    let plan = prepare::build::<S>(topology, requests, new_points, tolerance, budget)?;
    if plan.edges.is_empty() {
        return Ok(plan.result);
    }
    let mut candidate = topology.clone();
    plan.reserve(&mut candidate)?;
    let result = plan.publish(&mut candidate);
    candidate
        .validate()
        .map_err(|_| EdgeSplitError::InvalidTopology)?;
    *topology = candidate;
    Ok(result)
}

/// 旧in-place入口共用同一计划；调用者继续持有事务回滚责任。
pub(super) fn in_place(
    topology: &mut BRepTopology,
    requests: &[EdgeSplitRequest<'_>],
    new_points: &[XYZ<f32>],
    tolerance: f32,
    budget: EdgeSplitBudget,
) -> Result<EdgeSplitBatchResult, EdgeSplitBatchError> {
    let plan =
        prepare::build::<ToleranceSpacing>(topology, requests, new_points, tolerance, budget)?;
    plan.reserve(topology)?;
    let result = plan.publish(topology);
    topology
        .validate()
        .map_err(|_| EdgeSplitError::InvalidTopology)?;
    Ok(result)
}

fn vector<T>(capacity: usize) -> Result<Vec<T>, EdgeSplitBatchError> {
    let mut result = Vec::new();
    allocation::reserve(&mut result, capacity)?;
    Ok(result)
}

pub(super) fn add(a: usize, b: usize) -> Result<usize, EdgeSplitBatchError> {
    a.checked_add(b)
        .ok_or(EdgeSplitBatchError::CapacityOverflow)
}

fn limit(value: usize, maximum: usize) -> Result<(), EdgeSplitBatchError> {
    if value > maximum {
        Err(EdgeSplitBatchError::BudgetExceeded)
    } else {
        Ok(())
    }
}
