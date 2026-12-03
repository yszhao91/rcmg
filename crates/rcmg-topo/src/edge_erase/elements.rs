//! 同一BRep元素删除计划：依赖退役与原Edge heal共享一份计划正文。
use super::{BRepEdgeEraseError, BRepEdgeErasePlan};
use crate::exact_validation::{
    ExactBRepRootError, ExactBRepRootPolicy, validate_exact_brep_roots_with_policy,
};
use crate::{
    BRepTopology, EdgeId, ExactCompactionError, ExactTopologyEntity as E, FaceId, LoopId, VertexId,
};
use alloc::{collections::BTreeSet, vec::Vec};
use core::fmt;
mod lower;
/// 通用元素删除的有界错误；所有计划均不修改输入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BRepElementEraseError {
    /// 原Edge计划/壳分区错误。
    Topology(BRepEdgeEraseError),
    /// 原完整根所有权错误。
    Roots(ExactBRepRootError),
    /// 原seed闭包引用或容量错误。
    Closure(ExactCompactionError),
}
impl fmt::Display for BRepElementEraseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "元素删除计划被拒绝: {self:?}")
    }
}
/// 原稠密元素的一次删除计划；几何重建/native/持久身份仍归原发布Owner。
#[derive(Debug, Clone)]
pub struct BRepElementErasePlan {
    /// 原Edge heal、失效Face和壳分区计划；包含真正级联删除的Edge。
    pub topology: BRepEdgeErasePlan,
    /// 明确删除的顶点，不能按原Vertex root重新收留。
    pub erased_vertices: Vec<VertexId>,
    /// 明确删除的Loop，不能按原Loop root重新收留。
    pub erased_loops: Vec<LoopId>,
}
/// 批次六层元素删除，Face/Loop保界线，Shell/Solid只清独占下级。
/// Vertex退役其incident Edge/依赖Face；选中的Face永不被原Edge heal重生。
/// 完整输入引用及roots须合法，预算按源表/关联与请求数分别预检。
pub fn plan_brep_element_erase(
    t: &BRepTopology,
    roots: &[E],
    selected: &[E],
    budget: usize,
) -> Result<BRepElementErasePlan, BRepElementEraseError> {
    use BRepElementEraseError as Error;
    let invalid = || Error::Topology(BRepEdgeEraseError::InvalidTopology);
    if selected.is_empty() {
        return Err(Error::Topology(BRepEdgeEraseError::EmptySelection));
    }
    let entries = crate::exact_brep_entry_count(t).map_err(Error::Closure)?;
    if selected.len() > budget
        || entries
            .checked_add(roots.len())
            .ok_or(Error::Topology(BRepEdgeEraseError::Budget))?
            > budget
    {
        return Err(Error::Topology(BRepEdgeEraseError::Budget));
    }
    // source与请求各自已限额；闭包Owner按其原合同计入这次seed访问，而非提高源额度。
    let closure_budget = entries
        .checked_add(selected.len())
        .ok_or(Error::Topology(BRepEdgeEraseError::Budget))?;
    t.validate().map_err(|_| invalid())?;
    validate_exact_brep_roots_with_policy(t, roots, ExactBRepRootPolicy::AllowClosedShellRoots)
        .map_err(Error::Roots)?;
    // 同一闭包Owner也负责检查六种seed的Kind/索引；没有CAD第二遍历。
    crate::exact_brep_seed_closure(t, selected, closure_budget).map_err(Error::Closure)?;
    let containers = selected
        .iter()
        .copied()
        .filter(|e| matches!(e, E::Shell(_) | E::Solid(_)))
        .collect::<Vec<_>>();
    let closure =
        crate::exact_brep_seed_closure(t, &containers, closure_budget).map_err(Error::Closure)?;
    let vertices = selected
        .iter()
        .filter_map(|e| if let E::Vertex(v) = e { Some(*v) } else { None })
        .collect::<BTreeSet<_>>();
    let loops = selected
        .iter()
        .filter_map(|e| if let E::Loop(v) = e { Some(*v) } else { None })
        .collect::<BTreeSet<_>>();
    let mut edges: BTreeSet<EdgeId> = selected
        .iter()
        .filter_map(|e| if let E::Edge(v) = e { Some(*v) } else { None })
        .collect::<BTreeSet<_>>();
    let incident = t
        .edges
        .iter()
        .filter(|e| vertices.contains(&e.start_vertex) || vertices.contains(&e.end_vertex))
        .map(|e| e.id)
        .collect::<BTreeSet<_>>();
    edges.extend(&incident);
    let mut invalid_faces: BTreeSet<FaceId> = closure
        .iter()
        .chain(selected)
        .filter_map(|e| if let E::Face(f) = e { Some(*f) } else { None })
        .collect::<BTreeSet<_>>();
    for f in &t.faces {
        if core::iter::once(f.outer_loop)
            .chain(f.inner_loops.iter().copied())
            .any(|l| {
                loops.contains(&l)
                    || t.loops[l.0]
                        .edges
                        .iter()
                        .any(|e| incident.contains(&e.edge_id))
            })
        {
            invalid_faces.insert(f.id);
        }
    }
    let mut topology = super::plan::with_invalid_faces(
        t,
        &edges.into_iter().collect::<Vec<_>>(),
        &invalid_faces,
        budget,
    )
    .map_err(Error::Topology)?;
    lower::prune(t, roots, &closure, &loops, &mut topology);
    Ok(BRepElementErasePlan {
        topology,
        erased_vertices: vertices.into_iter().collect(),
        erased_loops: loops.into_iter().collect(),
    })
}
