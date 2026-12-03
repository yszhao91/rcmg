//! 原公有入口的同正文Before/After控制；不依赖新增证书模块。
use rcmg_geometry::{PredicateSign, orient2d_sign};
use rcmg_mesh::{PlanarPolygonVertex, PolygonTriangulationOptions, triangulate_planar_polygon};

fn expect_fan(points: [[f64; 2]; 5], tolerance: f64) {
    let mut input = points
        .into_iter()
        .enumerate()
        .map(|(payload, point)| PlanarPolygonVertex { point, payload })
        .collect::<Vec<_>>();
    let expected = vec![[4, 0, 1], [4, 1, 2], [2, 3, 4]];
    for _ in 0..2 {
        assert_eq!(
            triangulate_planar_polygon(
                &input,
                &[],
                PolygonTriangulationOptions {
                    distance_tolerance: tolerance,
                },
            )
            .unwrap(),
            expected
        );
        input.reverse();
    }
}

#[test]
fn public_convex_f32_max_minsub_mixture_keeps_exact_predicate_and_full_payloads() {
    let high = f64::from(f32::MAX);
    let low = f64::from(f32::from_bits(1));
    // 精确行列式为4*high*low>0；同时混合最大值与最小subnormal。
    assert_eq!(
        orient2d_sign([high, low], [-high, low], [0.0, -low])
            .unwrap()
            .sign,
        PredicateSign::Positive
    );
    expect_fan(
        [
            [-high, 0.0],
            [0.0, -low],
            [high, 0.0],
            [high, high],
            [-high, high],
        ],
        low / 16.0,
    );
}

#[test]
fn public_non_f32_roundtrip_fallback_keeps_full_payloads() {
    let offset = f64::from_bits(((1023 - 40) << 52) + 1);
    assert_ne!(f64::from(offset as f32), offset);
    expect_fan(
        [
            [offset, 0.0],
            [1.0, 1.0],
            [2.0, 4.0],
            [3.0, 9.0],
            [4.0, 16.0],
        ],
        1.0e-10,
    );
}

#[test]
fn public_f32_max_minsub_cancellation_requires_exact_path() {
    let high = f64::from(f32::MAX);
    let low = f64::from(f32::from_bits(1));
    // 真det=2*high*low，两个快速乘项相消为0；独立于普通凸环的快路控制。
    let positive = orient2d_sign([high, high], [-high, -high], [low, 0.0]).unwrap();
    assert!(positive.used_exact_path);
    assert_eq!(positive.sign, PredicateSign::Positive);
    let negative = orient2d_sign([-high, -high], [high, high], [low, 0.0]).unwrap();
    assert!(negative.used_exact_path);
    assert_eq!(negative.sign, PredicateSign::Negative);
}
