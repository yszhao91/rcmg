//! 生成两张同坐标线网。普通线表示实际采样行列，挖填使用 Mesh 的细三角合同。
use crate::model::{Output, line};
use rcmg_mesh::measurement::{EarthworkGrid, MeshMeasureOptions};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    x_m: Vec<f64>,
    z_m: Vec<f64>,
    existing_m: Vec<f64>,
    design_m: Vec<f64>,
}

pub(super) fn run(v: &Value) -> Result<Output, String> {
    let Input {
        x_m,
        z_m,
        existing_m,
        design_m,
    } = serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
    let (w, h) = (x_m.len(), z_m.len());
    if !(2..=256).contains(&w) || !(2..=256).contains(&h) || w * h > 4096 {
        return Err("Each axis needs 2..256 samples, at most 4096 points total".into());
    }
    if existing_m.len() != w * h || design_m.len() != w * h {
        return Err(format!("Each elevation array requires {} samples", w * h));
    }
    let q = EarthworkGrid::Rectilinear {
        x_m: &x_m,
        z_m: &z_m,
    }
    .measure(
        &existing_m,
        &design_m,
        1.,
        [0, 0, w - 1, h - 1],
        MeshMeasureOptions::default(),
    )
    .map_err(|e| e.to_string())?;
    let mut lines = Vec::with_capacity(2 * (w + h));
    for (values, color) in [(&existing_m, "#be661e"), (&design_m, "#008974")] {
        let point = |x: usize, z: usize| [x_m[x], values[z * w + x], z_m[z]];
        for z in 0..h {
            lines.push(line((0..w).map(|x| point(x, z)).collect(), color));
        }
        for x in 0..w {
            lines.push(line((0..h).map(|z| point(x, z)).collect(), color));
        }
    }
    Ok(Output::mesh(
        json!({"cut_m3":q.cut_m3,"fill_m3":q.fill_m3,
        "net_cut_m3":q.cut_m3-q.fill_m3,"cells":(w-1)*(h-1)}),
        vec![],
        lines,
    ))
}
