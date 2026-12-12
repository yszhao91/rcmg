//! 两个独立页面的输入/显示装配；算法只消费原Geometry/Curve Owner。
mod curve_line;
mod linear_set;
use crate::model::{Label, Path, line};
use rcmg_core::XYZ;
use rcmg_geometry::line_incidence::LineParameterDomain;
pub fn run(input: &serde_json::Value, sets: bool) -> Result<crate::model::Output, String> {
    if sets {
        linear_set::run(input)
    } else {
        curve_line::run(input)
    }
}
fn domain(text: &serde_json::Value) -> Result<LineParameterDomain, String> {
    match text.as_str() {
        Some("segment") => Ok(LineParameterDomain::Segment),
        Some("ray") => Ok(LineParameterDomain::Ray),
        Some("infinite") => Ok(LineParameterDomain::Infinite),
        _ => Err("Invalid linear domain".into()),
    }
}
fn visible_range(domain: LineParameterDomain) -> [f64; 2] {
    match domain {
        LineParameterDomain::Segment => [0., 1.],
        LineParameterDomain::Ray => [0., 4.],
        LineParameterDomain::Infinite => [-3., 4.],
    }
}
fn draw(p: XYZ<f32>, scale: f32) -> [f64; 3] {
    [
        f64::from(p.x) / f64::from(scale),
        f64::from(p.y) / f64::from(scale),
        0.,
    ]
}
fn raw(p: XYZ<f32>) -> [f64; 3] {
    [f64::from(p.x), f64::from(p.y), f64::from(p.z)]
}
fn source(
    points: [XYZ<f32>; 2],
    domain: LineParameterDomain,
    scale: f32,
    color: &'static str,
) -> (Path, Vec<Label>) {
    let [a, b] = points.map(|p| draw(p, scale));
    let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, 0.];
    let [lo, hi] = visible_range(domain);
    let path = line(vec![at(lo), at(hi)], color);
    let mut labels = vec![Label {
        point: a,
        text: "t=0".into(),
    }];
    if domain != LineParameterDomain::Segment {
        labels.push(Label {
            point: at(hi),
            text: "→ +∞".into(),
        });
    }
    if domain == LineParameterDomain::Infinite {
        labels.push(Label {
            point: at(lo),
            text: "← −∞".into(),
        });
    }
    (path, labels)
}
