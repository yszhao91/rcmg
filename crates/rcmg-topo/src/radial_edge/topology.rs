use alloc::collections::BTreeMap;

use super::types::{
    RadialEdge, RadialEdgeClosure, RadialEdgeId, RadialEdgeUse, RadialFace, RadialFaceId,
    RadialLoop, RadialLoopId, RadialLoopRole, RadialOrientation, RadialTopologyError, RadialUseId,
    RadialVertex, RadialVertexId,
};

/// 支持非流形边邻接的纯拓扑容器。
#[derive(Debug, Clone, Default)]
pub struct RadialEdgeTopology {
    pub(super) vertices: BTreeMap<RadialVertexId, RadialVertex>,
    pub(super) edges: BTreeMap<RadialEdgeId, RadialEdge>,
    pub(super) faces: BTreeMap<RadialFaceId, RadialFace>,
    pub(super) loops: BTreeMap<RadialLoopId, RadialLoop>,
    pub(super) uses: BTreeMap<RadialUseId, RadialEdgeUse>,
}

impl RadialEdgeTopology {
    /// 创建空拓扑。
    pub const fn new() -> Self {
        Self {
            vertices: BTreeMap::new(),
            edges: BTreeMap::new(),
            faces: BTreeMap::new(),
            loops: BTreeMap::new(),
            uses: BTreeMap::new(),
        }
    }

    /// 添加纯拓扑顶点。
    pub fn add_vertex(&mut self, id: RadialVertexId) -> Result<(), RadialTopologyError> {
        if self.vertices.contains_key(&id) {
            return Err(RadialTopologyError::DuplicateVertex(id));
        }
        self.vertices.insert(id, RadialVertex { id });
        Ok(())
    }

    /// 添加具有规范端点顺序的几何边。
    pub fn add_edge(
        &mut self,
        id: RadialEdgeId,
        vertices: [RadialVertexId; 2],
    ) -> Result<(), RadialTopologyError> {
        if self.edges.contains_key(&id) {
            return Err(RadialTopologyError::DuplicateEdge(id));
        }
        if vertices[0] == vertices[1] {
            return Err(RadialTopologyError::DegenerateEdge(vertices[0]));
        }
        for vertex in vertices {
            if !self.vertices.contains_key(&vertex) {
                return Err(RadialTopologyError::MissingVertex(vertex));
            }
        }
        self.edges.insert(
            id,
            RadialEdge {
                id,
                vertices,
                closure: RadialEdgeClosure::Open,
                first_use: None,
            },
        );
        Ok(())
    }

    /// 添加尚无边界环的面。
    pub fn add_face(&mut self, id: RadialFaceId) -> Result<(), RadialTopologyError> {
        if self.faces.contains_key(&id) {
            return Err(RadialTopologyError::DuplicateFace(id));
        }
        self.faces.insert(
            id,
            RadialFace {
                id,
                first_loop: None,
            },
        );
        Ok(())
    }

    /// 添加面内环并接入该面的 loop 双向循环。
    pub fn add_loop(
        &mut self,
        id: RadialLoopId,
        face_id: RadialFaceId,
    ) -> Result<(), RadialTopologyError> {
        self.add_loop_with_role(id, face_id, RadialLoopRole::Outer)
    }

    /// 添加具有明确外边界或孔洞角色的面内环。
    pub fn add_loop_with_role(
        &mut self,
        id: RadialLoopId,
        face_id: RadialFaceId,
        role: RadialLoopRole,
    ) -> Result<(), RadialTopologyError> {
        if self.loops.contains_key(&id) {
            return Err(RadialTopologyError::DuplicateLoop(id));
        }
        let first = self
            .faces
            .get(&face_id)
            .ok_or(RadialTopologyError::MissingFace(face_id))?
            .first_loop;
        let previous = first
            .map(|first_id| self.loops[&first_id].previous_loop)
            .unwrap_or(id);
        let next = first.unwrap_or(id);
        self.loops.insert(
            id,
            RadialLoop {
                id,
                face: face_id,
                role,
                first_use: None,
                next_loop: next,
                previous_loop: previous,
            },
        );
        if let Some(first_id) = first {
            self.loops
                .get_mut(&first_id)
                .expect("已验证首环")
                .previous_loop = id;
            self.loops.get_mut(&previous).expect("已验证尾环").next_loop = id;
        } else {
            self.faces.get_mut(&face_id).expect("已验证面").first_loop = Some(id);
        }
        Ok(())
    }

    /// 添加 edge-use，并原子接入面环和边径向双向循环。
    pub fn add_use(
        &mut self,
        id: RadialUseId,
        edge_id: RadialEdgeId,
        loop_id: RadialLoopId,
        orientation: RadialOrientation,
    ) -> Result<(), RadialTopologyError> {
        if self.uses.contains_key(&id) {
            return Err(RadialTopologyError::DuplicateUse(id));
        }
        let loop_first = self
            .loops
            .get(&loop_id)
            .ok_or(RadialTopologyError::MissingLoop(loop_id))?
            .first_use;
        let radial_first = self
            .edges
            .get(&edge_id)
            .ok_or(RadialTopologyError::MissingEdge(edge_id))?
            .first_use;
        let previous = loop_first
            .map(|first| self.uses[&first].previous)
            .unwrap_or(id);
        let radial_previous = radial_first
            .map(|first| self.uses[&first].radial_previous)
            .unwrap_or(id);
        self.uses.insert(
            id,
            RadialEdgeUse {
                id,
                edge: edge_id,
                loop_id,
                orientation,
                next: loop_first.unwrap_or(id),
                previous,
                radial_next: radial_first.unwrap_or(id),
                radial_previous,
            },
        );
        self.link_loop_insert(id, loop_id, loop_first, previous);
        self.link_radial_insert(id, edge_id, radial_first, radial_previous);
        Ok(())
    }

    /// 删除 edge-use，并在两套循环中保持剩余邻接闭合。
    pub fn remove_use(&mut self, id: RadialUseId) -> Result<RadialEdgeUse, RadialTopologyError> {
        let edge_use = self
            .uses
            .get(&id)
            .copied()
            .ok_or(RadialTopologyError::MissingUse(id))?;
        self.preflight_use_removal(edge_use)?;
        self.unlink_loop(edge_use);
        self.unlink_radial(edge_use);
        Ok(self.uses.remove(&id).expect("已验证 edge-use"))
    }

    /// 查询顶点。
    pub fn vertex(&self, id: RadialVertexId) -> Option<&RadialVertex> {
        self.vertices.get(&id)
    }
    /// 查询边。
    pub fn edge(&self, id: RadialEdgeId) -> Option<&RadialEdge> {
        self.edges.get(&id)
    }
    /// 查询面。
    pub fn face(&self, id: RadialFaceId) -> Option<&RadialFace> {
        self.faces.get(&id)
    }
    /// 查询面内环。
    pub fn loop_item(&self, id: RadialLoopId) -> Option<&RadialLoop> {
        self.loops.get(&id)
    }
    /// 查询有向 edge-use。
    pub fn edge_use(&self, id: RadialUseId) -> Option<&RadialEdgeUse> {
        self.uses.get(&id)
    }

    /// 径向使用数；`0/1/2/>2` 分别表示孤立、边界、流形和非流形邻接。
    pub fn radial_degree(&self, edge_id: RadialEdgeId) -> Result<usize, RadialTopologyError> {
        self.radial_uses(edge_id).map(|uses| uses.len())
    }

    fn link_loop_insert(
        &mut self,
        id: RadialUseId,
        loop_id: RadialLoopId,
        first: Option<RadialUseId>,
        previous: RadialUseId,
    ) {
        if let Some(first) = first {
            self.uses.get_mut(&first).expect("已验证环首").previous = id;
            self.uses.get_mut(&previous).expect("已验证环尾").next = id;
        } else {
            self.loops.get_mut(&loop_id).expect("已验证环").first_use = Some(id);
        }
    }

    fn link_radial_insert(
        &mut self,
        id: RadialUseId,
        edge_id: RadialEdgeId,
        first: Option<RadialUseId>,
        previous: RadialUseId,
    ) {
        if let Some(first) = first {
            self.uses
                .get_mut(&first)
                .expect("已验证径向首项")
                .radial_previous = id;
            self.uses
                .get_mut(&previous)
                .expect("已验证径向尾项")
                .radial_next = id;
        } else {
            self.edges.get_mut(&edge_id).expect("已验证边").first_use = Some(id);
        }
    }

    fn unlink_loop(&mut self, edge_use: RadialEdgeUse) {
        if edge_use.next == edge_use.id {
            self.loops
                .get_mut(&edge_use.loop_id)
                .expect("环存在")
                .first_use = None;
        } else {
            self.uses
                .get_mut(&edge_use.previous)
                .expect("前项存在")
                .next = edge_use.next;
            self.uses
                .get_mut(&edge_use.next)
                .expect("后项存在")
                .previous = edge_use.previous;
            let loop_item = self.loops.get_mut(&edge_use.loop_id).expect("环存在");
            if loop_item.first_use == Some(edge_use.id) {
                loop_item.first_use = Some(edge_use.next);
            }
        }
    }

    fn unlink_radial(&mut self, edge_use: RadialEdgeUse) {
        if edge_use.radial_next == edge_use.id {
            self.edges
                .get_mut(&edge_use.edge)
                .expect("边存在")
                .first_use = None;
        } else {
            self.uses
                .get_mut(&edge_use.radial_previous)
                .expect("径向前项存在")
                .radial_next = edge_use.radial_next;
            self.uses
                .get_mut(&edge_use.radial_next)
                .expect("径向后项存在")
                .radial_previous = edge_use.radial_previous;
            let edge = self.edges.get_mut(&edge_use.edge).expect("边存在");
            if edge.first_use == Some(edge_use.id) {
                edge.first_use = Some(edge_use.radial_next);
            }
        }
    }
}
