//! 借用同一后端的查询；不公开临时句柄，不分配第二份空间树。
use super::{
    Delaunay2, DelaunayDimension, DelaunayError, DelaunayLocation, DelaunayOptions, Site,
    build::checked_point,
};
use rcmg_core::{XY, revision::RevisionId};
use spade::{PositionInTriangulation as Location, Triangulation};

/// 当前站点的借用视图；修改Owner前须结束借用。
#[derive(Clone, Copy)]
pub struct DelaunaySiteView<'a> {
    pub(super) vertex: spade::handles::VertexHandle<'a, Site>,
}
impl DelaunaySiteView<'_> {
    /// 几何位置m，不覆盖作者原始±0位模式。
    pub fn point_m(&self) -> XY<f64> {
        self.vertex.data().point_m
    }
    /// 所有原身份，递增，静态分派借用迭代，不产生Vec副本。
    pub fn source_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.vertex.data().sources.iter()
    }
    /// 当前cohort最小原ID；不是后端索引。
    pub fn representative(&self) -> u64 {
        self.vertex.data().sources.first()
    }
    /// 同位置原来源数量。
    pub fn source_count(&self) -> usize {
        self.vertex.data().sources.len()
    }
}
impl Delaunay2 {
    /// 当前原身份数量。
    pub fn source_count(&self) -> usize {
        self.authors.len()
    }
    /// 当前不同几何位置数量。
    pub fn site_count(&self) -> usize {
        self.backend.num_vertices()
    }
    /// 当前真实三角数量，线/点维为零。
    pub fn triangle_count(&self) -> usize {
        self.backend.num_inner_faces()
    }
    /// 配置的数量/公开工作与更新策略。
    pub fn options(&self) -> DelaunayOptions {
        self.options
    }
    /// 当前修订，不单独作为跨对象身份。
    pub fn revision(&self) -> RevisionId {
        self.revision
    }
    /// 原作者输入位模式，按原ID递增；不通过几何点重建作者数据。
    pub fn original_points(&self) -> impl ExactSizeIterator<Item = (u64, XY<f64>)> + '_ {
        self.authors.iter().map(|(&id, &p)| (id, p))
    }
    /// 当前真实数据维数。
    pub fn dimension(&self) -> DelaunayDimension {
        match self.site_count() {
            0 => DelaunayDimension::Empty,
            1 => DelaunayDimension::Point,
            _ if self.triangle_count() == 0 => DelaunayDimension::Line,
            _ => DelaunayDimension::Plane,
        }
    }
    /// 查询原身份所属站点；原身份不存在与内部丢失分开。
    pub fn site(&self, id: u64) -> Result<DelaunaySiteView<'_>, DelaunayError> {
        let p = *self
            .authors
            .get(&id)
            .ok_or(DelaunayError::MissingSource(id))?;
        let v = self
            .backend
            .locate_vertex(checked_point(p)?)
            .ok_or(DelaunayError::InconsistentState)?;
        if !v.data().sources.contains(id) {
            return Err(DelaunayError::InconsistentState);
        }
        Ok(DelaunaySiteView { vertex: v })
    }
    /// 最近几何站点；空集正常None，数值越域明确拒绝。
    pub fn nearest(&self, point_m: XY<f64>) -> Result<Option<DelaunaySiteView<'_>>, DelaunayError> {
        Ok(self
            .backend
            .nearest_neighbor(checked_point(point_m)?)
            .map(|v| DelaunaySiteView { vertex: v }))
    }
    /// 同一原身份站点的邻域借用，按后端逆时针循环顺序，不保证起始来源固定。
    /// 点维为空，线维返回相邻链点；不复制邻接，不返回可跨编辑保存的后端句柄。
    pub fn neighbors(
        &self,
        id: u64,
    ) -> Result<impl Iterator<Item = DelaunaySiteView<'_>> + '_, DelaunayError> {
        let vertex = self.site(id)?.vertex;
        Ok(vertex
            .out_edges()
            .map(|edge| DelaunaySiteView { vertex: edge.to() }))
    }
    /// 精确判号的拓扑定位；输出原身份代表，不返回Spade句柄。
    pub fn locate(&self, point_m: XY<f64>) -> Result<DelaunayLocation, DelaunayError> {
        let point = checked_point(point_m)?;
        Ok(match self.backend.locate(point) {
            Location::OnVertex(v) => {
                DelaunayLocation::Site(self.backend.vertex(v).data().sources.first())
            }
            Location::OnEdge(e) => DelaunayLocation::Edge(
                self.backend
                    .directed_edge(e)
                    .vertices()
                    .map(|v| v.data().sources.first()),
            ),
            Location::OnFace(f) => DelaunayLocation::Triangle(
                self.backend
                    .face(f)
                    .vertices()
                    .map(|v| v.data().sources.first()),
            ),
            Location::OutsideOfConvexHull(e) => DelaunayLocation::OutsideHull(
                self.backend
                    .directed_edge(e)
                    .vertices()
                    .map(|v| v.data().sources.first()),
            ),
            Location::NoTriangulation => match self.backend.vertices().next() {
                None => DelaunayLocation::Empty,
                Some(v) if self.site_count() == 1 => {
                    DelaunayLocation::OutsidePoint(v.data().sources.first())
                }
                _ => return Err(DelaunayError::InconsistentState),
            },
        })
    }
}
