//! 同一焊接正文的代表和距离合同；不以桶命中代替几何接受。
use super::*;

#[test]
fn metric_weld_selects_the_first_representative_without_transitive_merging() {
    // 0 与 1.5 不可合并；0.75 同时靠近两个代表，稳定选择最先出现的0。
    let mesh = IndexedTriangleMesh {
        vertices: alloc::vec![
            [0.0, 0.0, 0.0],
            [1.5, 0.0, 0.0],
            [0.75, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [0.0, 10.0, 0.0],
        ],
        triangles: alloc::vec![[0, 3, 4], [1, 3, 4], [2, 3, 4]],
    };
    let result = weld_with_remap(&mesh, 1.0).unwrap();
    assert_eq!(result.source_to_welded, alloc::vec![0, 1, 0, 2, 3]);
    assert_eq!(result.triangle_sources, alloc::vec![0, 1, 2]);
    assert_eq!(result.points[0], [0.0, 0.0, 0.0]);
    assert_eq!(result.points[1], [1.5, 0.0, 0.0]);
}

#[test]
fn saturated_bucket_keys_do_not_overflow_or_drop_equal_points() {
    let mesh = IndexedTriangleMesh {
        vertices: alloc::vec![
            [1e20, 0.0, 0.0],
            [1e20, 0.0, 0.0],
            [-1e20, 0.0, 0.0],
            [0.0, 1e20, 0.0]
        ],
        triangles: alloc::vec![[0, 2, 3], [1, 2, 3]],
    };
    let result = weld_with_remap(&mesh, 1e-20).unwrap();
    assert_eq!(result.source_to_welded, alloc::vec![0, 0, 1, 2]);
    assert_eq!(result.points.len(), 3);
}

#[test]
fn distinct_large_coordinates_in_the_same_saturated_bucket_are_not_welded() {
    let first = 1e20_f32;
    let second = f32::from_bits(first.to_bits() + 1);
    let tolerance = 1e-20;
    let mesh = IndexedTriangleMesh {
        vertices: alloc::vec![
            [first, 0.0, 0.0],
            [second, 0.0, 0.0],
            [first, 0.0, 0.0],
            [0.0, 1e20, 0.0],
            [0.0, 0.0, 0.0],
        ],
        triangles: alloc::vec![[0, 3, 4], [1, 3, 4], [2, 3, 4]],
    };
    let first_key = MetricWeld::key(mesh.vertices[0].map(f64::from), tolerance);
    let second_key = MetricWeld::key(mesh.vertices[1].map(f64::from), tolerance);
    assert_eq!(first_key, second_key);
    assert_eq!(first_key[0], i64::MAX);
    assert!(f64::from(second) - f64::from(first) > tolerance);
    let result = weld_with_remap(&mesh, tolerance).unwrap();
    assert_eq!(result.source_to_welded, alloc::vec![0, 1, 0, 2, 3]);
    assert_eq!(result.points.len(), 4);
    assert_eq!(result.triangle_sources, alloc::vec![0, 1, 2]);
}

#[test]
fn multiple_neighbor_buckets_choose_source_order_instead_of_bucket_order() {
    // 两代表分别在(1,0)与(0,1)桶，彼此超过容差；query在(0,0)且距两者均小于1。
    // 桶遍历先碰到第二个代表，仍须按原源索引选择第一个代表。
    let mesh = IndexedTriangleMesh {
        vertices: alloc::vec![
            [1.1, 0.1, 0.0],
            [0.1, 1.1, 0.0],
            [0.99, 0.99, 0.0],
            [10.0, 0.0, 0.0],
            [0.0, 10.0, 0.0],
        ],
        triangles: alloc::vec![[0, 3, 4], [1, 3, 4], [2, 3, 4]],
    };
    for (index, key) in [[1, 0, 0], [0, 1, 0], [0, 0, 0]].into_iter().enumerate() {
        assert_eq!(
            MetricWeld::key(mesh.vertices[index].map(f64::from), 1.0),
            key
        );
    }
    let result = weld_with_remap(&mesh, 1.0).unwrap();
    assert_eq!(result.source_to_welded, alloc::vec![0, 1, 0, 2, 3]);
    assert_eq!(result.points[0], mesh.vertices[0].map(f64::from));
    assert_eq!(result.points[1], mesh.vertices[1].map(f64::from));
}
