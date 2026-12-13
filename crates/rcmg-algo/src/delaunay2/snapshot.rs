//! 导出当前派生索引；不逐来源重新定位，cohort和边/面均线性访问。
use super::{Delaunay2, DelaunayDimension, DelaunayError, DelaunaySnapshot, build::Work};
use alloc::{vec, vec::Vec};
use spade::Triangulation;

impl Delaunay2 {
    /// 完整快照，预算为各公开数组元素总数（XY/边/三角各作为一条记录）。
    /// 不含后端暂存/Vec开销，亦不是毫秒；不接受这些索号作为后续编辑身份。
    pub fn snapshot(&self, max_records: usize) -> Result<DelaunaySnapshot, DelaunayError> {
        self.snapshot_with(max_records, |_| true)
    }
    /// 导出记录之间可取消；输入和Owner不修改，任何失败不返回半份快照。
    pub fn snapshot_with(
        &self,
        max_records: usize,
        mut control: impl FnMut(usize) -> bool,
    ) -> Result<DelaunaySnapshot, DelaunayError> {
        let n = self.site_count();
        let faces = self.triangle_count();
        let edges = self.backend.num_undirected_edges();
        let dimension = self.dimension();
        let hull_count = if dimension == DelaunayDimension::Plane {
            self.backend.convex_hull_size()
        } else {
            n.min(2)
        };
        let sides = faces.checked_mul(3).ok_or(DelaunayError::Capacity)?;
        let records = [n, n, self.source_count(), edges, faces, sides, hull_count]
            .into_iter()
            .try_fold(0usize, |a, b| {
                a.checked_add(b).ok_or(DelaunayError::Capacity)
            })?;
        if records > max_records
            || n >= u32::MAX as usize
            || sides >= u32::MAX as usize
            || self.source_count() > u32::MAX as usize
        {
            return Err(DelaunayError::Capacity);
        }
        let mut work = Work::new(max_records, &mut control);
        work.add(0)?;
        let mut out = DelaunaySnapshot {
            revision: self.revision,
            dimension,
            points_m: Vec::with_capacity(n),
            source_ends: Vec::with_capacity(n),
            source_ids: Vec::with_capacity(self.source_count()),
            edges: Vec::with_capacity(edges),
            triangles: Vec::with_capacity(faces),
            opposite_halfedges: vec![None; sides],
            hull: Vec::with_capacity(hull_count),
        };
        for vertex in self.backend.vertices() {
            let site = vertex.data();
            work.add(2 + site.sources.len())?;
            if vertex.index() != out.points_m.len() {
                return Err(DelaunayError::InconsistentState);
            }
            out.points_m.push(site.point_m);
            out.source_ids.extend(site.sources.iter());
            out.source_ends.push(index(out.source_ids.len())?);
        }
        if out.source_ids.len() != self.source_count() {
            return Err(DelaunayError::InconsistentState);
        }
        for edge in self.backend.undirected_edges() {
            work.add(1)?;
            let [a, b] = edge.vertices();
            out.edges.push([index(a.index())?, index(b.index())?]);
        }
        if faces > 0 {
            // 后端edge编号只作本次内部映射；输出只暴露三角侧序号。
            let mut side_of_edge = vec![u32::MAX; self.backend.num_directed_edges()];
            for (face_index, face) in self.backend.inner_faces().enumerate() {
                work.add(4)?;
                let adjacent = face.adjacent_edges();
                let [a, b, c] = adjacent.map(|edge| edge.from().index());
                out.triangles.push([index(a)?, index(b)?, index(c)?]);
                for (side, edge) in adjacent.into_iter().enumerate() {
                    side_of_edge[edge.index()] = index(3 * face_index + side)?;
                }
            }
            for (face_index, face) in self.backend.inner_faces().enumerate() {
                for (side, edge) in face.adjacent_edges().into_iter().enumerate() {
                    let opposite = side_of_edge[edge.rev().index()];
                    out.opposite_halfedges[3 * face_index + side] =
                        (opposite != u32::MAX).then_some(opposite);
                }
            }
        }
        work.add(hull_count)?;
        match dimension {
            DelaunayDimension::Empty => {}
            DelaunayDimension::Point => out.hull.push(0),
            DelaunayDimension::Line => {
                let cmp = |a: &(usize, &rcmg_core::XY<f64>), b: &(usize, &rcmg_core::XY<f64>)| {
                    a.1.x
                        .total_cmp(&b.1.x)
                        .then_with(|| a.1.y.total_cmp(&b.1.y))
                };
                let first = out
                    .points_m
                    .iter()
                    .enumerate()
                    .min_by(cmp)
                    .ok_or(DelaunayError::InconsistentState)?
                    .0;
                let last = out
                    .points_m
                    .iter()
                    .enumerate()
                    .max_by(cmp)
                    .ok_or(DelaunayError::InconsistentState)?
                    .0;
                out.hull.extend([index(first)?, index(last)?]);
            }
            DelaunayDimension::Plane => {
                // Spade凸包为顺时针，规范结果反转成CCW。
                for edge in self.backend.convex_hull() {
                    out.hull.push(index(edge.from().index())?);
                }
                out.hull.reverse();
            }
        }
        work.add(0)?;
        Ok(out)
    }
}
fn index(n: usize) -> Result<u32, DelaunayError> {
    u32::try_from(n).map_err(|_| DelaunayError::Capacity)
}
