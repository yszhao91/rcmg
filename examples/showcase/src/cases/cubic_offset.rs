//! 可编辑Bezier偏移逼近；只构造输入并消费Curve原结果，不维护偏移内核。
use crate::model::{Label, Output, count, line, number};
use rcmg_core::XYZ;
use rcmg_curve::{
    CubicOffsetOptions, OffsetDirection, OffsetOptions, OffsetSampling, ParametricCurve,
    sample_curve, sample_offset_curve,
};
use serde_json::{Value, json};

pub fn run(input: &Value) -> Result<Output, String> {
    let origin = number(input, "origin_m", -1e9, 1e9)?;
    let scale = number(input, "scale_m", 1e-8, 1e4)?;
    let distance = number(input, "distance_m", -1e4, 1e4)?;
    let tolerance = number(input, "tolerance_m", 1e-16, 1e3)?;
    let weight = number(input, "weight", 0.01, 10.0)?;
    let shape = number(input, "shape_ratio", 0.25, 3.0)?;
    let max_points = count(input, "max_output_points", 4, 65536)?;
    let max_evaluations = count(input, "max_evaluations", 1, 100000)?;
    let depth = count(input, "max_depth", 0, 32)? as u8;
    let segments = count(input, "segments", 16, 128)?;
    let show = input["show_controls"]
        .as_bool()
        .ok_or("缺少show_controls")?;
    let family = input["family"].as_str().ok_or("缺少family")?;
    let mut source = if family == "sloped-line" {
        ParametricCurve::Line {
            start: XYZ::new(origin, 0.0, 0.0),
            end: XYZ::new(origin + 2.0 * scale, 0.0, 2.0 * scale * shape),
        }
    } else {
        super::parametric_native::input::curve(family, origin, scale, weight)?
    };
    // 以下只编辑作者控制数据；形状/单位不经过第二套求值算法。
    match &mut source {
        ParametricCurve::Bezier { control_points }
        | ParametricCurve::BSpline { control_points, .. } => control_points[1].y *= shape,
        ParametricCurve::RationalQuadratic { control, .. } => control.y *= shape,
        ParametricCurve::Ellipse { minor, .. }
        | ParametricCurve::EllipticArc { minor, .. }
        | ParametricCurve::Hyperbola { minor, .. } => minor.y *= shape,
        ParametricCurve::Parabola { axis, .. } => axis.y *= shape,
        ParametricCurve::Line { end, .. } if family != "sloped-line" => end.y *= shape,
        _ => {}
    }
    if !source.is_valid() {
        return Err("来源曲线非法".into());
    }
    let before = source.clone();
    let domain = source.domain();
    let display = |p: XYZ<f64>| [(p.x - origin) / scale, p.y / scale, p.z / scale];
    let raw = |p: XYZ<f64>| [p.x, p.y, p.z];
    let mut paths = vec![line(
        sample_curve(&source, segments + 1)
            .into_iter()
            .map(display)
            .collect(),
        "#adb2bc",
    )];
    let options = CubicOffsetOptions {
        tolerance,
        max_output_points: max_points,
        max_evaluations,
        max_depth: depth,
    };
    let result = source.offset_2d_with(distance, options, |_| true);
    let mut labels = vec![];
    let summary = match result {
        Err(error) => {
            json!({"demo":"cubic-offset-fit","accepted":false,"error_code":format!("{error:?}"),"owner_error":error.to_string(),"source_unchanged":source==before,"distance_m":distance,"tolerance_m":tolerance,"source_native_domain":[domain.0,domain.1],"segments":0})
        }
        Ok(out) => {
            let reference = sample_offset_curve(
                &source,
                |_| distance,
                OffsetDirection::CrossTangent(XYZ::Z),
                OffsetOptions {
                    sampling: OffsetSampling::Uniform {
                        points: segments + 1,
                    },
                    max_output_points: segments + 1,
                    max_evaluations: segments + 1,
                },
                |_| true,
            )
            .map_err(|e| e.to_string())?;
            paths.push(line(
                reference.points.iter().copied().map(display).collect(),
                "#a4bad0",
            ));
            let mut pieces = vec![];
            let mut control_paths = 0;
            for (part, range) in out.segments.iter().zip(&out.parameter_ranges) {
                paths.push(line(
                    sample_curve(part, 9).into_iter().map(display).collect(),
                    "#d47327",
                ));
                let ParametricCurve::Bezier { control_points } = part else {
                    return Err("原Curve返回非Bezier".into());
                };
                if show && control_paths < 32 {
                    paths.push(line(
                        control_points.iter().copied().map(display).collect(),
                        "#bdd0b8",
                    ));
                    control_paths += 1;
                }
                pieces.push(json!({"source_range":[range.0,range.1],"control_points_m":control_points.iter().copied().map(raw).collect::<Vec<_>>() }));
            }
            labels.push(Label {
                point: display(source.point_at(domain.0)),
                text: "原曲线 / Source".into(),
            });
            let p = out.segments.last().ok_or("原核没有返回分段")?.point_at(1.0);
            labels.push(Label {
                point: display(p),
                text: "Bezier 偏移 / Offset".into(),
            });
            json!({"demo":"cubic-offset-fit","accepted":true,"source_unchanged":source==before,"family":family,"distance_m":distance,"tolerance_m":tolerance,
    "source_native_domain":[domain.0,domain.1],"segments":out.segments.len(),"control_points":out.segments.len()*4,"evaluations":out.evaluations,"max_sampled_error_m":out.maximum_error,"pieces":pieces,"control_polygons_drawn":control_paths,
    "reference_kind":"同Owner均匀偏移采样参考，不是独立oracle；三次拟合沿原Curve/Hermite核。","scope":"误差为面板四分样点实测，不是连续证书；控制点/求值累计预算，无净材料重建。"})
        }
    };
    let mut output = if family == "sloped-line" {
        Output::mesh(summary, vec![], paths)
    } else {
        Output::plot(summary, paths)
    };
    output.scene.labels = labels;
    Ok(output)
}
