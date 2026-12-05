//! 原mst图算法；归集前后保持计算、节点顺序与结果合同。
use super::*;
use alloc::vec::Vec;

/// Kruskal 算法生成最小生成树
pub fn kruskal(graph: &Graph) -> Vec<Edge> {
    let mut edges = Vec::new();

    // 收集所有边
    for (from_idx, neighbors) in graph.edges.iter().enumerate() {
        for &(to, cost) in neighbors {
            edges.push(Edge {
                from: NodeId(from_idx),
                to,
                cost,
            });
        }
    }

    // 按代价排序
    edges.sort_by(|a, b| a.cost.partial_cmp(&b.cost).unwrap());

    // 只需要连通资格，不消费内部代表身份；统一使用原公共并查集。
    let mut components = crate::disjoint_set::DisjointSet::with_len(graph.nodes.len());

    let mut mst_edges = Vec::new();

    for edge in edges {
        if components
            .union(edge.from.0, edge.to.0)
            .expect("原未校验Graph要求边端点属于节点域")
        {
            mst_edges.push(edge);
        }
    }

    mst_edges
}
