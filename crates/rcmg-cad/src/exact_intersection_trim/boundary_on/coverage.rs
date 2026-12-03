//! 原生覆盖与真实拓扑接缝适配；不复制圆证书或改变任何native参数。
use crate::exact_face_fragment_lineage::boundary_reuse::certify_native_gap_mapping;
use rcmg_geometry::point_distance::{PointDistanceRelation, classify_point_distance_f32};
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, EdgeOrientation, LoopId};

#[derive(Clone, Copy)]
pub(super) struct Span {
    pub(super) range: (f32, f32),
    pub(super) loop_id: LoopId,
    pub(super) slot: usize,
    pub(super) edge_id: EdgeId,
}

pub(super) fn covers(
    topology: &BRepTopology,
    native: &CurveGeometry,
    range: (f32, f32),
    spans: &mut [Span],
    physical_tolerance: f32,
) -> bool {
    spans.sort_by(|a, b| {
        a.range
            .0
            .total_cmp(&b.range.0)
            .then_with(|| a.range.1.total_cmp(&b.range.1))
    });
    let mut covered = range.0;
    let mut previous: Option<Span> = None;
    for &span in spans.iter() {
        if span.range.0 > covered {
            let left = match previous {
                Some(item) if item.range.1 == covered => item,
                None if range == (0., core::f32::consts::TAU) => {
                    let Some(last) = spans.last() else {
                        return false;
                    };
                    if last.range.1 != range.1 {
                        return false;
                    }
                    *last
                }
                _ => return false,
            };
            if !gap(
                topology,
                native,
                (covered, span.range.0),
                left,
                span,
                physical_tolerance,
            ) {
                return false;
            }
        }
        if span.range.1 > covered {
            covered = span.range.1;
            previous = Some(span);
        }
        if covered >= range.1 {
            return true;
        }
    }
    // 跨TAU求值断点的尾部缺口目前无完整证书，严格保持原fallback。
    false
}

fn gap(
    t: &BRepTopology,
    native: &CurveGeometry,
    range: (f32, f32),
    left: Span,
    right: Span,
    tolerance: f32,
) -> bool {
    if left.loop_id != right.loop_id || !tolerance.is_finite() || tolerance <= 0. {
        return false;
    }
    let Some(ring) = t.loops.get(left.loop_id.0) else {
        return false;
    };
    let Some(lu) = ring.edges.get(left.slot) else {
        return false;
    };
    let Some(ru) = ring.edges.get(right.slot) else {
        return false;
    };
    if ring.edges.is_empty()
        || lu.edge_id != left.edge_id
        || ru.edge_id != right.edge_id
        || lu.orientation != ru.orientation
    {
        return false;
    }
    let adjacent = if lu.orientation == EdgeOrientation::Reversed {
        (right.slot + 1) % ring.edges.len() == left.slot
    } else {
        (left.slot + 1) % ring.edges.len() == right.slot
    };
    if !adjacent {
        return false;
    }
    let Some(a) = t.edges.get(left.edge_id.0) else {
        return false;
    };
    let Some(b) = t.edges.get(right.edge_id.0) else {
        return false;
    };
    if a.degenerate
        || b.degenerate
        || a.end_vertex != b.start_vertex
        || left.range.1 != a.parameter_range.1
        || right.range.0 != b.parameter_range.0
    {
        return false;
    }
    let Some(vertex) = t.vertices.get(a.end_vertex.0) else {
        return false;
    };
    let budget = tolerance.min(vertex.tolerance);
    if !vertex.tolerance.is_finite() || budget <= 0. {
        return false;
    }
    for point in [
        rcmg_topo::evaluate_curve(&a.curve, a.parameter_range.1),
        rcmg_topo::evaluate_curve(&b.curve, b.parameter_range.0),
    ] {
        if !matches!(
            classify_point_distance_f32(point, vertex.point, budget),
            Ok(PointDistanceRelation::Within)
        ) {
            return false;
        }
    }
    // target始终是真实旧Edge内非零子域；没有伪造constant-point域或修改原生边参数。
    let width = f64::from(range.1) - f64::from(range.0);
    let suffix = (
        (f64::from(a.parameter_range.1) - width) as f32,
        a.parameter_range.1,
    );
    let prefix = (
        b.parameter_range.0,
        (f64::from(b.parameter_range.0) + width) as f32,
    );
    let allowed = |edge: &rcmg_topo::BRepEdge, sub: (f32, f32)| {
        sub.0 < sub.1 && edge.parameter_range.0 <= sub.0 && sub.1 <= edge.parameter_range.1
    };
    (allowed(a, suffix) && certify_native_gap_mapping(native, range, &a.curve, suffix, budget))
        || (allowed(b, prefix)
            && certify_native_gap_mapping(native, range, &b.curve, prefix, budget))
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use alloc::vec::Vec;
    fn fixture() -> (BRepTopology, CurveGeometry, Vec<Span>) {
        let source: crate::direct_body_source::DirectBodySource =
            serde_json::from_str(include_str!(
                "../../../tests/fixtures/direct_circle_writer_negative_cap_height1_25.json"
            ))
            .unwrap();
        let topology = source.to_brep().unwrap().topology;
        let face = topology.faces.iter().find(|face| matches!(&face.surface, rcmg_topo::SurfaceGeometry::Plane(p) if p.origin.z==1.25)).unwrap();
        let ring = &topology.loops[face.outer_loop.0];
        let spans = ring
            .edges
            .iter()
            .enumerate()
            .map(|(slot, u)| Span {
                range: topology.edges[u.edge_id.0].parameter_range,
                loop_id: face.outer_loop,
                slot,
                edge_id: u.edge_id,
            })
            .collect::<Vec<_>>();
        let native = topology.edges[spans[0].edge_id.0].curve.clone();
        (topology, native, spans)
    }
    #[test]
    fn actual_internal_seam_and_reversed_loop_keep_true_shared_vertex_certificate() {
        let (mut t, native, mut spans) = fixture();
        assert!(covers(
            &t,
            &native,
            (0., core::f32::consts::TAU),
            &mut spans,
            1e-5
        ));
        let id = spans[0].loop_id;
        t.loops[id.0].edges.reverse();
        for u in &mut t.loops[id.0].edges {
            u.orientation = if u.orientation == EdgeOrientation::Forward {
                EdgeOrientation::Reversed
            } else {
                EdgeOrientation::Forward
            };
        }
        for span in &mut spans {
            span.slot = t.loops[id.0]
                .edges
                .iter()
                .position(|u| u.edge_id == span.edge_id)
                .unwrap();
        }
        assert!(covers(
            &t,
            &native,
            (0., core::f32::consts::TAU),
            &mut spans,
            1e-5
        ));
    }
    #[test]
    fn no_budget_no_shared_vertex_or_nonadjacent_occurrences_cannot_fill_native_gap() {
        let (t, native, spans) = fixture();
        assert!(!covers(
            &t,
            &native,
            (0., core::f32::consts::TAU),
            &mut spans.clone(),
            1e-8
        ));
        let mut sorted = spans.clone();
        sorted.sort_by(|a, b| a.range.0.total_cmp(&b.range.0));
        let right = sorted[2];
        let mut changed = t.clone();
        changed.edges[right.edge_id.0].start_vertex = changed.edges[right.edge_id.0].end_vertex;
        assert!(!covers(
            &changed,
            &native,
            (0., core::f32::consts::TAU),
            &mut spans.clone(),
            1e-5
        ));
        let mut changed = t.clone();
        let ring = &mut changed.loops[right.loop_id.0].edges;
        ring.swap(0, 1);
        assert!(!covers(
            &changed,
            &native,
            (0., core::f32::consts::TAU),
            &mut spans.clone(),
            1e-5
        ));
    }

    #[test]
    fn declared_degenerate_adjacent_edges_cannot_certify_a_native_gap() {
        let (t, native, mut spans) = fixture();
        spans.sort_by(|a, b| a.range.0.total_cmp(&b.range.0));
        for edge in [spans[1].edge_id, spans[2].edge_id] {
            let mut changed = t.clone();
            changed.edges[edge.0].degenerate = true;
            assert!(!covers(
                &changed,
                &native,
                (0., core::f32::consts::TAU),
                &mut spans.clone(),
                1e-5
            ));
        }
    }
}
