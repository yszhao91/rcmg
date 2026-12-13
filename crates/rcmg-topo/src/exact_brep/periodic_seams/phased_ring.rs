//! 原生闭圆的带相位/反向角度框：以同一精确表达式认证f32周期端点，不用几何epsilon猜缝。
use super::{BRepPCurve, BRepTopology, CurveGeometry, ParametricCurve2D};
use crate::{FaceId, LoopId};
use alloc::collections::BTreeMap;
use rcmg_scalar::{Expansion64 as Exact, Interval64, round_interval_f32_with_cmp};

type Curves<'a> = BTreeMap<(FaceId, LoopId, usize), Option<&'a BRepPCurve>>;

pub(super) fn certifies(
    topology: &BRepTopology,
    curves: &Curves<'_>,
    first: &BRepPCurve,
    second: &BRepPCurve,
    period: f32,
) -> bool {
    let (ParametricCurve2D::Line { origin: a, .. }, ParametricCurve2D::Line { origin: b, .. }) =
        (&first.curve, &second.curve)
    else {
        return false;
    };
    let (lo, hi) = (a[0].min(b[0]), a[0].max(b[0]));
    if lo >= hi {
        return false;
    }
    let Some(seam) = topology.edges.get(first.edge_id.0) else {
        return false;
    };
    let Some(ring) = topology.loops.get(first.loop_id.0) else {
        return false;
    };
    ring.edges.iter().enumerate().any(|(index, occurrence)| {
        let Some(edge) = topology.edges.get(occurrence.edge_id.0) else {
            return false;
        };
        let (start_angle, end_angle, radius) = match &edge.curve {
            CurveGeometry::Arc {
                start_angle,
                end_angle,
                radius,
                ..
            }
            | CurveGeometry::CircularArc {
                start_angle,
                end_angle,
                radius,
                ..
            } => (*start_angle, *end_angle, *radius),
            _ => return false,
        };
        if edge.degenerate
            || edge.start_vertex != edge.end_vertex
            || ![seam.start_vertex, seam.end_vertex].contains(&edge.start_vertex)
            || !radius.is_finite()
            || radius <= 0.
            || !start_angle.is_finite()
            || !end_angle.is_finite()
            || start_angle >= end_angle
            || start_angle + period != end_angle
            || edge.parameter_range != (start_angle, end_angle)
        {
            return false;
        }
        let Some(Some(row)) = curves.get(&(first.face_id, first.loop_id, index)) else {
            return false;
        };
        // 该闭圆必须真的横跨两条缝，不能拿别处的闭圆、过期pcurve或近点替代身份。
        if row.edge_id != edge.id || row.parameter_range != edge.parameter_range {
            return false;
        }
        let ParametricCurve2D::Line { origin, direction } = &row.curve else {
            return false;
        };
        if !origin.iter().all(|v| v.is_finite())
            || direction[1] != 0.
            || ![1., -1.].contains(&direction[0])
        {
            return false;
        }
        // 闭圆原生参数可以相对曲面反向并有相位；周期端点从同一个未舍入表达式导出。
        // 不做RN(anchor)再减周期，亦不凭lo+period==hi吞掉minsub伪偏移。
        if rounded_bounds(origin[0], direction[0], start_angle, period) != Some([lo, hi]) {
            return false;
        }
        // 原闭圆顶点身份已锚定到缝端；V与三维绑定沿用调用方原生验证预算。
        // 不额外要求不同求值路径得到位相同的V，从而收窄原合法域。
        true
    })
}

fn rounded_bounds(origin: f32, direction: f32, start: f32, period: f32) -> Option<[f32; 2]> {
    let base = Exact::scalar(f64::from(origin))
        .add(&Exact::scalar(f64::from(direction) * f64::from(start)));
    let exact_period = Exact::scalar(f64::from(period));
    let pair = if direction > 0. {
        [base.clone(), base.add(&exact_period)]
    } else {
        [base.sub(&exact_period), base]
    };
    let [lo, hi] = pair.map(|exact| {
        // 由原展开核消去后再以原区间加法包围分量，避免大相位相消造成无谓失证。
        let interval = exact
            .components()
            .iter()
            .try_fold(Interval64::point(0.).ok()?, |sum, &v| {
                Some(sum.add_outward(Interval64::point(v).ok()?))
            })?;
        round_interval_f32_with_cmp(interval, |threshold| {
            Ok(exact.sub(&Exact::scalar(threshold)).sign().cmp(&0))
        })
        .ok()
    });
    Some([lo?, hi?])
}
