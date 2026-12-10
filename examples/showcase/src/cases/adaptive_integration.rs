//! 自适应积分真实终止；可预期预算失败作为带状态回执展示，不伪装成积分成功。
use crate::model::{Output, count, line, number};
use rcmg_calculus::integrate::{IntegrationOptions, adaptive_simpson_with};
use serde_json::{Value, json};
pub fn run(v: &Value) -> Result<Output, String> {
    let a = number(v, "a", -10., 10.)?;
    let b = number(v, "b", -10., 10.)?;
    let epsilon = number(v, "epsilon", 1e-14, 1e-2)?;
    let depth = count(v, "max_depth", 0, 32)? as u32;
    let budget = count(v, "max_evaluations", 1, 100000)?;
    // 只记录真实Owner回调，显示最多1024点；不在页面模拟求值/自适应分割。
    let mut sampled_evaluations = 0_usize;
    let mut shown_samples = Vec::new();
    let result = adaptive_simpson_with(
        |x: f64| {
            sampled_evaluations += 1;
            let y = x.exp();
            if shown_samples.len() < 1024 {
                shown_samples.push([x, y, 0.]);
            }
            Ok::<_, core::convert::Infallible>(y)
        },
        a,
        b,
        IntegrationOptions {
            absolute_error: epsilon,
            max_depth: depth,
            max_evaluations: budget,
        },
    );
    let analytic = b.exp() - a.exp();
    let mut summary = match result {
        Ok(r) => {
            json!({"termination":"estimated_converged","value":r.value,"estimated_error":r.estimated_error,"evaluations":r.evaluations,"analytic":analytic,"actual_error":(r.value-analytic).abs(),"error_is_estimate_not_certificate":true})
        }
        Err(e) => {
            json!({"termination":format!("{e:?}"),"value":null,"analytic":analytic,"error_is_estimate_not_certificate":true})
        }
    };
    summary["sampled_evaluations"] = json!(sampled_evaluations);
    summary["displayed_evaluations"] = json!(shown_samples.len());
    summary["display_limit"] = json!(1024);
    let points = (0..=128)
        .map(|i| {
            let x = a + (b - a) * i as f64 / 128.;
            [x, x.exp(), 0.]
        })
        .collect();
    let mut lines = vec![
        line(points, "#285ed0"),
        line(vec![[a, 0., 0.], [b, 0., 0.]], "#148563"),
    ];
    lines.extend(
        shown_samples
            .into_iter()
            .map(|point| line(vec![point], "#c44b30")),
    );
    Ok(Output::plot(summary, lines))
}
