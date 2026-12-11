//! 两个独立示例：外部样本积分、单位圆比例。只准备输入/画图并调用原Owner。
use crate::model::{Label, Output, count, line, number};
use rcmg_core::XY;
use rcmg_stats::{MonteCarlo, Sobol2};
use serde_json::{Value, json};

fn points(v: &Value) -> Result<Vec<XY<f64>>, String> {
    if let Some(values) = v.get("samples").filter(|v| !v.is_null()) {
        let values = values
            .as_array()
            .filter(|v| v.len() <= 4096)
            .ok_or("samples must be an array of at most4096 points")?;
        return values
            .iter()
            .map(|p| {
                let p = p
                    .as_array()
                    .filter(|v| v.len() == 2)
                    .ok_or("sample must be [u,v]")?;
                Ok(XY::new(
                    p[0].as_f64().ok_or("sample u must be numeric")?,
                    p[1].as_f64().ok_or("sample v must be numeric")?,
                ))
            })
            .collect();
    }
    let n = count(v, "count", 0, 4096)?;
    let seed = v["seed"]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or("seed must be u32")?;
    Ok(Sobol2::with_digital_shift([seed, seed.rotate_left(13)])
        .take(n)
        .collect())
}
fn point_path(points: Vec<[f64; 3]>, color: &'static str) -> crate::model::Path {
    let mut path = line(points, color);
    path.points_only = true;
    path
}
pub fn run(id: &str, v: &Value) -> Result<Output, String> {
    let mut points = points(v)?;
    if id == "pi-estimate" && v.get("samples").is_none_or(Value::is_null) {
        for point in &mut points {
            point.x = 2. * point.x - 1.;
            point.y = 2. * point.y - 1.;
        }
    }
    let budget = count(v, "max_samples", 0, 4096)?;
    let cancel = count(v, "cancel_after", 0, 4096)?;
    if id == "pi-estimate" {
        return pi(&points, budget, cancel);
    }
    let (a, b) = (number(v, "a", -8., 8.)?, number(v, "b", -8., 8.)?);
    let function = v["function"]
        .as_str()
        .filter(|v| matches!(*v, "square" | "sin"))
        .ok_or("function must be square or sin")?;
    let f = |x: f64| if function == "square" { x * x } else { x.sin() };
    let analytic = if function == "square" {
        (b.powi(3) - a.powi(3)) / 3.
    } else {
        a.cos() - b.cos()
    };
    let samples: Vec<_> = points.iter().map(|p| p.x).collect();
    let mut evaluated = vec![];
    let mut callback_calls = 0;
    let result = rcmg_calculus::monte_carlo_with(
        |x| {
            callback_calls += 1;
            if evaluated.len() >= cancel {
                return Err("Cancelled");
            }
            let y = f(x);
            evaluated.push([x, y, 0.]);
            Ok(y)
        },
        a,
        b,
        &samples,
        budget,
    );
    let mut paths = vec![line(
        (0..=128)
            .map(|i| {
                let x = a + (b - a) * (i as f64 / 128.);
                [x, f(x), 0.]
            })
            .collect(),
        "#8795a8",
    )];
    paths.push(line(vec![[a, 0., 0.], [b, 0., 0.]], "#b5bdcc"));
    let mut displayed_stems = 0;
    // 高度线只展示已求值的输入，最多64根；返回值仍来自同一Calculus内核。
    for &p in evaluated
        .iter()
        .step_by(evaluated.len().div_ceil(64).max(1))
    {
        paths.push(line(vec![[p[0], 0., 0.], p], "#bbcaeb"));
        displayed_stems += 1;
    }
    if let Ok(value) = &result
        && a != b
    {
        let height = value / (b - a);
        paths.push(line(vec![[a, height, 0.], [b, height, 0.]], "#27815a"));
    }
    paths.push(point_path(evaluated.clone(), "#285ed0"));
    let summary = match result {
        Ok(value) => {
            json!({"demo":id,"status":"estimated","value":value,"analytic":analytic,"absolute_difference":(value-analytic).abs(),"error_reason":null})
        }
        Err(error) => {
            json!({"demo":id,"status":"rejected","value":null,"analytic":analytic,"absolute_difference":null,"error_reason":format!("{error:?}")})
        }
    };
    let mut summary = summary;
    summary["source_points"] = json!(points.iter().map(|p| [p.x, p.y]).collect::<Vec<_>>());
    summary["sample_count"] = json!(samples.len());
    summary["evaluations"] = json!(evaluated.len());
    summary["displayed_stems"] = json!(displayed_stems);
    summary["callback_invocations"] = json!(callback_calls);
    summary["evaluated_points"] = json!(evaluated);
    summary["max_samples"] = json!(budget);
    summary["sample_source"] = json!(if v.get("samples").is_some_and(|v| !v.is_null()) {
        "author points"
    } else {
        "Sobol2 digital XOR shift; not independent RNG"
    });
    summary["error_estimate"] = Value::Null;
    summary["scope"] = json!(
        "Dimensionless demo; blue points are actual function evaluations, grey curve is independent preview sampling. Analytic comparison is not a confidence interval."
    );
    let labels = if a == b {
        vec![Label {
            point: [a, 0., 0.],
            text: format!("a=b={a:.2}"),
        }]
    } else {
        vec![
            Label {
                point: [a, 0., 0.],
                text: format!("a={a:.2}"),
            },
            Label {
                point: [b, 0., 0.],
                text: format!("b={b:.2}"),
            },
        ]
    };
    Ok(Output::plot(summary, paths).with_labels(labels))
}
fn pi(points: &[XY<f64>], budget: usize, cancel: usize) -> Result<Output, String> {
    let mut polls = 0;
    let result = MonteCarlo::estimate_pi_with(points, budget, || {
        let stop = polls >= cancel;
        polls += 1;
        stop
    });
    let mut paths = vec![
        line(
            vec![
                [-1., -1., 0.],
                [1., -1., 0.],
                [1., 1., 0.],
                [-1., 1., 0.],
                [-1., -1., 0.],
            ],
            "#b5bdcc",
        ),
        line(
            (0..=128)
                .map(|i| {
                    let a = i as f64 * core::f64::consts::TAU / 128.;
                    [a.cos(), a.sin(), 0.]
                })
                .collect(),
            "#8795a8",
        ),
    ];
    paths.push(line(vec![[-1., 0., 0.], [1., 0., 0.]], "#e2e5eb"));
    paths.push(line(vec![[0., -1., 0.], [0., 1., 0.]], "#e2e5eb"));
    // 分组颜色只是原输入的显示，不把页面分类/计数用作算法返回值。
    for (inside, color) in [(true, "#285ed0"), (false, "#e18c35")] {
        paths.push(point_path(
            points
                .iter()
                .filter(|p| (p.x * p.x + p.y * p.y <= 1.) == inside)
                .map(|p| [p.x, p.y, 0.])
                .collect(),
            color,
        ));
    }
    let summary = match result {
        Ok(value) => {
            json!({"status":"estimated","value":value,"absolute_difference":(value-core::f64::consts::PI).abs(),"error_reason":null})
        }
        Err(error) => {
            json!({"status":"rejected","value":null,"absolute_difference":null,"error_reason":format!("{error:?}")})
        }
    };
    let mut summary = summary;
    summary["demo"] = json!("pi-estimate");
    summary["analytic"] = json!(core::f64::consts::PI);
    summary["source_points"] = json!(points.iter().map(|p| [p.x, p.y]).collect::<Vec<_>>());
    summary["sample_count"] = json!(points.len());
    summary["cancel_polls"] = json!(polls);
    summary["max_samples"] = json!(budget);
    summary["error_estimate"] = Value::Null;
    summary["scope"] = json!(
        "4 times native floating-point unit-disk membership proportion. Caller supplies uniform square samples; deterministic Sobol points do not provide independent-random confidence intervals. Preview colors are not the return-value oracle."
    );
    Ok(Output::plot(summary, paths).with_labels(vec![
        Label {
            point: [-1., -1., 0.],
            text: "(-1,-1)".into(),
        },
        Label {
            point: [1., -1., 0.],
            text: "(1,-1)".into(),
        },
        Label {
            point: [0., 1., 0.],
            text: "r=1".into(),
        },
    ]))
}
