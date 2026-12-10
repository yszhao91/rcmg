//! 机体局部增量的真实累计；位置/朝向直接读取Autonomous Pose。
use super::display::xyz;
use crate::model::{Output, count, line, number};
use rcmg_autonomous::localization::{Odometry, Pose};
use rcmg_core::{Quat, XYZ};
use serde_json::{Value, json};
pub(super) fn run(v: &Value) -> Result<Output, String> {
    let steps = count(v, "steps", 1, 60)?;
    let distance = number(v, "forward_m", 0.01, 2.)?;
    let yaw = number(v, "turn_rad", -core::f64::consts::PI, core::f64::consts::PI)?;
    let mut odometry = Odometry::with_history_limit(steps);
    let delta = Pose::new(XYZ::new(distance, 0., 0.), Quat::from_rotation_z(yaw));
    let mut path = vec![[0.; 3]];
    let mut headings = vec![];
    for _ in 0..steps {
        odometry.update(delta).map_err(|e| e.to_string())?;
        let p = odometry.get_pose();
        path.push(xyz(p.position));
        let direction = p
            .transform_point(&XYZ::new(distance * 0.4, 0., 0.))
            .map_err(|e| e.to_string())?;
        headings.push(line(vec![xyz(p.position), xyz(direction)], "#148563"));
    }
    headings.insert(0, line(path.clone(), "#285ed0"));
    let mut out = Output::plot(
        json!({"steps":steps,"positions_m":path,
        "final_transform":super::display::matrix(odometry.get_pose().to_matrix().map_err(|e|e.to_string())?),
        "scope":"body-local translation then rotation; not world-coordinate addition"}),
        headings,
    );
    out.scene.dimension = 2;
    Ok(out)
}
