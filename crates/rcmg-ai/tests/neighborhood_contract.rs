//! 多重边平滑保留原权重、边顺序、自环一次及原混合算式。
use rcmg_ai::differentiable::mesh_ops::laplacian_smooth;
use rcmg_core::XYZ;

#[test]
fn weighted_edges_and_self_loop_match_independent_mean() {
    let points = [
        XYZ::new(0., 0., 0.),
        XYZ::new(3., 0., 0.),
        XYZ::new(9., 0., 0.),
        XYZ::new(17., 0., 0.),
    ];
    let output = laplacian_smooth(&points, &[(0, 1), (0, 2), (1, 0), (1, 1)], 1.);
    assert_eq!(output[0].x, 5.);
    assert_eq!(output[1].x, 1.);
    assert_eq!(output[2].x, 0.);
    assert_eq!(output[3], points[3]);
}

#[test]
fn high_dynamic_range_preserves_original_arithmetic_and_order() {
    let points = [
        XYZ::new(0., 0., 0.),
        XYZ::new(1e20, 1., -3.),
        XYZ::new(1., -1., 7.),
        XYZ::new(-1e20, 4., 11.),
    ];
    let edges = [(0, 1), (0, 3), (0, 2), (0, 2), (2, 2)];
    for lambda in [-0.25, 0., 0.3, 1.] {
        let actual = laplacian_smooth(&points, &edges, lambda);
        for (i, &old) in points.iter().enumerate() {
            let mut sum = XYZ::new(0., 0., 0.);
            let mut count = 0;
            for &(a, b) in &edges {
                if a == i {
                    sum += points[b];
                    count += 1;
                } else if b == i {
                    sum += points[a];
                    count += 1;
                }
            }
            let expected = if count == 0 {
                old
            } else {
                old * (1. - lambda) + (sum / count as f32) * lambda
            };
            assert_eq!(
                [
                    actual[i].x.to_bits(),
                    actual[i].y.to_bits(),
                    actual[i].z.to_bits()
                ],
                [
                    expected.x.to_bits(),
                    expected.y.to_bits(),
                    expected.z.to_bits()
                ]
            );
        }
    }
}
