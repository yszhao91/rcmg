//! 构造与拆边；所有原环按实际use方向同步，失败不污染原表。
use super::{
    BRepEditReport, BRepOperationError as Error,
    commit::{commit, draft},
    incidence::Incidence,
};
use crate::{BRep, EdgeIndex, VertexIndex};
use alloc::vec::Vec;
use rcmg_core::XYZ;

impl BRep {
    /// MEV：从合法原点添加悬枝和新点；位置沿原模型米制，maximum是单快照记录上限。
    /// 返回全部旧新映射与新增身份；外部Shell/Compound须应用映射。
    pub fn make_edge_vertex(
        &mut self,
        from: VertexIndex,
        position: XYZ<f32>,
        maximum: usize,
    ) -> Result<BRepEditReport, Error> {
        let incidence = Incidence::build(self, maximum)?;
        if from >= self.vertices.len() {
            return Err(Error::VertexNotFound(from));
        }
        incidence.admit_growth(2, maximum)?;
        let mut draft = draft(self);
        let vertex = draft.add_vertex(position);
        draft.add_edge(from, vertex);
        commit(self, draft, [None; 3], maximum)
    }
    /// 从指定有序开放边路径添加闭合边与面；不是已有面的通用分面算子。
    /// v1→v2是新增边，其余原路径须能闭合且未形成非流形边；孔/几何域不自动推断。
    pub fn make_edge_face(
        &mut self,
        v1: VertexIndex,
        v2: VertexIndex,
        mut edges: Vec<EdgeIndex>,
        maximum: usize,
    ) -> Result<BRepEditReport, Error> {
        let incidence = Incidence::build(self, maximum)?;
        for v in [v1, v2] {
            if v >= self.vertices.len() {
                return Err(Error::VertexNotFound(v));
            }
        }
        incidence.admit_growth(edges.len().checked_add(4).ok_or(Error::Budget)?, maximum)?;
        let mut draft = draft(self);
        edges.push(draft.add_edge(v1, v2));
        draft.add_face(edges);
        commit(self, draft, [None; 3], maximum)
    }
    /// 在可表示的几何中点拆边，所有外环/孔环按原use顺序展开；不改相邻面的归属。
    /// 输入几何单位为m，maximum为单快照逻辑记录上限，输出索引属于提交后模型。
    pub fn split_edge_make_vertex(
        &mut self,
        edge: EdgeIndex,
        maximum: usize,
    ) -> Result<BRepEditReport, Error> {
        let incidence = Incidence::build(self, maximum)?;
        let original = self.edges.get(edge).ok_or(Error::EdgeNotFound(edge))?;
        incidence.admit_growth(2 + incidence.edge_faces[edge].len(), maximum)?;
        let start = self.vertices[original.start].position;
        let end = self.vertices[original.end].position;
        let middle = XYZ::new(
            (start.x as f64).midpoint(end.x as f64) as f32,
            (start.y as f64).midpoint(end.y as f64) as f32,
            (start.z as f64).midpoint(end.z as f64) as f32,
        );
        if middle == start || middle == end {
            return Err(Error::UnrepresentableSplit(edge));
        }
        let mut draft = draft(self);
        let vertex = draft.add_vertex(middle);
        draft.edges[edge].end = vertex;
        let added = draft.add_edge(vertex, original.end);
        for (face, rings) in draft.faces.iter_mut().zip(incidence.rings) {
            for (target, uses) in core::iter::once(&mut face.outer_loop)
                .chain(&mut face.inner_loops)
                .zip(rings)
            {
                target.clear();
                for (id, forward) in uses {
                    if id != edge {
                        target.push(id);
                    } else if forward {
                        target.extend([edge, added]);
                    } else {
                        target.extend([added, edge]);
                    }
                }
            }
        }
        commit(self, draft, [None; 3], maximum)
    }
}
