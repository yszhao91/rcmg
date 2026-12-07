//! 输入适配与显示回执；布尔归Topo，含孔显示三角化归Mesh，同一代码供原生和WASM。
use crate::model::{Frame, Output, Point, Scene, line};
use rcmg_core::XY;
use rcmg_geometry::Polygon2;
use rcmg_mesh::{PlanarPolygonVertex, PolygonTriangulationOptions, triangulate_planar_polygon};
use rcmg_topo::BooleanOp;
use rcmg_topo::polygon::{PolygonFillRule, PolygonOptions, PolygonSet, polygon_boolean};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    subject: Vec<Vec<[f64; 2]>>,
    clip: Vec<Vec<[f64; 2]>>,
    operation: String,
    fill_rule: String,
    tolerance_m: f64,
    max_work: usize,
}
pub(super) fn contours(input: &[Vec<[f64; 2]>]) -> Vec<Polygon2<f64>> {
    input
        .iter()
        .map(|ring| Polygon2::new(ring.iter().map(|p| XY::new(p[0], p[1])).collect()))
        .collect()
}
pub(super) fn path(ring: &Polygon2<f64>, color: &'static str) -> crate::model::Path {
    let mut points: Vec<Point> = ring.vertices.iter().map(|p| [p.x, p.y, 0.]).collect();
    if let Some(first) = points.first().copied() {
        points.push(first);
    }
    line(points, color)
}
pub(super) fn result_scene(result: &PolygonSet, tolerance: f64) -> Result<Scene, String> {
    let mut lines = Vec::new();
    let mut triangles = Vec::new();
    let vertex = |ring: &Polygon2<f64>| {
        ring.vertices
            .iter()
            .map(|p| PlanarPolygonVertex {
                point: [p.x, p.y],
                payload: [p.x, p.y, 0.],
            })
            .collect::<Vec<_>>()
    };
    for region in &result.regions {
        lines.push(path(&region.outer.polygon, "#12815a"));
        let holes: Vec<_> = region
            .holes
            .iter()
            .map(|h| {
                lines.push(path(&h.polygon, "#c43e38"));
                vertex(&h.polygon)
            })
            .collect();
        triangles.extend(
            triangulate_planar_polygon(
                &vertex(&region.outer.polygon),
                &holes,
                PolygonTriangulationOptions {
                    distance_tolerance: tolerance,
                },
            )
            .map_err(|error| {
                format!("Owner material operation succeeded; display triangulation failed: {error}")
            })?,
        );
    }
    Ok(Scene {
        dimension: 2,
        lines,
        triangles,
        labels: vec![],
    })
}
pub fn run(value: &Value) -> Result<Output, String> {
    let input: Input = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    let input_vertices = input
        .subject
        .iter()
        .chain(&input.clip)
        .try_fold(0usize, |sum, r| sum.checked_add(r.len()))
        .ok_or("Input count overflow")?;
    if input_vertices > 2048 || input.max_work > 10_000_000 {
        return Err("Example budget: 2048 input vertices and 10000000 work units".into());
    }
    let op = match input.operation.as_str() {
        "union" => BooleanOp::Union,
        "intersection" => BooleanOp::Intersection,
        "difference" => BooleanOp::Difference,
        "xor" => BooleanOp::SymmetricDifference,
        _ => return Err("Unknown set operation".into()),
    };
    let fill = match input.fill_rule.as_str() {
        "evenodd" => PolygonFillRule::EvenOdd,
        "nonzero" => PolygonFillRule::NonZero,
        "positive" => PolygonFillRule::Positive,
        "negative" => PolygonFillRule::Negative,
        _ => return Err("Unknown fill rule".into()),
    };
    let a = contours(&input.subject);
    let b = contours(&input.clip);
    let options = PolygonOptions {
        tolerance_m: input.tolerance_m,
        subject_fill: fill,
        clip_fill: fill,
        max_input_vertices: 2048,
        max_intermediate_records: 32768,
        max_work: input.max_work,
    };
    let result = polygon_boolean(&a, &b, op, options).map_err(|e| format!("Topo: {e:?}"))?;
    let summary = json!({"operation":input.operation,"fill_rule":input.fill_rule,
        "area_m2":result.area_m2().map_err(|e|format!("Area: {e:?}"))?,
        "regions":result.regions.len(),"holes":result.regions.iter().map(|r|r.holes.len()).sum::<usize>(),
        "input_vertices":input_vertices,"output_vertices":result.boundaries().map(|b|b.polygon.vertices.len()).sum::<usize>(),
        "work_units":result.work_units,"precision":"native f64; explicit weld tolerance; no integer quantization",
        "boundaries":result.boundaries().map(|b|json!({"points_m":b.polygon.vertices.iter().map(|p|[p.x,p.y]).collect::<Vec<_>>(),
            "sources":b.sources.iter().map(|s|s.iter().map(|s|json!({"operand":s.operand,"contour":s.contour,"edge":s.edge,"parameters":s.parameters})).collect::<Vec<_>>()).collect::<Vec<_>>() })).collect::<Vec<_>>()});
    let before = Scene {
        dimension: 2,
        lines: a
            .iter()
            .map(|r| path(r, "#2967bd"))
            .chain(b.iter().map(|r| path(r, "#d17822")))
            .collect(),
        triangles: vec![],
        labels: vec![],
    };
    let after = result_scene(&result, input.tolerance_m)?;
    Ok(Output {
        summary: summary.clone(),
        scene: after.clone(),
        frames: vec![
            Frame {
                title: "输入：蓝 A / 橙 B · Inputs".into(),
                summary: json!({"input_vertices":input_vertices}),
                scene: before,
            },
            Frame {
                title: "结果：绿外环 / 红孔 · Material result".into(),
                summary,
                scene: after,
            },
        ],
    })
}
