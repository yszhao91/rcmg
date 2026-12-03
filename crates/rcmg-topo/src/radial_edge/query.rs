//! Radial-edge 双向循环的安全有界查询。

use alloc::{collections::BTreeSet, vec::Vec};

use super::{
    topology::RadialEdgeTopology,
    types::{
        RadialEdgeId, RadialFaceId, RadialLoopId, RadialOrientation, RadialTopologyError,
        RadialUseId, RadialVertexId,
    },
};

/// 按径向 edge-use 数量得到的边拓扑分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadialEdgeClass {
    /// 没有任何面使用。
    Isolated,
    /// 只有一个面使用。
    Boundary,
    /// 恰好两个面使用。
    TwoManifold,
    /// 超过两个面使用。
    NonManifold,
}

impl RadialEdgeTopology {
    /// 返回 edge-use 按方向解释后的起点和终点。
    pub fn use_vertices(
        &self,
        use_id: RadialUseId,
    ) -> Result<[RadialVertexId; 2], RadialTopologyError> {
        let edge_use = self
            .uses
            .get(&use_id)
            .ok_or(RadialTopologyError::MissingUse(use_id))?;
        let edge = self
            .edges
            .get(&edge_use.edge)
            .ok_or(RadialTopologyError::MissingEdge(edge_use.edge))?;
        Ok(match edge_use.orientation {
            RadialOrientation::Forward => edge.vertices,
            RadialOrientation::Reversed => [edge.vertices[1], edge.vertices[0]],
        })
    }

    /// 按面内双向循环顺序返回全部 loop。
    pub fn face_loops(
        &self,
        face_id: RadialFaceId,
    ) -> Result<Vec<RadialLoopId>, RadialTopologyError> {
        let face = self
            .faces
            .get(&face_id)
            .ok_or(RadialTopologyError::MissingFace(face_id))?;
        let Some(first) = face.first_loop else {
            return Ok(Vec::new());
        };
        let mut result = Vec::new();
        let mut reached = BTreeSet::new();
        let mut current = first;
        for _ in 0..=self.loops.len() {
            if !reached.insert(current) {
                return if current == first {
                    Ok(result)
                } else {
                    Err(RadialTopologyError::BrokenLoopCycle(first))
                };
            }
            let item = self
                .loops
                .get(&current)
                .ok_or(RadialTopologyError::MissingLoop(current))?;
            if item.face != face_id {
                return Err(RadialTopologyError::BrokenLoopCycle(first));
            }
            result.push(current);
            current = item.next_loop;
        }
        Err(RadialTopologyError::BrokenLoopCycle(first))
    }

    /// 按面环顺序返回 loop 中的全部 edge-use。
    pub fn loop_uses(
        &self,
        loop_id: RadialLoopId,
    ) -> Result<Vec<RadialUseId>, RadialTopologyError> {
        let loop_item = self
            .loops
            .get(&loop_id)
            .ok_or(RadialTopologyError::MissingLoop(loop_id))?;
        let Some(first) = loop_item.first_use else {
            return Ok(Vec::new());
        };
        self.collect_use_cycle(first, UseOwner::Loop(loop_id))
    }

    /// 按径向顺序返回使用该几何边的全部 edge-use。
    pub fn radial_uses(
        &self,
        edge_id: RadialEdgeId,
    ) -> Result<Vec<RadialUseId>, RadialTopologyError> {
        let edge = self
            .edges
            .get(&edge_id)
            .ok_or(RadialTopologyError::MissingEdge(edge_id))?;
        let Some(first) = edge.first_use else {
            return Ok(Vec::new());
        };
        self.collect_use_cycle(first, UseOwner::Edge(edge_id))
    }

    /// 返回边的孤立、边界、二面流形或非流形分类。
    pub fn edge_class(
        &self,
        edge_id: RadialEdgeId,
    ) -> Result<RadialEdgeClass, RadialTopologyError> {
        Ok(match self.radial_uses(edge_id)?.len() {
            0 => RadialEdgeClass::Isolated,
            1 => RadialEdgeClass::Boundary,
            2 => RadialEdgeClass::TwoManifold,
            _ => RadialEdgeClass::NonManifold,
        })
    }

    /// 验证 loop 中相邻 edge-use 的有向端点首尾闭合。
    pub fn loop_is_vertex_closed(
        &self,
        loop_id: RadialLoopId,
    ) -> Result<bool, RadialTopologyError> {
        let uses = self.loop_uses(loop_id)?;
        if uses.is_empty() {
            return Ok(true);
        }
        for index in 0..uses.len() {
            let current = self.use_vertices(uses[index])?;
            let next = self.use_vertices(uses[(index + 1) % uses.len()])?;
            if current[1] != next[0] {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn collect_use_cycle(
        &self,
        first: RadialUseId,
        owner: UseOwner,
    ) -> Result<Vec<RadialUseId>, RadialTopologyError> {
        let mut result = Vec::new();
        let mut reached = BTreeSet::new();
        let mut current = first;
        for _ in 0..=self.uses.len() {
            if !reached.insert(current) {
                return if current == first {
                    Ok(result)
                } else {
                    Err(RadialTopologyError::BrokenUseCycle(first))
                };
            }
            let item = self
                .uses
                .get(&current)
                .ok_or(RadialTopologyError::MissingUse(current))?;
            current = match owner {
                UseOwner::Loop(loop_id) if item.loop_id == loop_id => item.next,
                UseOwner::Edge(edge_id) if item.edge == edge_id => item.radial_next,
                _ => return Err(RadialTopologyError::BrokenUseCycle(first)),
            };
            result.push(item.id);
        }
        Err(RadialTopologyError::BrokenUseCycle(first))
    }
}

#[derive(Debug, Clone, Copy)]
enum UseOwner {
    Loop(RadialLoopId),
    Edge(RadialEdgeId),
}
