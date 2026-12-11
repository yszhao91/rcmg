//! 面积质心与体积/惯性分成两个独立页面；这里仅输入适配和返回值可视化。
mod inputs;
use crate::model::{Label, Output, count, line};
use inputs::{Prepared, point};
use rcmg_core::XYZ;
use rcmg_mesh::{
    measurement::*, orientation::orient_triangle_winding_with_work,
    triangulate_polygon_3d_with_work,
};
use serde_json::{Value, json};

fn tensor(m: rcmg_core::Mat3<f64>) -> [[f64; 3]; 3] {
    [
        [m.x_axis.x, m.y_axis.x, m.z_axis.x],
        [m.x_axis.y, m.y_axis.y, m.z_axis.y],
        [m.x_axis.z, m.y_axis.z, m.z_axis.z],
    ]
}
pub fn run(id: &str, v: &Value) -> Result<Output, String> {
    let maximum_work = count(v, "max_work", 0, 1_000_000)?;
    let cancel = count(v, "cancel_after", 0, 1_000_000)?;
    let maximum_vertices = count(v, "max_vertices", 0, 512)?;
    let mut calls = 0;
    let mut work = |n: usize| -> Result<(), String> {
        calls += n;
        if calls > cancel {
            return Err("Cancelled".into());
        }
        if calls > maximum_work {
            return Err("WorkBudget".into());
        }
        Ok(())
    };
    let mut boundaries = vec![];
    let mut source_points = vec![];
    let mut source_triangles = vec![];
    let prepared: Result<Prepared, String> = if let Some(p) = inputs::manual(v)? {
        Ok(p)
    } else if id == "mesh-surface-properties" {
        let rings = inputs::surface(v)?;
        match triangulate_polygon_3d_with_work(&rings[0], &rings[1..], 1e-7, &mut work) {
            Ok(t) => Ok((rings.iter().flatten().copied().collect(), t, rings)),
            Err(e) => {
                source_points = rings.iter().flatten().copied().collect();
                boundaries = rings;
                Err(format!("{e:?}"))
            }
        }
    } else {
        inputs::solid(v)
    };
    let mut centroid = None;
    let options = MeshMeasureOptions {
        maximum_vertices,
        maximum_triangles: 512,
        maximum_work,
        volume_tolerance: 0.0,
    };
    let result: Result<Value, String> = match prepared {
        Err(e) => Err(e),
        Ok((p, t, b)) => {
            source_points = p;
            source_triangles = t;
            boundaries = b;
            if id == "mesh-surface-properties" {
                measure_triangle_surface_with_work(&source_points,&source_triangles,options,||work(1)).map(|m|{
                    centroid=Some(m.centroid);json!({"area_m2":m.area,"surface_centroid_m":point(m.centroid),"triangle_count":m.triangle_count})
                }).map_err(|e|format!("{e:?}"))
            } else {
                // 网格关联由同一Mesh Owner检查；作者仍须满足无自交和正确嵌套前提。
                let winding = orient_triangle_winding_with_work(&source_triangles, &mut work)
                    .and_then(|r| {
                        if !r.consistent || !r.closed_incidence {
                            return Err("InvalidClosedBoundary".into());
                        }
                        if r.triangles != source_triangles {
                            return Err("InconsistentProvidedWinding".into());
                        }
                        Ok(())
                    });
                winding.and_then(|()|integrate_triangle_boundary_with_work(&source_points,&source_triangles,options,||work(1)).map_err(|e|format!("{e:?}"))).map(|m|{
                    centroid=Some(m.centroid);json!({"volume_m3":m.volume,"boundary_signed_volume_m3":m.boundary_signed_volume,"surface_area_m2":m.surface_area,
                        "volume_centroid_m":point(m.centroid),"inertia_centroid_m5":tensor(m.inertia_about_centroid),"inertia_origin_m5":tensor(m.inertia_about_origin),"triangle_count":m.triangle_count})
                })
            }
        }
    };
    let cutaway = id == "mesh-mass-properties"
        && v["shape"] == "cavity"
        && v.get("vertices_m").is_none_or(Value::is_null)
        && source_points.len() >= 16
        && source_triangles.len() >= 24;
    let mut lines = boundaries
        .into_iter()
        .enumerate()
        .filter_map(|(index, mut r)| {
            let first = *r.first()?;
            r.push(first);
            Some(line(
                r.into_iter().map(point).collect(),
                if cutaway && index >= 6 {
                    "#d4871c"
                } else {
                    "#285ed0"
                },
            ))
        })
        .collect::<Vec<_>>();
    if lines.is_empty() && !source_points.is_empty() {
        let mut points = line(
            source_points.iter().copied().map(point).collect(),
            "#285ed0",
        );
        points.points_only = true;
        lines.push(points);
    }
    let triangles = source_triangles
        .iter()
        .enumerate()
        .filter(|(index, _)| {
            !cutaway || (*index < 12 && !matches!(*index, 2 | 3 | 6 | 7 | 10 | 11))
        })
        .filter_map(|(_, t)| {
            let a = *source_points.get(t[0])?;
            let b = *source_points.get(t[1])?;
            let c = *source_points.get(t[2])?;
            Some([point(a), point(b), point(c)])
        })
        .collect();
    let (status, error, properties) = match result {
        Ok(p) => ("measured", Value::Null, p),
        Err(e) => ("rejected", json!(e), Value::Null),
    };
    if let Some(c) = centroid {
        let extent = source_points
            .iter()
            .map(|p| (*p - c).length())
            .fold(0_f64, f64::max)
            .max(0.01)
            * 0.04;
        for d in [
            XYZ::new(extent, 0., 0.),
            XYZ::new(0., extent, 0.),
            XYZ::new(0., 0., extent),
        ] {
            lines.push(line(vec![point(c - d), point(c + d)], "#16a06b"));
        }
    }
    let (field, prefix, unit, kind) = if id == "mesh-surface-properties" {
        ("area_m2", "A", "m²", "面积质心")
    } else {
        ("volume_m3", "V", "m³", "体积质心")
    };
    let centroid_caption = properties
        .get(field)
        .and_then(Value::as_f64)
        .map(|value| {
            let text = if value.abs() < 0.001 {
                format!("{value:.3e}")
            } else {
                format!("{value:.4}")
            };
            format!("{prefix}≈{text} {unit} · {kind}")
        })
        .unwrap_or_else(|| kind.into());
    let mut output = Output::mesh(
        json!({"demo":id,"status":status,"error_reason":error,"properties":properties,"work_items":calls,
        "source_vertices_m":source_points.iter().copied().map(point).collect::<Vec<_>>(),"source_triangles":source_triangles,
        "accumulation":"f64, local scaled frame; floating result, no exact error certificate",
        "solid_precondition":"Closed, compatible winding, no self-intersection, correctly nested cavities; incidence is not an embedding certificate",
        "display_cutaway":cutaway,"units":"m / m² / m³ / unit-density inertia m⁵"}),
        triangles,
        lines,
    );
    if cutaway {
        output.scene.labels.push(Label {
            point: point(source_points[8]),
            text: "剖视：橙线为空腔边界 / Cavity cutaway".into(),
        });
    }
    output
        .scene
        .labels
        .extend(centroid.into_iter().map(|p| Label {
            point: point(p),
            text: centroid_caption.clone(),
        }));
    Ok(output)
}
