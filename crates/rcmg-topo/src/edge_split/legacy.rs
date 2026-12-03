//! 原单边API的薄适配；排序、切边、环/pcurve算法只有批核一份。
use super::{batch, types::*};
use crate::{BRepTopology, EdgeId};
use alloc::vec::Vec;

/// 在多个原生参数处原子分裂一条BRep边；保留原接口和错误类型。
pub fn split_brep_edge(
    topology: &mut BRepTopology,
    edge: EdgeId,
    points: &[EdgeSplitPoint],
    tolerance: f32,
) -> Result<EdgeSplitResult, EdgeSplitError> {
    apply(topology, edge, points, tolerance, false)
}

/// 调用方持有可回滚事务副本时使用；仍会统一验证输入和结果。
/// 不克隆整份拓扑；存储预留可能改变容量，最终校验失败时调用者必须丢弃副本。
pub fn split_brep_edge_in_place(
    topology: &mut BRepTopology,
    edge: EdgeId,
    points: &[EdgeSplitPoint],
    tolerance: f32,
) -> Result<EdgeSplitResult, EdgeSplitError> {
    apply(topology, edge, points, tolerance, true)
}

fn apply(
    topology: &mut BRepTopology,
    edge: EdgeId,
    points: &[EdgeSplitPoint],
    tolerance: f32,
    in_place: bool,
) -> Result<EdgeSplitResult, EdgeSplitError> {
    // 旧API按参数方向顺序分配dense顶点；只规范此分配次序，几何验证仍唯一在批核。
    let descending = topology
        .edges
        .get(edge.0)
        .is_some_and(|e| e.parameter_range.1 < e.parameter_range.0);
    let mut ordered = points.to_vec();
    ordered.sort_by(|a, b| {
        if descending {
            b.parameter.total_cmp(&a.parameter)
        } else {
            a.parameter.total_cmp(&b.parameter)
        }
    });
    let points = ordered.as_slice();
    let new_points = points.iter().map(|p| p.point).collect::<Vec<_>>();
    let cuts = points
        .iter()
        .enumerate()
        .map(|(slot, p)| EdgeSplitVertexPoint {
            parameter: p.parameter,
            vertex: EdgeSplitVertex::New(slot),
        })
        .collect::<Vec<_>>();
    let requests = [EdgeSplitRequest {
        edge,
        points: &cuts,
    }];
    // 旧入口没有新增存储额度限制；新批入口要求调用方提供显式预算。
    let budget = EdgeSplitBudget {
        max_input_elements: usize::MAX,
        max_edges: 1,
        max_points: points.len(),
        max_new_vertices: points.len(),
        max_loop_occurrences: usize::MAX,
        max_pcurves: usize::MAX,
    };
    let result = if in_place {
        batch::in_place(topology, &requests, &new_points, tolerance, budget)
    } else {
        batch::split_brep_edges(topology, &requests, &new_points, tolerance, budget)
    };
    result
        .map_err(|error| match error {
            EdgeSplitBatchError::Input(error) => error,
            EdgeSplitBatchError::InvalidVertex => EdgeSplitError::InvalidSplitPoint,
            EdgeSplitBatchError::UncertainDistance => EdgeSplitError::InvalidSplitPoint,
            _ => EdgeSplitError::InvalidTopology,
        })
        .map(|mut batch| batch.mappings.remove(0).split)
}
