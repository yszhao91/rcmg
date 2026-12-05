//! 二维边界净空消费者；只投影协议和显示数据，距离直接调用Spatial端口。
use crate::model::{Label, Output, line};
use rcmg_geometry::{Box2, Point2, Segment2};
use rcmg_spatial::{SegmentIndex2, SegmentIndexOptions, ports_2d::NearestSegmentDistance2D};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    segments_m: Vec<[f64; 4]>,
    queries_m: Vec<[f64; 2]>,
    #[serde(default)]
    degenerate_length_squared_m2: f64,
    leaf_capacity: Option<usize>,
}

pub fn run(v: &Value) -> Result<Output, String> {
    let input: Input = serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
    if input.segments_m.len() > 64 || input.queries_m.len() > 64 {
        return Err("示例最多64段/查询".into());
    }
    let segments = input
        .segments_m
        .iter()
        .map(|&[x, y, u, v]| Segment2::new(Point2::new(x, y), Point2::new(u, v)))
        .collect();
    let index = SegmentIndex2::new(
        segments,
        SegmentIndexOptions {
            leaf_capacity: input.leaf_capacity.unwrap_or(8),
            degenerate_length_squared: input.degenerate_length_squared_m2,
        },
    )
    .map_err(|e| e.to_string())?;
    let distances = input
        .queries_m
        .iter()
        .map(|&[x, y]| {
            index
                .nearest_distance_squared(Point2::new(x, y))
                .map_err(|e| e.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    // 仅绘图减显示原点，输入和距离回执仍为原始f64；避免渲染缓冲把微小间距窄化掉。
    let origin = input
        .segments_m
        .first()
        .map(|s| [s[0], s[1]])
        .or_else(|| input.queries_m.first().copied())
        .unwrap_or([0., 0.]);
    let local = |[x, y]: [f64; 2]| [x - origin[0], y - origin[1], 0.];
    let points = input
        .segments_m
        .iter()
        .flat_map(|&[x, y, u, v]| [Point2::new(x, y), Point2::new(u, v)])
        .chain(input.queries_m.iter().map(|&[x, y]| Point2::new(x, y)))
        .collect::<Vec<_>>();
    let marker = Box2::from_points(&points)
        .map(|b| (b.max.x() - b.min.x()).max(b.max.y() - b.min.y()) * 0.01)
        .unwrap_or(0.02)
        .max(1e-6);
    let mut lines = input
        .segments_m
        .iter()
        .map(|&[x, y, u, v]| line(vec![local([x, y]), local([u, v])], "#245eae"))
        .collect::<Vec<_>>();
    let mut labels = Vec::new();
    for (i, &[x, y]) in input.queries_m.iter().enumerate() {
        lines.push(line(
            vec![local([x - marker, y]), local([x + marker, y])],
            "#d15e21",
        ));
        lines.push(line(
            vec![local([x, y - marker]), local([x, y + marker])],
            "#d15e21",
        ));
        labels.push(Label {
            point: local([x, y]),
            text: format!("q{i}: {:?} m²", distances[i]),
        });
    }
    Ok(Output::plot(json!({"distances_squared_m2":distances,"display_origin_m":origin,"degenerate_length_squared_m2":input.degenerate_length_squared_m2,"scope":"二维闭线段距离；不是包含、命中身份或曲线精确净空"}),lines).with_labels(labels))
}
