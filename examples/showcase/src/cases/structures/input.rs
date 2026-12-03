use crate::model::*;
use serde_json::Value;

/// 示例索引输入；不执行连通性、求交或拓扑分析。
pub fn index(v: &Value, upper: usize) -> Result<usize, String> {
    v.as_u64()
        .and_then(|x| usize::try_from(x).ok())
        .filter(|x| *x <= upper)
        .ok_or_else(|| format!("Index must be in [0,{upper}]"))
}
pub fn rows(v: &Value, key: &str, width: usize) -> Result<Vec<Vec<Value>>, String> {
    let values = v[key]
        .as_array()
        .ok_or_else(|| format!("Missing rows: {key}"))?;
    if values.len() > 64 {
        return Err("Example row budget exceeds 64".into());
    }
    values
        .iter()
        .map(|row| {
            row.as_array()
                .filter(|row| row.len() == width)
                .cloned()
                .ok_or_else(|| format!("{key} rows require {width} entries"))
        })
        .collect()
}
pub fn graph(v: &Value) -> Result<(usize, Vec<[usize; 2]>), String> {
    let n = count(v, "nodes", 2, 8)?;
    let edges = rows(v, "edges", 2)?
        .into_iter()
        .map(|p| Ok([index(&p[0], n - 1)?, index(&p[1], n - 1)?]))
        .collect::<Result<_, String>>()?;
    Ok((n, edges))
}
pub fn point(i: usize) -> Point {
    [(i % 4) as f64, (i / 4) as f64, 0.]
}
pub fn labels(n: usize) -> Vec<Label> {
    (0..n)
        .map(|i| Label {
            point: point(i),
            text: i.to_string(),
        })
        .collect()
}
pub fn draw(n: usize, edges: &[[usize; 2]], roots: &[usize]) -> Vec<Path> {
    const COLORS: [&str; 8] = [
        "#285ed0", "#148563", "#bd3657", "#8e45bb", "#cc740c", "#087f8c", "#555565", "#87421f",
    ];
    let mut lines = edges
        .iter()
        .map(|p| line(vec![point(p[0]), point(p[1])], "#a2afc5"))
        .collect::<Vec<_>>();
    lines.extend((0..n).map(|i| line(vec![point(i)], COLORS[roots[i] % 8])));
    lines
}
