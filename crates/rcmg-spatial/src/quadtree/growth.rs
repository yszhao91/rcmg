//! 先规划、再包裹原根；不克隆条目、不重建位置表或旧子树。

use super::{QuadtreeIndex, validate_bounds};
use crate::quadtree::{
    QuadtreeError,
    node::{self, QuadtreeNode},
};
use alloc::vec::Vec;
use rcmg_geometry::{Box2, Point2};

struct Growth {
    bounds: Box2,
    split: Point2,
    old_slot: usize,
}

impl<I: Ord + Clone> QuadtreeIndex<I> {
    /// 从业务范围建立覆盖它的平衡根，避免狭长初始根使大量有限代理滞留父级。
    ///
    /// 常规有限范围取最大轴跨度形成方形；有限域边界裁剪后可能为矩形。
    /// 原 new 保留精确根合同，此构造是显式选择的初始化策略，不改变作者范围。
    pub fn new_covering(
        bounds: Box2,
        options: crate::QuadtreeOptions,
    ) -> Result<Self, QuadtreeError> {
        validate_bounds(&bounds)?;
        let minimum = [bounds.min.x(), bounds.min.y()].map(f64::from);
        let maximum = [bounds.max.x(), bounds.max.y()].map(f64::from);
        let half = ((maximum[0] - minimum[0]).max(maximum[1] - minimum[1])) * 0.5;
        let center = core::array::from_fn::<_, 2, _>(|axis| (minimum[axis] + maximum[axis]) * 0.5);
        // 极大/极小数混合时，中心±半径即使用f64也会消减；显式并入原端点确保覆盖合同。
        let lower = core::array::from_fn::<_, 2, _>(|axis| {
            (center[axis] - half)
                .min(minimum[axis])
                .max(-f64::from(f32::MAX)) as f32
        });
        let upper = core::array::from_fn::<_, 2, _>(|axis| {
            (center[axis] + half)
                .max(maximum[axis])
                .min(f64::from(f32::MAX)) as f32
        });
        Self::new(
            Box2::new(
                Point2::new(lower[0], lower[1]),
                Point2::new(upper[0], upper[1]),
            ),
            options,
        )
    }

    /// 扩张到包含给定有限范围，保留所有旧条目、位置和分区边界。
    ///
    /// 按需倍增矩形轴并追加祖先；在512步内先完成规划，失败不改原树。
    /// 原层号保持，包裹祖先不消耗 max_depth 的局部细分预算。
    /// 不遍历旧条目；节点 Vec 扩容仍可能移动节点存储，不保证所有分配为常量耗时。
    pub fn cover_root(&mut self, required: Box2) -> Result<(), QuadtreeError> {
        validate_bounds(&required)?;
        let plan = plan(self.root_bounds, required)?;
        self.nodes.reserve(plan.len() * 4);
        for growth in plan {
            let old = self.root_index;
            let mut parent = QuadtreeNode::new(
                growth.bounds,
                self.options.looseness,
                self.nodes[old].depth - 1,
            );
            parent.split = growth.split;
            let root = self.nodes.len();
            self.nodes.push(parent);
            let children = node::append_children(
                &mut self.nodes,
                root,
                self.options.looseness,
                Some((growth.old_slot, old)),
            );
            self.nodes[root].children = Some(children);
            self.root_index = root;
            self.root_bounds = growth.bounds;
        }
        Ok(())
    }
}

fn plan(mut current: Box2, required: Box2) -> Result<Vec<Growth>, QuadtreeError> {
    let mut result = Vec::new();
    // f32从最小次正规间距到全有限域不到512次倍增；该上限同时阻止无进展循环。
    for _ in 0..512 {
        if current.contains_box(&required) {
            return Ok(result);
        }
        let x = grow_axis(current.min.x(), current.max.x(), required.min.x());
        let y = grow_axis(current.min.y(), current.max.y(), required.min.y());
        let bounds = Box2::new(Point2::new(x.0, y.0), Point2::new(x.1, y.1));
        if bounds == current {
            return Err(QuadtreeError::OutsideRoot);
        }
        result.push(Growth {
            bounds,
            split: Point2::new(x.2, y.2),
            old_slot: usize::from(x.3) + 2 * usize::from(y.3),
        });
        current = bounds;
    }
    if current.contains_box(&required) {
        Ok(result)
    } else {
        Err(QuadtreeError::OutsideRoot)
    }
}

fn grow_axis(minimum: f32, maximum: f32, required_minimum: f32) -> (f32, f32, f32, bool) {
    let negative = required_minimum < minimum;
    let width = f64::from(maximum) - f64::from(minimum);
    if negative {
        let next = if width == 0.0 {
            minimum.next_down()
        } else {
            (f64::from(minimum) - width).max(-f64::from(f32::MAX)) as f32
        };
        (next.max(-f32::MAX), maximum, minimum, true)
    } else {
        let next = if width == 0.0 {
            maximum.next_up()
        } else {
            (f64::from(maximum) + width).min(f64::from(f32::MAX)) as f32
        };
        (minimum, next.min(f32::MAX), maximum, false)
    }
}
