//! 方向角的一/二阶AD和尺度；只组合原表达式，不在示例手写导数。
use crate::model::{Label, Output, line, number};
use rcmg_calculus::{evaluate_value_and_jacobian, evaluate_value_jacobian_hessians};
use rcmg_core::reduction::norm;
use rcmg_traits::DifferentiableScalar;
use serde_json::{Value, json};

fn angle<T: DifferentiableScalar>(v: &[T], factors: [f64; 2]) -> Vec<T> {
    vec![(v[0].clone() * T::constant(factors[0])).atan2(v[1].clone() * T::constant(factors[1]))]
}

pub fn run(input: &Value) -> Result<Output, String> {
    let x = number(input, "x", -4.0, 4.0)?;
    let y = number(input, "y", -4.0, 4.0)?;
    let sx = 10.0_f64.powf(number(input, "x_exponent", -200.0, 200.0)?);
    let sy = 10.0_f64.powf(number(input, "y_exponent", -200.0, 200.0)?);
    let world = [y * sy, x * sx];
    let parameters = match input["differentiate"].as_str() {
        Some("parameters") => true,
        Some("world") => false,
        _ => return Err("differentiate须为parameters或world".into()),
    };
    let second = match input["order"].as_str() {
        Some("first") => false,
        Some("second") => true,
        _ => return Err("order须为first或second".into()),
    };
    let point = if parameters { [y, x] } else { world };
    let factors = if parameters { [sy, sx] } else { [1.0; 2] };
    let result = if second {
        evaluate_value_jacobian_hessians(&point, |v| angle(v, factors))
            .map(|out| (out.values, out.jacobian, out.hessians))
    } else {
        evaluate_value_and_jacobian(&point, |v| angle(v, factors))
            .map(|out| (out.values, out.jacobian, vec![]))
    };
    let mut summary = json!({"demo":"atan2-differentiation","world_yx_m":world,"variable_order":["y","x"],
        "derivative_space":if parameters{"dimensionless_parameters"}else{"world_m"},"second_order":second,
        "gradient_units":if parameters{"rad/parameter"}else{"rad/m"},"hessian_units":if parameters{"rad/parameter²"}else{"rad/m²"},
        "scope":"数值压力情形不是现实物理场景尺寸；零点/不可表示导数显式拒绝，不签全尺度或分支连续性。"});
    match result {
        Err(error) => {
            summary["accepted"] = json!(false);
            summary["error_code"] = json!(format!("{error:?}"));
            summary["owner_error"] = json!(error.to_string());
        }
        Ok((values, jacobian, hessians)) => {
            let j = jacobian
                .to_dense()
                .map_err(|e| format!("读取Jacobian失败: {e:?}"))?;
            summary["accepted"] = json!(true);
            summary["angle_rad"] = json!(values[0]);
            summary["gradient_yx"] = json!([j[(0, 0)], j[(0, 1)]]);
            if second {
                let h = hessians[0]
                    .to_dense()
                    .map_err(|e| format!("读取Hessian失败: {e:?}"))?;
                summary["hessian_yx"] = json!([[h[(0, 0)], h[(0, 1)]], [h[(1, 0)], h[(1, 1)]]]);
            }
        }
    }
    let mut paths = vec![
        line(vec![[-1.2, 0.0, 0.0], [1.2, 0.0, 0.0]], "#ccd0d8"),
        line(vec![[0.0, -1.2, 0.0], [0.0, 1.2, 0.0]], "#ccd0d8"),
    ];
    let radius = norm(world.into_iter());
    let mut labels = vec![
        Label {
            point: [1.2, 0.0, 0.0],
            text: "X".into(),
        },
        Label {
            point: [0.0, 1.2, 0.0],
            text: "Y".into(),
        },
    ];
    if radius > 0.0 {
        let direction = [world[1] / radius, world[0] / radius, 0.0];
        paths.push(line(vec![[0.0; 3], direction], "#285ed0"));
        labels.push(Label {
            point: direction,
            text: "方向（仅显示归一化） / Direction".into(),
        });
    }
    let mut output = Output::plot(summary, paths);
    output.scene.labels = labels;
    Ok(output)
}
