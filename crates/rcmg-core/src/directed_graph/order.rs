//! 借用领域原存储的单一Kahn内核；适配器只提供节点、邻接和就绪策略。

use super::ReadyQueue;
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};

/// 一次排序的可执行前缀及完整性。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphOrder<N> {
    /// 环及其下游之前的可执行节点，保持调用方的就绪策略。
    pub order: Vec<N>,
    /// 所有登记节点均已输出时为真；空图也完整。
    pub complete: bool,
}

/// 节点域或邻接不满足图合同。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphOrderError<N> {
    /// 节点迭代器重复登记同一身份。
    DuplicateNode(N),
    /// 邻接查询引用未登记的目标身份。
    UnknownTarget(N),
}

/// 对稳定节点快照执行拓扑排序，保留可执行前缀，不复制邻接表。
///
/// 节点身份的Ord/Eq须一致且唯一；节点与邻接闭包在调用中必须保持不变。
/// 邻接会在计数及出队时重复查询，允许平行边但两次枚举必须一致。
/// 首轮就绪节点按身份升序登记，后续邻接保持适配器枚举顺序。
/// 未登记目标返回Err；有环返回complete=false，调用方不能当作完整成功。
/// 队列先清空；BTreeSet/VecDeque/Vec分别提供升序/FIFO/LIFO静态策略。
pub fn topological_order<N, Nodes, Adjacent, Neighbors, Queue>(
    nodes: Nodes,
    adjacent: Adjacent,
    mut ready: Queue,
) -> Result<GraphOrder<N>, GraphOrderError<N>>
where
    N: Ord + Clone,
    Nodes: Iterator<Item = N> + Clone,
    Adjacent: Fn(&N) -> Neighbors,
    Neighbors: IntoIterator<Item = N>,
    Queue: ReadyQueue<N>,
{
    // 常用切片/有序键迭代器的长度已知，批量建表，避免每个节点单独树查找。
    let expected = match nodes.size_hint() {
        (low, Some(high)) if low == high => low,
        _ => nodes.clone().count(),
    };
    let mut indegree = nodes
        .clone()
        .map(|node| (node, 0_usize))
        .collect::<BTreeMap<_, _>>();
    if indegree.len() != expected {
        // 仅非法输入才付出第二份集合的代价，以返回原重复身份诊断。
        let mut seen = BTreeSet::new();
        for node in nodes.clone() {
            if !seen.insert(node.clone()) {
                return Err(GraphOrderError::DuplicateNode(node));
            }
        }
    }
    for node in nodes {
        for target in adjacent(&node) {
            let Some(degree) = indegree.get_mut(&target) else {
                return Err(GraphOrderError::UnknownTarget(target));
            };
            *degree += 1;
        }
    }
    ready.clear();
    for (node, degree) in &indegree {
        if *degree == 0 {
            ready.push(node.clone());
        }
    }
    let mut order = Vec::with_capacity(indegree.len());
    while let Some(node) = ready.pop() {
        order.push(node.clone());
        for target in adjacent(&node) {
            let Some(degree) = indegree.get_mut(&target) else {
                return Err(GraphOrderError::UnknownTarget(target));
            };
            *degree -= 1;
            if *degree == 0 {
                ready.push(target);
            }
        }
    }
    Ok(GraphOrder {
        complete: order.len() == indegree.len(),
        order,
    })
}
