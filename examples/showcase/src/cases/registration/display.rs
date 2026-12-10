//! 原点云/变换的显示投影；点只绘点，不把不相关样本串成折线。
use crate::model::{Frame, Output, line};
use rcmg_core::{Mat4, XYZ, XYZW, reduction::norm};
use serde_json::Value;
pub(super) fn xyz(p: XYZ<f64>) -> [f64; 3] {
    [p.x, p.y, p.z]
}
pub(super) fn apply(m: Mat4<f64>, p: XYZ<f64>) -> XYZ<f64> {
    let v = m * XYZW::new(p.x, p.y, p.z, 1.);
    XYZ::new(v.x, v.y, v.z)
}
pub(super) fn matrix(m: Mat4<f64>) -> [[f64; 4]; 4] {
    [m.x_axis, m.y_axis, m.z_axis, m.w_axis].map(|p| [p.x, p.y, p.z, p.w])
}
pub(super) fn pair_rms(source: &[XYZ<f64>], target: &[XYZ<f64>], m: Mat4<f64>) -> f64 {
    norm(
        source
            .iter()
            .zip(target)
            .flat_map(|(&p, &q)| (apply(m, p) - q).into_iter()),
    ) / (source.len() as f64).sqrt()
}
fn scene(target: &[XYZ<f64>], points: &[XYZ<f64>], color: &'static str) -> crate::model::Scene {
    let mut out = Output::plot(
        Value::Null,
        vec![
            line(target.iter().copied().map(xyz).collect(), "#285ed0"),
            line(points.iter().copied().map(xyz).collect(), color),
        ],
    );
    out.scene.dimension = 3;
    for p in &mut out.scene.lines {
        p.points_only = true;
    }
    out.scene
}
pub(super) fn output(
    summary: Value,
    target: &[XYZ<f64>],
    start: &[XYZ<f64>],
    finish: Option<&[XYZ<f64>]>,
) -> Output {
    let before = scene(target, start, "#bd3657");
    let mut out = Output::plot(summary.clone(), vec![]);
    out.scene = before.clone();
    out.frames.push(Frame {
        title: "求解前：蓝目标、红来源 / Before".into(),
        summary: summary.clone(),
        scene: before,
    });
    if let Some(finish) = finish {
        out.scene = scene(target, finish, "#148563");
        out.frames.push(Frame {
            title: "求解后：蓝目标、绿候选 / After".into(),
            summary,
            scene: out.scene.clone(),
        });
    }
    out
}
