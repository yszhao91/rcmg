use crate::model::*;
use rcmg_core::XYZ;
use serde_json::{Value, json};

/// 原刚体积分，保留指定阻尼；时间步与渲染帧率无关。
pub fn gravity(v: &Value) -> Result<Output, String> {
    let steps = count(v, "steps", 1, 256)?;
    let dt = number(v, "dt", 0.001, 0.05)? as f32;
    let gravity = number(v, "gravity", 0., 20.)? as f32;
    let damping = number(v, "damping", 0., 2.)? as f32;
    let mut body = rcmg_physics::RigidBody::new(1.);
    body.position = XYZ::new(0., 10., 0.);
    body.linear_damping = damping;
    let mut points = vec![[0., 10., 0.]];
    for i in 0..steps {
        body.apply_force(XYZ::new(0., -gravity, 0.));
        body.integrate(dt);
        points.push([(i + 1) as f64 * dt as f64, body.position.y as f64, 0.]);
    }
    Ok(Output::plot(
        json!({"position":xyz(body.position),"velocity":xyz(body.velocity),"time_s":steps as f64*dt as f64,"damping":damping}),
        vec![line(points, "#148563")],
    ))
}
