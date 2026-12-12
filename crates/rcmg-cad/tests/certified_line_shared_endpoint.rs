//! 实际 OS 非二进制分数端点：公共曲线入口的方向、身份与重合负控。

use rcmg_curve::ParametricCurve;

use rcmg_core::XYZ;
use rcmg_geometry::line_incidence::{LineIncidence, certify_line_incidence_f32};
use rcmg_topo::planar_arrangement::PlanarArrangementCurve;

fn point(x: f32, y: f32) -> XYZ<f32> {
    XYZ::new(x, y, 0.)
}

fn line([start, end]: [XYZ<f32>; 2]) -> ParametricCurve {
    ParametricCurve::Line { start, end }
}

fn actual_points() -> [XYZ<f32>; 3] {
    [
        point(-2., 1.),
        point(-2., f32::from_bits(1_031_434_696)),
        point(f32::from_bits(1_048_945_448), f32::from_bits(1_029_941_760)),
    ]
}

#[test]
fn actual_endpoint_all_directions_and_pair_orders_keep_exact_native_parameters() {
    let [top, old, inner] = actual_points();
    for reverse_first in [false, true] {
        for reverse_second in [false, true] {
            let first = if reverse_first {
                [old, top]
            } else {
                [top, old]
            };
            let second = if reverse_second {
                [old, inner]
            } else {
                [inner, old]
            };
            let parameters = [
                if reverse_first { 0. } else { 1. },
                if reverse_second { 0. } else { 1. },
            ];
            for swapped in [false, true] {
                let (a, b, expected) = if swapped {
                    (line(second), line(first), [parameters[1], parameters[0]])
                } else {
                    (line(first), line(second), parameters)
                };
                let hits = a.intersections_with(&b, 1e-6).unwrap().intersections;
                assert_eq!(hits.len(), 1);
                let hit = hits[0];
                assert_eq!([hit.t1, hit.t2.unwrap()], expected);
                assert_eq!(hit.point.x.to_bits(), old.x.to_bits());
                assert_eq!(hit.point.y.to_bits(), old.y.to_bits());
                assert_eq!(hit.point.z.to_bits(), old.z.to_bits());
                assert_eq!(
                    hit.intersection_type,
                    rcmg_curve::IntersectionType::Transversal
                );
                assert_eq!(a.point(hit.t1), [old.x, old.y]);
                assert_eq!(b.point(hit.t2.unwrap()), [old.x, old.y]);
            }
        }
    }
}

#[test]
fn distinct_near_endpoint_is_not_promoted_to_existing_endpoint_identity() {
    let [top, old, inner] = actual_points();
    let near = point(old.x, f32::from_bits(old.y.to_bits() + 32));
    assert_ne!(near, old);
    let first = line([top, old]);
    let second = line([inner, near]);
    let hits = first
        .intersections_with(&second, 1e-6)
        .unwrap()
        .intersections;
    assert_eq!(hits.len(), 1);
    // 真实 T 点仍在旧边内部，不得归一成旧尾端 1 或旧 Vertex。
    assert!(hits[0].t1 > 0. && hits[0].t1 < 1.);
    assert_ne!(hits[0].point.y.to_bits(), old.y.to_bits());
    assert_eq!(hits[0].t2.unwrap(), 1.);
}

#[test]
fn parallel_overlap_singleton_and_t_intersections_keep_their_original_roles() {
    let a = line([point(0., 0.), point(2., 0.)]);
    let overlap = line([point(1., 0.), point(3., 0.)]);
    assert!(a.overlaps(&overlap, 1e-6));
    let report = a.intersections_with(&overlap, 1e-6).unwrap();
    assert_eq!(report.intersections.len(), 2);
    assert!(!report.is_complete_within_tolerance());
    assert!(
        report
            .intersections
            .iter()
            .all(|p| p.intersection_type == rcmg_curve::IntersectionType::Overlap)
    );
    assert_eq!(
        certify_line_incidence_f32([[0., 0.], [2., 0.]], [[1., 0.], [3., 0.]]),
        Ok(LineIncidence::Overlap)
    );
    let singleton = line([point(2., 0.), point(3., 0.)]);
    assert!(!a.overlaps(&singleton, 1e-6));
    assert_eq!(
        a.intersections_with(&singleton, 1e-6)
            .unwrap()
            .intersections
            .len(),
        1
    );
    let t = line([point(1., 0.), point(1., 1.)]);
    let hit = a.intersections_with(&t, 1e-6).unwrap().intersections;
    assert_eq!(hit.len(), 1);
    assert_eq!([hit[0].t1, hit[0].t2.unwrap()], [0.5, 0.]);
    let crossing = line([point(1., -1.), point(1., 1.)]);
    let hit = a.intersections_with(&crossing, 1e-6).unwrap().intersections;
    assert_eq!(hit.len(), 1);
    assert_eq!([hit[0].t1, hit[0].t2.unwrap()], [0.5, 0.5]);
}

#[test]
fn valid_shallow_endpoint_is_kept_and_invalid_input_is_not_an_empty_success() {
    let a = line([point(0., 0.), point(1., 0.)]);
    let tiny_angle = line([point(1., 0.), point(2., 1e-8)]);
    assert_eq!(
        a.intersections_with(&tiny_angle, 1e-6)
            .unwrap()
            .intersections
            .len(),
        1
    );
    let zero = line([point(1., 0.), point(1., 0.)]);
    assert!(
        a.intersections_with(&zero, 1e-6)
            .unwrap()
            .intersections
            .is_empty()
    );
    for bad in [f32::INFINITY, f32::NAN] {
        let invalid = line([point(1., 0.), point(1., bad)]);
        assert_eq!(
            a.intersections_with(&invalid, 1e-6),
            Err(rcmg_curve::CurveIntersectionError::InvalidInput)
        );
    }
}

#[cfg(feature = "std")]
#[test]
fn actual_source_near_but_distinct_vertex_remains_a_typed_atomic_rejection() {
    use rcmg_cad::api::modeling::direct::{
        DirectBodyLineBudget, DirectBodyLineError, DirectBodySource, insert_planar_face_line,
    };
    let source: DirectBodySource =
        serde_json::from_str(include_str!("fixtures/direct_line_actual_os03_erased.json")).unwrap();
    let snapshot = source.clone();
    let [_, old, inner] = actual_points();
    let near = [old.x, f32::from_bits(old.y.to_bits() + 32)];
    let mut allocated = 0;
    let mut allocator = || {
        allocated += 1;
        format!("must_not_publish_{allocated}")
    };
    let error = insert_planar_face_line(
        &source,
        &source.faces[0].id,
        [inner.x, inner.y],
        near,
        DirectBodyLineBudget::default(),
        &mut allocator,
    )
    .unwrap_err();
    assert!(matches!(error, DirectBodyLineError::UncertifiedJunction));
    assert_eq!(allocated, 0);
    assert_eq!(source, snapshot);
}
