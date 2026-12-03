//! 不同近点与同坐标桥复制点分离；直接守原耳切/对角线合同，不放宽raw断言。
use super::*;
use alloc::collections::BTreeSet;

fn rows(points: &[[f64; 2]]) -> Vec<PlanarPolygonVertex<usize>> {
    points
        .iter()
        .enumerate()
        .map(|(payload, &point)| PlanarPolygonVertex { point, payload })
        .collect()
}
fn doubled(points: &[[f64; 2]], indices: [usize; 3]) -> f64 {
    let [a, b, c] = indices.map(|i| points[i]);
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

#[test]
fn distinct_near_corner_on_ear_boundary_blocks_crossing_and_keeps_short_edge() {
    // 原trace最后四点的独立简化见证；点2在耳[3,0,1]闭边界开区间，不能近角豁免。
    let delta = 1. / 16777216.;
    let points = [[-0.25, -0.125], [0., 0.], [-delta, 0.], [-0.5, 0.]];
    let values = rows(&points);
    let result = triangulate(&values, false, &mut |_| Ok::<_, ()>(())).unwrap();
    assert_eq!(result.len(), 2);
    assert!(result.iter().all(|&t| doubled(&points, t) > 0.));
    assert_eq!(
        result.iter().flatten().copied().collect::<BTreeSet<_>>(),
        BTreeSet::from([0, 1, 2, 3])
    );
    assert!(
        result.iter().any(|t| t.contains(&1) && t.contains(&2)),
        "原正短边不能被跨耳"
    );
    assert_eq!(
        result.iter().map(|&t| doubled(&points, t)).sum::<f64>(),
        1. / 16.
    );
}

#[test]
fn exact_same_coordinate_bridge_copies_still_triangulate_with_original_payloads() {
    let points = [
        [-2., -2.],
        [0., -2.],
        [-0.5, -1.],
        [0.5, -1.],
        [0., -2.],
        [2., -2.],
        [2., 2.],
        [-2., 2.],
    ];
    let result = triangulate(&rows(&points), false, &mut |_| Ok::<_, ()>(())).unwrap();
    assert!(result.iter().all(|&t| doubled(&points, t) > 0.));
    assert!(result.iter().flatten().all(|&i| i < points.len()));
    assert_eq!(
        result.iter().map(|&t| doubled(&points, t)).sum::<f64>(),
        31.
    );
}

#[test]
fn distinct_near_diagonal_endpoints_are_not_a_zero_connection() {
    let delta = 1. / 16777216.;
    let points = [[-delta, 0.], [0., -1.], [delta, 0.], [0., 1.]];
    assert!(
        valid_diagonal(
            &rows(&points),
            &[0, 1, 2, 3],
            0,
            2,
            &mut |_| Ok::<_, ()>(())
        )
        .unwrap()
    );
    let same = [[-delta, 0.], [0., -1.], [-delta, 0.], [0., 1.]];
    assert!(!valid_diagonal(&rows(&same), &[0, 1, 2, 3], 0, 2, &mut |_| Ok::<_, ()>(())).unwrap());
    // 保留独立相同坐标判断，不以distance²==0代替，避免极小差值下溢伪同点。
    assert_ne!(points[0], points[2]);
}
