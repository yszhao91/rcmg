use super::input;
use crate::model::*;
use rcmg::core::graph::{DynamicConnectivityOperation as Op, solve_offline_dynamic_connectivity};
use serde_json::{Value, json};

/// 原离线动态连通，删除与查询严格沿操作时间处理。
pub fn dynamic(v: &Value) -> Result<Output, String> {
    let n = count(v, "nodes", 2, 8)?;
    let operations = input::rows(v, "operations", 3)?
        .into_iter()
        .map(|row| {
            let left = input::index(&row[1], n - 1)?;
            let right = input::index(&row[2], n - 1)?;
            match row[0].as_str() {
                Some("add") => Ok(Op::AddEdge { left, right }),
                Some("remove") => Ok(Op::RemoveEdge { left, right }),
                Some("query") => Ok(Op::QueryConnected { left, right }),
                _ => Err("Operation must be add/remove/query".to_string()),
            }
        })
        .collect::<Result<Vec<_>, String>>()?;
    let result =
        solve_offline_dynamic_connectivity(n, &operations).map_err(|e| format!("{e:?}"))?;
    let answers = result
        .iter()
        .map(|r| json!({"operation_index":r.operation_index,"connected":r.connected}))
        .collect::<Vec<_>>();
    let points = result
        .iter()
        .map(|r| {
            [
                r.operation_index as f64,
                if r.connected { 1. } else { 0. },
                0.,
            ]
        })
        .collect();
    Ok(Output::plot(
        json!({"answers":answers,"operations":operations.len()}),
        vec![
            line(
                vec![[0., 0., 0.], [operations.len() as f64, 0., 0.]],
                "#a2afc5",
            ),
            line(points, "#148563"),
        ],
    ))
}
