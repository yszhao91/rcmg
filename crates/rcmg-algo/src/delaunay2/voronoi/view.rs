use super::super::{Delaunay2, DelaunaySiteView};
use super::{VoronoiCellKind, VoronoiError};

/// 只借用同一Owner；视图存在时Rust禁止可变编辑，不维护第二份站点状态。
pub struct Voronoi<'a> {
    pub(super) graph: &'a Delaunay2,
}
/// 指向同一几何站点/cohort的单元借用；不暴露后端句柄。
pub struct VoronoiCell<'a> {
    pub(super) site: DelaunaySiteView<'a>,
    pub(super) graph: &'a Delaunay2,
}
impl Delaunay2 {
    /// 借用该图的普通欧氏Voronoi；不是受限CDT或带权power diagram。
    pub fn voronoi(&self) -> Voronoi<'_> {
        Voronoi { graph: self }
    }
}
impl<'a> Voronoi<'a> {
    /// 原u64身份查对应站点单元；复用原来源表/空间定位，无全图线性搜索。
    pub fn cell(&self, id: u64) -> Result<VoronoiCell<'a>, VoronoiError> {
        Ok(VoronoiCell {
            site: self.graph.site(id)?,
            graph: self.graph,
        })
    }
}
impl VoronoiCell<'_> {
    /// 借用全部原来源，最小ID在前；重复位置只有一个几何单元。
    pub fn source_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.site.source_ids()
    }
    /// 同一图站点索号；仅当前借用有效，不是跨图/跨编辑永久句柄。
    pub fn site_index(&self) -> usize {
        self.site.vertex.index()
    }
    /// 真实单元类型；共线内部条带也无界。
    pub fn kind(&self) -> VoronoiCellKind {
        if self.graph.site_count() == 1 {
            VoronoiCellKind::WholePlane
        } else if self
            .site
            .vertex
            .out_edges()
            .any(|edge| edge.is_part_of_convex_hull())
        {
            VoronoiCellKind::Unbounded
        } else {
            VoronoiCellKind::Bounded
        }
    }
    /// 共用同一站点邻接，借用迭代；相邻单元不复制来源/几何。
    pub fn neighbors(&self) -> impl Iterator<Item = DelaunaySiteView<'_>> + '_ {
        self.site
            .vertex
            .out_edges()
            .map(|edge| DelaunaySiteView { vertex: edge.to() })
    }
}
