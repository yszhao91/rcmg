//! 三个独立偏移入口共用原Curve核；这里只准备f64 B样条作者及显示回执。
use crate::model::{Frame, Label, Output, Scene, count, line, number};
use rcmg_core::XYZ;
use rcmg_curve::{
    OffsetDirection, OffsetOptions, OffsetSampling, ParametricCurve, sample_offset_curve,
};
use serde_json::{Value, json};

pub fn run(id: &str, v: &Value) -> Result<Output, String> {
    let raw = v["control_points_m"]
        .as_array()
        .filter(|r| r.len() == 4)
        .ok_or("Demo requires four XYZ controls")?;
    let controls = raw
        .iter()
        .map(|p| {
            let a = p
                .as_array()
                .filter(|a| a.len() == 3)
                .ok_or("Each control requires XYZ")?;
            let mut out = [0.; 3];
            for (i, x) in a.iter().enumerate() {
                out[i] = x
                    .as_f64()
                    .filter(|x| x.is_finite() && x.abs() <= 100.)
                    .ok_or("Controls must be finite and within demo bounds ±100 m")?;
            }
            Ok(XYZ::new(out[0], out[1], out[2]))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let domain = v["native_domain"]
        .as_array()
        .filter(|a| a.len() == 2)
        .ok_or("Expected two native domain endpoints")?;
    let a = domain[0]
        .as_f64()
        .filter(|x| x.is_finite())
        .ok_or("Invalid domain start")?;
    let b = domain[1]
        .as_f64()
        .filter(|x| x.is_finite() && *x > a)
        .ok_or("Domain must increase for B-spline knots")?;
    let curve = ParametricCurve::BSpline {
        degree: 3,
        control_points: controls.clone(),
        knots: vec![a, a, a, a, b, b, b, b],
        weights: vec![1.; 4],
        closed: false,
    };
    if !curve.is_valid() {
        return Err("Invalid original B-spline author".into());
    }
    let reference = v["reference_direction"]
        .as_array()
        .filter(|a| a.len() == 3)
        .ok_or("Expected three reference components")?;
    let mut axis = [0.; 3];
    for (i, x) in reference.iter().enumerate() {
        axis[i] = x
            .as_f64()
            .filter(|x| x.is_finite())
            .ok_or("Invalid reference component")?;
    }
    let reference = XYZ::new(axis[0], axis[1], axis[2]);
    let direction = if id == "curve-offset-spatial" {
        OffsetDirection::ProjectedReference(reference)
    } else {
        OffsetDirection::CrossTangent(reference)
    };
    let distance = number(v, "distance_m", -2., 2.)?;
    let slope = if id == "curve-offset-variable" {
        number(v, "distance_change_m", -2., 2.)?
    } else {
        0.
    };
    let tolerance = number(v, "chord_tolerance_m", 0., 0.1)?;
    let sampling = match v["sampling"].as_str() {
        Some("uniform") => OffsetSampling::Uniform {
            points: count(v, "sample_points", 0, 8192)?,
        },
        Some("adaptive") => OffsetSampling::Adaptive {
            chord_tolerance: tolerance,
            initial_segments: count(v, "initial_segments", 0, 32)?,
            max_depth: count(v, "max_depth", 0, 32)? as u8,
        },
        _ => return Err("sampling must be uniform or adaptive".into()),
    };
    let options = OffsetOptions {
        sampling,
        max_output_points: count(v, "max_output_points", 0, 8192)?,
        max_evaluations: count(v, "max_evaluations", 0, 65536)?,
    };
    let distance_at = |t| distance + slope * ((t - a) / (b - a));
    let result = sample_offset_curve(&curve, distance_at, direction, options, |_| true);
    // 来源预览是同核零偏移的独立显示采样，不计入上面操作的求值预算。
    // 域不能支持65个不同参数时保留作者控制多边形，明确不冒充已采样的原曲线。
    let source = sample_offset_curve(
        &curve,
        |_| 0.,
        OffsetDirection::CrossTangent(XYZ::Z),
        OffsetOptions {
            sampling: OffsetSampling::Uniform { points: 65 },
            max_output_points: 65,
            max_evaluations: 65,
        },
        |_| true,
    );
    let (source_points, source_kind) = match source {
        Ok(r) => (r.points, "source_curve"),
        Err(_) => (controls.clone(), "authored_control_polygon_only"),
    };
    let initial = Scene {
        dimension: if controls.iter().all(|p| p.z == 0.) {
            2
        } else {
            3
        },
        lines: vec![line(
            source_points.iter().map(|p| [p.x, p.y, p.z]).collect(),
            "#b5bdcc",
        )],
        triangles: vec![],
        labels: vec![],
    };
    let mut scene = initial.clone();
    let summary = match result {
        Ok(r) => {
            // 三处实际采样位置的偏移向量，只显示原曲线/原核结果，不重算偏移。
            let mut indices = vec![0, r.points.len() / 2, r.points.len() - 1];
            indices.sort_unstable();
            indices.dedup();
            for i in indices {
                let t = r.parameters[i];
                let source = curve.point_at(t);
                let point = r.points[i];
                if source != point {
                    scene.lines.push(line(
                        vec![[source.x, source.y, source.z], [point.x, point.y, point.z]],
                        "#d4871c",
                    ));
                }
                scene.labels.push(Label {
                    point: [point.x, point.y, point.z],
                    text: format!("{:+.3} m", distance_at(t)),
                });
            }
            scene.lines.push(line(
                r.points.iter().map(|p| [p.x, p.y, p.z]).collect(),
                "#285ed0",
            ));
            json!({"demo":"curve-offset","case":id,"status":"sampled","error_reason":null,"output_points":r.points.len(),"parameters":r.parameters,"evaluations":r.evaluations,"max_sampled_deviation_m":r.max_sampled_deviation,"source_preview":source_kind,"distance_m":distance,"distance_change_m":slope,"scope":"Native f64 sample estimate, not a continuous certificate or repaired material boundary. Source preview uses a separate zero-distance sampling budget."})
        }
        Err(e) => {
            json!({"demo":"curve-offset","case":id,"status":"rejected","error_reason":format!("{e:?}"),"output_points":0,"parameters":[],"evaluations":null,"max_sampled_deviation_m":null,"source_preview":source_kind,"distance_m":distance,"distance_change_m":slope,"scope":"Explicit owner error, not an empty successful offset. Source preview is separate."})
        }
    };
    Ok(Output {
        summary: summary.clone(),
        scene: scene.clone(),
        frames: vec![
            Frame {
                title: "原曲线或明确标注的作者控制多边形 / Source".into(),
                summary: json!({"source_preview":source_kind}),
                scene: initial,
            },
            Frame {
                title: if summary["status"] == "sampled" {
                    "原核偏移 / Native sampled offset"
                } else {
                    "明确拒绝，保留作者 / Rejected; source retained"
                }
                .into(),
                summary,
                scene,
            },
        ],
    })
}
