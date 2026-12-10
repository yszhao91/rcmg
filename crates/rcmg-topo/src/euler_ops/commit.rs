//! 草稿只在完整重映射/输出验证成功后替换来源；稠密表一次压实，不逐条remove。
use super::{BRepEditMap, BRepEditReport, BRepOperationError as Error, incidence::Incidence};
use crate::BRep;
use alloc::vec::Vec;

/// 草稿只复制规范位置/端点/环；冗余缓存可由外部污染，不应绕过预算再被整表复制。
pub(super) fn draft(source: &BRep) -> BRep {
    BRep {
        vertices: source
            .vertices
            .iter()
            .map(|v| crate::Vertex::new(v.position))
            .collect(),
        edges: source
            .edges
            .iter()
            .map(|e| crate::Edge::new(e.start, e.end))
            .collect(),
        faces: source.faces.clone(),
    }
}

fn index_map(length: usize, removed: Option<usize>) -> Vec<Option<usize>> {
    let mut next = 0;
    (0..length)
        .map(|i| {
            if Some(i) == removed {
                None
            } else {
                let result = Some(next);
                next += 1;
                result
            }
        })
        .collect()
}
pub(super) fn commit(
    target: &mut BRep,
    mut draft: BRep,
    removed: [Option<usize>; 3],
    maximum: usize,
) -> Result<BRepEditReport, Error> {
    let old = [
        target.vertices.len(),
        target.edges.len(),
        target.faces.len(),
    ];
    let mut map = BRepEditMap {
        vertices: index_map(draft.vertices.len(), removed[0]),
        edges: index_map(draft.edges.len(), removed[1]),
        faces: index_map(draft.faces.len(), removed[2]),
    };
    draft.vertices = draft
        .vertices
        .into_iter()
        .enumerate()
        .filter_map(|(i, v)| map.vertices[i].map(|_| v))
        .collect();
    let mut edges = Vec::with_capacity(draft.edges.len());
    for (i, mut e) in draft.edges.into_iter().enumerate() {
        if map.edges[i].is_none() {
            continue;
        }
        e.start = map
            .vertices
            .get(e.start)
            .copied()
            .flatten()
            .ok_or(Error::VertexNotFound(e.start))?;
        e.end = map
            .vertices
            .get(e.end)
            .copied()
            .flatten()
            .ok_or(Error::VertexNotFound(e.end))?;
        edges.push(e);
    }
    draft.edges = edges;
    let mut faces = Vec::with_capacity(draft.faces.len());
    for (i, mut f) in draft.faces.into_iter().enumerate() {
        if map.faces[i].is_none() {
            continue;
        }
        for ring in core::iter::once(&mut f.outer_loop).chain(&mut f.inner_loops) {
            for e in ring {
                *e = map
                    .edges
                    .get(*e)
                    .copied()
                    .flatten()
                    .ok_or(Error::EdgeNotFound(*e))?;
            }
        }
        faces.push(f);
    }
    draft.faces = faces;
    let adjacency = Incidence::build(&draft, maximum)?;
    adjacency.apply(&mut draft);
    let created_vertex = map.vertices.get(old[0]).copied().flatten();
    let created_edge = map.edges.get(old[1]).copied().flatten();
    let created_face = map.faces.get(old[2]).copied().flatten();
    map.vertices.truncate(old[0]);
    map.edges.truncate(old[1]);
    map.faces.truncate(old[2]);
    *target = draft;
    Ok(BRepEditReport {
        map,
        created_vertex,
        created_edge,
        created_face,
    })
}
impl BRep {
    /// 从原边表/外环/孔环验证并原子重建无向顶点邻接及两侧面槽。
    /// maximum为单快照逻辑记录上限；不验证几何孔包含或顶点流形扇。
    pub fn rebuild_incidence(&mut self, maximum: usize) -> Result<(), Error> {
        let incidence = Incidence::build(self, maximum)?;
        incidence.apply(self);
        Ok(())
    }
}
