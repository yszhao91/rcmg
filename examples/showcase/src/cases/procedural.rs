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

/// 原 R8 纹理核的真实字节样本，并以同一像素值显示高度表面。
pub fn noise_texture(v: &Value) -> Result<Output, String> {
    use rcmg_game::noise_texture::{
        NoiseTextureLimits, PerlinNoiseTextureOptions, generate_perlin_noise_texture,
    };

    let width = count(v, "width", 2, 32)?;
    let height = count(v, "height", 2, 32)?;
    let seed = count(v, "seed", 0, 1_000_000)? as u32;
    let frequency = number(v, "frequency", 0.001, 128.)? as f32;
    let octaves = count(v, "octaves", 1, 8)? as u32;
    let lacunarity = number(v, "lacunarity", 1., 4.)? as f32;
    let persistence = number(v, "persistence", 0., 1.)? as f32;
    let texture = generate_perlin_noise_texture(
        PerlinNoiseTextureOptions {
            width: width as u32,
            height: height as u32,
            seed,
            frequency,
            octaves,
            lacunarity,
            persistence,
        },
        NoiseTextureLimits::default(),
    )
    .map_err(|error| error.to_string())?;

    let point_at = |x: usize, y: usize| {
        let pixel = f64::from(texture.pixels[y * width + x]) / 255.0;
        [
            x as f64 / (width - 1) as f64,
            pixel,
            y as f64 / (height - 1) as f64,
        ]
    };
    let mut triangles = Vec::with_capacity((width - 1) * (height - 1) * 2);
    for y in 0..height - 1 {
        for x in 0..width - 1 {
            let a = point_at(x, y);
            let b = point_at(x + 1, y);
            let c = point_at(x + 1, y + 1);
            let d = point_at(x, y + 1);
            triangles.push([a, b, c]);
            triangles.push([a, c, d]);
        }
    }
    let mut lines = (0..height)
        .map(|y| line((0..width).map(|x| point_at(x, y)).collect(), "#148563"))
        .collect::<Vec<_>>();
    lines
        .extend((0..width).map(|x| line((0..height).map(|y| point_at(x, y)).collect(), "#148563")));
    let minimum = texture
        .pixels
        .iter()
        .copied()
        .min()
        .ok_or_else(|| "Perlin纹理未产生样本".to_owned())?;
    let maximum = texture.pixels.iter().copied().max().unwrap_or(minimum);
    Ok(Output::mesh(
        json!({
            "width": texture.width,
            "height": texture.height,
            "seed": seed,
            "frequency": frequency,
            "octaves": octaves,
            "lacunarity": lacunarity,
            "persistence": persistence,
            "r8_min": minimum,
            "r8_max": maximum,
            "r8_row_major": texture.pixels,
            "periodic": false
        }),
        triangles,
        lines,
    ))
}

/// 原 Dijkstra 在有向加权图上的最短路；灰线是输入边，绿线是真实路径。
pub fn graph(v: &Value) -> Result<Output, String> {
    use rcmg_core::graph::{
        Edge, GraphLimits, GraphSearch, NodeId, WeightedGraph, distances, shortest_path,
    };
    let cost = number(v, "bridge_cost", 0.1, 20.)? as f32;
    let points = [
        [0., 0., 0.],
        [1., 1., 0.],
        [1., -1., 0.],
        [2., 0., 0.],
        [3., 0., 0.],
    ];
    let edges = [(0, 1, 1.), (0, 2, 2.), (1, 3, cost), (2, 3, 1.), (3, 4, 1.)];
    let input = edges.map(|(from, to, cost)| Edge {
        from: NodeId(from),
        to: NodeId(to),
        cost,
    });
    let graph = WeightedGraph::new(5, &input, GraphLimits { nodes: 5, edges: 5 })
        .map_err(|e| e.to_string())?;
    let distances = distances(&graph, NodeId(0)).map_err(|e| e.to_string())?;
    let result = shortest_path(&graph, NodeId(0), NodeId(4), GraphSearch::Dijkstra)
        .map_err(|e| e.to_string())?
        .ok_or("预设图应连通")?;
    let path = result.nodes;
    let mut lines = edges
        .iter()
        .map(|(a, b, _)| line(vec![points[*a], points[*b]], "#a2afc5"))
        .collect::<Vec<_>>();
    lines.push(line(path.iter().map(|i| points[i.0]).collect(), "#148563"));
    Ok(Output::plot(
        json!({"path":path.iter().map(|id|id.0).collect::<Vec<_>>(),"cost":distances[4],"distances":distances}),
        lines,
    ))
}
