use crate::model::*;
use serde_json::{Value, json};

/// 原 DH 链逐前缀 FK，长度以 m、输入关节角以 rad。
pub fn robot(v: &Value) -> Result<Output, String> {
    use rcmg_robot::kinematics::{Joint, JointType, KinematicChain};
    let q = array(v, "angles", 3)?;
    let lengths = array(v, "lengths", 3)?;
    if lengths.iter().any(|x| *x <= 0. || *x > 5.)
        || q.iter().any(|x| x.abs() > std::f32::consts::TAU)
    {
        return Err("Invalid links or angles".into());
    }
    let q = q.iter().map(|x| *x as f64).collect::<Vec<_>>();
    let mut chain = KinematicChain::new();
    let mut path = vec![[0.; 3]];
    for i in 0..3 {
        chain.add_joint(Joint::from_dh(
            JointType::Revolute,
            lengths[i] as f64,
            0.,
            0.,
            0.,
        ));
        let p = chain.end_effector_position(&q[..i + 1]);
        path.push([p.x, p.y, p.z]);
    }
    Ok(Output::mesh(
        json!({"end_effector":path.last(),"joint_positions":path,"angle_unit":"rad","length_unit":"m"}),
        vec![],
        vec![line(path, "#148563")],
    ))
}
