//! 显示原顶点/环与Owner法向；面填充只调用原Mesh三角化。
use crate::model::{Label, Scene, line};
use rcmg_core::XYZ;
use rcmg_topo::{BRep, Shell, ValidationError};
use serde_json::{Value, json};
use std::collections::BTreeMap;
pub(super) fn scene(
    m: &BRep,
    shell: &Shell,
    error: Option<&ValidationError>,
    arrow_m: f64,
) -> (Scene, Vec<Value>) {
    let points: Vec<_> = m
        .vertices
        .iter()
        .map(|v| {
            [
                v.position.x as f64,
                v.position.y as f64,
                v.position.z as f64,
            ]
        })
        .collect();
    let mut lines = vec![];
    let mut triangles = vec![];
    let mut labels = vec![];
    let mut rejected = vec![];
    let mut used = 0usize;
    let mut work = |n: usize| {
        used = used.checked_add(n).ok_or("PreviewWorkBudget")?;
        if used > 250_000 {
            Err("PreviewWorkBudget")
        } else {
            Ok(())
        }
    };
    for (slot, &id) in shell.faces.iter().enumerate() {
        let Some(face) = m.faces.get(id) else {
            rejected.push(json!({"face":id,"missing":true}));
            continue;
        };
        let color = if slot % 2 == 0 { "#315bd0" } else { "#148563" };
        let mut rings = vec![];
        for ring in core::iter::once(&face.outer_loop).chain(face.inner_loops.iter()) {
            for &e in ring {
                if let Some(edge) = m.edges.get(e)
                    && let (Some(a), Some(b)) = (points.get(edge.start), points.get(edge.end))
                {
                    let conflict = matches!(error,Some(ValidationError::NonManifoldEdge(x)|ValidationError::InconsistentOrientation(x))if *x==e);
                    lines.push(line(vec![*a, *b], if conflict { "#d14432" } else { color }));
                }
            }
            match m.boundary_vertices(ring) {
                Ok(ids) => rings.push(
                    ids.into_iter()
                        .map(|v| XYZ::new(points[v][0], points[v][1], points[v][2]))
                        .collect::<Vec<_>>(),
                ),
                Err(e) => rejected.push(json!({"face":id,"error":format!("{e:?}")})),
            }
        }
        if rings.len() != face.inner_loops.len() + 1 {
            continue;
        }
        let flat: Vec<_> = rings.iter().flatten().map(|p| [p.x, p.y, p.z]).collect();
        let mut normal_origin = None;
        match rcmg_mesh::triangulate_polygon_3d_with_work(&rings[0], &rings[1..], 1e-7, &mut work) {
            Ok(t) => {
                // 标记落在真实材料三角内，不能放在外环均值所落入的孔中央。
                normal_origin = t
                    .first()
                    .map(|t| [0, 1, 2].map(|axis| t.iter().map(|&i| flat[i][axis] / 3.).sum()));
                triangles.extend(t.into_iter().map(|t| t.map(|i| flat[i])));
            }
            Err(e) => rejected.push(json!({"face":id,"error":format!("{e:?}")})),
        }
        let outer: Vec<_> = rings[0].iter().map(|p| [p.x, p.y, p.z]).collect();
        match rcmg_mesh::polygon_unit_normal(&outer) {
            Ok(normal) => {
                let n = outer.len() as f64;
                let c = normal_origin.unwrap_or_else(|| {
                    [0, 1, 2]
                        .map(|axis| rcmg_core::reduction::sum(outer.iter().map(|p| p[axis] / n)))
                });
                let tip = [0, 1, 2].map(|axis| c[axis] + normal[axis] * arrow_m);
                lines.push(line(vec![c, tip], color));
                labels.push(Label {
                    point: tip,
                    text: format!("F{id} n"),
                });
            }
            Err(e) => rejected.push(json!({"face":id,"normal_error":e.to_string()})),
        }
    }
    // 只合并坐标重叠的文字标记；原顶点/边身份与几何输入不焊接、不改写。
    let mut text_points = BTreeMap::<[u64; 3], ([f64; 3], Vec<usize>)>::new();
    for (id, &point) in points.iter().enumerate() {
        let bad = matches!(error,Some(ValidationError::NonManifoldVertex(v))if *v==id);
        lines.push(line(vec![point], if bad { "#d14432" } else { "#334155" }));
        // 密集孔环不堆叠全部文字；原始ID完整保留在source JSON，拒绝点始终标记。
        if points.len() > 6 && id >= 4 && !bad {
            continue;
        }
        text_points
            .entry(point.map(|x| if x == 0.0 { 0 } else { x.to_bits() }))
            .or_insert_with(|| (point, Vec::new()))
            .1
            .push(id);
    }
    for (_, (point, ids)) in text_points {
        labels.push(Label {
            point,
            text: ids
                .iter()
                .map(|id| format!("V{id}"))
                .collect::<Vec<_>>()
                .join(" / "),
        });
    }
    (
        Scene {
            dimension: 3,
            lines,
            triangles,
            labels,
        },
        rejected,
    )
}
