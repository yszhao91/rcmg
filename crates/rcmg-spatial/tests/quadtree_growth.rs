//! 包裹扩张的公共合同：旧ID零克隆、分区边界、原端口与任意业务数据投影。

use rcmg_geometry::{Box2, Point2};
use rcmg_spatial::{QuadtreeError, QuadtreeIndex, QuadtreeOptions, RangeQueryIndex2D};
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
#[path = "support/quadtree.rs"]
mod support;
use support::{CountedId, assert_linear_oracle, bounds};
#[path = "quadtree_growth/extremes.rs"]
mod extremes;

#[test]
fn balanced_initial_root_covers_a_thin_business_extent_without_changing_exact_new() {
    let source = Box2::new(Point2::new(0.0, 0.0), Point2::new(4000.0, 1.0));
    let mut index = QuadtreeIndex::new_covering(source, QuadtreeOptions::default()).unwrap();
    let root = index.root_bounds();
    assert!(root.contains_box(&source));
    assert_eq!(root.size().x(), root.size().y());
    assert_eq!(
        QuadtreeIndex::<usize>::new(source, QuadtreeOptions::default())
            .unwrap()
            .root_bounds(),
        source
    );
    for (id, point) in [source.min, source.max].into_iter().enumerate() {
        index.insert(id, Box2::new(point, point)).unwrap();
        assert_eq!(index.locate_point_2d(point), vec![&id]);
    }
}

#[test]
fn cover_preserves_old_ids_without_cloning_or_rebuilding_their_locations() {
    let clones = Arc::new(AtomicUsize::new(0));
    let mut index = QuadtreeIndex::build(
        bounds(-1.0, 1.0),
        (0..512).map(|value| {
            (
                CountedId {
                    value,
                    clones: clones.clone(),
                },
                bounds(-0.5, 0.5),
            )
        }),
        QuadtreeOptions::default(),
    )
    .unwrap();
    let options = index.options();
    clones.store(0, Ordering::Relaxed);
    index.cover_root(bounds(-1000.0, 2000.0)).unwrap();
    assert_eq!(clones.load(Ordering::Relaxed), 0, "扩张不能克隆任何旧条目");
    assert_eq!(index.options(), options);
    assert_eq!(index.query_point(Point2::new(0.0, 0.0)).len(), 512);
    let target = CountedId {
        value: 127,
        clones: clones.clone(),
    };
    index.update(&target, bounds(100.0, 101.0)).unwrap();
    assert_eq!(index.query_point(Point2::new(0.0, 0.0)).len(), 511);
    assert_eq!(index.query_point(Point2::new(100.5, 100.5)).len(), 1);
    assert_eq!(index.remove(&target), Some(bounds(100.0, 101.0)));
    assert_eq!(index.len(), 511);
    println!("QUADTREE_COVER old_entries=512 old_id_clones=0");
}

#[test]
fn asymmetric_float_boundaries_and_all_growth_directions_match_the_query_port() {
    let mut entries = BTreeMap::new();
    let root = Box2::new(Point2::new(-0.37, -0.91), Point2::new(0.82, 1.7));
    let mut index = QuadtreeIndex::new(
        root,
        QuadtreeOptions {
            max_entries: 4,
            ..Default::default()
        },
    )
    .unwrap();
    for id in 0..200 {
        let p = Point2::new(
            -0.3 + (id % 20) as f32 * 0.05,
            -0.8 + (id / 20) as f32 * 0.2,
        );
        let item = Box2::new(p, p);
        index.insert(id, item).unwrap();
        entries.insert(id, item);
    }
    for (step, point) in [
        [10.0, 1.01],
        [-10.0, 2.0],
        [30.0, -80.0],
        [-500.0, -900.0],
        [3000.0, 20.0],
    ]
    .into_iter()
    .enumerate()
    {
        let p = Point2::new(point[0], point[1]);
        let item = Box2::new(p, p);
        index.cover_root(item).unwrap();
        assert!(index.root_bounds().contains_box(&root));
        assert!(index.root_bounds().contains_box(&item));
        index.insert(200 + step, item).unwrap();
        entries.insert(200 + step, item);
        assert_linear_oracle(&index, &entries);
        // 额外逐项核对实际边界，固定网格oracle之外也不能丢失小坐标点。
        for item in entries.values() {
            let expected = entries
                .iter()
                .filter_map(|(id, value)| value.contains(&item.min).then_some(id))
                .collect::<Vec<_>>();
            assert_eq!(index.locate_point_2d(item.min), expected);
            assert_eq!(index.query_range_2d(item), index.query_box(item));
        }
    }
}

#[test]
fn cover_clone_rebuild_clear_and_failed_growth_preserve_their_lifecycle_contracts() {
    let mut entries = (0..32)
        .map(|id| (id, bounds(-1.0, 1.0)))
        .collect::<BTreeMap<_, _>>();
    let mut index = QuadtreeIndex::build(
        bounds(-2.0, 2.0),
        entries.iter().map(|(id, b)| (*id, *b)),
        QuadtreeOptions::default(),
    )
    .unwrap();
    index.cover_root(bounds(-128.0, 256.0)).unwrap();
    let copy = index.clone();
    let old_root = index.root_bounds();
    for invalid in [
        bounds(f32::NAN, 0.0),
        bounds(4.0, -4.0),
        bounds(-f32::INFINITY, 4.0),
    ] {
        assert_eq!(index.cover_root(invalid), Err(QuadtreeError::InvalidBounds));
        assert_eq!(index.root_bounds(), old_root);
        assert_linear_oracle(&index, &entries);
    }
    index.rebuild_root(bounds(-2.0, 2.0)).unwrap();
    assert_linear_oracle(&index, &entries);
    index.cover_root(bounds(-1024.0, 1024.0)).unwrap();
    index.clear();
    entries.clear();
    assert_linear_oracle(&index, &entries);
    index.insert(100, bounds(10.0, 11.0)).unwrap();
    entries.insert(100, bounds(10.0, 11.0));
    assert_linear_oracle(&index, &entries);
    assert_eq!(copy.query_point(Point2::new(0.0, 0.0)).len(), 32);
}

#[test]
fn business_data_adapters_build_once_then_query_through_the_same_capability() {
    struct Drawing {
        stable: usize,
        region: Box2,
        _name: &'static str,
    }
    struct Tile {
        ordinal: usize,
        minimum: f32,
        maximum: f32,
        _pixels: Vec<u8>,
    }
    let mut drawings = [
        Drawing {
            stable: 1,
            region: bounds(-1.0, 1.0),
            _name: "墙线",
        },
        Drawing {
            stable: 2,
            region: bounds(5.0, 6.0),
            _name: "轴线",
        },
    ];
    let tiles = [
        Tile {
            ordinal: 1,
            minimum: -1.0,
            maximum: 1.0,
            _pixels: vec![0; 16],
        },
        Tile {
            ordinal: 2,
            minimum: 5.0,
            maximum: 6.0,
            _pixels: vec![1; 16],
        },
    ];
    // 业务字段提取由泛型Iterator::map适配；原build只接收统一ID/范围，查询不回调业务数据。
    let projections = std::cell::Cell::new(0);
    let a = QuadtreeIndex::build(
        bounds(-8.0, 8.0),
        drawings.iter().map(|d| {
            projections.set(projections.get() + 1);
            (d.stable, d.region)
        }),
        QuadtreeOptions::default(),
    )
    .unwrap();
    assert_eq!(projections.get(), drawings.len());
    // 索引持有明确投影快照；业务值之后变化必须显式更新，不在查询中偷偷回调。
    drawings[0].region = bounds(20.0, 21.0);
    let b = QuadtreeIndex::build(
        bounds(-8.0, 8.0),
        tiles
            .iter()
            .map(|t| (t.ordinal, bounds(t.minimum, t.maximum))),
        QuadtreeOptions::default(),
    )
    .unwrap();
    let expected = [(1, bounds(-1.0, 1.0)), (2, bounds(5.0, 6.0))]
        .into_iter()
        .collect();
    assert_linear_oracle(&a, &expected);
    assert_linear_oracle(&b, &expected);
    assert_eq!(a.locate_point_2d(Point2::new(0.0, 0.0)), vec![&1]);
    assert_eq!(projections.get(), drawings.len());
}
