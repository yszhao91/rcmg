use super::snapshot::*;
use crate::model::{Output, number};
use rcmg_cad::api::{analysis::measurement::*, modeling::direct::*};
use serde_json::{Value, json};

pub fn run(kind: &str, v: &Value) -> Result<Output, String> {
    let s = number(v, "scale", 0.25, 4.)? as f32;
    let distance = number(v, "distance", -1., 2.)? as f32 * s;
    if distance.abs() < 0.05 * s {
        return Err("Pull magnitude must be at least .05 times scale".into());
    }
    let mut a = allocator();
    let base = face([0.; 3], s, &mut a)?;
    let mut frames = vec![frame(
        &base,
        "闭合轮廓成面 / Closed profile",
        json!({"type":"create-face"}),
    )?];
    let body = extrude_open_face(&base, &base.faces[0].id, s, &mut a)
        .map_err(|e| format!("Extrude profile: {e:?}"))?;
    let mut source = body.source;
    let cap = body.primary_face;
    let mut current = frame(
        &source,
        "挤压为闭体 / Extrude solid",
        json!({"evolution":body.evolution}),
    )?;
    current.summary["volume_m3"] = json!(volume(&source)?);
    frames.push(current);
    let neighbor = if kind == "scene-scope" {
        let origin = v
            .get("neighbor_offset_m")
            .map(super::input::coordinates)
            .transpose()?
            .unwrap_or([1.5 * s, 0., 0.]);
        let other = face(origin, s, &mut a)?;
        let solid = extrude_open_face(&other, &other.faces[0].id, s, &mut a)
            .map_err(|e| format!("Neighbor: {e:?}"))?;
        Some(frame(
            &solid.source,
            "独立对象 / Independent definition",
            json!({"scope":"neighbor"}),
        )?)
    } else {
        None
    };
    if kind != "patch-pull" && kind != "scene-scope" {
        return Err("Unknown solid modeling scenario".into());
    }
    let cap_plane = *source
        .faces
        .iter()
        .find(|f| f.id == cap)
        .and_then(|f| f.plane())
        .ok_or("Cap lost plane")?;
    // 输入四个世界点由原Face坐标架投影为UV；只是作者数据适配，不求交或分面。
    let uv = |x: f32, y: f32| {
        let delta = [
            x - cap_plane.origin[0],
            y - cap_plane.origin[1],
            s - cap_plane.origin[2],
        ];
        [
            delta.iter().zip(cap_plane.u_axis).map(|(d, a)| d * a).sum(),
            delta.iter().zip(cap_plane.v_axis).map(|(d, a)| d * a).sum(),
        ]
    };
    let [x0, y0, x1, y1] = v
        .get("patch_fraction")
        .map(super::input::coordinates)
        .transpose()?
        .unwrap_or([0.25, 0.25, 0.75, 0.75]);
    if x0 < 0.02 || y0 < 0.02 || x1 > 0.98 || y1 > 0.98 || x1 - x0 < 0.05 || y1 - y0 < 0.05 {
        return Err("patch_fraction requires an interior rectangle at least .05 wide/high".into());
    }
    let ring = [
        uv(x0 * s, y0 * s),
        uv(x1 * s, y0 * s),
        uv(x1 * s, y1 * s),
        uv(x0 * s, y1 * s),
    ];
    let mut patch = None;
    for i in 0..4 {
        let result = insert_planar_face_line(
            &source,
            &cap,
            ring[i],
            ring[(i + 1) % 4],
            DirectBodyLineBudget::default(),
            &mut a,
        )
        .map_err(|e| format!("Draw on solid cap: {e:?}"))?;
        let change = match result {
            DirectBodyLineEditResult::Changed(change) => change,
            _ => return Err("Cap stroke unexpectedly unchanged".into()),
        };
        patch = change.primary_face;
        let op = json!({"evolution":change.evolution,"inserted_edges":change.inserted_edges});
        source = change.source;
        frames.push(frame(
            &source,
            &format!("实体表面画线 {} / Solid face stroke {}", i + 1, i + 1),
            op,
        )?);
    }
    let pulled = pull_solid_face(
        &source,
        patch
            .as_deref()
            .ok_or("Closed strokes did not create patch")?,
        distance,
        &mut a,
    )
    .map_err(|e| format!("Pull original solid patch: {e:?}"))?;
    let mut last = frame(
        &pulled.source,
        "局部推拉改变原实体 / Pull patch in original solid",
        json!({"evolution":pulled.evolution,"primary_faces":pulled.primary_faces}),
    )?;
    last.summary["volume_m3"] = json!(volume(&pulled.source)?);
    frames.push(last);
    if let Some(neighbor) = neighbor {
        for f in &mut frames {
            f.scene.lines.extend(neighbor.scene.lines.clone());
            f.scene.triangles.extend(neighbor.scene.triangles.clone());
            f.summary["unmodified_neighbor"] = neighbor.summary.clone();
        }
    }
    output(frames)
}
fn volume(source: &DirectBodySource) -> Result<f64, String> {
    let decoded = source
        .to_brep()
        .map_err(|e| format!("Decode volume: {e:?}"))?;
    compute_exact_mass_properties(&decoded.topology, ExactMassPropertiesOptions::default())
        .map(|m| m.volume)
        .map_err(|e| format!("Measure closed body: {e:?}"))
}
