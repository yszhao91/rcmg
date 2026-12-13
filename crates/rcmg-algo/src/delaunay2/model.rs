//! 原作者输入与派生加速分别持有；只有作者表保存原输入位模式。
use super::{DelaunayOptions, cohort::Cohort};
use alloc::collections::BTreeMap;
use rcmg_core::{XY, revision::RevisionId};
use spade::{DelaunayTriangulation, HasPosition, HierarchyHintGenerator, Point2};

#[derive(Clone, Debug)]
pub(super) struct Site {
    pub point_m: XY<f64>,
    pub sources: Cohort,
}
impl HasPosition for Site {
    type Scalar = f64;
    fn position(&self) -> Point2<f64> {
        Point2::new(self.point_m.x, self.point_m.y)
    }
}
pub(super) type Backend = DelaunayTriangulation<Site, (), (), (), HierarchyHintGenerator<f64>>;

/// 持有唯一点集/来源及派生DT。后端句柄私有，查询/视图借用本Owner。
/// 不实现Clone以免误认跨对象身份；需要复制数据时显式取快照或原作者输入。
pub struct Delaunay2 {
    pub(super) backend: Backend,
    pub(super) authors: BTreeMap<u64, XY<f64>>,
    pub(super) revision: RevisionId,
    pub(super) options: DelaunayOptions,
}
