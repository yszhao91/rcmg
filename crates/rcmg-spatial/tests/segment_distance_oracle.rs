//! 独立的叉积/端点解析穷举检验BVH遍历，不以同一最近点内核作oracle。
use rcmg_geometry::{Point2, Segment2};
use rcmg_spatial::{SegmentIndex2, SegmentIndexOptions, ports_2d::NearestSegmentDistance2D};

fn distance([x, y]: [f64; 2], [a, b, c, d]: [f64; 4]) -> f64 {
    let (u, v, w, z) = (c - a, d - b, x - a, y - b);
    let length = u * u + v * v;
    let projection = w * u + z * v;
    if projection <= 0. || length == 0. {
        w * w + z * z
    } else if projection >= length {
        (x - c).powi(2) + (y - d).powi(2)
    } else {
        (u * z - v * w).powi(2) / length
    }
}

#[test]
fn oblique_segments_match_independent_scan_under_multiple_tree_shapes() {
    // 有限米制负载；二进制分数输入让f32/f64使用相同原始几何。
    let mut state = 7907_u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((state >> 32) % 8193) as f64 / 256. - 16.
    };
    let segments: Vec<_> = (0..257)
        .map(|i| {
            let (x, y) = (next(), next());
            if i % 17 == 0 {
                [x, y, x, y]
            } else {
                [x, y, next(), next()]
            }
        })
        .collect();
    let queries: Vec<_> = (0..173).map(|_| [next(), next()]).collect();
    for leaf_capacity in [1, 8, 32] {
        let index = SegmentIndex2::new(
            segments
                .iter()
                .map(|&[a, b, c, d]| Segment2::new(Point2::new(a, b), Point2::new(c, d)))
                .collect(),
            SegmentIndexOptions {
                leaf_capacity,
                ..Default::default()
            },
        )
        .unwrap();
        let single = SegmentIndex2::new(
            segments
                .iter()
                .map(|&[a, b, c, d]| {
                    Segment2::new(
                        Point2::new(a as f32, b as f32),
                        Point2::new(c as f32, d as f32),
                    )
                })
                .collect(),
            SegmentIndexOptions {
                leaf_capacity,
                ..Default::default()
            },
        )
        .unwrap();
        for &p in &queries {
            let expected = segments
                .iter()
                .map(|&s| distance(p, s))
                .fold(f64::INFINITY, f64::min);
            let result = index
                .nearest_distance_squared(Point2::new(p[0], p[1]))
                .unwrap()
                .unwrap();
            assert!(
                (result - expected).abs() < 1e-10,
                "f64 {p:?}: {result} != {expected}"
            );
            let result32 = single
                .nearest_distance_squared(Point2::new(p[0] as f32, p[1] as f32))
                .unwrap()
                .unwrap() as f64;
            assert!(
                (result32 - expected).abs() < 1e-4,
                "f32 {p:?}: {result32} != {expected}"
            );
        }
    }
}
