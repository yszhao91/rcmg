//! 参数域缓存的内容身份、错误与容量合同；不以拓扑 ID 代替原始参数数据。

use rcmg_cad::AnalyticFacePreparationCache;
use rcmg_cad::api::kernel::topology::append_brep;
use rcmg_topo::{
    CurveGeometry, EdgeOrientation, FaceId, LoopId, PCurveDomainError, PCurveDomainOptions,
    ParameterFaceLocation, ParametricCurve2D, SurfaceGeometry,
};
use std::sync::Arc;

#[path = "face_preparation_cache_contract/support.rs"]
mod support;
use support::{square, translate_parameters};

#[test]
fn unchanged_and_remapped_content_reuses_the_same_prepared_domain() {
    let topology = square(0.0);
    let options = PCurveDomainOptions::default();
    let mut cache = AnalyticFacePreparationCache::default();
    let first = cache.prepare_domain(&topology, FaceId(0), options).unwrap();
    assert_eq!(first.classify([0.5, 0.5]), ParameterFaceLocation::Inside);
    assert_eq!(first.classify([2.0, 0.5]), ParameterFaceLocation::Outside);
    assert_eq!(first.classify([0.0, 0.5]), ParameterFaceLocation::Boundary);
    let second = cache.prepare_domain(&topology, FaceId(0), options).unwrap();
    assert!(Arc::ptr_eq(&first, &second));

    let mut remapped = square(10.0);
    let map = append_brep(&mut remapped, &topology);
    assert_ne!(map.faces[0], FaceId(0));
    let third = cache
        .prepare_domain(&remapped, map.faces[0], options)
        .unwrap();
    assert!(Arc::ptr_eq(&first, &third));
    assert_eq!(cache.stats().hits, 2);
    assert_eq!(cache.stats().misses, 1);
}

#[test]
fn changing_content_at_the_same_ids_never_reuses_stale_geometry() {
    let mut topology = square(0.0);
    let options = PCurveDomainOptions::default();
    let mut cache = AnalyticFacePreparationCache::default();
    let first = cache.prepare_domain(&topology, FaceId(0), options).unwrap();
    translate_parameters(&mut topology, 4.0);
    let second = cache.prepare_domain(&topology, FaceId(0), options).unwrap();
    assert!(!Arc::ptr_eq(&first, &second));
    assert_eq!(first.classify([0.5, 0.5]), ParameterFaceLocation::Inside);
    assert_eq!(second.classify([0.5, 0.5]), ParameterFaceLocation::Outside);
    assert_eq!(second.classify([4.5, 0.5]), ParameterFaceLocation::Inside);
    assert_eq!(cache.stats().misses, 2);
}

#[test]
fn native_range_and_occurrence_orientation_are_part_of_content_identity() {
    let mut topology = square(0.0);
    let options = PCurveDomainOptions::default();
    let mut cache = AnalyticFacePreparationCache::default();
    let first = cache.prepare_domain(&topology, FaceId(0), options).unwrap();
    // 同一条线改用 [2,3] 原生域，物理参数边界仍是原单位正方形。
    for pcurve in &mut topology.pcurves {
        let ParametricCurve2D::Line { origin, direction } = &mut pcurve.curve else {
            panic!("夹具应为解析直线");
        };
        for axis in 0..2 {
            origin[axis] -= 2.0 * direction[axis];
        }
        pcurve.parameter_range = (2.0, 3.0);
    }
    let second = cache.prepare_domain(&topology, FaceId(0), options).unwrap();
    assert!(!Arc::ptr_eq(&first, &second));
    assert_eq!(second.classify([0.5, 0.5]), ParameterFaceLocation::Inside);

    // 反向几何加反向 occurrence，保持同一闭环；身份仍必须包含该方向。
    for (pcurve, occurrence) in topology
        .pcurves
        .iter_mut()
        .zip(&mut topology.loops[0].edges)
    {
        let ParametricCurve2D::Line { origin, direction } = &mut pcurve.curve else {
            unreachable!();
        };
        for axis in 0..2 {
            origin[axis] += 5.0 * direction[axis];
            direction[axis] = -direction[axis];
        }
        occurrence.orientation = EdgeOrientation::Reversed;
    }
    let third = cache.prepare_domain(&topology, FaceId(0), options).unwrap();
    assert!(!Arc::ptr_eq(&second, &third));
    assert_eq!(third.classify([0.5, 0.5]), ParameterFaceLocation::Inside);
    assert_eq!(cache.stats().misses, 3);
}

#[test]
fn period_and_tessellation_options_remain_in_cache_identity() {
    let mut topology = square(0.0);
    let options = PCurveDomainOptions::default();
    let mut cache = AnalyticFacePreparationCache::default();
    let first = cache.prepare_domain(&topology, FaceId(0), options).unwrap();
    for period in [4.0, 8.0] {
        topology.faces[0].surface = SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::Nurbs(rcmg_curve::NurbsCurve::new(
                vec![
                    rcmg_core::XYZ::new(1.0, 0.0, 0.0),
                    rcmg_core::XYZ::new(-1.0, 0.0, 0.0),
                    rcmg_core::XYZ::new(1.0, 0.0, 0.0),
                ],
                vec![1.0; 3],
                vec![0.0, 0.0, period / 2.0, period, period],
                1,
            )),
            direction: rcmg_core::XYZ::new(0.0, 0.0, 1.0),
        };
        let prepared = cache.prepare_domain(&topology, FaceId(0), options).unwrap();
        assert!(!Arc::ptr_eq(&first, &prepared));
        assert_eq!(prepared.classify([0.5, 0.5]), ParameterFaceLocation::Inside);
    }
    for changed in [
        PCurveDomainOptions {
            tolerance: options.tolerance * 2.0,
            ..options
        },
        PCurveDomainOptions {
            max_depth: options.max_depth - 1,
            ..options
        },
    ] {
        cache.prepare_domain(&topology, FaceId(0), changed).unwrap();
    }
    assert_eq!(cache.stats().hits, 0);
    assert_eq!(cache.stats().misses, 5);
}

#[test]
fn capacity_preserves_fifo_and_clear_resets_entries_and_statistics() {
    let options = PCurveDomainOptions::default();
    let mut cache = AnalyticFacePreparationCache::with_capacity(2);
    let a = square(0.0);
    let first = cache.prepare_domain(&a, FaceId(0), options).unwrap();
    cache
        .prepare_domain(&square(2.0), FaceId(0), options)
        .unwrap();
    assert!(Arc::ptr_eq(
        &first,
        &cache.prepare_domain(&a, FaceId(0), options).unwrap()
    ));
    cache
        .prepare_domain(&square(4.0), FaceId(0), options)
        .unwrap();
    let replacement = cache.prepare_domain(&a, FaceId(0), options).unwrap();
    assert!(!Arc::ptr_eq(&first, &replacement));
    assert_eq!(cache.len(), 2);
    assert_eq!(cache.stats().hits, 1);
    assert_eq!(cache.stats().misses, 4);
    assert_eq!(cache.stats().evictions, 2);
    cache.clear();
    assert!(cache.is_empty());
    assert_eq!(cache.stats(), Default::default());
}

#[test]
fn missing_occurrences_and_invalid_options_cannot_hit_old_entries() {
    let original = square(0.0);
    let options = PCurveDomainOptions::default();
    let mut cache = AnalyticFacePreparationCache::default();
    cache.prepare_domain(&original, FaceId(0), options).unwrap();
    let before = cache.stats();
    let mut missing = original.clone();
    missing.pcurves.pop();
    assert!(matches!(
        cache.prepare_domain(&missing, FaceId(0), options),
        Err(PCurveDomainError::MissingPCurve)
    ));
    let mut invalid = original.clone();
    invalid.faces[0].inner_loops.push(LoopId(usize::MAX));
    assert!(matches!(
        cache.prepare_domain(&invalid, FaceId(0), options),
        Err(PCurveDomainError::InvalidTopology)
    ));
    assert!(matches!(
        cache.prepare_domain(
            &original,
            FaceId(0),
            PCurveDomainOptions {
                tolerance: 0.0,
                ..options
            }
        ),
        Err(PCurveDomainError::InvalidTolerance)
    ));
    assert_eq!(cache.stats(), before);
    assert_eq!(cache.len(), 1);
}

#[test]
fn duplicate_occurrence_lookup_preserves_first_match_and_signed_zero_equality() {
    let mut topology = square(0.0);
    let options = PCurveDomainOptions::default();
    let mut cache = AnalyticFacePreparationCache::default();
    let first = cache.prepare_domain(&topology, FaceId(0), options).unwrap();
    let mut duplicate = topology.pcurves[0].clone();
    if let ParametricCurve2D::Line { origin, .. } = &mut duplicate.curve {
        origin[0] = 100.0;
    }
    topology.pcurves.push(duplicate);
    if let ParametricCurve2D::Line { origin, .. } = &mut topology.pcurves[0].curve {
        origin[0] = -0.0;
    }
    assert!(Arc::ptr_eq(
        &first,
        &cache.prepare_domain(&topology, FaceId(0), options).unwrap()
    ));
    topology.pcurves.remove(0);
    assert!(matches!(
        cache.prepare_domain(&topology, FaceId(0), options),
        Err(PCurveDomainError::OpenLoop { .. })
    ));
    assert_eq!(cache.stats().hits, 1);
    assert_eq!(cache.stats().misses, 1);
}
