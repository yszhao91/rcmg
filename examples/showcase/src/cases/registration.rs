//! 三个独立能力入口；只构造作者数据、调用唯一Owner和整理原始结果。
mod display;
mod inputs;
mod odometry;
use crate::model::{Output, count, number};
use rcmg_algo::pointcloud::{
    icp::{ICPOptions, IcpTarget, icp},
    ndt::{NdtOptions, NdtTarget, NdtTargetOptions, ndt},
};
use rcmg_core::{Mat4, XYZ};
use serde_json::{Value, json};

pub fn run(id: &str, v: &Value) -> Result<Output, String> {
    if id == "odometry-rigid" {
        return odometry::run(v);
    }
    let scale = number(v, "scale_m", 0.01, 100.)?;
    let yaw = number(v, "yaw_rad", -0.15, 0.15)?;
    let offset = XYZ::new(
        number(v, "offset_x_m", -2., 2.)?,
        number(v, "offset_y_m", -2., 2.)?,
        number(v, "offset_z_m", -2., 2.)?,
    );
    let noise = number(v, "noise_m", 0., 0.03)?;
    let layers = count(v, "layers", 3, 12)?;
    let iterations = count(v, "maximum_iterations", 1, 200)?;
    let initial = Mat4::from_translation(XYZ::new(number(v, "initial_x_m", -100., 100.)?, 0., 0.));
    let target_points = inputs::cloud(
        v.get("shape")
            .and_then(Value::as_str)
            .unwrap_or("landmarks"),
        scale,
        layers,
    )?;
    let source_matrix = Mat4::from_translation(offset) * Mat4::from_rotation_z(yaw);
    let source: Vec<_> = target_points
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            // 可重放的采样扰动，只构造输入，不替代配准；幅度m。
            let phase = i as f64 * 2.399963229728653;
            display::apply(source_matrix, p)
                + XYZ::new(phase.sin(), (phase * 1.7).cos(), (phase * 0.8).sin()) * noise
        })
        .collect();
    let start: Vec<_> = source.iter().map(|&p| display::apply(initial, p)).collect();
    let result = if id == "registration-icp" {
        let gate = number(v, "gate_m", 0., 10.)?;
        IcpTarget::new(&target_points, 1000)
            .and_then(|target| {
                icp(
                    &source,
                    &target,
                    ICPOptions {
                        maximum_iterations: iterations,
                        tolerance_m: 1e-7 * scale,
                        initial_transform: Some(initial),
                        maximum_correspondence_distance_m: Some(gate),
                        maximum_points: 1000,
                    },
                )
            })
            .map(|r| {
                (
                    r.result.transform,
                    json!({"termination":format!("{:?}",r.termination),
                "iterations":r.result.iterations,"rms_m":r.result.error,
                "matched_points":r.matched_points,"source_points":r.source_points}),
                )
            })
    } else {
        let resolution = number(v, "resolution_m", 0.01, 10.)?;
        NdtTarget::new(&target_points,NdtTargetOptions {resolution_m:resolution,
            maximum_points:1000,maximum_cells:1000,..Default::default()}).and_then(|target| {
            let initial_score=target.score(&source,initial,0.55,1000)?;
            ndt(&source,&target,NdtOptions {initial_transform:initial,maximum_iterations:iterations,
                translation_tolerance_m:1e-7*scale,maximum_points:1000,..Default::default()})
                .map(|r|(r.transform,json!({"termination":format!("{:?}",r.optimization.termination),
                    "iterations":r.optimization.iterations,"mean_response":r.score.mean_response,
                    "initial_mean_response":initial_score.mean_response,"cost":r.optimization.cost,
                    "matched_points":r.score.matched_points,"source_points":r.score.source_points,
                    "cells":target.cell_count(),"discarded_cells":target.discarded_cell_count(),
                    "accepted_steps":r.optimization.accepted_steps,"rejected_steps":r.optimization.rejected_steps,
                    "gaussian_cells":target.cells().map(|c|json!({"key":c.key,"mean_m":display::xyz(c.mean_m),
                        "covariance_m2":[display::xyz(c.covariance_m2.x_axis),display::xyz(c.covariance_m2.y_axis),display::xyz(c.covariance_m2.z_axis)],
                        "samples":c.sample_count})).collect::<Vec<_>>()})))
        })
    };
    let inputs = json!({"source_m":source.iter().map(|&p|display::xyz(p)).collect::<Vec<_>>(),
        "target_m":target_points.iter().map(|&p|display::xyz(p)).collect::<Vec<_>>(),
        "initial_transform":display::matrix(initial),"source_count":source.len(),
        "scope":"local rigid registration; authored sample identities are an independent diagnostic, not nearest-neighbor identities"});
    match result {
        Ok((matrix, mut summary)) => {
            summary["status"] = json!("candidate");
            summary["transform"] = json!(display::matrix(matrix));
            summary["known_pair_rms_m"] = json!(display::pair_rms(&source, &target_points, matrix));
            summary["initial_known_pair_rms_m"] =
                json!(display::pair_rms(&source, &target_points, initial));
            summary["inputs"] = inputs;
            let finish: Vec<_> = source.iter().map(|&p| display::apply(matrix, p)).collect();
            Ok(display::output(
                summary,
                &target_points,
                &start,
                Some(&finish),
            ))
        }
        Err(e) => Ok(display::output(
            json!({"status":"rejected","error":format!("{e:?}"),"inputs":inputs}),
            &target_points,
            &start,
            None,
        )),
    }
}
