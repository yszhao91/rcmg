//! 确定性有向图存储、拓扑排序与强连通分量分析。

extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::{vec, vec::Vec};

mod depth;
mod order;
mod ready;

pub use depth::{DepthFirstOrder, depth_first_finish};
pub use order::{GraphOrder, GraphOrderError, topological_order};
pub use ready::ReadyQueue;

/// 使用有序节点和有序邻接集保存的确定性有向图。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectedGraph<N> {
    nodes: BTreeSet<N>,
    outgoing: BTreeMap<N, BTreeSet<N>>,
}

impl<N: Ord> Default for DirectedGraph<N> {
    fn default() -> Self {
        Self {
            nodes: BTreeSet::new(),
            outgoing: BTreeMap::new(),
        }
    }
}

impl<N: Ord + Clone> DirectedGraph<N> {
    /// 创建空图。
    pub fn new() -> Self {
        Self::default()
    }

    /// 加入节点；已存在时保持不变。
    pub fn add_node(&mut self, node: N) {
        self.nodes.insert(node);
    }

    /// 加入从 `source` 到 `target` 的边，并自动登记两端节点。
    pub fn add_edge(&mut self, source: N, target: N) {
        self.nodes.insert(source.clone());
        self.nodes.insert(target.clone());
        self.outgoing.entry(source).or_default().insert(target);
    }

    /// 按节点顺序执行稳定拓扑排序，并同时隔离真实循环强连通分量。
    pub fn analyze(&self) -> DirectedGraphAnalysis<N> {
        DirectedGraphAnalysis {
            topological_order: self.topological_order(),
            cyclic_components: self.cyclic_components(),
        }
    }

    /// 返回完整无环顺序；存在环时返回None，不把可执行前缀当作成功。
    ///
    /// 就绪节点按稳定身份升序选择；沿原Kahn实现，不额外计算调用方不需要的SCC报告。
    pub fn try_topological_order(&self) -> Option<Vec<N>> {
        let order = self.topological_order();
        (order.len() == self.nodes.len()).then_some(order)
    }

    /// 返回可执行前缀；有环时前缀不能当作完整成功。
    pub fn topological_order(&self) -> Vec<N> {
        topological_order(
            self.nodes.iter().cloned(),
            |node| self.outgoing.get(node).into_iter().flatten().cloned(),
            BTreeSet::new(),
        )
        .unwrap_or_else(|_| unreachable!("原有向图存储保证节点唯一且邻接目标已登记"))
        .order
    }

    fn cyclic_components(&self) -> Vec<Vec<N>> {
        let finish = self.finish_order();
        let reverse = self.reverse_adjacency();
        let mut visited = BTreeSet::new();
        let mut components = Vec::new();
        for start in finish.into_iter().rev() {
            if !visited.insert(start.clone()) {
                continue;
            }
            let mut stack = vec![start];
            let mut component = Vec::new();
            while let Some(node) = stack.pop() {
                component.push(node.clone());
                if let Some(sources) = reverse.get(&node) {
                    for source in sources.iter().rev() {
                        if visited.insert(source.clone()) {
                            stack.push(source.clone());
                        }
                    }
                }
            }
            component.sort();
            let self_loop = component.len() == 1
                && self
                    .outgoing
                    .get(&component[0])
                    .is_some_and(|targets| targets.contains(&component[0]));
            if component.len() > 1 || self_loop {
                components.push(component);
            }
        }
        components.sort_by(|left, right| left[0].cmp(&right[0]));
        components
    }

    fn finish_order(&self) -> Vec<N> {
        depth_first_finish(self.nodes.iter().cloned(), |node| {
            self.outgoing.get(node).into_iter().flatten().cloned()
        })
        .finished
    }

    fn reverse_adjacency(&self) -> BTreeMap<N, BTreeSet<N>> {
        let mut reverse = self
            .nodes
            .iter()
            .cloned()
            .map(|node| (node, BTreeSet::new()))
            .collect::<BTreeMap<_, _>>();
        for (source, targets) in &self.outgoing {
            for target in targets {
                reverse
                    .get_mut(target)
                    .expect("图中的边目标必须已经登记为节点")
                    .insert(source.clone());
            }
        }
        reverse
    }
}

/// 一次有向图分析的确定性结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectedGraphAnalysis<N> {
    /// Kahn 排序能够确定执行顺序的节点；循环及其下游不会出现在此列表。
    pub topological_order: Vec<N>,
    /// 只包含真实循环的强连通分量，不包含单节点无环分量。
    pub cyclic_components: Vec<Vec<N>>,
}
