//! 独立曲线—平面实验，直接调用Owner的完整搜索报告；显示不参与求根。
use crate::model::{Output, count, line, number};
use rcmg_core::XYZ;
use rcmg_curve::{
    Curve, CurveIntersectionOptions, ParametricCurve, curve_plane_intersection_with_options,
    sample_curve,
};
use rcmg_geometry::Plane;
use serde_json::{Value, json};

pub fn run(input: &Value) -> Result<Output, String> {
    let family = input["family"].as_str().ok_or("缺少family")?;
    let scale = 10.0_f64.powf(number(input, "scale_exponent", -100., 100.)?);
    let height = number(input, "plane_height_ratio", -2., 2.)?;
    let tolerance = number(input, "tolerance_ratio", 1e-12, 0.1)? * scale;
    let resolution = number(input, "parameter_resolution", 0., 1.)?;
    let normal_scale = 10.0_f64.powf(number(input, "normal_exponent", -100., 100.)?);
    let regions = count(input, "maximum_regions", 1, 32768)?;
    let depth = count(input, "maximum_depth", 1, 80)?;
    let iterations = count(input, "maximum_iterations", 1, 64)?;
    let segments = count(input, "segments", 16, 128)?;
    let provide_bounds = input["provide_bounds"]
        .as_bool()
        .ok_or("缺少provide_bounds")?;
    let controls = if family == "tangent" {
        vec![
            XYZ::new(0., scale, 0.),
            XYZ::new(0.5 * scale, -scale, 0.),
            XYZ::new(scale, scale, 0.),
        ]
    } else {
        vec![
            XYZ::new(0., -scale, 0.),
            XYZ::new(scale, scale, 0.),
            XYZ::new(2. * scale, scale, 0.),
            XYZ::new(3. * scale, -scale, 0.),
        ]
    };
    let source: Box<dyn Curve<f64>> = match family {
        "bezier" | "tangent" => Box::new(ParametricCurve::<f64>::Bezier {
            control_points: controls,
        }),
        "nurbs" => Box::new(ParametricCurve::<f64>::BSpline {
            degree: 3,
            control_points: controls,
            weights: vec![1.; 4],
            knots: vec![2., 2., 2., 2., 5., 5., 5., 5.],
            closed: false,
        }),
        _ => return Err("未知曲线族".into()),
    };
    let adapter = BoundsView {
        source: source.as_ref(),
        provided: provide_bounds,
    };
    let domain = adapter.parameter_range();
    let mut options = CurveIntersectionOptions::<f64, 1>::new(tolerance);
    options.maximum_regions = regions;
    options.maximum_depth = depth;
    options.maximum_iterations = iterations;
    options.parameter_tolerance = [(domain.1 - domain.0) * resolution];
    let plane = Plane {
        origin: XYZ::new(0., height * scale, 0.),
        normal: XYZ::new(0., normal_scale, 0.),
    };
    let report = curve_plane_intersection_with_options(&adapter, &plane, options)
        .map_err(|e| e.to_string())?;
    let plot = |p: XYZ<f64>| [p.x / scale, p.y / scale, p.z / scale];
    let mut paths = vec![
        line(
            sample_curve(&adapter, segments + 1)
                .into_iter()
                .map(plot)
                .collect(),
            "#aeb8c7",
        ),
        line(vec![[-0.2, height, 0.], [3.2, height, 0.]], "#285ed0"),
    ];
    let mut hits = line(
        report.intersections.iter().map(|p| plot(p.point)).collect(),
        "#d47327",
    );
    hits.points_only = true;
    paths.push(hits);
    for region in report.unresolved.iter().take(64) {
        let (a, b) = region.ranges[0];
        paths.push(line(
            (0..=8)
                .map(|i| plot(adapter.evaluate(a + (b - a) * i as f64 / 8.)))
                .collect(),
            "#c94943",
        ));
    }
    let raw = |p: XYZ<f64>| [p.x, p.y, p.z];
    let summary = json!({"demo":"curve-plane-search","family":family,"nominal_scale_m":scale,"source_domain":[domain.0,domain.1],"plane_height_m":plane.origin.y,"normal_scale":normal_scale,
  "tolerance_m":tolerance,"parameter_tolerance_native":options.parameter_tolerance[0],"complete_within_tolerance":report.is_complete_within_tolerance(),"candidate_count":report.intersections.len(),"unresolved_count":report.unresolved.len(),"visited_regions":report.visited_regions,"bounds_provided":provide_bounds,
  "intersections":report.intersections.iter().map(|p|json!({"point_m":raw(p.point),"parameter":p.t1,"kind":format!("{:?}",p.intersection_type)})).collect::<Vec<_>>(),
  "unresolved":report.unresolved.iter().map(|r|json!({"range":r.ranges[0],"reason":format!("{:?}",r.reason)})).collect::<Vec<_>>(),
  "displayed_unresolved_regions":report.unresolved.len().min(64),"all_ranges_retained_in_receipt":true,
  "scope":"完整只指保守排除或m误差内空间覆盖，点为残差复验候选，不认证根数/重根阶/重合拓扑。灰为原曲线，蓝为平面截线，橙为候选，红为最多64未解决域；原始回执保留全部域。"});
    Ok(Output::plot(summary, paths))
}
/// 合法外部曲线可以没有保守界。仅关闭本适配提供的证书，不改变Owner曲线或求值。
struct BoundsView<'a> {
    source: &'a dyn Curve<f64>,
    provided: bool,
}
impl Curve<f64> for BoundsView<'_> {
    fn evaluate(&self, t: f64) -> XYZ<f64> {
        self.source.evaluate(t)
    }
    fn tangent(&self, t: f64) -> XYZ<f64> {
        self.source.tangent(t)
    }
    fn derivative(&self, t: f64) -> XYZ<f64> {
        self.source.derivative(t)
    }
    fn parameter_range(&self) -> (f64, f64) {
        self.source.parameter_range()
    }
    fn conservative_bounds(&self, range: (f64, f64)) -> Option<(XYZ<f64>, XYZ<f64>)> {
        if self.provided {
            self.source.conservative_bounds(range)
        } else {
            None
        }
    }
}
