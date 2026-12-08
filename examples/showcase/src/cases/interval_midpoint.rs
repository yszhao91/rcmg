//! 单独展示规范区间中点；不同时混入四则运算，且不在显示层补算中点。
use crate::model::{Label, Output, line};
use rcmg_scalar::Interval64;
use serde_json::{Value, json};

pub fn run(input: &Value) -> Result<Output, String> {
    let bounds: [f64; 2] = serde_json::from_value(
        input
            .get("bounds")
            .cloned()
            .ok_or("Missing interval bounds")?,
    )
    .map_err(|error| error.to_string())?;
    if bounds.iter().any(|x| !x.is_finite()) {
        return Err("Finite interval endpoints required".into());
    }
    let interval = Interval64::new(bounds[0], bounds[1]).map_err(|error| format!("{error:?}"))?;
    let middle = interval.midpoint();
    let point = [middle, 0., 0.];
    Ok(Output::plot(
        json!({"bounds":bounds,"midpoint":middle,"inside":interval.contains(middle),
            "midpoint_bits_hex":format!("{:016x}",middle.to_bits())}),
        vec![
            line(vec![[bounds[0], 0., 0.], [bounds[1], 0., 0.]], "#285ed0"),
            line(vec![point], "#148563"),
        ],
    )
    .with_labels(vec![Label {
        point,
        text: format!("midpoint={middle:e}"),
    }]))
}
