//! 显式混合根/补集/原子拒绝的独立表与native参数核对；不宣称作者或UI已迁移。
use super::*;
use crate::{CurveGeometry, FaceId, SurfaceGeometry};
#[path = "root_tests/fixture.rs"]
mod fixture;
use fixture::{fixture, triangle};

#[test]
fn explicit_mixed_roots_keep_native_geometry_pcurves_and_complete_old_to_new_maps() {
    let (t, roots) = fixture();
    let original = format!("{t:?}");
    let extracted =
        extract_exact_brep_from_roots(&t, &roots, ExactBRepRootPolicy::RequireSolidOwner, 4096)
            .unwrap();
    assert_eq!(format!("{t:?}"), original, "只读提取不改变源");
    let next = &extracted.topology;
    let map = &extracted.report.map;
    assert_eq!(map.vertices[0], None);
    assert_eq!(extracted.report.removed_vertices, 1);
    assert_eq!(
        extracted.report.roots,
        roots
            .iter()
            .map(|&r| map.entity(r).unwrap())
            .collect::<Vec<_>>()
    );
    for (old, new) in map
        .vertices
        .iter()
        .enumerate()
        .filter_map(|(i, v)| v.map(|v| (i, v)))
    {
        assert_eq!(next.vertices[new.0].point, t.vertices[old].point);
        assert_eq!(next.vertices[new.0].tolerance, t.vertices[old].tolerance);
    }
    for (old, new) in map
        .edges
        .iter()
        .enumerate()
        .filter_map(|(i, v)| v.map(|v| (i, v)))
    {
        let CurveGeometry::Line {
            start: old_start,
            end: old_end,
        } = t.edges[old].curve
        else {
            panic!("本夹具只生成原生Line")
        };
        let CurveGeometry::Line {
            start: new_start,
            end: new_end,
        } = next.edges[new.0].curve
        else {
            panic!("压实必须保留Line家族")
        };
        assert_eq!((new_start, new_end), (old_start, old_end));
        assert_eq!(
            next.edges[new.0].parameter_range,
            t.edges[old].parameter_range
        );
        assert_eq!(
            next.edges[new.0].start_vertex,
            map.vertices[t.edges[old].start_vertex.0].unwrap()
        );
        assert_eq!(
            next.edges[new.0].end_vertex,
            map.vertices[t.edges[old].end_vertex.0].unwrap()
        );
    }
    for (old, new) in map
        .pcurves
        .iter()
        .enumerate()
        .filter_map(|(i, v)| v.map(|v| (i, v)))
    {
        let a = &t.pcurves[old];
        let b = &next.pcurves[new];
        assert_eq!(b.curve, a.curve);
        assert_eq!(b.parameter_range, a.parameter_range);
        assert_eq!(b.edge_index, a.edge_index);
        assert_eq!(Some(b.face_id), map.faces[a.face_id.0]);
        assert_eq!(Some(b.loop_id), map.loops[a.loop_id.0]);
        assert_eq!(Some(b.edge_id), map.edges[a.edge_id.0]);
    }
    assert_eq!(next.pcurves.len(), 6);
}

#[test]
fn work_and_complement_extract_from_same_dense_domain_without_copying_removed_geometry() {
    let (t, roots) = fixture();
    let work = extract_exact_brep_from_roots(
        &t,
        &roots[..1],
        ExactBRepRootPolicy::RequireSolidOwner,
        4096,
    )
    .unwrap();
    let remainder = extract_exact_brep_from_roots(
        &t,
        &roots[1..],
        ExactBRepRootPolicy::RequireSolidOwner,
        4096,
    )
    .unwrap();
    assert_eq!(
        (
            work.topology.faces.len(),
            work.topology.edges.len(),
            work.topology.vertices.len()
        ),
        (1, 3, 3)
    );
    assert_eq!(
        (
            remainder.topology.faces.len(),
            remainder.topology.edges.len(),
            remainder.topology.vertices.len()
        ),
        (1, 4, 6)
    );
    assert_eq!(work.report.map.vertices.len(), t.vertices.len());
    assert_eq!(remainder.report.map.vertices.len(), t.vertices.len());
    for (a, b) in work
        .report
        .map
        .vertices
        .iter()
        .zip(&remainder.report.map.vertices)
    {
        assert!(
            !(a.is_some() && b.is_some()),
            "本夹具根不共享子形，映射不得混域"
        );
    }
    let SurfaceGeometry::Plane(old) = t.faces[1].surface else {
        panic!("本夹具只生成原生Plane")
    };
    let SurfaceGeometry::Plane(new) = remainder.topology.faces[0].surface else {
        panic!("压实必须保留Plane家族")
    };
    assert_eq!(
        (new.origin, new.u_axis, new.v_axis),
        (old.origin, old.u_axis, old.v_axis)
    );
}

#[test]
fn invalid_duplicate_redundant_roots_and_budget_leave_mutable_source_unchanged() {
    let (mut t, roots) = fixture();
    let original = format!("{t:?}");
    for invalid in [
        vec![roots[0], roots[0]],
        vec![ExactTopologyEntity::Face(FaceId(999))],
        vec![roots[0], ExactTopologyEntity::Edge(crate::EdgeId(0))],
        vec![ExactTopologyEntity::PCurve(0)],
    ] {
        assert!(
            compact_exact_brep_from_roots(
                &mut t,
                &invalid,
                ExactBRepRootPolicy::RequireSolidOwner,
                4096
            )
            .is_err()
        );
        assert_eq!(format!("{t:?}"), original);
    }
    assert!(matches!(
        compact_exact_brep_from_roots(&mut t, &roots, ExactBRepRootPolicy::RequireSolidOwner, 1),
        Err(ExactCompactionError::Budget)
    ));
    assert_eq!(format!("{t:?}"), original);
}

#[test]
fn explicit_empty_roots_reclaim_all_levels_and_original_solid_entry_stays_strict() {
    let (mut t, _) = fixture();
    assert!(matches!(
        compact_exact_solid_brep(&mut t),
        Err(ExactSolidCompactionError::MissingSolid)
    ));
    let report =
        compact_exact_brep_from_roots(&mut t, &[], ExactBRepRootPolicy::RequireSolidOwner, 4096)
            .unwrap();
    assert!(report.roots.is_empty());
    assert!(
        t.vertices.is_empty() && t.edges.is_empty() && t.loops.is_empty() && t.faces.is_empty()
    );
    assert!(t.shells.is_empty() && t.solids.is_empty() && t.pcurves.is_empty());
    assert!(report.map.vertices.iter().all(Option::is_none));
    assert!(report.map.pcurves.iter().all(Option::is_none));
}

#[test]
fn entry_budget_counts_all_native_relations_before_any_extraction_allocation() {
    let (t, roots) = fixture();
    // 27表项 + 14边端 + 18pcurve引用 + 6环边 + 2面外环 = 67。
    assert_eq!(exact_brep_entry_count(&t).unwrap(), 67);
    assert!(
        extract_exact_brep_from_roots(&t, &roots, ExactBRepRootPolicy::RequireSolidOwner, 71)
            .is_ok()
    );
    assert_eq!(
        extract_exact_brep_from_roots(&t, &roots, ExactBRepRootPolicy::RequireSolidOwner, 70)
            .unwrap_err(),
        ExactCompactionError::Budget
    );
}

#[test]
fn closed_shell_root_requires_explicit_policy_and_shared_descendants_keep_maps() {
    let mut t = BRepTopology::new();
    let face = triangle(&mut t, 0.);
    let shell = t.add_shell(true);
    t.shells[shell.0].add_face(face);
    let roots = [ExactTopologyEntity::Shell(shell)];
    assert!(
        extract_exact_brep_from_roots(&t, &roots, ExactBRepRootPolicy::RequireSolidOwner, 4096)
            .is_err()
    );
    let a =
        extract_exact_brep_from_roots(&t, &roots, ExactBRepRootPolicy::AllowClosedShellRoots, 4096)
            .unwrap();
    let b = extract_exact_brep_from_roots(
        &t,
        &[ExactTopologyEntity::Face(face)],
        ExactBRepRootPolicy::RequireSolidOwner,
        4096,
    )
    .unwrap();
    assert!(
        a.report
            .map
            .vertices
            .iter()
            .zip(&b.report.map.vertices)
            .all(|(a, b)| a.is_some() && b.is_some())
    );
    assert_eq!(a.topology.shells.len(), 1);
    assert!(b.topology.shells.is_empty());
}
