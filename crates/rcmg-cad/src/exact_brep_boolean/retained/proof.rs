//! 仅沿append与rebuild真实映射核原行；无坐标搜索、重求交或名字推测。
use super::*;
use crate::exact_fragment_rebuild::CopiedBooleanElements;
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, ParametricCurve2D};
mod values;
use values::{curve, pcurve, range, xyz};

pub(super) fn operand(
    source: &BRepTopology,
    appended: &BRepAppendMap,
    rebuilt: &RebuiltBooleanShells,
) -> CopiedBooleanElements {
    let t = &rebuilt.topology;
    let copied = &rebuilt.copied;
    let vm = unique(copied.vertices.iter().map(|&(a, b)| (a.0, b.0)));
    let em = unique(copied.edges.iter().map(|&(a, b)| (a.0, b.0)));
    let lm = unique(copied.loops.iter().map(|&(a, b)| (a.0, b.0)));
    let fm = unique(rebuilt.face_map.iter().map(|&(a, b)| (a.0, b.0)));
    let lookup =
        |index: usize, map: &BTreeMap<usize, Option<usize>>| map.get(&index).copied().flatten();
    let vp = paths(
        appended
            .vertices
            .iter()
            .take(source.vertices.len())
            .map(|id| id.0),
        &vm,
    );
    let ep = paths(
        appended
            .edges
            .iter()
            .take(source.edges.len())
            .map(|id| id.0),
        &em,
    );
    let lp = paths(
        appended
            .loops
            .iter()
            .take(source.loops.len())
            .map(|id| id.0),
        &lm,
    );
    let mut vertices = BTreeMap::new();
    for (old, v) in source.vertices.iter().enumerate() {
        let Some(new) = vp.get(&old).copied() else {
            continue;
        };
        if let Some(w) = t.vertices.get(new)
            && xyz(v.point, w.point)
            && v.tolerance.to_bits() == w.tolerance.to_bits()
        {
            vertices.insert(VertexId(old), VertexId(new));
        }
    }
    // 被焊成同一槽的两个旧身份均不能作为完整复制发布。
    injective(&mut vertices);
    let mut edges = BTreeMap::new();
    for (old, e) in source.edges.iter().enumerate() {
        let Some(new) = ep.get(&old).copied() else {
            continue;
        };
        if let Some(w) = t.edges.get(new)
            && vertices.get(&e.start_vertex) == Some(&w.start_vertex)
            && vertices.get(&e.end_vertex) == Some(&w.end_vertex)
            && e.degenerate == w.degenerate
            && range(e.parameter_range, w.parameter_range)
            && curve(&e.curve, &w.curve)
        {
            edges.insert(EdgeId(old), EdgeId(new));
        }
    }
    injective(&mut edges);
    let mut original_rows: BTreeMap<LoopId, Vec<_>> = BTreeMap::new();
    let mut result_counts: BTreeMap<LoopId, usize> = BTreeMap::new();
    let mut result_rows = BTreeMap::new();
    for row in &source.pcurves {
        original_rows.entry(row.loop_id).or_default().push(row);
    }
    for row in &t.pcurves {
        *result_counts.entry(row.loop_id).or_default() += 1;
        result_rows
            .entry((row.face_id, row.loop_id, row.edge_index))
            .and_modify(|slot| *slot = None)
            .or_insert(Some(row));
    }
    let mut loops = BTreeMap::new();
    for (old, l) in source.loops.iter().enumerate() {
        let Some(new) = lp.get(&old).copied() else {
            continue;
        };
        let Some(w) = t.loops.get(new) else { continue };
        if l.is_outer != w.is_outer
            || l.edges.len() != w.edges.len()
            || !l.edges.iter().zip(&w.edges).all(|(a, b)| {
                a.orientation == b.orientation && edges.get(&a.edge_id) == Some(&b.edge_id)
            })
        {
            continue;
        }
        let Some(rows) = original_rows.get(&LoopId(old)) else {
            continue;
        };
        let count = result_counts.get(&LoopId(new)).copied().unwrap_or(0);
        if rows.is_empty() || rows.len() != count {
            continue;
        }
        if rows.iter().all(|p| {
            let Some(face) = appended
                .faces
                .get(p.face_id.0)
                .and_then(|a| lookup(a.0, &fm))
            else {
                return false;
            };
            result_rows
                .get(&(rcmg_topo::FaceId(face), LoopId(new), p.edge_index))
                .copied()
                .flatten()
                .is_some_and(|q| {
                    edges.get(&p.edge_id) == Some(&q.edge_id)
                        && range(p.parameter_range, q.parameter_range)
                        && pcurve(&p.curve, &q.curve)
                })
        }) {
            loops.insert(LoopId(old), LoopId(new));
        }
    }
    injective(&mut loops);
    CopiedBooleanElements {
        vertices: vertices.into_iter().collect(),
        edges: edges.into_iter().collect(),
        loops: loops.into_iter().collect(),
    }
}
fn injective<T: Copy + Ord>(rows: &mut BTreeMap<T, T>) {
    let mut counts = BTreeMap::new();
    for &new in rows.values() {
        *counts.entry(new).or_insert(0_usize) += 1;
    }
    rows.retain(|_, new| counts[new] == 1);
}

fn unique(rows: impl Iterator<Item = (usize, usize)>) -> BTreeMap<usize, Option<usize>> {
    let mut result = BTreeMap::new();
    for (old, new) in rows {
        result
            .entry(old)
            .and_modify(|slot| *slot = None)
            .or_insert(Some(new));
    }
    result
}

// 先排除原typed复制关系中的多对一；不能因某一行恰数值相等就抢占共同结果名。
fn paths(
    ids: impl Iterator<Item = usize>,
    map: &BTreeMap<usize, Option<usize>>,
) -> BTreeMap<usize, usize> {
    let mut result = ids
        .enumerate()
        .filter_map(|(old, mid)| map.get(&mid).copied().flatten().map(|new| (old, new)))
        .collect();
    injective(&mut result);
    result
}
