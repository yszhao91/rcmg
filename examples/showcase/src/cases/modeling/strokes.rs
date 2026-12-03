use super::snapshot::*;
use crate::model::{Output, number};
use rcmg_cad::api::modeling::direct::*;
use rcmg_topo::BRepTopology;
use serde_json::{Value, json};

pub fn run(kind: &str, v: &Value) -> Result<Output, String> {
    let s = number(v, "scale", 0.25, 4.)? as f32;
    let mut a = allocator();
    let mut source =
        DirectBodySource::from_brep_with_roots(&BRepTopology::new(), 1e-5, &[], &mut a)
            .map_err(|e| format!("Empty source: {e:?}"))?;
    let square = |r: f32| vec![[-r, -r], [r, -r], [r, r], [-r, r]];
    let rings = match kind {
        "loop" => vec![square(s)],
        "nested" => vec![square(2. * s), square(s), square(0.5 * s)],
        "self-crossing" => vec![vec![[-2. * s, -s], [2. * s, s], [-2. * s, s], [2. * s, -s]]],
        "cross-faces" => vec![square(2. * s), square(s)],
        _ => return Err("Unknown line modeling scenario".into()),
    };
    let custom = v.get("strokes_m");
    let strokes = if let Some(value) = custom {
        super::input::strokes(value)?
    } else {
        rings
            .into_iter()
            .flat_map(|ring| {
                (0..ring.len())
                    .map(|i| [ring[i], ring[(i + 1) % ring.len()]])
                    .collect::<Vec<_>>()
            })
            .collect()
    };
    let mut frames = vec![];
    for [start, end] in strokes {
        let vertex = |uv: [f32; 2]| {
            source
                .vertices
                .iter()
                .find(|v| v.position == [uv[0], uv[1], 0.])
                .map(|v| v.id.as_str())
        };
        let result = insert_planar_root_line(
            &source,
            DirectBodyRootLineRequest {
                plane: plane([0.; 3]),
                start,
                end,
                endpoint_vertices: [vertex(start), vertex(end)],
            },
            DirectBodyLineBudget::default(),
            &mut a,
        )
        .map_err(|e| format!("Line {start:?} -> {end:?}: {e:?}"))?;
        let change = match result {
            DirectBodyLineEditResult::Changed(change) => change,
            DirectBodyLineEditResult::NoOp => {
                frames.push(frame(
                    &source,
                    "重复覆盖保持原源 / Duplicate coverage is a no-op",
                    json!({"start_m":start,"end_m":end,"no_op":true}),
                )?);
                continue;
            }
        };
        let op = json!({"start_m":start,"end_m":end,"inserted_edges":change.inserted_edges,"endpoint_vertices":change.endpoint_vertices,"evolution":change.evolution,"primary_face":change.primary_face});
        source = change.source;
        frames.push(frame(
            &source,
            &format!("画线 {} / Stroke {}", frames.len() + 1, frames.len() + 1),
            op,
        )?);
    }
    if kind == "cross-faces" && custom.is_none() {
        let start = [-3. * s, 0.];
        let end = [3. * s, 0.];
        let result = insert_planar_root_line(
            &source,
            DirectBodyRootLineRequest {
                plane: plane([0.; 3]),
                start,
                end,
                endpoint_vertices: [None, None],
            },
            DirectBodyLineBudget::default(),
            &mut a,
        )
        .map_err(|e| format!("Cross multiple faces: {e:?}"))?;
        if let DirectBodyLineEditResult::Changed(change) = result {
            let op = json!({"start_m":start,"end_m":end,"inserted_edges":change.inserted_edges,"evolution":change.evolution});
            source = change.source;
            frames.push(frame(
                &source,
                "跨越多个面并延伸到面外 / Across faces and beyond",
                op,
            )?);
        } else {
            return Err("Cross-face stroke unexpectedly did not change source".into());
        }
    }
    output(frames)
}
