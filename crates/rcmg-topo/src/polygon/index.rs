//! 组合原Spatial的f64区间索引；只提供本材料域的边候选适配，不复制索引实现。
use super::types::{PolygonError, Work};
use alloc::vec::Vec;
use rcmg_core::XY;
use rcmg_scalar::Interval64;
use rcmg_spatial::IntervalTree;

pub(super) struct EdgeIndex {
    axes: [IntervalTree<usize>; 2],
    ranges: [f64; 2],
    typical: [f64; 2],
    upper_x: f64,
}
impl EdgeIndex {
    pub fn new(
        segments: impl Clone + Iterator<Item = (XY<f64>, XY<f64>)>,
    ) -> Result<Self, PolygonError> {
        let axis = |axis| {
            let mut minimum = f64::INFINITY;
            let mut maximum = f64::NEG_INFINITY;
            let mut mean = 0.;
            let mut count = 0usize;
            let tree = IntervalTree::build(segments.clone().enumerate().map(|(id, (a, b))| {
                let value = |p: XY<f64>| if axis == 0 { p.x } else { p.y };
                let lo = value(a).min(value(b));
                let hi = value(a).max(value(b));
                minimum = minimum.min(lo);
                maximum = maximum.max(hi);
                count += 1;
                mean += (hi - lo - mean) / count as f64;
                (
                    id,
                    Interval64::new(value(a).min(value(b)), value(a).max(value(b)))
                        .expect("有限端点"),
                )
            }))
            .map_err(|_| PolygonError::NumericResolution)?;
            Ok::<_, PolygonError>((tree, maximum - minimum, mean, maximum))
        };
        let (x, rx, mx, upper_x) = axis(0)?;
        let (y, ry, my, _) = axis(1)?;
        Ok(Self {
            axes: [x, y],
            ranges: [rx, ry],
            typical: [mx, my],
            upper_x,
        })
    }
    pub fn upper_x(&self) -> f64 {
        self.upper_x
    }
    pub fn query(
        &self,
        bounds: [[f64; 2]; 2],
        work: &mut Work<impl FnMut(usize) -> bool>,
    ) -> Result<Vec<usize>, PolygonError> {
        // 只遍历预计选择性更好的轴；另一轴直接核原条目区间，避免两次遍历和结果交集。
        let score = |axis: usize| {
            let extent = self.ranges[axis];
            if extent > 0. && extent.is_finite() && self.typical[axis].is_finite() {
                ((bounds[axis][1] - bounds[axis][0] + self.typical[axis]) / extent).clamp(0., 1.)
            } else {
                1.
            }
        };
        let mut axis = usize::from(score(1) < score(0));
        // 少量真实命中试探识别“同列/同行”聚集；试探不是结果上限，两个轴都稠密时继续完整查询。
        let pilot = |axis: usize, work: &mut Work<_>| {
            let interval = Interval64::new(bounds[axis][0], bounds[axis][1])
                .map_err(|_| PolygonError::NumericResolution)?;
            let mut ids = Vec::new();
            let flow = self.axes[axis].visit_interval_with(
                interval,
                |n| work.add(n),
                |id| {
                    ids.push(*id);
                    if ids.len() == 16 {
                        core::ops::ControlFlow::Break(())
                    } else {
                        core::ops::ControlFlow::Continue(())
                    }
                },
            )?;
            Ok::<_, PolygonError>((ids, flow.is_continue()))
        };
        let (mut candidates, mut complete) = pilot(axis, work)?;
        if !complete {
            let (other_ids, other_complete) = pilot(1 - axis, work)?;
            if other_complete {
                axis = 1 - axis;
                candidates = other_ids;
                complete = true;
            }
        }
        let other = 1 - axis;
        let interval = Interval64::new(bounds[axis][0], bounds[axis][1])
            .map_err(|_| PolygonError::NumericResolution)?;
        if !complete {
            candidates = self.axes[axis]
                .query_interval_with(interval, |n| work.add(n))?
                .into_iter()
                .copied()
                .collect();
        }
        candidates.sort_unstable();
        let mut out = Vec::new();
        for id in candidates {
            work.add(1)?;
            // 两轴均以原enumerate顺序构建，边ID就是构建序号；直接借原条目，避免热查询逐项BTreeMap查找。
            let (stored_id, range) = self.axes[other]
                .entry(id)
                .ok_or(PolygonError::InvalidTopology)?;
            debug_assert_eq!(*stored_id, id);
            if range.lower() <= bounds[other][1] && range.upper() >= bounds[other][0] {
                out.push(id);
            }
        }
        Ok(out)
    }
}
