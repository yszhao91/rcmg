//! 双operand以同Key的stored Vertex构图；native资格只读，求交与证书仍走原Owner。
use super::*;
use crate::constraints::ParametricCurve;
use crate::direct_body_source::{
    line::RepartitionParameters,
    planar_lines::{self, NativeLine, Pinned},
};
use crate::exact_planar_pcurve::PlanarCoordinates;
use rcmg_geometry::plane_frame_relation::same_oriented_plane_support_f32;
use rcmg_topo::planar_arrangement::{
    PlanarConnectionError, PlanarConnectionPolicy, PlanarLineInput,
};

mod embedding;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Key {
    Original(VertexId),
    Tool(VertexId),
}
pub(super) struct Inputs<'a> {
    pub decoded: &'a DecodedDirectBody,
    pub tool: &'a BRepTopology,
    pub base: BTreeMap<VertexId, VertexId>,
}
impl<'a> Inputs<'a> {
    pub fn new(
        decoded: &'a DecodedDirectBody,
        prepared: &profile::PreparedFace,
        tool: &'a crate::ExactExtrudeResult,
    ) -> Result<Self, Error> {
        let mut base = BTreeMap::new();
        for row in &tool.edges {
            let id = prepared
                .start_vertices
                .get(&row.source_name)
                .ok_or(Error::InvalidTopology("base缺原Vertex证据"))?;
            let old = decoded
                .index
                .get(id)
                .filter(|v| v.kind == DirectBodyElementKind::Vertex)
                .ok_or(Error::InvalidTopology("base Vertex身份失效"))?;
            if base
                .insert(row.base_start_vertex, VertexId(old.index))
                .is_some_and(|v| v != VertexId(old.index))
            {
                return Err(Error::InvalidTopology("base端口多重身份"));
            }
        }
        Ok(Self {
            decoded,
            tool: &tool.topology,
            base,
        })
    }
    pub fn key(&self, slot: usize, vertex: VertexId) -> Key {
        if slot == 0 {
            Key::Original(vertex)
        } else {
            self.base
                .get(&vertex)
                .copied()
                .map_or(Key::Tool(vertex), Key::Original)
        }
    }
    pub fn id(&self, slot: usize, edge: EdgeId) -> usize {
        if slot == 0 {
            edge.0
        } else {
            self.decoded.topology.edges.len() + edge.0
        }
    }
    pub fn pinned(&self, key: Key) -> Result<Pinned, LineError> {
        let v = match key {
            Key::Original(v) => self.decoded.topology.vertices.get(v.0),
            Key::Tool(v) => self.tool.vertices.get(v.0),
        }
        .ok_or(LineError::UncertifiedJunction)?;
        Ok(Pinned {
            point: v.point,
            tolerance: v.tolerance,
        })
    }
    pub fn edge(&self, id: usize) -> Result<(usize, &rcmg_topo::BRepEdge), LineError> {
        let n = self.decoded.topology.edges.len();
        let (slot, at, topology) = if id < n {
            (0, id, &self.decoded.topology)
        } else {
            (1, id - n, self.tool)
        };
        Ok((
            slot,
            topology
                .edges
                .get(at)
                .ok_or(LineError::UncertifiedJunction)?,
        ))
    }
}
#[derive(Clone)]
pub(super) struct Projection<'a> {
    pub data: &'a Inputs<'a>,
    pub plane: PlaneSurface<f32>,
    pub uvs: BTreeMap<usize, [[f32; 2]; 2]>,
    pub max_ports: usize,
}
impl<'a> Projection<'a> {
    pub fn new(
        data: &'a Inputs<'a>,
        plane: PlaneSurface<f32>,
        old: &[FaceId],
        swept: &[FaceId],
        tolerance: f32,
        budget: Budget,
    ) -> Result<Self, Error> {
        let frame =
            PlanarCoordinates::try_new(plane, tolerance).map_err(Error::PlanarCoordinates)?;
        let old_edges = edges(&data.decoded.topology, old)?;
        let tool_edges = edges(data.tool, swept)?;
        if old_edges
            .len()
            .checked_add(tool_edges.len())
            .is_none_or(|n| n > budget.max_plane_edges)
        {
            return Err(partition_error(LineError::Budget));
        }

        let native =
            RepartitionParameters::new(data.decoded, plane, &frame, &old_edges, old, tolerance)
                .map_err(partition_error)?;
        // native保留原声明/整carrier证明；Graph边界独立采用同Key的stored World投影。
        let axes = [plane.origin, plane.u_axis, plane.v_axis];
        let embedding = embedding::Embedding::new(&frame, &axes, tolerance)?;
        let mut uvs = BTreeMap::new();
        for (slot, edges) in [(0, old_edges), (1, tool_edges)] {
            for edge in edges {
                let id = data.id(slot, edge);
                let (_, e) = data.edge(id).map_err(partition_error)?;
                let keys = [data.key(slot, e.start_vertex), data.key(slot, e.end_vertex)];
                let point = |key| data.pinned(key).map(|v| v.point).map_err(partition_error);
                let declared = |key| match key {
                    Key::Original(v) => native
                        .vertices
                        .get(&v)
                        .copied()
                        .map(Some)
                        .ok_or(Error::InvalidTopology("旧native缺真实Key端口")),
                    Key::Tool(_) => Ok(None),
                };
                uvs.insert(
                    id,
                    embedding.line(
                        e,
                        [point(keys[0])?, point(keys[1])?],
                        [declared(keys[0])?, declared(keys[1])?],
                    )?,
                );
            }
        }
        if uvs.len() > budget.max_plane_edges {
            return Err(Error::Kernel("侧壁编辑闭包超预算"));
        }
        Ok(Self {
            data,
            plane,
            uvs,
            max_ports: budget
                .max_arrangement_half_edges
                .min(budget.max_source_elements),
        })
    }
    pub fn uv(&self, slot: usize, vertex: VertexId) -> Result<[f32; 2], LineError> {
        let mut value = None;
        for (&id, uv) in &self.uvs {
            let (side, e) = self.data.edge(id)?;
            if side != slot {
                continue;
            }
            for (at, v) in [e.start_vertex, e.end_vertex].into_iter().enumerate() {
                if v == vertex && value.replace(uv[at]).is_some_and(|old| old != uv[at]) {
                    return Err(LineError::UncertifiedJunction);
                }
            }
        }
        value.ok_or(LineError::UncertifiedJunction)
    }
}
impl planar_lines::Projection for Projection<'_> {
    type Key = Key;
    fn plane(&self) -> PlaneSurface<f32> {
        self.plane
    }
    fn line(&self, id: usize) -> Result<NativeLine<Key>, LineError> {
        let (slot, edge) = self.data.edge(id)?;
        let CurveGeometry::Line { start, end } = edge.curve else {
            return Err(LineError::UnsupportedSource);
        };
        Ok(NativeLine {
            support: [start, end],
            range: [edge.parameter_range.0, edge.parameter_range.1],
            endpoints: [
                Some(self.data.key(slot, edge.start_vertex)),
                Some(self.data.key(slot, edge.end_vertex)),
            ],
        })
    }
    fn pinned(&self, key: Key) -> Result<Pinned, LineError> {
        self.data.pinned(key)
    }
    fn overlap_allowed(&self, a: usize, b: usize) -> bool {
        (a < self.data.decoded.topology.edges.len()) != (b < self.data.decoded.topology.edges.len())
    }
}
impl PlanarConnectionPolicy<usize, ParametricCurve> for Projection<'_> {
    type EndpointKey = Key;
    const CERTIFIED_LINES: bool = true;
    fn max_ports(&self) -> usize {
        self.max_ports
    }
    fn project_line(
        &self,
        id: &usize,
        _: &ParametricCurve,
    ) -> Result<PlanarLineInput<Key>, PlanarConnectionError> {
        use planar_lines::Projection as _;
        let line = self
            .line(*id)
            .map_err(|_| PlanarConnectionError::Uncertified)?;
        Ok(PlanarLineInput {
            points: *self.uvs.get(id).ok_or(PlanarConnectionError::Uncertified)?,
            endpoint_keys: line.endpoints,
        })
    }
}
pub(super) fn edges(t: &BRepTopology, faces: &[FaceId]) -> Result<Vec<EdgeId>, Error> {
    let mut result = BTreeSet::new();
    for &face in faces {
        let face = t
            .faces
            .get(face.0)
            .ok_or(Error::InvalidTopology("侧壁Face失效"))?;
        for id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
            for edge in &t
                .loops
                .get(id.0)
                .ok_or(Error::InvalidTopology("侧壁Loop失效"))?
                .edges
            {
                result.insert(edge.edge_id);
            }
        }
    }
    Ok(result.into_iter().collect())
}
pub(super) fn same_plane(
    first: PlaneSurface<f32>,
    second: PlaneSurface<f32>,
) -> Result<Option<bool>, Error> {
    let a = [first.origin, first.u_axis, first.v_axis];
    for (axes, same) in [
        ([second.origin, second.u_axis, second.v_axis], true),
        ([second.origin, second.u_axis, -second.v_axis], false),
    ] {
        if same_oriented_plane_support_f32(a, axes)
            .map_err(|_| Error::InvalidTopology("侧壁支撑关系未获证"))?
        {
            return Ok(Some(same));
        }
    }
    Ok(None)
}
