use super::super::ExactTopologyEntity as Entity;
use super::{ExactBRepRootError as Error, ExactBRepRootStats};
use crate::{BRepTopology, EdgeId, FaceId, LoopId, ShellId, VertexId};
use alloc::{vec, vec::Vec};

#[derive(Debug, Clone)]
pub(super) struct Layout {
    counts: [usize; 6],
    offsets: [usize; 6],
    pub(super) total: usize,
}

impl Layout {
    fn new(topology: &BRepTopology) -> Result<Self, Error> {
        let counts = [
            topology.vertices.len(),
            topology.edges.len(),
            topology.loops.len(),
            topology.faces.len(),
            topology.shells.len(),
            topology.solids.len(),
        ];
        let mut offsets = [0; 6];
        let mut total = 0_usize;
        for (index, count) in counts.iter().enumerate() {
            offsets[index] = total;
            total = total.checked_add(*count).ok_or(Error::SizeOverflow)?;
        }
        Ok(Self {
            counts,
            offsets,
            total,
        })
    }

    pub(super) fn slot(&self, entity: Entity) -> Result<usize, Error> {
        let (kind, at) = match entity {
            Entity::Vertex(id) => (0, id.0),
            Entity::Edge(id) => (1, id.0),
            Entity::Loop(id) => (2, id.0),
            Entity::Face(id) => (3, id.0),
            Entity::Shell(id) => (4, id.0),
            Entity::Solid(id) => (5, id),
            _ => return Err(Error::InvalidRootKind(entity)),
        };
        if at >= self.counts[kind] {
            return Err(Error::MissingElement(entity));
        }
        Ok(self.offsets[kind] + at)
    }

    pub(super) fn entity(&self, slot: usize) -> Entity {
        for kind in 0..6 {
            if slot >= self.offsets[kind] && slot - self.offsets[kind] < self.counts[kind] {
                let at = slot - self.offsets[kind];
                return match kind {
                    0 => Entity::Vertex(VertexId(at)),
                    1 => Entity::Edge(EdgeId(at)),
                    2 => Entity::Loop(LoopId(at)),
                    3 => Entity::Face(FaceId(at)),
                    4 => Entity::Shell(ShellId(at)),
                    _ => Entity::Solid(at),
                };
            }
        }
        unreachable!("slot来自已界定的稠密扫描")
    }
}

pub(super) struct Incidence {
    pub(super) layout: Layout,
    pub(super) has_parent: Vec<bool>,
    pub(super) stats: ExactBRepRootStats,
}

impl Incidence {
    pub(super) fn new(
        topology: &BRepTopology,
        policy: super::ExactBRepRootPolicy,
    ) -> Result<Self, Error> {
        let layout = Layout::new(topology)?;
        let mut output = Self {
            has_parent: vec![false; layout.total],
            stats: ExactBRepRootStats {
                nodes: layout.total,
                incidences: 0,
            },
            layout,
        };
        // 每条关联只标记一次，不追溯根；共享子元素不构成冲突。
        for edge in &topology.edges {
            output.mark(Entity::Vertex(edge.start_vertex))?;
            output.mark(Entity::Vertex(edge.end_vertex))?;
        }
        for item in &topology.loops {
            for edge in &item.edges {
                output.mark(Entity::Edge(edge.edge_id))?;
            }
        }
        for face in &topology.faces {
            output.mark(Entity::Loop(face.outer_loop))?;
            for &id in &face.inner_loops {
                output.mark(Entity::Loop(id))?;
            }
        }
        for shell in &topology.shells {
            for &id in &shell.faces {
                output.mark(Entity::Face(id))?;
            }
        }
        for solid in &topology.solids {
            output.mark(Entity::Shell(solid.outer_shell))?;
            for &id in &solid.inner_shells {
                output.mark(Entity::Shell(id))?;
            }
        }
        for (at, shell) in topology.shells.iter().enumerate() {
            if policy == super::ExactBRepRootPolicy::RequireSolidOwner
                && shell.closed
                && !output.has_parent[output.layout.slot(Entity::Shell(ShellId(at)))?]
            {
                return Err(Error::ClosedShellWithoutSolid(ShellId(at)));
            }
        }
        Ok(output)
    }

    fn mark(&mut self, entity: Entity) -> Result<(), Error> {
        let slot = self.layout.slot(entity)?;
        self.has_parent[slot] = true;
        self.stats.incidences = self
            .stats
            .incidences
            .checked_add(1)
            .ok_or(Error::SizeOverflow)?;
        Ok(())
    }
}
