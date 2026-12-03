//! 闭体工具到开放替换patch的有向链适配；只按真实base seam，不按distance猜符号。
use super::*;
use rcmg_topo::{EdgeOrientation, OrientedEdge};
/// 私有字段只能由完整typed base seam构造，不能外传一个任意翻面布尔冒充证明。
pub(super) struct Orientation {
    reverse: bool,
}
impl Orientation {
    pub fn face(&self, value: FaceOrientation) -> FaceOrientation {
        if self.reverse {
            match value {
                FaceOrientation::Forward => FaceOrientation::Reversed,
                FaceOrientation::Reversed => FaceOrientation::Forward,
            }
        } else {
            value
        }
    }
}
pub(super) fn derive(
    data: &project::Inputs<'_>,
    selected: FaceId,
    extruded: &crate::ExactExtrudeResult,
) -> Result<Orientation, Error> {
    let mut reverse = None;
    for row in &extruded.edges {
        let source = data
            .decoded
            .index
            .get(&row.source_name)
            .filter(|v| v.kind == DirectBodyElementKind::Edge)
            .ok_or(Error::InvalidTopology("patch base Edge缺原稳定来源"))?;
        let expected = effective_pair(&data.decoded.topology, selected, EdgeId(source.index))?;
        let actual = effective_pair(data.tool, row.side_face, row.base_edge)?;
        let mapped = actual.map(|v| data.key(1, v));
        let [project::Key::Original(a), project::Key::Original(b)] = mapped else {
            return Err(Error::InvalidTopology("patch base缺原Vertex seam"));
        };
        let flip = if [a, b] == expected {
            false
        } else if [b, a] == expected {
            true
        } else {
            return Err(Error::InvalidTopology("patch base有效EdgeUse未对应原选面"));
        };
        if reverse.replace(flip).is_some_and(|old| old != flip) {
            return Err(Error::InvalidTopology("各base seam不能证明统一patch方向"));
        }
    }
    Ok(Orientation {
        reverse: reverse.ok_or(Error::InvalidTopology("patch没有base seam"))?,
    })
}
fn effective_pair(t: &BRepTopology, face: FaceId, edge: EdgeId) -> Result<[VertexId; 2], Error> {
    let f = t
        .faces
        .get(face.0)
        .ok_or(Error::InvalidTopology("patch Face引用无效"))?;
    let mut found = None;
    for id in core::iter::once(f.outer_loop).chain(f.inner_loops.iter().copied()) {
        for &use_ in &t
            .loops
            .get(id.0)
            .ok_or(Error::InvalidTopology("patch Loop引用无效"))?
            .edges
        {
            if use_.edge_id == edge && found.replace(use_).is_some() {
                return Err(Error::InvalidTopology("patch base Edge出现不唯一"));
            }
        }
    }
    let OrientedEdge { orientation, .. } =
        found.ok_or(Error::InvalidTopology("patch base不在目标Face"))?;
    let e = t
        .edges
        .get(edge.0)
        .ok_or(Error::InvalidTopology("patch Edge引用无效"))?;
    let forward =
        (orientation == EdgeOrientation::Forward) != (f.orientation == FaceOrientation::Reversed);
    Ok(if forward {
        [e.start_vertex, e.end_vertex]
    } else {
        [e.end_vertex, e.start_vertex]
    })
}
#[cfg(test)]
mod tests;
