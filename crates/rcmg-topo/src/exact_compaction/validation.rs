//! 原pcurve出现位置校验及先于分配的访问预算；不验证几何流形资格。
use super::{ExactBRepEntryView, ExactCompactionError as Error};
use crate::BRepTopology;
use alloc::format;
/// 只读计数；所有表、边两端、pcurve三元引用及逐级父子关联共用一个公式。
pub(super) fn entry_count(t: &BRepTopology) -> Result<usize, Error> {
    count_view(&ExactBRepEntryView::from(t))
}
pub(super) fn count_view(t: &ExactBRepEntryView<'_>) -> Result<usize, Error> {
    super::ExactBRepTableCounts {
        vertices: t.vertices.len(),
        edges: t.edges.len(),
        loops: t.loops.len(),
        faces: t.faces.len(),
        shells: t.shells.len(),
        solids: t.solids.len(),
        pcurves: t.pcurves.len(),
    }
    .entry_count(
        t.loops
            .iter()
            .map(|l| l.edges.len())
            .chain(t.faces.iter().map(|f| f.inner_loops.len()))
            .chain(t.shells.iter().map(|s| s.faces.len()))
            .chain(t.solids.iter().map(|s| s.inner_shells.len())),
    )
}
/// 调用者roots也计入当前提取预算；任何keep/map分配前执行。
pub(super) fn preflight(t: &BRepTopology, roots: usize, max: usize) -> Result<(), Error> {
    if entry_count(t)?.checked_add(roots).ok_or(Error::Budget)? > max {
        return Err(Error::Budget);
    }
    Ok(())
}
pub(super) fn pcurves(topology: &BRepTopology) -> Result<(), Error> {
    for (index, pcurve) in topology.pcurves.iter().enumerate() {
        let Some(face) = topology.faces.get(pcurve.face_id.0) else {
            return Err(Error::InvalidSource(format!(
                "p-curve {index} 引用无效面 {}",
                pcurve.face_id.0
            )));
        };
        let Some(boundary_loop) = topology.loops.get(pcurve.loop_id.0) else {
            return Err(Error::InvalidSource(format!(
                "p-curve {index} 引用无效环 {}",
                pcurve.loop_id.0
            )));
        };
        let loop_belongs_to_face =
            face.outer_loop == pcurve.loop_id || face.inner_loops.contains(&pcurve.loop_id);
        let occurrence_matches = boundary_loop
            .edges
            .get(pcurve.edge_index)
            .is_some_and(|occurrence| occurrence.edge_id == pcurve.edge_id);
        if !loop_belongs_to_face
            || topology.edges.get(pcurve.edge_id.0).is_none()
            || !occurrence_matches
        {
            return Err(Error::InvalidSource(format!(
                "p-curve {index} 的面、边或出现位置无效"
            )));
        }
    }
    Ok(())
}
