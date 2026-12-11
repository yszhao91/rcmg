//! 最后native跨度的参数保真图，计算只调用原ParametricCurve；周期终点不画伪连续线。
use crate::model::{Label, Output, count, line, number};
use rcmg_core::{FloatScalar, XYZ};
use rcmg_curve::{Curve, ParametricCurve};
use serde_json::{Value, json};
pub fn run(input: &Value) -> Result<Output, String> {
    match input["precision"].as_str() {
        Some("f32") => native::<f32>(input),
        Some("f64") => native::<f64>(input),
        _ => Err("precision必须f32/f64".into()),
    }
}
fn native<T: FloatScalar>(input: &Value) -> Result<Output, String> {
    let parameter = T::from_f64(number(input, "native_parameter", 0., 5.)?);
    let exponent = count(input, "start_exponent", 2, 20)?;
    let last = T::from_f64(number(input, "last_x_m", 2., 8.)?);
    let closed = input["closed"].as_bool().ok_or("缺少closed")?;
    let segments = count(input, "segments", 16, 128)?;
    let zero = T::zero();
    let first = T::from_f64(-10.0_f64.powi(exponent as i32));
    let end = T::from_f64(5.);
    let curve = ParametricCurve::<T>::BSpline {
        degree: 1,
        control_points: vec![
            XYZ::new(zero, zero, zero),
            XYZ::new(T::from_f64(3.), zero, zero),
            XYZ::new(last, zero, zero),
        ],
        knots: vec![first, first, zero, end, end],
        weights: vec![T::one(); 3],
        closed,
    };
    if !curve.is_valid() {
        return Err("原生样条结构非法".into());
    }
    let before = curve.clone();
    let domain = curve.domain();
    let selected = curve.jet(parameter);
    let mut open = curve.clone();
    if let ParametricCurve::BSpline { closed, .. } = &mut open {
        *closed = false;
    }
    let graph = |source: &ParametricCurve<T>, i: usize| {
        let t = T::from_f64(5. * i as f64 / segments as f64);
        [t.value(), source.point_at(t).x.value(), 0.]
    };
    let mut paths = vec![
        line((0..=segments).map(|i| graph(&open, i)).collect(), "#b5bdcc"),
        line((0..segments).map(|i| graph(&curve, i)).collect(), "#d47327"),
    ];
    let point = [parameter.value(), selected.point.x.value(), 0.];
    let terminal = [5., curve.point_at(end).x.value(), 0.];
    let mut marker = line(vec![point], "#285ed0");
    marker.points_only = true;
    paths.push(marker);
    let mut endpoint = line(vec![terminal], "#d47327");
    endpoint.points_only = true;
    paths.push(endpoint);
    paths.push(line(vec![[parameter.value(), 0., 0.], point], "#b5bdcc"));
    let bounds = Curve::conservative_bounds(&curve, (zero, end));
    let raw = |p: XYZ<f64>| [p.x, p.y, p.z];
    let summary = json!({"demo":"native-domain-mapping","precision":input["precision"],"source_domain":[domain.0.value(),domain.1.value()],"actual_native_parameter":parameter.value(),"closed":closed,"point_x_m":selected.point.x.value(),"derivative_x_m_per_native":selected.first.x.value(),"last_x_m":last.value(),"source_unchanged":curve==before,"window_bounds_m":bounds.map(|(a,b)|json!({"minimum":raw(a),"maximum":raw(b)})),"plot_window_native":[0.,5.],"scope":"横轴native参数，纵轴x(m)；只显示最后跨度[0,5]，不是完整作者域。灰为开放源，橙为原闭合/开放曲线；周期终点单独标点不连接伪连续线。端点Jet沿原商分支，不证明接缝可微。"});
    let mut out = Output::plot(summary, paths);
    out.scene.labels = vec![
        Label {
            point: [point[0], point[1] + 0.3, point[2]],
            text: "实际选点 / Selected".into(),
        },
        Label {
            point: [terminal[0], terminal[1] - 0.3, terminal[2]],
            text: if closed {
                "end→start".into()
            } else {
                "原生终点 / End".into()
            },
        },
    ];
    Ok(out)
}
