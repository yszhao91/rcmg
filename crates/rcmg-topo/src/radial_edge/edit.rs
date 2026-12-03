//! Radial-edge 高层实体的安全删除操作。

use super::{
    topology::RadialEdgeTopology,
    types::{
        RadialEdge, RadialEdgeClosure, RadialEdgeId, RadialFace, RadialFaceId, RadialLoop,
        RadialLoopId, RadialTopologyError, RadialVertex, RadialVertexId,
    },
};

impl RadialEdgeTopology {
    /// 添加在一个周期缝点处闭合的边。
    pub fn add_closed_edge(
        &mut self,
        id: RadialEdgeId,
        vertex: RadialVertexId,
    ) -> Result<(), RadialTopologyError> {
        if self.edges.contains_key(&id) {
            return Err(RadialTopologyError::DuplicateEdge(id));
        }
        if !self.vertices.contains_key(&vertex) {
            return Err(RadialTopologyError::MissingVertex(vertex));
        }
        self.edges.insert(
            id,
            RadialEdge {
                id,
                vertices: [vertex, vertex],
                closure: RadialEdgeClosure::Closed,
                first_use: None,
            },
        );
        Ok(())
    }

    /// 删除未被任何边引用的顶点。
    pub fn remove_vertex(
        &mut self,
        id: RadialVertexId,
    ) -> Result<RadialVertex, RadialTopologyError> {
        if !self.vertices.contains_key(&id) {
            return Err(RadialTopologyError::MissingVertex(id));
        }
        if self.edges.values().any(|edge| edge.vertices.contains(&id)) {
            return Err(RadialTopologyError::VertexInUse(id));
        }
        Ok(self.vertices.remove(&id).expect("已验证顶点"))
    }

    /// 删除径向循环为空的边。
    pub fn remove_edge(&mut self, id: RadialEdgeId) -> Result<RadialEdge, RadialTopologyError> {
        let edge = self
            .edges
            .get(&id)
            .ok_or(RadialTopologyError::MissingEdge(id))?;
        if edge.first_use.is_some() {
            return Err(RadialTopologyError::EdgeHasUses(id));
        }
        Ok(self.edges.remove(&id).expect("已验证边"))
    }

    /// 删除边界为空的 loop，并保持所属面的 loop 循环闭合。
    pub fn remove_loop(&mut self, id: RadialLoopId) -> Result<RadialLoop, RadialTopologyError> {
        let loop_item = self
            .loops
            .get(&id)
            .copied()
            .ok_or(RadialTopologyError::MissingLoop(id))?;
        if loop_item.first_use.is_some() {
            return Err(RadialTopologyError::LoopHasUses(id));
        }
        self.preflight_loop_removal(loop_item)?;
        if loop_item.next_loop == id {
            self.faces
                .get_mut(&loop_item.face)
                .expect("已预检面")
                .first_loop = None;
        } else {
            self.loops
                .get_mut(&loop_item.previous_loop)
                .expect("已预检上一环")
                .next_loop = loop_item.next_loop;
            self.loops
                .get_mut(&loop_item.next_loop)
                .expect("已预检下一环")
                .previous_loop = loop_item.previous_loop;
            let face = self.faces.get_mut(&loop_item.face).expect("已预检面");
            if face.first_loop == Some(id) {
                face.first_loop = Some(loop_item.next_loop);
            }
        }
        Ok(self.loops.remove(&id).expect("已验证环"))
    }

    /// 删除不再拥有任何 loop 的面。
    pub fn remove_face(&mut self, id: RadialFaceId) -> Result<RadialFace, RadialTopologyError> {
        let face = self
            .faces
            .get(&id)
            .ok_or(RadialTopologyError::MissingFace(id))?;
        if face.first_loop.is_some() {
            return Err(RadialTopologyError::FaceHasLoops(id));
        }
        Ok(self.faces.remove(&id).expect("已验证面"))
    }

    pub(super) fn preflight_use_removal(
        &self,
        edge_use: super::types::RadialEdgeUse,
    ) -> Result<(), RadialTopologyError> {
        let loop_item = self
            .loops
            .get(&edge_use.loop_id)
            .ok_or(RadialTopologyError::MissingLoop(edge_use.loop_id))?;
        let edge = self
            .edges
            .get(&edge_use.edge)
            .ok_or(RadialTopologyError::MissingEdge(edge_use.edge))?;
        let previous = self
            .uses
            .get(&edge_use.previous)
            .ok_or(RadialTopologyError::MissingUse(edge_use.previous))?;
        let next = self
            .uses
            .get(&edge_use.next)
            .ok_or(RadialTopologyError::MissingUse(edge_use.next))?;
        let radial_previous = self
            .uses
            .get(&edge_use.radial_previous)
            .ok_or(RadialTopologyError::MissingUse(edge_use.radial_previous))?;
        let radial_next = self
            .uses
            .get(&edge_use.radial_next)
            .ok_or(RadialTopologyError::MissingUse(edge_use.radial_next))?;
        let loop_reachable = loop_item
            .first_use
            .is_some_and(|first| self.use_cycle_contains(first, edge_use.id, false));
        let radial_reachable = edge
            .first_use
            .is_some_and(|first| self.use_cycle_contains(first, edge_use.id, true));
        let loop_valid = previous.next == edge_use.id
            && next.previous == edge_use.id
            && previous.loop_id == edge_use.loop_id
            && next.loop_id == edge_use.loop_id
            && loop_reachable;
        let radial_valid = radial_previous.radial_next == edge_use.id
            && radial_next.radial_previous == edge_use.id
            && radial_previous.edge == edge_use.edge
            && radial_next.edge == edge_use.edge
            && radial_reachable;
        if !loop_valid || !radial_valid {
            return Err(RadialTopologyError::BrokenUseCycle(edge_use.id));
        }
        Ok(())
    }

    fn use_cycle_contains(
        &self,
        first: super::types::RadialUseId,
        target: super::types::RadialUseId,
        radial: bool,
    ) -> bool {
        let mut current = first;
        for _ in 0..=self.uses.len() {
            if current == target {
                return true;
            }
            let Some(item) = self.uses.get(&current) else {
                return false;
            };
            current = if radial { item.radial_next } else { item.next };
            if current == first {
                return false;
            }
        }
        false
    }

    fn preflight_loop_removal(&self, loop_item: RadialLoop) -> Result<(), RadialTopologyError> {
        let face = self
            .faces
            .get(&loop_item.face)
            .ok_or(RadialTopologyError::MissingFace(loop_item.face))?;
        if loop_item.next_loop == loop_item.id {
            if loop_item.previous_loop != loop_item.id || face.first_loop != Some(loop_item.id) {
                return Err(RadialTopologyError::BrokenLoopCycle(loop_item.id));
            }
            return Ok(());
        }
        let previous = self
            .loops
            .get(&loop_item.previous_loop)
            .ok_or(RadialTopologyError::MissingLoop(loop_item.previous_loop))?;
        let next = self
            .loops
            .get(&loop_item.next_loop)
            .ok_or(RadialTopologyError::MissingLoop(loop_item.next_loop))?;
        let valid = previous.next_loop == loop_item.id
            && next.previous_loop == loop_item.id
            && previous.face == loop_item.face
            && next.face == loop_item.face
            && face.first_loop.is_some();
        if !valid {
            return Err(RadialTopologyError::BrokenLoopCycle(loop_item.id));
        }
        Ok(())
    }
}
