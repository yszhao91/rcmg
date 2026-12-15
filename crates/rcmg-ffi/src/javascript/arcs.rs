//! 正式 JS 有限圆弧接口。固定长度输入，每次调用只返回独立的 TypedArray 副本。
use rcmg_core::XYZ;
use rcmg_curve::{ArcProjectionLocation as Location, IntersectionType, ParametricCurve as Curve};
use rcmg_geometry::line_incidence::LineParameterDomain;
use wasm_bindgen::prelude::*;

fn error(e: impl core::fmt::Debug) -> JsValue {
    JsValue::from_str(&format!("{e:?}"))
}
fn point(p: &[f64]) -> XYZ<f64> {
    XYZ::new(p[0], p[1], p[2])
}
fn decode(data: &[f64], clockwise: bool) -> Result<Curve<f64>, JsValue> {
    if data.len() != 12 {
        return Err(JsValue::from_str("ExpectedArc12"));
    }
    let curve = Curve::CircularArc {
        center: point(data),
        start: point(&data[3..]),
        end: point(&data[6..]),
        normal: point(&data[9..]),
        clockwise,
    };
    curve
        .project_circular_arc(point(&data[3..]))
        .map_err(error)?;
    Ok(curve)
}
fn pack(curve: Curve<f64>) -> Result<Vec<f64>, JsValue> {
    let Curve::CircularArc {
        center,
        start,
        end,
        normal,
        ..
    } = curve
    else {
        return Err(JsValue::from_str("NotCircularArc"));
    };
    Ok([center, start, end, normal]
        .into_iter()
        .flat_map(|p| [p.x, p.y, p.z])
        .collect())
}

/// 输入依次是圆心、起点、终点（m）、法向（无量纲）的 XYZ。输出 t、最近点 XYZ、距离 m、位置码。
#[wasm_bindgen(js_name=projectCircularArc)]
pub fn project_circular_arc(
    data: &[f64],
    clockwise: bool,
    target: &[f64],
) -> Result<Vec<f64>, JsValue> {
    if target.len() != 3 {
        return Err(JsValue::from_str("ExpectedTargetXYZ"));
    }
    let hit = decode(data, clockwise)?
        .project_circular_arc(point(target))
        .map_err(error)?;
    let code = match hit.location {
        Location::Start => 0.,
        Location::End => 1.,
        Location::Interior => 2.,
        Location::BothEndpoints => 3.,
        Location::Axis => 4.,
    };
    Ok(vec![
        hit.parameter,
        hit.point.x,
        hit.point.y,
        hit.point.z,
        hit.distance_m,
        code,
    ])
}

/// 沿原参数方向保留两参数间的弧，返回相同 12 个标量，方向不变。
#[wasm_bindgen(js_name=trimCircularArc)]
pub fn trim_circular_arc(
    data: &[f64],
    clockwise: bool,
    first: f64,
    second: f64,
) -> Result<Vec<f64>, JsValue> {
    pack(
        decode(data, clockwise)?
            .segment_between(first, second)
            .map_err(error)?,
    )
}

/// 仅接受严格内部参数，输出前后两段，各 12 个标量，方向不变。
#[wasm_bindgen(js_name=splitCircularArc)]
pub fn split_circular_arc(data: &[f64], clockwise: bool, t: f64) -> Result<Vec<f64>, JsValue> {
    let (a, b) = decode(data, clockwise)?.split_at(t).map_err(error)?;
    let mut values = pack(a)?;
    values.extend(pack(b)?);
    Ok(values)
}

/// XY 投影求交。弧为 12 个 f32，线为两端 XY（m）。域码 0 线段、1 射线、2 无限线。
/// 首项为未解决区间数，其后每个候选为 t、线参数、x、y、接触码（0 横截、1 切向、2 重合）。
#[wasm_bindgen(js_name=intersectCircularArcLine)]
pub fn intersect_circular_arc_line(
    data: &[f32],
    clockwise: bool,
    line: &[f32],
    domain: u32,
    tolerance_m: f32,
) -> Result<Vec<f32>, JsValue> {
    if data.len() != 12 || line.len() != 4 {
        return Err(JsValue::from_str("ExpectedArc12Line4"));
    }
    let xyz = |i: usize| XYZ::new(data[i], data[i + 1], data[i + 2]);
    let arc = Curve::CircularArc {
        center: xyz(0),
        start: xyz(3),
        end: xyz(6),
        normal: xyz(9),
        clockwise,
    };
    arc.project_circular_arc(xyz(3)).map_err(error)?;
    let line = Curve::Line {
        start: XYZ::new(line[0], line[1], 0.),
        end: XYZ::new(line[2], line[3], 0.),
    };
    let domain = match domain {
        0 => LineParameterDomain::Segment,
        1 => LineParameterDomain::Ray,
        2 => LineParameterDomain::Infinite,
        _ => return Err(JsValue::from_str("InvalidLineDomain")),
    };
    let report = arc
        .intersections_with_line(&line, domain, tolerance_m)
        .map_err(error)?;
    let mut values = vec![report.unresolved.len() as f32];
    for hit in report.intersections {
        let kind = match hit.intersection_type {
            IntersectionType::Transversal => 0.,
            IntersectionType::Tangent => 1.,
            IntersectionType::Overlap => 2.,
        };
        values.extend([
            hit.t1,
            hit.t2
                .ok_or_else(|| JsValue::from_str("MissingLineParameter"))?,
            hit.point.x,
            hit.point.y,
            kind,
        ]);
    }
    Ok(values)
}
