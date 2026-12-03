//! 公共空间合同的共享观测工具；通过已有二维能力端口验证线性 oracle。
use rcmg_geometry::{Box2, Point2};
use rcmg_spatial::{QuadtreeIndex, RangeQueryIndex2D};
use std::{
    cmp::Ordering,
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering as AtomicOrdering},
    },
};

pub(super) fn bounds(minimum: f32, maximum: f32) -> Box2 {
    Box2::new(Point2::new(minimum, minimum), Point2::new(maximum, maximum))
}

#[derive(Debug)]
pub(super) struct CountedId {
    pub(super) value: usize,
    pub(super) clones: Arc<AtomicUsize>,
}
impl Clone for CountedId {
    fn clone(&self) -> Self {
        self.clones.fetch_add(1, AtomicOrdering::Relaxed);
        Self {
            value: self.value,
            clones: self.clones.clone(),
        }
    }
}
impl PartialEq for CountedId {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}
impl Eq for CountedId {}
impl Ord for CountedId {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}
impl PartialOrd for CountedId {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub(super) fn assert_linear_oracle(index: &QuadtreeIndex<usize>, entries: &BTreeMap<usize, Box2>) {
    assert_eq!(index.len(), entries.len());
    for x in [-20.0, -8.0, -0.5, 0.0, 3.0, 8.0, 20.0] {
        for y in [-20.0, -3.0, 0.0, 9.0, 20.0] {
            let point = Point2::new(x, y);
            let expected = entries
                .iter()
                .filter_map(|(id, bounds)| bounds.contains(&point).then_some(id))
                .collect::<Vec<_>>();
            assert_eq!(index.locate_point_2d(point), expected);
            let query = Box2::new(
                Point2::new(x - 0.75, y - 0.75),
                Point2::new(x + 0.75, y + 0.75),
            );
            let expected = entries
                .iter()
                .filter_map(|(id, bounds)| bounds.intersects(&query).then_some(id))
                .collect::<Vec<_>>();
            assert_eq!(index.query_range_2d(&query), expected);
        }
    }
}
