use crate::model::*;
use rcmg_core::XYZ;
use serde_json::{Value, json};

/// checked PCA 法线，平面由输入坡度定义；法线正负未定。
pub fn normal(v: &Value) -> Result<Output, String> {
    let sx = number(v, "slope_x", -4., 4.)? as f32;
    let sy = number(v, "slope_y", -4., 4.)? as f32;
    let points = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.), (0., 0.)]
        .map(|(x, y)| XYZ::new(x, y, sx * x + sy * y));
    let n = rcmg_algo::pointcloud::normal::try_estimate_normal_pca(points[4], &points)
        .map_err(|e| format!("PCA: {e:?}"))?;
    let mut boundary = points[..4].iter().copied().map(xyz).collect::<Vec<_>>();
    boundary.push(boundary[0]);
    Ok(Output::mesh(
        json!({"normal":xyz(n),"sign":"undetermined"}),
        vec![],
        vec![
            line(boundary, "#285ed0"),
            line(vec![[0.; 3], xyz(n)], "#148563"),
        ],
    ))
}
