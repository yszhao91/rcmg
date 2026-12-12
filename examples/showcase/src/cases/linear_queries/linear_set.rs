//! 原Geometry集合关系可视化；显示窗口不影响Owner输入域。
use super::*;
use crate::model::{Output, number};
use rcmg_geometry::line_incidence::{LineIncidenceExact, certify_line_incidence_domains_f32};
use serde_json::{Value, json};
pub(super) fn run(input: &Value) -> Result<Output, String> {
    let scale = 10_f64.powf(number(input, "scale_exponent", -12., 12.)?) as f32;
    let tolerance = scale * number(input, "tolerance_ratio", 1e-8, 0.001)? as f32;
    let angle = number(input, "angle_degrees", 0., 180.)?;
    let (sin, cos) = match angle {
        0. => (0., 1.),
        90. => (1., 0.),
        180. => (0., -1.),
        _ => angle.to_radians().sin_cos(),
    };
    let x = number(input, "origin_x_ratio", -2., 2.)?;
    let y = number(input, "origin_y_ratio", -2., 2.)?;
    let p = |x: f64, y: f64| {
        XYZ::new(
            (x * f64::from(scale)) as f32,
            (y * f64::from(scale)) as f32,
            0.,
        )
    };
    let sources = [[p(0., 0.), p(1., 0.)], [p(x, y), p(x + cos, y + sin)]];
    let domains = [
        domain(&input["first_domain"])?,
        domain(&input["second_domain"])?,
    ];
    let xy = |p: XYZ<f32>| [p.x, p.y];
    let relation = certify_line_incidence_domains_f32(
        sources[0].map(xy),
        domains[0],
        sources[1].map(xy),
        domains[1],
    )
    .map_err(|e| format!("{e:?}"))?;
    let (a, mut labels) = source(sources[0], domains[0], scale, "#2963c3");
    let (b, other) = source(sources[1], domains[1], scale, "#637082");
    labels.extend(other);
    let mut paths = vec![a, b];
    let mut hits = Vec::new();
    let mut storage_unresolved = false;
    let mut push =
        |proof: &rcmg_geometry::line_incidence::CertifiedLineIntersection| -> Result<(), String> {
            if let Some(hit) = proof
                .round_within(tolerance)
                .map_err(|e| format!("{e:?}"))?
            {
                hits.push(json!({"point_m":[hit.point[0],hit.point[1],0.],"t1":hit.parameters[0],"t2":hit.parameters[1]}));
            } else {
                storage_unresolved = true;
            }
            Ok(())
        };
    let (kind, boundaries) = match &relation {
        LineIncidenceExact::Disjoint => ("disjoint", Value::Null),
        LineIncidenceExact::Point(p) => {
            push(p)?;
            ("point", Value::Null)
        }
        LineIncidenceExact::Overlap(overlap) => {
            let mut parameters = [None, None];
            for (i, end) in overlap.boundaries().iter().enumerate() {
                if let Some(end) = end {
                    push(end)?;
                    parameters[i] = Some(
                        end.round_parameter(0, [0., 1.])
                            .map_err(|e| format!("{e:?}"))?,
                    );
                }
            }
            let [lo, hi] = visible_range(domains[0]);
            let range = [
                parameters[0].map_or(lo, f64::from).max(lo),
                parameters[1].map_or(hi, f64::from).min(hi),
            ];
            if range[0] <= range[1] {
                paths.push(line(range.map(|t| [t, 0., 0.]).to_vec(), "#d56b19"));
            }
            ("overlap", json!(parameters))
        }
    };
    let mut markers = line(
        hits.iter()
            .map(|p| {
                [
                    p["point_m"][0].as_f64().unwrap() / f64::from(scale),
                    p["point_m"][1].as_f64().unwrap() / f64::from(scale),
                    0.,
                ]
            })
            .collect(),
        "#d56b19",
    );
    markers.points_only = true;
    paths.push(markers);
    let summary = json!({"demo":"linear-domains","display_scale_m":scale,"tolerance_m":tolerance,"sources_m":sources.map(|p|p.map(raw)),"domains":[input["first_domain"],input["second_domain"]],"relation":kind,"boundaries_first_parameter":boundaries,"intersections":hits,"complete_relation":true,"storage_unresolved":storage_unresolved,"source_unchanged":true,"scope":"原f32两点精确线性集合关系；null边界为对应方向无界，非空集。显示窗口截取不改变计算域；不是三维相交。"});
    Ok(Output::plot(summary, paths).with_labels(labels))
}
