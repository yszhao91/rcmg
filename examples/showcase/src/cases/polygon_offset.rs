//! 原规范材料偏移/笔划的真实调用与展示；没有JS几何内核。
use super::polygon_material::{contours, path, result_scene};
use crate::model::{Frame, Output, Scene, line};
use rcmg_curve::offset::stroke::{OffsetCap, OffsetJoin, StrokeOptions, StrokePieceSource};
use rcmg_topo::polygon::{PolygonFillRule, PolygonOptions, offset_polygons, stroke_polylines};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    paths_m: Vec<Vec<[f64; 2]>>,
    mode: String,
    distance_m: f64,
    join: String,
    cap: String,
    miter_limit: f64,
    arc_tolerance_m: f64,
    fill_rule: String,
    tolerance_m: f64,
    max_work: usize,
}
pub fn run(value: &Value) -> Result<Output, String> {
    let input: Input = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    let input_vertices = input
        .paths_m
        .iter()
        .try_fold(0usize, |n, p| n.checked_add(p.len()))
        .ok_or("Input overflow")?;
    if input_vertices > 2048 || input.paths_m.len() > 2048 || input.max_work > 10_000_000 {
        return Err("Example budget: 2048 input vertices/paths and 10000000 work units".into());
    }
    let join = match input.join.as_str() {
        "miter" => OffsetJoin::Miter {
            limit: input.miter_limit,
        },
        "bevel" => OffsetJoin::Bevel,
        "square" => OffsetJoin::Square,
        "round" => OffsetJoin::Round,
        _ => return Err("Unknown join".into()),
    };
    let cap = match input.cap.as_str() {
        "butt" => OffsetCap::Butt,
        "square" => OffsetCap::Square,
        "round" => OffsetCap::Round,
        _ => return Err("Unknown cap".into()),
    };
    let fill = match input.fill_rule.as_str() {
        "evenodd" => PolygonFillRule::EvenOdd,
        "nonzero" => PolygonFillRule::NonZero,
        _ => return Err("Unknown fill rule".into()),
    };
    let stroke = StrokeOptions {
        join,
        cap,
        arc_tolerance_m: input.arc_tolerance_m,
        max_input_vertices: 2048,
        max_generated_vertices: 32768,
        max_work: input.max_work,
    };
    let options = PolygonOptions {
        tolerance_m: input.tolerance_m,
        subject_fill: fill,
        clip_fill: fill,
        max_input_vertices: 2048,
        max_intermediate_records: 65536,
        max_work: input.max_work,
    };
    let paths = contours(&input.paths_m);
    let slices: Vec<_> = paths.iter().map(|p| p.vertices.as_slice()).collect();
    let result = match input.mode.as_str() {
        "offset" => offset_polygons(&paths, input.distance_m, stroke, options),
        "open-stroke" => stroke_polylines(&slices, false, input.distance_m, stroke, options),
        "closed-stroke" => stroke_polylines(&slices, true, input.distance_m, stroke, options),
        _ => return Err("Unknown mode".into()),
    }
    .map_err(|e| format!("Topo: {e:?}"))?;
    let source = |b: &rcmg_topo::polygon::PolygonBoundary| {
        json!({
            "points_m":b.polygon.vertices.iter().map(|p|[p.x,p.y]).collect::<Vec<_>>(),
            "sources":b.sources.iter().map(|s|s.iter().map(|s|json!({"operand":s.operand,"contour":s.contour,"edge":s.edge,"parameters":s.parameters})).collect::<Vec<_>>()).collect::<Vec<_>>()
        })
    };
    let generated: Vec<_> = result.generated.iter().map(|p| {
        let sources:Vec<_> = p.piece.sources.iter().map(|s| {
            let (kind,index) = match *s {StrokePieceSource::Edge(i)=>("edge",i),
                StrokePieceSource::Join(i)=>("join",i),StrokePieceSource::Cap(i)=>("cap",i)};
            json!({"kind":kind,"index":index})
        }).collect();
        json!({"path":p.path,"sources":sources,"points_m":p.piece.polygon.vertices.iter().map(|p|[p.x,p.y]).collect::<Vec<_>>()})
    }).collect();
    let summary = json!({"mode":input.mode,"distance_m":input.distance_m,"join":input.join,"cap":input.cap,
        "area_m2":result.polygons.area_m2().map_err(|e|format!("Area: {e:?}"))?,
        "regions":result.polygons.regions.len(),"holes":result.polygons.regions.iter().map(|r|r.holes.len()).sum::<usize>(),
        "work_units":result.polygons.work_units,"input_vertices":input_vertices,
        "boundaries":result.polygons.boundaries().map(source).collect::<Vec<_>>(),
        "normalized_input":result.normalized_input.boundaries().map(source).collect::<Vec<_>>(),"generated":generated,
        "precision":"native f64; m; arc chord tolerance is approximate, not analytic BRep"});
    let before = Scene {
        dimension: 2,
        lines: paths
            .iter()
            .map(|p| {
                if input.mode == "open-stroke" {
                    line(
                        p.vertices.iter().map(|p| [p.x, p.y, 0.]).collect(),
                        "#2967bd",
                    )
                } else {
                    path(p, "#2967bd")
                }
            })
            .collect(),
        triangles: vec![],
        labels: vec![],
    };
    let pieces = Scene {
        dimension: 2,
        lines: result
            .generated
            .iter()
            .map(|p| path(&p.piece.polygon, "#d17822"))
            .collect(),
        triangles: vec![],
        labels: vec![],
    };
    let after = result_scene(&result.polygons, input.tolerance_m)?;
    Ok(Output {
        summary: summary.clone(),
        scene: after.clone(),
        frames: vec![
            Frame {
                title: "输入：蓝色原轮廓/路径 · Input".into(),
                summary: json!({"mode":input.mode}),
                scene: before,
            },
            Frame {
                title: "构造：橙色偏移轮廓，尚未裁剪 · Generated outlines".into(),
                summary: json!({"pieces":result.generated.len()}),
                scene: pieces,
            },
            Frame {
                title: "结果：绿外环 / 红孔 · Material result".into(),
                summary,
                scene: after,
            },
        ],
    })
}
