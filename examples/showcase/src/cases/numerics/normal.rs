use crate::model::*;
use serde_json::{Value, json};

/// 正态 PDF 与真实 Box–Muller 样本；不把固定样本称为随机生成器。
pub fn normal(v: &Value) -> Result<Output, String> {
    let mean = number(v, "mean", -20., 20.)? as f32;
    let sigma = number(v, "sigma", 0.01, 10.)? as f32;
    let distribution = rcmg_stats::Normal::new(mean, sigma).ok_or("Invalid normal distribution")?;
    let points = (0..=128)
        .map(|i| {
            let x = mean + sigma * (-4. + 8. * i as f32 / 128.);
            [x as f64, distribution.pdf(x) as f64, 0.]
        })
        .collect();
    let samples =
        [(0.1, 0.2), (0.3, 0.8), (0.5, 0.4), (0.8, 0.6)].map(|(a, b)| distribution.sample(a, b));
    Ok(Output::plot(
        json!({"mean":mean,"sigma":sigma,"fixed_uniform_samples":samples}),
        vec![line(points, "#285ed0")],
    ))
}
