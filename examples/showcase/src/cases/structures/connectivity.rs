use super::input;
use crate::model::*;
use rcmg::core::graph::{DisjointSet, RollbackDisjointSet};
use serde_json::{Value, json};

/// 原按大小合并/路径压缩；颜色由原返回的根身份确定。
pub fn disjoint(v: &Value) -> Result<Output, String> {
    let (n, edges) = input::graph(v)?;
    let mut set = DisjointSet::with_len(n);
    let mut changes = Vec::new();
    for [a, b] in &edges {
        changes.push(set.union(*a, *b).map_err(|e| format!("{e:?}"))?);
    }
    let roots = (0..n)
        .map(|i| set.find(i).map_err(|e| format!("{e:?}")))
        .collect::<Result<Vec<_>, _>>()?;
    let sizes = (0..n)
        .map(|i| set.component_size(i).map_err(|e| format!("{e:?}")))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Output::plot(
        json!({"roots":roots,"sizes":sizes,"components":set.component_count(),"successful_unions":changes}),
        input::draw(n, &edges, &roots),
    ).with_labels(input::labels(n)))
}

/// 原快照/回滚；回滚前后的分量均来自原结构查询。
pub fn rollback(v: &Value) -> Result<Output, String> {
    let (n, edges) = input::graph(v)?;
    let after = count(v, "checkpoint_after", 0, edges.len())?;
    let mut set = RollbackDisjointSet::with_len(n);
    for [a, b] in &edges[..after] {
        set.union(*a, *b).map_err(|e| format!("{e:?}"))?;
    }
    let snapshot = set.snapshot();
    let saved = set.component_count();
    for [a, b] in &edges[after..] {
        set.union(*a, *b).map_err(|e| format!("{e:?}"))?;
    }
    let before = set.component_count();
    set.rollback(snapshot).map_err(|e| format!("{e:?}"))?;
    let roots = (0..n)
        .map(|i| set.find(i).map_err(|e| format!("{e:?}")))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Output::plot(
        json!({"saved_components":saved,"before_rollback":before,"after_rollback":set.component_count(),"roots":roots}),
        input::draw(n, &edges[..after], &roots),
    ).with_labels(input::labels(n)))
}
