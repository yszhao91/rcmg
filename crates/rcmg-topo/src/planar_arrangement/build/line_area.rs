//! 原净边界到公共Line面积核的薄适配；不使用canonical点或gapped参数积分。
use super::super::PlanarSourceSpanRef;
use super::super::types::{PlanarArrangement, PlanarArrangementCurve, PlanarCurveInput};
use alloc::{collections::BTreeMap, vec::Vec};
mod source_projection;
mod source_segment;
use rcmg_geometry::{oriented_line_area_exact_f32, oriented_line_area_interval};
use rcmg_scalar::{Expansion64, F32RoundError, Interval64, round_interval_f32_with_cmp};

pub(super) fn measure<I: Ord, C: PlanarArrangementCurve>(
    inputs: &[PlanarCurveInput<I, C>],
    graph: &PlanarArrangement<I>,
    boundary: &[usize],
    bounds: &[[Interval64; 2]],
) -> Result<f32, ()> {
    if bounds.len() != graph.nodes.len() || boundary.is_empty() {
        return Err(());
    }
    // 原net_boundary已核真实twin/来源域/端口，Line plan已核共享事件及精确参数序。
    let area = oriented_line_area_interval(boundary.iter().map(|at| {
        let edge = &graph.half_edges[*at];
        (bounds[edge.origin], bounds[edge.target])
    }))
    .map_err(|_| ())?;
    if area.contains_zero() {
        return Err(());
    }
    // 保真实区间的严格符号；只有唯一RN不能直接证明时才借来源完整段的精确比较。
    // 微面原true bounds的唯一165路径不访问来源投影，也不替换为canonical面积。
    let mut exact = None;
    let rounded = round_interval_f32_with_cmp(area, |query| {
        if exact.is_none() {
            exact = Some(source_area(inputs, graph, boundary, bounds)?);
        }
        Ok(exact
            .as_ref()
            .expect("首次比较已取得来源面积证书")
            .sub(&Expansion64::scalar(query))
            .sign()
            .cmp(&0))
    })
    .map_err(|_| ())?;
    if !rounded.is_finite() || rounded == 0. {
        return Err(());
    }
    Ok(rounded)
}

/// 仅把同source且同真实node/native端口的出入项相消；不改graph或净twin取消核。
/// 每个来源必须恰剩完整[0,1]一次或反向一次；部分域/重数/错接均保持Uncertain。
fn source_area<'a, I: Ord, C: PlanarArrangementCurve>(
    inputs: &[PlanarCurveInput<I, C>],
    graph: &'a PlanarArrangement<I>,
    boundary: &[usize],
    bounds: &[[Interval64; 2]],
) -> Result<Expansion64, F32RoundError> {
    let uncertain = F32RoundError::Uncertain;
    let mut originals = BTreeMap::new();
    for input in inputs {
        originals
            .entry(&input.source_id)
            .and_modify(|curve| *curve = None)
            .or_insert(Some(&input.curve));
    }
    let shared = !graph.shared_source_spans.is_empty();
    let mut sources = BTreeMap::<&I, BTreeMap<(usize, u32), i64>>::new();
    let mut nodes = BTreeMap::new();
    for &at in boundary {
        let edge = graph.half_edges.get(at).ok_or(uncertain)?;
        if edge.origin >= graph.nodes.len() || edge.target >= graph.nodes.len() {
            return Err(uncertain);
        }
        // 物理闭边界仍每half只计一次；多来源不是额外几何边或额外面积。
        balance(&mut nodes, edge.origin, -1)?;
        balance(&mut nodes, edge.target, 1)?;
        let single = PlanarSourceSpanRef {
            source_id: &edge.source_id,
            parameter_start: edge.parameter_start,
            parameter_end: edge.parameter_end,
        };
        let mut add = |span: PlanarSourceSpanRef<'a, I>| -> Result<(), F32RoundError> {
            let ports = sources.entry(span.source_id).or_default();
            for (node, parameter, direction) in [
                (edge.origin, span.parameter_start, -1),
                (edge.target, span.parameter_end, 1),
            ] {
                if !parameter.is_finite() || !(0. ..=1.).contains(&parameter) {
                    return Err(uncertain);
                }
                let bits = if parameter == 0. {
                    0
                } else {
                    parameter.to_bits()
                };
                balance(ports, (node, bits), direction)?;
            }
            Ok(())
        };
        if shared {
            for span in graph.atom_sources(at).ok_or(uncertain)? {
                add(span)?;
            }
        } else {
            add(single)?;
        }
    }
    if nodes.values().any(|net| *net != 0) || sources.is_empty() {
        return Err(uncertain);
    }
    let mut complete = BTreeMap::new();
    for (source, ports) in sources {
        // 未知/重复输入、坏原域、非finite、坏端口始终是Err，不能伪装合法Partial后丢弃。
        let curve = originals
            .get(&source)
            .and_then(|curve| *curve)
            .ok_or(uncertain)?;
        match source_segment::classify(curve, ports, bounds)? {
            Some(segment) => {
                complete.insert(source, segment);
            }
            None if shared => {}
            None => return Err(uncertain),
        }
    }
    let segments = if shared {
        let selected =
            source_projection::select(graph, boundary, |source| complete.contains_key(source))?;
        selected
            .into_iter()
            .map(|source| complete.get(source).copied().ok_or(uncertain))
            .collect::<Result<Vec<_>, _>>()?
    } else {
        complete.into_values().collect()
    };
    oriented_line_area_exact_f32(segments).map_err(|_| uncertain)
}

fn balance<K: Ord>(
    map: &mut BTreeMap<K, i64>,
    key: K,
    direction: i64,
) -> Result<(), F32RoundError> {
    let net = map.entry(key).or_default();
    *net = net.checked_add(direction).ok_or(F32RoundError::Uncertain)?;
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod fastpath_tests;
