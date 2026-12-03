//! 原P3两微面的stored/support/native位；只验准入子门，不代替完整Source推拉。
use super::*;
use rcmg_mesh::{CertifiedF32Boundary as Strict, MetricBoundary};
use rcmg_topo::CurveGeometry;
use serde_json::Value;

fn point(row: &Value) -> XYZ<f32> {
    let component = |i| f32::from_bits(row[i].as_u64().unwrap() as u32);
    XYZ::new(component(0), component(1), component(2))
}

fn profiles() -> Vec<(ExactProfileLoop, f32)> {
    let rows: Value = serde_json::from_str(include_str!("actual_micro_profile.json")).unwrap();
    rows["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                ExactProfileLoop {
                    source_name: row["loop_id"].as_str().unwrap().into(),
                    edges: row["edges"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|e| ExactProfileEdge {
                            source_name: e["source_name"].as_str().unwrap().into(),
                            start: point(&e["start_bits"]),
                            end: point(&e["end_bits"]),
                            curve: CurveGeometry::Line {
                                start: point(&e["line_start_bits"]),
                                end: point(&e["line_end_bits"]),
                            },
                            parameter_range: (
                                f32::from_bits(e["range_bits"][0].as_u64().unwrap() as u32),
                                f32::from_bits(e["range_bits"][1].as_u64().unwrap() as u32),
                            ),
                        })
                        .collect(),
                },
                f32::from_bits(row["tolerance_bits"].as_u64().unwrap() as u32),
            )
        })
        .collect()
}

fn canonical<P: rcmg_mesh::PolygonBoundaryPolicy>(
    profile: &ExactProfileLoop,
    outer: bool,
    tolerance: f32,
) -> Result<ExactProfileLoop, &'static str> {
    canonical_loop_with_boundary::<P>(
        profile,
        outer,
        XYZ::new(0., 0., 0.),
        XYZ::new(1., 0., 0.),
        XYZ::new(0., 1., 0.),
        tolerance,
    )
}

fn same_edge(actual: &ExactProfileEdge, expected: &ExactProfileEdge) {
    let word = |p: XYZ<f32>| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
    assert_eq!(actual.source_name, expected.source_name);
    assert_eq!(word(actual.start), word(expected.start));
    assert_eq!(word(actual.end), word(expected.end));
    assert_eq!(
        [
            actual.parameter_range.0.to_bits(),
            actual.parameter_range.1.to_bits()
        ],
        [
            expected.parameter_range.0.to_bits(),
            expected.parameter_range.1.to_bits()
        ]
    );
    let CurveGeometry::Line { start: a, end: b } = actual.curve else {
        panic!("原Line")
    };
    let CurveGeometry::Line { start: c, end: d } = expected.curve else {
        panic!("原Line")
    };
    assert_eq!([word(a), word(b)], [word(c), word(d)]);
}

#[test]
fn actual_two_micro_profiles_use_exact_discrete_sign_and_preserve_all_native_ports() {
    for (profile, tolerance) in profiles() {
        assert_eq!(profile.edges.len(), 3);
        assert!(canonical::<MetricBoundary>(&profile, true, tolerance).is_err());
        let outer = canonical::<Strict>(&profile, true, tolerance).unwrap();
        let hole = canonical::<Strict>(&profile, false, tolerance).unwrap();
        assert_eq!(outer.source_name, profile.source_name);
        assert_eq!(hole.source_name, profile.source_name);
        assert_eq!(outer.edges.len(), 3);
        assert_eq!(hole.edges.len(), 3);
        for (actual, original) in outer.edges.iter().zip(&profile.edges) {
            same_edge(actual, original);
        }
        for (actual, original) in hole.edges.iter().zip(profile.edges.iter().rev()) {
            same_edge(actual, &reverse_edge(original.clone()));
        }
        // 独立Fraction witness=253755205/2^70；这里仅守正方向，不冒Topo真实面积165。
        assert_eq!(
            line_boundary::sign(
                &profile.edges,
                XYZ::new(0., 0., 0.),
                XYZ::new(1., 0., 0.),
                XYZ::new(0., 1., 0.),
                tolerance
            ),
            Ok(1)
        );
    }
}

#[test]
fn actual_native_spans_do_not_use_world_length_tolerance_and_default_metric_remains() {
    use crate::exact_planar_pcurve::certify_parameter_range;
    for (profile, tolerance) in profiles() {
        for edge in profile.edges {
            assert!((edge.parameter_range.1 - edge.parameter_range.0).abs() < tolerance);
            assert!(
                certify_parameter_range::<Strict>(&edge.curve, edge.parameter_range, tolerance)
                    .is_ok()
            );
            assert!(
                certify_parameter_range::<MetricBoundary>(
                    &edge.curve,
                    edge.parameter_range,
                    tolerance
                )
                .is_err()
            );
            for range in [(0., 0.), (f32::NAN, 1.), (0., f32::INFINITY)] {
                assert!(certify_parameter_range::<Strict>(&edge.curve, range, tolerance).is_err());
            }
        }
    }
}

#[test]
fn strict_profile_rejects_real_zero_broken_port_and_arc_without_relaxing_residuals() {
    let (profile, tolerance) = profiles().remove(0);
    let mut broken = profile.clone();
    broken.edges[0].end.x = broken.edges[0].end.x.next_up();
    assert!(canonical::<Strict>(&broken, true, tolerance).is_err());
    let mut zero = profile.clone();
    zero.edges[0].end = zero.edges[0].start;
    assert!(canonical::<Strict>(&zero, true, tolerance).is_err());
    let arc = CurveGeometry::Arc {
        center: XYZ::new(0., 0., 0.),
        radius: 1.,
        start_angle: 0.,
        end_angle: 1.,
    };
    assert!(
        crate::exact_planar_pcurve::certify_parameter_range::<Strict>(&arc, (0., 1.), tolerance)
            .is_err()
    );
    assert!(
        crate::exact_planar_pcurve::certify_parameter_range::<MetricBoundary>(
            &arc,
            (0., 1.),
            tolerance
        )
        .is_ok()
    );
    let mut off_plane = profile;
    off_plane.edges[0].start.z = tolerance * 4.;
    assert!(canonical::<Strict>(&off_plane, true, tolerance).is_err());
}
