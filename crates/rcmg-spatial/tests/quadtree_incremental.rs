//! 公共动态范围合同：父级跨区条目、线性 oracle 与有界 ID 克隆开销。
use rcmg_geometry::{Box2, Point2};
use rcmg_spatial::{QuadtreeError, QuadtreeIndex, QuadtreeOptions};
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering as AtomicOrdering},
    },
};
#[path = "support/quadtree.rs"]
mod support;
use support::{CountedId, assert_linear_oracle, bounds};

#[test]
fn parent_spanning_entries_do_not_trigger_quadratic_id_cloning() {
    let count = 512;
    let clones = Arc::new(AtomicUsize::new(0));
    let entries = (0..count).map(|value| {
        (
            CountedId {
                value,
                clones: clones.clone(),
            },
            bounds(-1.0, 1.0),
        )
    });
    let mut index = QuadtreeIndex::build(
        bounds(-1.0, 1.0),
        entries,
        QuadtreeOptions {
            max_entries: 8,
            ..Default::default()
        },
    )
    .unwrap();
    let built = clones.load(AtomicOrdering::Relaxed);
    println!("QUADTREE_CLONES build={built} entries={count}");
    assert!(
        built <= count * 12,
        "父级跨区条目不应因每次插入反复克隆：{built}"
    );
    assert_eq!(index.query_point(Point2::new(0.0, 0.0)).len(), count);
    clones.store(0, AtomicOrdering::Relaxed);
    index.rebuild_root(bounds(-2.0, 2.0)).unwrap();
    let rebuilt = clones.load(AtomicOrdering::Relaxed);
    println!("QUADTREE_CLONES rebuild={rebuilt} entries={count}");
    assert!(
        rebuilt <= count * 12,
        "根重建也必须保持该类输入的线性克隆额度：{rebuilt}"
    );
    assert_eq!(index.query_box(&bounds(-0.1, 0.1)).len(), count);
}

#[test]
fn parent_child_movement_removal_and_root_rebuild_match_linear_bounds() {
    let mut index = QuadtreeIndex::new(
        bounds(-16.0, 16.0),
        QuadtreeOptions {
            max_entries: 4,
            max_depth: 8,
            looseness: 1.25,
        },
    )
    .unwrap();
    let mut entries = BTreeMap::new();
    for id in 0..200 {
        let x = (id % 20) as f32 - 10.0;
        let y = (id / 20) as f32 - 5.0;
        let item = if id % 5 == 0 {
            bounds(-15.0, 15.0)
        } else {
            Box2::new(Point2::new(x, y), Point2::new(x + 0.1, y + 0.1))
        };
        index.insert(id, item).unwrap();
        entries.insert(id, item);
    }
    assert_linear_oracle(&index, &entries);
    for round in 0..4 {
        for id in 0..200 {
            let item = if (id + round) % 3 == 0 {
                bounds(-14.0, 14.0)
            } else {
                bounds(5.0 + (id % 8) as f32 * 0.1, 5.05 + (id % 8) as f32 * 0.1)
            };
            index.update(&id, item).unwrap();
            entries.insert(id, item);
        }
        assert_linear_oracle(&index, &entries);
        index
            .rebuild_root(bounds(-32.0 - round as f32, 32.0 + round as f32))
            .unwrap();
        assert_linear_oracle(&index, &entries);
    }
    for id in (0..200).step_by(3) {
        assert_eq!(index.remove(&id), entries.remove(&id));
    }
    assert_linear_oracle(&index, &entries);
    for id in (0..200).step_by(3) {
        let item = bounds(-0.25, 0.25);
        index.insert(id, item).unwrap();
        entries.insert(id, item);
    }
    assert_linear_oracle(&index, &entries);
}

#[test]
fn rejected_mutations_preserve_parent_and_child_entries() {
    let mut index = QuadtreeIndex::build(
        bounds(-16.0, 16.0),
        (0..20).map(|id| (id, bounds(-1.0, 1.0))),
        QuadtreeOptions::default(),
    )
    .unwrap();
    let expected = index
        .query_point(Point2::new(0.0, 0.0))
        .into_iter()
        .copied()
        .collect::<Vec<_>>();
    assert_eq!(
        index.update(&0, bounds(-20.0, 20.0)),
        Err(QuadtreeError::OutsideRoot)
    );
    assert_eq!(
        index.insert(0, bounds(2.0, 3.0)),
        Err(QuadtreeError::DuplicateId)
    );
    assert_eq!(
        index.update(&30, bounds(2.0, 3.0)),
        Err(QuadtreeError::MissingId)
    );
    assert_eq!(
        index.rebuild_root(bounds(2.0, 3.0)),
        Err(QuadtreeError::OutsideRoot)
    );
    assert_eq!(
        index.query_point(Point2::new(0.0, 0.0)),
        expected.iter().collect::<Vec<_>>()
    );
}
