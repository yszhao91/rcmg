//! 同一被积函数对比原三规则；原核独立回执与解析值分开，不把拒绝伪装为0。
use crate::model::*;
use core::convert::Infallible;
use rcmg_calculus::{FixedRule, integrate_fixed_with};
use serde_json::{Value, json};
use std::cell::Cell;
fn value(kind: &str, x: f64) -> f64 {
    match kind {
        "degree8" => x.powi(8),
        "sin" => x.sin(),
        _ => x * x,
    }
}
fn primitive(kind: &str, x: f64) -> f64 {
    match kind {
        "degree8" => x.powi(9) / 9.,
        "sin" => -x.cos(),
        _ => x * x * x / 3.,
    }
}
/// 同一作者输入送原三规则；绘图独立取样，不计入数值操作的求值预算。
pub fn integration(v: &Value) -> Result<Output, String> {
    let a = number(v, "a", -100., 100.)?;
    let b = number(v, "b", -100., 100.)?;
    let n = count(v, "intervals", 0, 4096)?;
    // 原a/b/intervals调用保持x²与有限默认预算；显式传入非法值仍拒绝。
    let budget = if v.get("max_evaluations").is_none() {
        8192
    } else {
        count(v, "max_evaluations", 0, 8192)?
    };
    let kind = match v.get("function") {
        None => "square",
        Some(value) => value
            .as_str()
            .filter(|s| matches!(*s, "square" | "degree8" | "sin"))
            .ok_or("Unknown demo function")?,
    };
    let analytic = primitive(kind, b) - primitive(kind, a);
    let mut summary = serde_json::Map::new();
    let mut reports = vec![];
    let mut trapezoid_ok = false;
    for (name, rule) in [
        ("trapezoid", FixedRule::Trapezoidal { intervals: n }),
        ("simpson", FixedRule::Simpson { intervals: n }),
        ("gauss5", FixedRule::GaussLegendre5),
    ] {
        let calls = Cell::new(0);
        let result = integrate_fixed_with(
            |x| {
                calls.set(calls.get() + 1);
                Ok::<_, Infallible>(value(kind, x))
            },
            a,
            b,
            rule,
            budget,
        );
        let actual = result.as_ref().ok().copied();
        let error = result.as_ref().err().map(|e| format!("{e:?}"));
        summary.insert(name.into(), json!(actual));
        summary.insert(
            format!("{name}_error"),
            json!(actual.map(|x| (x - analytic).abs())),
        );
        if name == "trapezoid" {
            trapezoid_ok = actual.is_some();
        }
        reports.push(json!({"method":name,"status":if actual.is_some(){"evaluated"}else{"rejected"},"value":actual,
            "error_reason":error,"evaluations":calls.get(),"max_evaluations":budget}));
    }
    let status = if reports.iter().any(|r| r["status"] == "rejected") {
        "contains_rejections"
    } else {
        "evaluated"
    };
    summary.extend(
        json!({"demo":"fixed-quadrature","status":status,"function":kind,"rules":reports,
        "analytic":analytic,"intervals":n,"max_evaluations":budget,
        "budget_scope":"Each rule separately; graph samples are a separate display operation",
        "error_estimate":null,"error_is_analytic_comparison_not_certificate":true})
        .as_object()
        .unwrap()
        .clone(),
    );
    let points = (0..=64)
        .map(|i| {
            let x = a + (b - a) * i as f64 / 64.;
            [x, value(kind, x), 0.]
        })
        .collect();
    let mut trapezoids = vec![];
    if trapezoid_ok && a != b {
        for i in 0..n {
            let x0 = a + (b - a) * i as f64 / n as f64;
            let x1 = a + (b - a) * (i + 1) as f64 / n as f64;
            trapezoids.push([[x0, 0., 0.], [x1, 0., 0.], [x1, value(kind, x1), 0.]]);
            trapezoids.push([
                [x0, 0., 0.],
                [x1, value(kind, x1), 0.],
                [x0, value(kind, x0), 0.],
            ]);
        }
    }
    let mut output = Output::mesh(
        Value::Object(summary),
        trapezoids,
        vec![
            line(points, "#285ed0"),
            line(vec![[a, 0., 0.], [b, 0., 0.]], "#148563"),
        ],
    );
    output.scene.dimension = 2;
    output.scene.labels = vec![
        Label {
            point: [a, value(kind, a), 0.],
            text: match kind {
                "degree8" => "y = x⁸",
                "sin" => "y = sin(x)",
                _ => "y = x²",
            }
            .into(),
        },
        Label {
            point: [b, 0., 0.],
            text: format!("x · {n} intervals; budget per rule"),
        },
    ];
    Ok(output)
}
