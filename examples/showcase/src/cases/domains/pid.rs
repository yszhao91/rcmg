use crate::model::*;
use rcmg_core::XYZ;
use serde_json::{Value, json};

/// PID 控制原刚体位置：控制器输出为力，原刚体积分消费该力。
pub fn pid(v: &Value) -> Result<Output, String> {
    let target = number(v, "target", -10., 10.)?;
    let kp = number(v, "kp", 0., 10.)?;
    let kd = number(v, "kd", 0., 10.)?;
    let mut controller = rcmg_autonomous::PidController::new(kp, 0., kd);
    let mut body = rcmg_physics::RigidBody::new(1.);
    body.linear_damping = 0.5;
    let mut points = vec![[0., 0., 0.]];
    for i in 0..200 {
        let force = controller.compute(target, body.position.x as f64, 0.02);
        body.apply_force(XYZ::new(force as f32, 0., 0.));
        body.integrate(0.02);
        points.push([(i + 1) as f64 * 0.02, body.position.x as f64, 0.]);
    }
    Ok(Output::plot(
        json!({"final_position":body.position.x,"target":target,"error":target-body.position.x as f64}),
        vec![
            line(points, "#148563"),
            line(vec![[0., target, 0.], [4., target, 0.]], "#bd3657"),
        ],
    ))
}
