//! 按输入优先级逐单占用同一期间的有向边。需求与容量使用相同的整数运输单位。
use super::{CapacityEdge, FlowError, FlowLimits, solve, validate_network, validate_terminals};
use alloc::{vec, vec::Vec};

/// 货主按业务优先级排列请求，自行保留运单、物料 ID 与数组下标的对应。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SupplyRequest {
    /// 始发节点。
    pub source: usize,
    /// 接收节点。
    pub sink: usize,
    /// 单个期间内最多接收的数量（例如标准载荷格或千克）。
    pub requested: u64,
}

/// 整批准入预算。扫描额度在所有运单间共享，含限流用的内部虚拟弧。
#[derive(Debug, Clone, Copy)]
pub struct PriorityFlowLimits {
    /// 节点、边上限用于输入网络；弧扫描额度用于整批实际搜索。
    pub graph: FlowLimits,
    /// 运单数上限。
    pub max_requests: usize,
    /// 稠密结果中运单数乘输入边数的上限，单位为 u64 表项。
    pub max_edge_entries: usize,
}

/// 单张运单在更高优先级运单结算后的最大可交付量，以及可核验的逐边用量。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShipmentFlow {
    /// 已交付量，介于零与该运单的请求上限之间。
    pub delivered: u64,
    /// 对应每条原始边的占用量，满足节点流量守恒。
    pub edge_flows: Vec<u64>,
}

/// 整批成功后发布。结果顺序与两份输入顺序一一对应。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriorityAllocation {
    /// 逐单交付量及占用。
    pub shipments: Vec<ShipmentFlow>,
    /// 输入边容量扣除全部已交付运单的占用。
    pub remaining_capacities: Vec<u64>,
}

/// 固定运单顺序和边序时结果可重放。先前运单的路径和占用一旦选定就保留，
/// 下一单对剩余网络求解；如需改优先级或取消，使用原图与新单序重算。
/// 这是优先分配策略，不进行全局多商品路径优化。支持单张运单沿多条路径拆分。
pub fn allocate_priority_flows(
    node_count: usize,
    edges: &[CapacityEdge],
    requests: &[SupplyRequest],
    limits: PriorityFlowLimits,
) -> Result<PriorityAllocation, FlowError> {
    if requests.len() > limits.max_requests
        || edges
            .len()
            .checked_mul(requests.len())
            .is_none_or(|count| count > limits.max_edge_entries)
    {
        return Err(FlowError::Budget);
    }
    validate_network(node_count, edges, limits.graph)?;
    for request in requests {
        validate_terminals(node_count, request.source, request.sink)?;
    }
    let mut shipments = Vec::new();
    shipments
        .try_reserve_exact(requests.len())
        .map_err(|_| FlowError::Budget)?;
    let mut remaining = edges.to_vec();
    let mut scans_left = limits.graph.max_arc_scans;
    for request in requests {
        if request.requested == 0 || edges.is_empty() {
            shipments.push(ShipmentFlow {
                delivered: 0,
                edge_flows: vec![0; edges.len()],
            });
            continue;
        }
        // 虚拟源只连到此单发货点，使真实边的占用天然满足该单上限。
        let augmented_nodes = node_count.checked_add(1).ok_or(FlowError::Budget)?;
        remaining.push(CapacityEdge {
            from: node_count,
            to: request.source,
            capacity: request.requested,
        });
        let flow = solve(
            augmented_nodes,
            &remaining,
            node_count,
            request.sink,
            &mut scans_left,
        )?;
        remaining.pop();
        let mut edge_flows = flow.edge_flows;
        let delivered = edge_flows.pop().expect("虚拟入边与原始边按输入顺序返回");
        for (edge, used) in remaining.iter_mut().zip(&edge_flows) {
            edge.capacity -= used;
        }
        shipments.push(ShipmentFlow {
            delivered,
            edge_flows,
        });
    }
    Ok(PriorityAllocation {
        shipments,
        remaining_capacities: remaining.into_iter().map(|e| e.capacity).collect(),
    })
}
