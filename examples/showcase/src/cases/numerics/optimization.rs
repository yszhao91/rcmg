use crate::model::*;
use rcmg_core::XYZ;
use serde_json::{Value, json};

/// 原梯度下降求解平移二次目标；轨迹记录真实梯度回调访问的点。
pub fn optimization(v: &Value) -> Result<Output, String> {
    let start = array(v, "start", 3)?;
    let target = array(v, "target", 3)?;
    let rate = number(v, "rate", 0.001, 0.49)? as f32;
    let iterations = count(v, "iterations", 1, 512)?;
    let target = XYZ::new(target[0], target[1], target[2]);
    let path = std::cell::RefCell::new(Vec::new());
    let result = rcmg_optim::GradientDescent::new(rate, iterations, 1e-6).minimize(
        XYZ::new(start[0], start[1], start[2]),
        |p| {
            path.borrow_mut().push(xyz(p));
            (p - target) * 2.
        },
    );
    let mut points = path.into_inner();
    points.push(xyz(result));
    Ok(Output::mesh(
        json!({"solution":xyz(result),"target":xyz(target),"error":(result-target).length(),
        "note":"Legacy optimizer has no termination report; do not infer convergence from return alone"}),
        vec![],
        vec![line(points, "#148563")],
    ))
}
