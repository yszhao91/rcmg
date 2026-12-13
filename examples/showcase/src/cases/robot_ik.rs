//! 三关节平面位置IK的真实消费者；求解、数值导数和FK全部直接调用原Owner。
use crate::model::*;
use rcmg_core::XYZ;
use rcmg_robot::kinematics::{Joint, JointType, KinematicChain};
use serde_json::{Value, json};

pub fn run(v: &Value) -> Result<Output, String> {
    let lengths = array64(v, "lengths_m", 3)?;
    let seed = array64(v, "initial_angles_rad", 3)?;
    if lengths.iter().any(|x| *x < 0.1 || *x > 5.)
        || seed.iter().any(|x| x.abs() > core::f64::consts::TAU)
    {
        return Err("Links require [0.1,5]m; initial angles require [-TAU,TAU]rad".into());
    }
    let target = XYZ::new(
        number(v, "target_x_m", -16., 16.)?,
        number(v, "target_y_m", -16., 16.)?,
        0.,
    );
    let iterations = count(v, "max_iterations", 1, 400)?;
    let tolerance = number(v, "tolerance_m", 1e-9, 0.01)?;
    let damping = number(v, "initial_damping", 0., 10.)?;
    let mut chain = KinematicChain::new();
    for &length in &lengths {
        chain.add_joint(Joint::from_dh(JointType::Revolute, length, 0., 0., 0.));
    }
    let initial = positions(&lengths, &seed);
    let initial_error = (chain.end_effector_position(&seed) - target).length();
    let solution = chain.inverse_kinematics(&target, &seed, iterations, tolerance, damping);
    let solved = solution.as_ref().map(|q| positions(&lengths, q));
    let residual = solution
        .as_ref()
        .map(|q| (chain.end_effector_position(q) - target).length());
    let reach = lengths.iter().sum::<f64>();
    let p = [target.x, target.y, target.z];
    let mut lines = vec![line(initial.clone(), "#8894a7")];
    if let Some(points) = &solved {
        lines.push(line(points.clone(), "#148563"));
        lines.push(line(vec![*points.last().unwrap(), p], "#d46625"));
    }
    let tick = reach * 0.025;
    lines.push(line(
        vec![[p[0] - tick, p[1], 0.], [p[0] + tick, p[1], 0.]],
        "#d64b48",
    ));
    lines.push(line(
        vec![[p[0], p[1] - tick, 0.], [p[0], p[1] + tick, 0.]],
        "#d64b48",
    ));
    Ok(Output::mesh(json!({
        "demo":"robot-position-ik", "status":if solution.is_some(){"converged"}else{"unresolved"},
        "target_m":p,"lengths_m":lengths,"initial_angles_rad":seed,
        "initial_positions_m":initial,"solution_angles_rad":solution,"joint_positions_m":solved,
        "initial_residual_m":initial_error,"position_residual_m":residual,"tolerance_m":tolerance,
        "max_iterations":iterations,"initial_damping":damping,"outer_reach_m":reach,
        "outside_outer_reach":target.length()>reach,
        "method":"Original Optim adaptive LM + Calculus numerical Jacobian + Robot DH FK",
        "scope":"Position only, metres/radians; None is not an infeasibility proof. No hidden seed changes."
    }),vec![],lines).with_labels(vec![Label{point:p,text:"目标 / Target".into()}]))
}

fn positions(lengths: &[f64], angles: &[f64]) -> Vec<Point> {
    let mut chain = KinematicChain::new();
    let mut result = vec![[0.; 3]];
    for (i, &length) in lengths.iter().enumerate() {
        chain.add_joint(Joint::from_dh(JointType::Revolute, length, 0., 0., 0.));
        let p = chain.end_effector_position(&angles[..i + 1]);
        result.push([p.x, p.y, p.z]);
    }
    result
}
