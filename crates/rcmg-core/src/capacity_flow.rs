//! 单商品、有向、整数容量的静态网络。业务层决定节点身份及同一期间的计量单位。

use alloc::{collections::VecDeque, vec, vec::Vec};
use core::fmt;

mod priority;
pub use priority::{
    PriorityAllocation, PriorityFlowLimits, ShipmentFlow, SupplyRequest, allocate_priority_flows,
};

/// 输入顺序定义边身份，平行、反向、自环及零容量边均合法。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapacityEdge {
    /// 起点，编号位于 0..node_count。
    pub from: usize,
    /// 终点，使用与起点同一节点表。
    pub to: usize,
    /// 非负整数上限，全图使用同一单位，如同一班次内的千克数。
    pub capacity: u64,
}

/// 建图规模与搜索工作量的硬上限，由调用方按运行场景提供。
#[derive(Debug, Clone, Copy)]
pub struct FlowLimits {
    /// 节点数量上限。
    pub max_nodes: usize,
    /// 原始有向边数量上限，每条分配两个残量弧。
    pub max_edges: usize,
    /// 所有 BFS 累计可检查的残量弧数，含最终割的搜索。
    pub max_arc_scans: usize,
}

/// 最大供给量及可独立检验的流、割证书。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaximumFlow {
    /// 源到汇的总量，多条 u64 容量边的和可以超过 u64。
    pub total: u128,
    /// 每条输入边实际使用量，保持原顺序。
    pub edge_flows: Vec<u64>,
    /// 最终残量图中从源可达的节点；从 true 到 false 的原始边构成最小割。
    pub source_side: Vec<bool>,
}

/// 输入或资源准入失败。失败时没有可发布的部分分配。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowError {
    /// 端点或源汇编号越界。
    InvalidNode(usize),
    /// 源与汇必须不同。
    SameTerminal,
    /// 节点、边、可寻址图存储或累计弧扫描量超过上限。
    Budget,
}

impl fmt::Display for FlowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidNode(node) => write!(f, "容量网络节点 {node} 越界"),
            Self::SameTerminal => f.write_str("容量网络源汇相同"),
            Self::Budget => f.write_str("容量网络超出规模或搜索预算"),
        }
    }
}

impl core::error::Error for FlowError {}

/// 用 Edmonds–Karp 的最短增广路求最大流。固定边序给出可重放的分配。
/// 不可达返回零流；多个最优方案可能有不同的逐边分配。
/// 工作空间 O(V+E)，最坏时间 O(V E² + V + E)。扫描上限可提前终止。
pub fn maximum_flow(
    node_count: usize,
    edges: &[CapacityEdge],
    source: usize,
    sink: usize,
    limits: FlowLimits,
) -> Result<MaximumFlow, FlowError> {
    validate_network(node_count, edges, limits)?;
    validate_terminals(node_count, source, sink)?;
    let mut scans_left = limits.max_arc_scans;
    solve(node_count, edges, source, sink, &mut scans_left)
}

fn validate_network(
    node_count: usize,
    edges: &[CapacityEdge],
    limits: FlowLimits,
) -> Result<(), FlowError> {
    if node_count > limits.max_nodes || edges.len() > limits.max_edges {
        return Err(FlowError::Budget);
    }
    for node in edges.iter().flat_map(|e| [e.from, e.to]) {
        if node >= node_count {
            return Err(FlowError::InvalidNode(node));
        }
    }
    Ok(())
}

fn validate_terminals(node_count: usize, source: usize, sink: usize) -> Result<(), FlowError> {
    for node in [source, sink] {
        if node >= node_count {
            return Err(FlowError::InvalidNode(node));
        }
    }
    if source == sink {
        return Err(FlowError::SameTerminal);
    }
    Ok(())
}

/// 单次或多单共用同一残量求解器；余额由最外层调用持有。
fn solve(
    node_count: usize,
    edges: &[CapacityEdge],
    source: usize,
    sink: usize,
    scans_left: &mut usize,
) -> Result<MaximumFlow, FlowError> {
    let arc_count = edges.len().checked_mul(2).ok_or(FlowError::Budget)?;
    let mut arcs = Vec::new();
    arcs.try_reserve_exact(arc_count)
        .map_err(|_| FlowError::Budget)?;
    let mut outgoing = Vec::new();
    outgoing
        .try_reserve_exact(node_count)
        .map_err(|_| FlowError::Budget)?;
    outgoing.resize_with(node_count, Vec::new);
    for edge in edges {
        // 连续偶/奇弧组成一对，反向残量只撤销对应原边的分配。
        outgoing[edge.from].push(arcs.len());
        arcs.push((edge.to, edge.capacity));
        outgoing[edge.to].push(arcs.len());
        arcs.push((edge.from, 0));
    }
    let mut total = 0_u128;
    let mut parent = vec![usize::MAX; node_count];
    let mut queue = VecDeque::new();
    loop {
        parent.fill(usize::MAX);
        parent[source] = arc_count;
        queue.clear();
        queue.push_back(source);
        'search: while let Some(node) = queue.pop_front() {
            for &arc in &outgoing[node] {
                *scans_left = scans_left.checked_sub(1).ok_or(FlowError::Budget)?;
                let (next, capacity) = arcs[arc];
                if capacity != 0 && parent[next] == usize::MAX {
                    parent[next] = arc;
                    if next == sink {
                        break 'search;
                    }
                    queue.push_back(next);
                }
            }
        }
        if parent[sink] == usize::MAX {
            return Ok(MaximumFlow {
                total,
                edge_flows: arcs
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|pair| pair[1].1)
                    .collect(),
                source_side: parent.iter().map(|&arc| arc != usize::MAX).collect(),
            });
        }
        let mut amount = u64::MAX;
        let mut node = sink;
        while node != source {
            let arc = parent[node];
            amount = amount.min(arcs[arc].1);
            node = arcs[arc ^ 1].0;
        }
        node = sink;
        while node != source {
            let arc = parent[node];
            arcs[arc].1 -= amount;
            arcs[arc ^ 1].1 += amount;
            node = arcs[arc ^ 1].0;
        }
        total += u128::from(amount);
    }
}
