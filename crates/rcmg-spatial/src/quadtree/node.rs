//! 松散范围节点与唯一分区投影；包裹根复用旧边界，不重算旧子树。

use alloc::vec::Vec;
use rcmg_geometry::{Box2, Point2};

#[derive(Debug, Clone)]
pub(super) struct QuadtreeNode<I> {
    pub tight_bounds: Box2,
    pub loose_bounds: Box2,
    pub split: Point2,
    pub children: Option<[usize; 4]>,
    pub entries: Vec<I>,
    pub depth: i32,
}

impl<I> QuadtreeNode<I> {
    pub fn root(bounds: Box2, looseness: f32) -> Self {
        Self::new(bounds, looseness, 0)
    }

    pub fn new(bounds: Box2, looseness: f32, depth: i32) -> Self {
        let (xmin, xmax) = loose_axis(bounds.min.x(), bounds.max.x(), looseness);
        let (ymin, ymax) = loose_axis(bounds.min.y(), bounds.max.y(), looseness);
        Self {
            tight_bounds: bounds,
            loose_bounds: Box2::new(Point2::new(xmin, ymin), Point2::new(xmax, ymax)),
            split: Point2::new(
                bounds.min.x().midpoint(bounds.max.x()),
                bounds.min.y().midpoint(bounds.max.y()),
            ),
            children: None,
            entries: Vec::new(),
            depth,
        }
    }

    pub fn can_split(&self) -> bool {
        let b = self.tight_bounds;
        b.min.x() < self.split.x() && self.split.x() < b.max.x()
            || b.min.y() < self.split.y() && self.split.y() < b.max.y()
    }
}

fn loose_axis(minimum: f32, maximum: f32, looseness: f32) -> (f32, f32) {
    // 中间宽度和扩张可超过f32，但有限输入的f64计算仍有界；最终裁到可表示域。
    let margin = (f64::from(maximum) - f64::from(minimum)) * (f64::from(looseness) - 1.0) * 0.5;
    (
        (f64::from(minimum) - margin).max(-f64::from(f32::MAX)) as f32,
        (f64::from(maximum) + margin).min(f64::from(f32::MAX)) as f32,
    )
}

pub(super) fn append_children<I>(
    nodes: &mut Vec<QuadtreeNode<I>>,
    parent: usize,
    looseness: f32,
    existing: Option<(usize, usize)>,
) -> [usize; 4] {
    let bounds = nodes[parent].tight_bounds;
    let split = nodes[parent].split;
    let depth = nodes[parent].depth + 1;
    let ranges = [
        Box2::new(bounds.min, split),
        Box2::new(
            Point2::new(split.x(), bounds.min.y()),
            Point2::new(bounds.max.x(), split.y()),
        ),
        Box2::new(
            Point2::new(bounds.min.x(), split.y()),
            Point2::new(split.x(), bounds.max.y()),
        ),
        Box2::new(split, bounds.max),
    ];
    let mut indices = [0; 4];
    for (slot, bounds) in ranges.into_iter().enumerate() {
        if let Some((old_slot, old_node)) = existing
            && slot == old_slot
        {
            debug_assert_eq!(nodes[old_node].tight_bounds, bounds);
            debug_assert_eq!(nodes[old_node].depth, depth);
            indices[slot] = old_node;
        } else {
            indices[slot] = nodes.len();
            nodes.push(QuadtreeNode::new(bounds, looseness, depth));
        }
    }
    indices
}

pub(super) fn child_quadrant<I>(node: &QuadtreeNode<I>, bounds: &Box2) -> usize {
    let x = bounds.min.x().midpoint(bounds.max.x());
    let y = bounds.min.y().midpoint(bounds.max.y());
    usize::from(x >= node.split.x()) + 2 * usize::from(y >= node.split.y())
}
