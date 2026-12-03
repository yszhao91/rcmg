//! 原公开Cache更新必须同步双端证据、共享来源和组件索引，不只比较元素数量。
use super::*;

#[test]
fn overlap_upsert_remove_and_component_offsets_match_fresh_full_graph() {
    let mut rows = rows();
    rows.extend([
        input(30, [[10., 0.], [12., 0.]]),
        input(40, [[11., 0.], [13., 0.]]),
    ]);
    let mut saved = cache(rows.clone());
    no_errors(saved.arrangement());
    assert_eq!(saved.component_count(), 2);
    assert_eq!(saved.arrangement().shared_source_spans.len(), 2);
    for (&h, ss) in &saved.arrangement().shared_source_spans {
        assert_eq!(h, h.min(saved.arrangement().half_edges[h].twin));
        assert_eq!(ss.len(), 2);
        assert_eq!(spans(saved.arrangement(), h).len(), 2);
    }
    rows[1] = input(20, [[2., 0.], [4., 0.]]);
    let report = saved.update([PlanarCurveChange::Upsert(rows[1].clone())]);
    assert_eq!(report.reused_components, 1);
    assert_eq!(saved.arrangement(), cache(rows.clone()).arrangement());
    assert_eq!(saved.arrangement().shared_source_spans.len(), 1);
    rows[1] = input(20, [[1., 0.], [3., 0.]]);
    saved.update([PlanarCurveChange::Upsert(rows[1].clone())]);
    assert_eq!(saved.arrangement(), cache(rows.clone()).arrangement());
    for removed in [10, 20] {
        let mut saved = cache(rows.clone());
        saved.update([PlanarCurveChange::Remove(removed)]);
        let fresh = cache(
            rows.iter()
                .filter(|r| r.source_id != removed)
                .cloned()
                .collect(),
        );
        assert_eq!(saved.arrangement(), fresh.arrangement());
        no_errors(saved.arrangement());
        assert_eq!(saved.arrangement().shared_source_spans.len(), 1);
        assert!(
            !saved
                .arrangement()
                .shared_source_spans
                .values()
                .flatten()
                .any(|r| r.source_id == removed)
        );
        let remain = if removed == 10 { 20 } else { 10 };
        assert_eq!(
            saved
                .arrangement()
                .half_edges
                .iter()
                .filter(|e| e.source_id == remain)
                .count(),
            2
        );
    }
}

#[test]
fn different_old_keys_at_overlap_endpoints_reject_instead_of_coordinate_union() {
    let mut rows = rows();
    rows[0].curve.keys[1] = Some(8);
    rows[1].curve.points[0] = [2., 0.];
    rows[1].curve.keys[0] = Some(9);
    rejected(cache(rows).arrangement());
    let mut rows = vec![
        input(10, [[0., 0.], [2., 0.]]),
        input(20, [[0., 0.], [2., 0.]]),
    ];
    rows[0].curve.keys[0] = Some(7);
    rows[1].curve.keys[0] = Some(8);
    rejected(cache(rows).arrangement());
    // 两个原UV端点确实不同，但在长source的原生参数都RN到0.5；不能借重合放松精确保序。
    rejected(
        cache(vec![
            input(10, [[-1., 0.], [1., 0.]]),
            input(20, [[2_f32.powi(-26), 0.], [2_f32.powi(-25), 0.]]),
        ])
        .arrangement(),
    );
}

#[test]
fn corrupt_sparse_metadata_and_foreign_canonical_keys_do_not_alias_sources() {
    let graph = cache(rows()).arrangement().clone();
    let h = atom(&graph, [1., 0.], [2., 0.]);
    for mode in 0..8 {
        let mut bad = graph.clone();
        let spans = bad.shared_source_spans.get_mut(&h).unwrap();
        match mode {
            0 => spans.swap(0, 1),
            1 => spans[1].source_id = spans[0].source_id,
            2 => spans[1].parameter_end = spans[1].parameter_start,
            3 => spans[0].parameter_end = 0.25,
            4 => spans[0].source_id = 9,
            5 => spans[1].parameter_start = f32::NAN,
            6 => spans[1].parameter_end = 2.,
            _ => spans[1].parameter_end = f32::INFINITY,
        }
        assert!(bad.atom_sources(h).is_none());
        assert!(bad.atom_sources(bad.half_edges[h].twin).is_none());
        assert!(
            validate_planar_arrangement(&bad)
                .issues
                .iter()
                .any(|e| e.kind == PlanarValidationIssueKind::InvalidSourceSpans),
            "mode={mode}"
        );
    }
    let mut isolated = graph.clone();
    isolated
        .shared_source_spans
        .insert(usize::MAX, graph.shared_source_spans[&h].clone());
    assert!(
        validate_planar_arrangement(&isolated)
            .issues
            .iter()
            .any(|e| e.kind == PlanarValidationIssueKind::InvalidSourceSpans
                && e.entity_index == usize::MAX)
    );
    let mut bad = graph.clone();
    let rows = bad.shared_source_spans.remove(&h).unwrap();
    bad.shared_source_spans.insert(bad.half_edges[h].twin, rows);
    assert!(bad.atom_sources(h).is_none());
    assert!(
        validate_planar_arrangement(&bad)
            .issues
            .iter()
            .any(|e| e.kind == PlanarValidationIssueKind::InvalidSourceSpans)
    );
}
