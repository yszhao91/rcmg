//! 证书与原唯一耳切对照；不复制耳循环，不把星形回退当作已修复非法输入。
use alloc::{format, string::String, vec::Vec};
use core::convert::Infallible;

use super::super::{
    PlanarPolygonVertex, PolygonTriangulationError, PolygonTriangulationOptions,
    control::PolygonWorkError, ear_clipping, orientation, triangulate_planar_polygon,
};
use super::certify;

type Vertex = PlanarPolygonVertex<String>;
type Output = Result<Vec<[String; 3]>, PolygonWorkError<Infallible>>;
const TOLERANCE: f64 = 1.0e-10;

fn vertices(points: &[[f64; 2]]) -> Vec<Vertex> {
    points
        .iter()
        .copied()
        .enumerate()
        .map(|(i, point)| Vertex {
            point,
            payload: format!("original-payload-{i}"),
        })
        .collect()
}

fn convex(n: usize) -> Vec<Vertex> {
    vertices(
        &(0..n)
            .map(|i| [i as f64, (i * i) as f64])
            .collect::<Vec<_>>(),
    )
}

fn trace(vertices: &[Vertex], allow: bool) -> (Output, Vec<usize>) {
    let mut calls = Vec::new();
    let result = ear_clipping::triangulate(vertices, allow, &mut |amount| {
        calls.push(amount);
        Ok::<(), Infallible>(())
    });
    (result, calls)
}

fn certified(vertices: &[Vertex]) -> bool {
    certify(vertices, &mut |_| Ok::<(), Infallible>(()), orientation).unwrap()
}

#[test]
fn strict_convex_payload_vectors_rotations_and_public_reverse_match_legacy() {
    for n in [5, 8, 64, 256] {
        for start in [0, 1, n / 2] {
            let mut input = convex(n);
            input.rotate_left(start);
            assert!(certified(&input));
            let (legacy, _) = trace(&input, false);
            let (fast, _) = trace(&input, true);
            assert_eq!(fast, legacy);
            let expected = legacy.unwrap();
            // 直接对完整原payload向量，不只比较面积/数量/散列。
            assert_eq!(
                expected.last().unwrap(),
                &[
                    input[n - 3].payload.clone(),
                    input[n - 2].payload.clone(),
                    input[n - 1].payload.clone(),
                ]
            );
            let options = PolygonTriangulationOptions {
                distance_tolerance: TOLERANCE,
            };
            assert_eq!(
                triangulate_planar_polygon(&input, &[], options).unwrap(),
                expected
            );
            input.reverse();
            assert!(!certified(&input));
            assert_eq!(
                triangulate_planar_polygon(&input, &[], options).unwrap(),
                expected
            );
        }
    }
}

#[test]
fn strict_convex_star_multiple_winding_and_collinear_keep_fallback() {
    let star = vertices(&[
        [0.0, 3.0],
        [-2.0, -3.0],
        [3.0, 1.0],
        [-3.0, 1.0],
        [2.0, -3.0],
    ]);
    assert!((0..star.len()).all(|i| {
        orientation(
            star[i].point,
            star[(i + 1) % 5].point,
            star[(i + 2) % 5].point,
        )
        .unwrap()
            > 0
    }));
    let twice = vertices(&[
        [0.0, 0.0],
        [2.0, 0.0],
        [0.0, 2.0],
        [0.0, 0.0],
        [2.0, 0.0],
        [0.0, 2.0],
    ]);
    let concave = vertices(&[[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [2.0, 2.0], [0.0, 4.0]]);
    let collinear = vertices(&[[0.0, 0.0], [2.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]]);
    for input in [star, twice, concave, collinear] {
        assert!(!certified(&input));
        assert_eq!(trace(&input, true).0, trace(&input, false).0);
    }
}

#[test]
fn strict_convex_complete_f32_scales_and_non_f32_fallback_preserve_output() {
    for scale in [f32::from_bits(1), f32::from_bits((127 + 120) << 23)] {
        let input = vertices(
            &(0..5)
                .map(|i| {
                    [
                        f64::from((i as f32) * scale),
                        f64::from(((i * i) as f32) * scale),
                    ]
                })
                .collect::<Vec<_>>(),
        );
        let tolerance = if scale < 1.0 {
            f64::from_bits((1023 - 160) << 52)
        } else {
            TOLERANCE
        };
        assert!(certified(&input));
        let expected = trace(&input, false).0.unwrap();
        assert_eq!(trace(&input, true).0.unwrap(), expected);
        assert_eq!(
            triangulate_planar_polygon(
                &input,
                &[],
                PolygonTriangulationOptions {
                    distance_tolerance: tolerance
                }
            )
            .unwrap(),
            expected
        );
    }
    let mut input = convex(8);
    input[0].point[0] = f64::from_bits(((1023 - 40) << 52) + 1);
    assert!(!certified(&input));
    assert_eq!(trace(&input, true).0, trace(&input, false).0);
}

#[test]
fn strict_convex_additional_predicate_failure_is_unknown_not_geometry_error() {
    for error in [
        PolygonTriangulationError::NumericalFailure,
        PolygonTriangulationError::NonFiniteInput,
    ] {
        let mut calls = Vec::new();
        let mut queried = 0;
        let result = certify(
            &convex(8),
            &mut |amount| {
                calls.push(amount);
                Ok::<(), Infallible>(())
            },
            |_, _, _| {
                queried += 1;
                Err(error)
            },
        );
        assert_eq!(result, Ok(false));
        assert_eq!(queried, 1);
        assert!(calls.iter().sum::<usize>() > 0);
    }
}

#[derive(Debug)]
struct OwnedStop(String);

#[test]
fn strict_convex_every_checkpoint_propagates_owned_stop_without_retry_or_refund() {
    let input = convex(32);
    let (complete, successful_calls) = trace(&input, true);
    assert!(complete.is_ok());
    for stop_at in 0..successful_calls.len() {
        let mut seen = Vec::new();
        let result = ear_clipping::triangulate(&input, true, &mut |amount| {
            seen.push(amount);
            if seen.len() == stop_at + 1 {
                Err(OwnedStop(format!("stop-{stop_at}")))
            } else {
                Ok(())
            }
        });
        match result {
            Err(PolygonWorkError::Stopped(OwnedStop(cause))) => {
                assert_eq!(cause, format!("stop-{stop_at}"))
            }
            other => panic!("停止原因不得重试/转换/返回部分输出: {other:?}"),
        }
        assert_eq!(seen, successful_calls[..=stop_at]);
        assert_eq!(
            seen.iter().sum::<usize>(),
            successful_calls[..=stop_at].iter().sum::<usize>()
        );
    }
}

#[test]
fn strict_convex_failed_certificate_work_is_not_refunded_before_legacy() {
    let mut input = convex(8);
    // 第一次域检查就拒绝；额外工作必须保留，随后原核收费序列仍完整。
    input[0].point[0] = f64::from_bits(((1023 - 40) << 52) + 1);
    let (legacy, legacy_calls) = trace(&input, false);
    let (candidate, candidate_calls) = trace(&input, true);
    assert_eq!(candidate, legacy);
    assert_eq!(candidate_calls[0], legacy_calls[0]);
    assert_eq!(candidate_calls[1], 1);
    assert_eq!(candidate_calls[2..], legacy_calls[1..]);
    assert_eq!(
        candidate_calls.iter().sum::<usize>(),
        legacy_calls.iter().sum::<usize>() + 1
    );
}
