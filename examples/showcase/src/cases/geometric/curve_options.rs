//! 示例输入选项，不是算法数据模型；作者/求解状态仍由原库拥有。
use crate::model::number;
use serde_json::Value;

pub(super) struct Input<'a> {
    pub shape: &'a str,
    pub fraction: f32,
    pub solve_parameter: bool,
}

pub(super) fn parse<'a>(value: &'a Value, kind: &str) -> Result<Input<'a>, String> {
    let fraction = value
        .get("fraction")
        .map(|_| number(value, "fraction", 0.0, 1.0))
        .transpose()?
        .unwrap_or(0.4) as f32;
    let solve_for = value
        .get("solve_for")
        .map(|v| v.as_str().ok_or("solve_for must be a string"))
        .transpose()?
        .unwrap_or("point");
    let solve_parameter = match solve_for {
        "point" => false,
        "parameter" => true,
        _ => return Err("solve_for must be point or parameter".into()),
    };
    Ok(Input {
        shape: value
            .get("curve")
            .map(|v| v.as_str().ok_or("curve must be a string"))
            .transpose()?
            .unwrap_or(if kind == "PointCurveDistance" {
                "line"
            } else {
                "bezier"
            }),
        fraction,
        solve_parameter,
    })
}
