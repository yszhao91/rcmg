//! 原单source的domain/端口/真实bounds资格；不是面积公式或新的原生参数求值器。
use super::super::super::PlanarArrangementCurve;
use alloc::collections::BTreeMap;
use rcmg_scalar::{F32RoundError, Interval64};

// 原完整有向Line两端的类型别名；不创建新包装或存储。
type SourceSegment = ([f32; 2], [f32; 2]);

/// Some为原完整0/1一次的有向两端；None仅表示已核的合法Partial；坏输入始终Err。
pub(super) fn classify<C: PlanarArrangementCurve>(
    curve: &C,
    ports: BTreeMap<(usize, u32), i64>,
    bounds: &[[Interval64; 2]],
) -> Result<Option<SourceSegment>, F32RoundError> {
    let uncertain = F32RoundError::Uncertain;
    if curve.parameter_range() != (0., 1.) || curve.is_closed() {
        return Err(uncertain);
    }
    let mut points = [curve.point(0.), curve.point(1.)];
    if points[0] == points[1] || points.iter().flatten().any(|value| !value.is_finite()) {
        return Err(uncertain);
    }
    let mut parameter_nodes = BTreeMap::new();
    let mut node_parameters = BTreeMap::new();
    let mut ends = [None, None];
    let mut residual = 0usize;
    let mut partial = false;
    let mut total = 0_i64;
    for ((node, parameter), net) in ports {
        let bound = bounds.get(node).ok_or(uncertain)?;
        let value = f32::from_bits(parameter);
        if !value.is_finite()
            || !(0. ..=1.).contains(&value)
            || !(-1..=1).contains(&net)
            || parameter_nodes
                .insert(parameter, node)
                .is_some_and(|old| old != node)
            || node_parameters
                .insert(node, parameter)
                .is_some_and(|old| old != parameter)
        {
            return Err(uncertain);
        }
        let side = match parameter {
            0 => Some(0),
            x if x == 1_f32.to_bits() => Some(1),
            _ => None,
        };
        if let Some(side) = side {
            // 只验原0/1端点；绝不对RN内部参数求point来冒true bounds证书。
            if (0..2).any(|axis| !bound[axis].contains(f64::from(points[side][axis]))) {
                return Err(uncertain);
            }
        }
        if net == 0 {
            continue;
        }
        total = total.checked_add(net).ok_or(uncertain)?;
        residual = residual.checked_add(1).ok_or(uncertain)?;
        if let Some(side) = side {
            if ends[side].replace((node, net)).is_some() {
                return Err(uncertain);
            }
        } else {
            partial = true;
        }
    }
    if total != 0 || residual < 2 {
        return Err(uncertain);
    }
    if partial {
        return Ok(None);
    }
    let (start, a) = ends[0].ok_or(uncertain)?;
    let (end, b) = ends[1].ok_or(uncertain)?;
    if residual != 2 || start == end || !matches!((a, b), (-1, 1) | (1, -1)) {
        return Err(uncertain);
    }
    if a > 0 {
        points.reverse();
    }
    Ok(Some((points[0], points[1])))
}

#[cfg(test)]
mod tests;
