use crate::model::*;
use serde_json::{Value, json};

/// 原 Perlin 场，显示实际原核采样高度；不承诺无缝周期纹理。
pub fn noise(v: &Value) -> Result<Output, String> {
    let seed = count(v, "seed", 0, 1_000_000)?;
    let frequency = number(v, "frequency", 0.1, 12.)? as f32;
    let size = count(v, "size", 3, 32)?;
    let generator = rcmg_game::procgen::PerlinNoise::new(seed as u32);
    let mut lines = Vec::new();
    for y in 0..size {
        lines.push(line(
            (0..size)
                .map(|x| {
                    let u = x as f32 / (size - 1) as f32;
                    let w = y as f32 / (size - 1) as f32;
                    [
                        u as f64,
                        generator.noise2d(u * frequency, w * frequency) as f64,
                        w as f64,
                    ]
                })
                .collect(),
            "#148563",
        ));
    }
    Ok(Output::mesh(
        json!({"seed":seed,"samples":size*size,"frequency":frequency,"periodic":false}),
        vec![],
        lines,
    ))
}

/// 原 Dijkstra 在有向加权图上的最短路；灰线是输入边，绿线是真实路径。
pub fn graph(v: &Value) -> Result<Output, String> {
    use rcmg_game::graph::{Graph, NodeId, dijkstra};
    let cost = number(v, "bridge_cost", 0.1, 20.)? as f32;
    let mut graph = Graph::new(5);
    let points = [
        [0., 0., 0.],
        [1., 1., 0.],
        [1., -1., 0.],
        [2., 0., 0.],
        [3., 0., 0.],
    ];
    let edges = [(0, 1, 1.), (0, 2, 2.), (1, 3, cost), (2, 3, 1.), (3, 4, 1.)];
    for (a, b, cost) in edges {
        graph.add_edge(NodeId(a), NodeId(b), cost);
    }
    let (distances, previous) = dijkstra::shortest_paths(&graph, NodeId(0));
    let mut path = vec![4];
    while let Some(p) = previous[*path.last().unwrap()] {
        path.push(p.0);
    }
    path.reverse();
    let mut lines = edges
        .iter()
        .map(|(a, b, _)| line(vec![points[*a], points[*b]], "#a2afc5"))
        .collect::<Vec<_>>();
    lines.push(line(path.iter().map(|i| points[*i]).collect(), "#148563"));
    Ok(Output::plot(
        json!({"path":path,"cost":distances[4],"distances":distances}),
        lines,
    ))
}
