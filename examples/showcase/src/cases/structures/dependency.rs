use super::input;
use crate::model::*;
use serde_json::{Value, json};

/// 原Kahn顺序和SCC；执行前缀不冒充完整无环顺序。
pub fn dependency(v: &Value) -> Result<Output, String> {
    let (n, edges) = input::graph(v)?;
    let mut graph = rcmg::core::graph::DirectedGraph::new();
    for i in 0..n {
        graph.add_node(i);
    }
    for [a, b] in &edges {
        graph.add_edge(*a, *b);
    }
    let report = graph.analyze();
    let complete = graph.try_topological_order();
    let mut colors = (0..n).collect::<Vec<_>>();
    for group in &report.cyclic_components {
        for i in group {
            colors[*i] = 2;
        }
    }
    Ok(Output::plot(
        json!({"executable_prefix":report.topological_order,"cyclic_components":report.cyclic_components,"complete_order":complete,"acyclic":complete.is_some(),"directed_edges":edges}),
        input::draw(n, &edges, &colors),
    ).with_labels(input::labels(n)))
}
