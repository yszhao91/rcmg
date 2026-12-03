//! 同一闭行走内真正twin的净边界；身份抵消不依赖面积epsilon或采样。
use super::super::types::{PlanarArrangement, PlanarArrangementCurve, PlanarCurveInput};
use alloc::{collections::BTreeMap, vec::Vec};

/// 一次追环借用原来源及原生参数域；同ID多输入不授权净边界证明。
pub(super) fn input_domains<I: Ord, C: PlanarArrangementCurve>(
    inputs: &[PlanarCurveInput<I, C>],
) -> BTreeMap<&I, Option<(f32, f32)>> {
    let mut domains = BTreeMap::new();
    for input in inputs {
        domains
            .entry(&input.source_id)
            .and_modify(|domain| *domain = None)
            .or_insert(Some(input.curve.parameter_range()));
    }
    domains
}

/// 保留原行走顺序，只从积分输入移除同walk内确证的两个相反半边。
/// marks由整个trace一次分配、stamp为本walk seed；总标记/扫描量为O(H)，
/// 来源域查找O(log I)，不为每个cycle重新清零或扫描整个halfedge表。
pub(super) fn net_boundary<I: Ord>(
    graph: &PlanarArrangement<I>,
    walk: &[usize],
    marks: &mut [usize],
    stamp: usize,
    domains: &BTreeMap<&I, Option<(f32, f32)>>,
) -> Result<Vec<usize>, ()> {
    if marks.len() != graph.half_edges.len() || stamp == usize::MAX {
        return Err(());
    }
    for &at in walk {
        let edge = graph.half_edges.get(at).ok_or(())?;
        let twin = graph.half_edges.get(edge.twin).ok_or(())?;
        let (a, b) = domains
            .get(&&edge.source_id)
            .and_then(|domain| *domain)
            .ok_or(())?;
        let valid = |t: f32| t.is_finite() && t >= a.min(b) && t <= a.max(b);
        if !a.is_finite()
            || !b.is_finite()
            || a == b
            || edge.twin == at
            || twin.twin != at
            || edge.source_id != twin.source_id
            || edge.origin >= graph.nodes.len()
            || edge.target >= graph.nodes.len()
            || twin.origin != edge.target
            || twin.target != edge.origin
            || edge.parameter_start == edge.parameter_end
            || edge.parameter_start != twin.parameter_end
            || edge.parameter_end != twin.parameter_start
            || !valid(edge.parameter_start)
            || !valid(edge.parameter_end)
        {
            return Err(());
        }
    }
    crate::net_twin_walk(walk, marks, stamp, |at| {
        graph.half_edges.get(at).map(|e| e.twin)
    })
    .map_err(|_| ())
}
