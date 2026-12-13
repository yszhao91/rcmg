//! 正式偏移/笔划仅做输入布局与原Owner调用，不实现几何构造。
use super::{PlanarOffsetOptions, PlanarOffsetResult, contours, offset_result};
use rcmg_core::XY;
use rcmg_topo::polygon::{offset_polygons, stroke_polylines};
use wasm_bindgen::prelude::*;
/// 闭材料等距偏移：正外扩/孔缩小，负内缩/孔扩大，零为规范化。
/// 平铺XY m与每环累计顶点数；每非空环至少三点。错误/预算不返回部分材料。
#[wasm_bindgen(js_name = polygonOffset)]
pub fn polygon_offset(
    xy: &[f64],
    ring_ends: &[u32],
    distance_m: f64,
    options: &PlanarOffsetOptions,
) -> Result<PlanarOffsetResult, JsValue> {
    run_offset(xy, ring_ends, distance_m, options).map_err(|e| JsValue::from_str(&e))
}
/// 开放/闭线笔划；half_width_m为正半宽。闭线生成环带，不填满闭圈。
/// 零/单点/全重复路径保原Owner中性语义；所有路径生成带取并集，不重复算重叠面积。
#[wasm_bindgen(js_name = polylineStroke)]
pub fn polyline_stroke(
    xy: &[f64],
    path_ends: &[u32],
    closed: bool,
    half_width_m: f64,
    options: &PlanarOffsetOptions,
) -> Result<PlanarOffsetResult, JsValue> {
    run_stroke(xy, path_ends, closed, half_width_m, options).map_err(|e| JsValue::from_str(&e))
}
pub(super) fn run_offset(
    xy: &[f64],
    ends: &[u32],
    distance: f64,
    o: &PlanarOffsetOptions,
) -> Result<PlanarOffsetResult, String> {
    let (p, s, bytes) = o.owner_options()?;
    if !xy.len().is_multiple_of(2) || xy.len() / 2 > p.max_input_vertices {
        return Err("offset: layout/input budget".into());
    }
    let rings = contours(xy, ends)?;
    let result = offset_polygons(&rings, distance, s, p).map_err(|e| format!("offset: {e:?}"))?;
    offset_result::pack(result, bytes)
}
pub(super) fn run_stroke(
    xy: &[f64],
    ends: &[u32],
    closed: bool,
    width: f64,
    o: &PlanarOffsetOptions,
) -> Result<PlanarOffsetResult, String> {
    let (p, s, bytes) = o.owner_options()?;
    if !xy.len().is_multiple_of(2)
        || xy.len() / 2 > p.max_input_vertices
        || ends.len() > p.max_intermediate_records
    {
        return Err("stroke: layout/input budget".into());
    }
    if ends.last().copied().unwrap_or(0) as usize != xy.len() / 2 {
        return Err("stroke: final path end must equal vertex count".into());
    }
    let points: Vec<_> = xy
        .as_chunks::<2>()
        .0
        .iter()
        .map(|q| XY::new(q[0], q[1]))
        .collect();
    let mut start = 0;
    let mut paths = Vec::with_capacity(ends.len());
    for &end in ends {
        let end = end as usize;
        if end < start || end > points.len() {
            return Err("stroke: nondecreasing path ends required".into());
        }
        paths.push(&points[start..end]);
        start = end;
    }
    let result =
        stroke_polylines(&paths, closed, width, s, p).map_err(|e| format!("stroke: {e:?}"))?;
    offset_result::pack(result, bytes)
}
