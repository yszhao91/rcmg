//! 平面材料域正式出站接口；只解释数组/容量，计算唯一消费Topo。
mod offset;
mod offset_options;
mod offset_result;
#[cfg(test)]
mod offset_tests;
mod options;
pub(in crate::javascript) mod result;
#[cfg(test)]
mod tests;

pub use offset::{polygon_offset, polyline_stroke};
pub use offset_options::{PlanarCap, PlanarJoin, PlanarOffsetOptions};
pub use offset_result::PlanarOffsetResult;
pub use options::{PlanarBooleanOperation, PlanarBooleanOptions, PlanarFillRule};
pub use result::PlanarRegionResult;

use rcmg_core::XY;
use rcmg_geometry::Polygon2;
use rcmg_topo::polygon::polygon_boolean as owner_boolean;
use wasm_bindgen::prelude::*;

/// 原生f64米制闭轮廓布尔。每输入使用平铺XY及每环累计顶点数；不重复闭合端点。
/// 空输入合法，非空每环至少三个顶点；自交/孔按显式填充规则交给同一Topo核。
/// 输出保所有边来源；数组getter为独立副本，释放结果对象后副本仍有效。
/// 同步调用，大任务放Worker；max_work不是毫秒，max_output_bytes只约束输出数组。
#[wasm_bindgen(js_name = polygonBoolean)]
pub fn polygon_boolean(
    a_xy_m: &[f64],
    a_ring_ends: &[u32],
    b_xy_m: &[f64],
    b_ring_ends: &[u32],
    options: &PlanarBooleanOptions,
) -> Result<PlanarRegionResult, JsValue> {
    run(a_xy_m, a_ring_ends, b_xy_m, b_ring_ends, options).map_err(|e| JsValue::from_str(&e))
}

fn run(
    a: &[f64],
    a_ends: &[u32],
    b: &[f64],
    b_ends: &[u32],
    options: &PlanarBooleanOptions,
) -> Result<PlanarRegionResult, String> {
    let (limits, output_limit) = options.owner_options()?;
    let vertices = a
        .len()
        .checked_add(b.len())
        .ok_or("layout: input size overflow")?;
    if !a.len().is_multiple_of(2) || !b.len().is_multiple_of(2) {
        return Err("layout: XY coordinates require pairs".into());
    }
    if vertices / 2 > limits.max_input_vertices {
        return Err("budget: input vertices exceeded".into());
    }
    let a = contours(a, a_ends)?;
    let b = contours(b, b_ends)?;
    let output = owner_boolean(&a, &b, options.operation.into(), limits)
        .map_err(|e| format!("polygon: {e:?}"))?;
    result::pack(output, output_limit)
}

pub(in crate::javascript) fn contours(
    xy: &[f64],
    ends: &[u32],
) -> Result<Vec<Polygon2<f64>>, String> {
    let count = xy.len() / 2;
    if ends.len() > count / 3 {
        return Err("layout: too many rings for supplied vertices".into());
    }
    if ends.last().copied().unwrap_or(0) as usize != count {
        return Err("layout: final ring end must equal vertex count".into());
    }
    let mut begin = 0;
    let mut polygons = Vec::with_capacity(ends.len());
    for &end in ends {
        let end = end as usize;
        if end > count || end < begin || end - begin < 3 {
            return Err("layout: each ring needs at least three increasing vertices".into());
        }
        polygons.push(Polygon2::new(
            (begin..end)
                .map(|i| XY::new(xy[2 * i], xy[2 * i + 1]))
                .collect(),
        ));
        begin = end;
    }
    Ok(polygons)
}
