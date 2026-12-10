//! 真正删除/拼接与压实；拓扑Euler操作不代替共面、曲面或材料域几何证书。
use super::{
    BRepEditReport, BRepOperationError as Error,
    commit::{commit, draft},
    incidence::Incidence,
};
use crate::{
    BRep, EdgeIndex, FaceIndex, OuterBoundaryJoinError, VertexIndex, face_outer_join::join_cycles,
};

impl BRep {
    /// KEV：删除度1悬枝终点及该边；面引用或错误边度明确失败，原模型不变。
    /// maximum为单快照逻辑记录上限；映射中的None表示旧项已移除。
    pub fn kill_edge_vertex(
        &mut self,
        edge: EdgeIndex,
        maximum: usize,
    ) -> Result<BRepEditReport, Error> {
        let incidence = Incidence::build(self, maximum)?;
        let original = self.edges.get(edge).ok_or(Error::EdgeNotFound(edge))?;
        let vertex = original.end;
        let actual = incidence.vertices[vertex].len();
        if actual != 1 {
            return Err(Error::InvalidDegree {
                vertex,
                actual,
                required: 1,
            });
        }
        if !incidence.edge_faces[edge].is_empty() {
            return Err(Error::EdgeInFace(edge));
        }
        let draft = draft(self);
        commit(self, draft, [Some(vertex), Some(edge), None], maximum)
    }
    /// KEF：移除所选面与外环边；有另一相邻面时沿唯一共享边拼接并保留全部孔。
    /// 边仅被选面使用时，其它原边保留为线网。不是任意曲面/共面材料域合并认证。
    pub fn kill_edge_face(
        &mut self,
        edge: EdgeIndex,
        face: FaceIndex,
        maximum: usize,
    ) -> Result<BRepEditReport, Error> {
        let incidence = Incidence::build(self, maximum)?;
        let selected = self.faces.get(face).ok_or(Error::FaceNotFound(face))?;
        let adjacent = incidence
            .edge_faces
            .get(edge)
            .ok_or(Error::EdgeNotFound(edge))?;
        if !selected.outer_loop.contains(&edge) {
            return Err(Error::NotOuterBoundary { face, edge });
        }
        let mut draft = draft(self);
        if let Some(&other) = adjacent.iter().find(|&&id| id != face) {
            if !self.faces[other].outer_loop.contains(&edge) {
                return Err(Error::NotOuterBoundary { face: other, edge });
            }
            let mut a = incidence.rings[face][0].clone();
            let b = &incidence.rings[other][0];
            let af = a
                .iter()
                .find(|u| u.0 == edge)
                .map(|u| u.1)
                .ok_or(Error::NotOuterBoundary { face, edge })?;
            let bf = b
                .iter()
                .find(|u| u.0 == edge)
                .map(|u| u.1)
                .ok_or(Error::NotOuterBoundary { face: other, edge })?;
            // 派生数据无每面方向；选择相反separator方向。精确BRep适配不采用此自动翻转。
            if af == bf {
                a.reverse();
                for u in &mut a {
                    u.1 = !u.1;
                }
            }
            let joined = join_cycles(
                &a,
                b,
                edge,
                maximum,
                |u| u.0,
                |u| u.1,
                |u| {
                    let e = self
                        .edges
                        .get(u.0)
                        .ok_or(OuterBoundaryJoinError::InvalidTopology)?;
                    Ok(if u.1 {
                        (e.start, e.end)
                    } else {
                        (e.end, e.start)
                    })
                },
            )
            .map_err(Error::BoundaryJoin)?;
            draft.faces[other].outer_loop = joined.into_iter().map(|u| u.0).collect();
            draft.faces[other]
                .inner_loops
                .extend(selected.inner_loops.iter().cloned().map(|mut ring| {
                    if af == bf {
                        ring.reverse();
                    }
                    ring
                }));
        }
        commit(self, draft, [None, Some(edge), Some(face)], maximum)
    }
    /// JEKV：移除度2点，将两条线边连接其余两端；非共线时会改变折线几何，需调用方授权。
    /// 全部环必须在移除后仍为简单闭环；外部持有者按回执应用稠密索引映射。
    pub fn join_edge_kill_vertex(
        &mut self,
        vertex: VertexIndex,
        maximum: usize,
    ) -> Result<BRepEditReport, Error> {
        let incidence = Incidence::build(self, maximum)?;
        let adjacent = incidence
            .vertices
            .get(vertex)
            .ok_or(Error::VertexNotFound(vertex))?;
        if adjacent.len() != 2 {
            return Err(Error::InvalidDegree {
                vertex,
                actual: adjacent.len(),
                required: 2,
            });
        }
        let (kept, removed) = (adjacent[0], adjacent[1]);
        let opposite = |id: usize| {
            let e = &self.edges[id];
            if e.start == vertex { e.end } else { e.start }
        };
        let (a, b) = (opposite(kept), opposite(removed));
        if a == b {
            return Err(Error::DegenerateEdge(kept));
        }
        let mut draft = draft(self);
        draft.edges[kept].start = a;
        draft.edges[kept].end = b;
        for (id, face) in draft.faces.iter_mut().enumerate() {
            for ring in core::iter::once(&mut face.outer_loop).chain(&mut face.inner_loops) {
                if ring.contains(&removed) && !ring.contains(&kept) {
                    return Err(Error::InvalidLoop(id));
                }
                ring.retain(|&id| id != removed);
            }
        }
        commit(self, draft, [Some(vertex), Some(removed), None], maximum)
    }
}
