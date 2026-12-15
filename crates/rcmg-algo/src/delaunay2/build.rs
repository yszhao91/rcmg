//! 输入准入/来源分组后使用同一成熟后端；不依赖产品、宿主或脚本。
use super::{Backend, Delaunay2, DelaunayBuildStrategy, DelaunayError, DelaunayOptions};
use rcmg_core::{XY, revision::RevisionId};
use spade::{Point2, Triangulation};

impl Delaunay2 {
    /// 从原身份及f64米制点构建；重复位置保留全部来源，重复ID拒绝。
    /// ```
    /// use rcmg_algo::delaunay2::{Delaunay2,DelaunayOptions};
    /// use rcmg_core::XY;
    /// let mut graph=Delaunay2::from_points(&[(10,XY::new(0.,0.)),(20,XY::new(1.,0.))],DelaunayOptions::default())?;
    /// graph.insert(30,XY::new(0.,1.))?;
    /// assert_eq!(graph.snapshot(100)?.triangles.len(),1);
    /// # Ok::<(),rcmg_algo::delaunay2::DelaunayError>(())
    /// ```
    pub fn from_points(
        points: &[(u64, XY<f64>)],
        options: DelaunayOptions,
    ) -> Result<Self, DelaunayError> {
        Self::from_points_with(points, options, |_| true)
    }
    /// 公开验证/插入步骤之间检查累计工作和取消；后端一次调用不可抢占。
    /// 失败不返回部分图；分配失败仍遵循Rust全局分配策略，不承诺进程内存上界。
    pub fn from_points_with(
        points: &[(u64, XY<f64>)],
        options: DelaunayOptions,
        mut control: impl FnMut(usize) -> bool,
    ) -> Result<Self, DelaunayError> {
        Self::from_iter(points.iter().copied(), points.len(), options, &mut control)
    }
    // 重建直接消费作者迭代器；暂存/排序由同一prepare阶段拥有，宿主不复制内核。
    pub(super) fn from_iter(
        points: impl Iterator<Item = (u64, XY<f64>)>,
        count: usize,
        options: DelaunayOptions,
        control: &mut impl FnMut(usize) -> bool,
    ) -> Result<Self, DelaunayError> {
        if count > options.max_sources {
            return Err(DelaunayError::Capacity);
        }
        let mut work = Work::new(options.max_work, control);
        work.add(0)?;
        let super::prepare::Prepared { authors, mut sites } =
            super::prepare::prepare(points, count, options, &mut work)?;
        let backend = match options.strategy {
            DelaunayBuildStrategy::Bulk => {
                work.add(sites.len())?;
                let backend =
                    Backend::bulk_load_stable(sites).map_err(|_| DelaunayError::NumericRange)?;
                work.add(0)?;
                backend
            }
            strategy => {
                if strategy == DelaunayBuildStrategy::AxisSorted {
                    work.add(sites.len())?;
                    let mut low = XY::new(f64::INFINITY, f64::INFINITY);
                    let mut high = XY::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
                    for site in &sites {
                        low.x = low.x.min(site.point_m.x);
                        low.y = low.y.min(site.point_m.y);
                        high.x = high.x.max(site.point_m.x);
                        high.y = high.y.max(site.point_m.y);
                    }
                    let x_axis = high.x - low.x >= high.y - low.y;
                    sites.sort_unstable_by(|a, b| {
                        let (a, b) = if x_axis {
                            ((a.point_m.x, a.point_m.y), (b.point_m.x, b.point_m.y))
                        } else {
                            ((a.point_m.y, a.point_m.x), (b.point_m.y, b.point_m.x))
                        };
                        a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1))
                    });
                }
                // 平面三角网有至多 3n 条无向边、2n 个面，按实际唯一点数一次预留。
                let n = sites.len();
                let mut backend =
                    Backend::with_capacity(n, n.saturating_mul(3), n.saturating_mul(2));
                // 对已完成归组的批输入只改变搜索起点。轴序策略及小批仍沿用层次定位。
                let hints = if strategy == DelaunayBuildStrategy::Incremental {
                    super::hints::predecessors(&sites)
                } else {
                    alloc::vec::Vec::new()
                };
                for (index, site) in sites.into_iter().enumerate() {
                    work.add(1)?;
                    let result = if index == 0 || hints.is_empty() {
                        backend.insert(site)
                    } else {
                        backend.insert_with_hint(
                            site,
                            spade::handles::FixedVertexHandle::from_index(hints[index]),
                        )
                    };
                    let id = result.map_err(|_| DelaunayError::NumericRange)?;
                    // 后续提示引用已经插入的唯一点。拒绝假设不成立的后端状态。
                    if id.index() != index {
                        return Err(DelaunayError::InconsistentState);
                    }
                }
                work.add(0)?;
                backend
            }
        };
        Ok(Self {
            backend,
            authors,
            revision: RevisionId::new(0),
            options,
        })
    }
}
pub(super) fn checked_point(point: XY<f64>) -> Result<Point2<f64>, DelaunayError> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return Err(DelaunayError::NonFinite);
    }
    let p = Point2::new(point.x, point.y);
    spade::validate_vertex(&p).map_err(|_| DelaunayError::NumericRange)?;
    Ok(p)
}
pub(super) fn canonical(p: XY<f64>) -> XY<f64> {
    XY::new(
        if p.x == 0. { 0. } else { p.x },
        if p.y == 0. { 0. } else { p.y },
    )
}
pub(super) struct Work<'a, F> {
    count: usize,
    limit: usize,
    control: &'a mut F,
}
impl<'a, F: FnMut(usize) -> bool> Work<'a, F> {
    pub fn count(&self) -> usize {
        self.count
    }
    pub fn new(limit: usize, control: &'a mut F) -> Self {
        Self {
            count: 0,
            limit,
            control,
        }
    }
    pub fn add(&mut self, n: usize) -> Result<(), DelaunayError> {
        self.count = self.count.checked_add(n).ok_or(DelaunayError::Capacity)?;
        if self.count > self.limit {
            return Err(DelaunayError::Capacity);
        }
        if !(self.control)(self.count) {
            return Err(DelaunayError::Cancelled);
        }
        Ok(())
    }
}
