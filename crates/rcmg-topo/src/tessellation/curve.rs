//! B-Rep 有向边的误差受控曲线采样；工作检查点借自调用方。

extern crate alloc;
use alloc::{vec, vec::Vec};
use core::convert::Infallible;
use rcmg_core::XYZ;
use rcmg_mesh::PolygonBoundaryPolicy;
mod stored_line;

use super::{
    TessellationError, TessellationOptions,
    work::{self, TessellationWorkError},
};
use crate::{BRepTopology, CurveGeometry, EdgeId, EdgeOrientation, OrientedEdge};

/// 一条曲线共享同一借用回调，不拥有计数器、停止政策或缓存。
struct CurveSubdivision<'a, W> {
    curve: &'a CurveGeometry,
    options: TessellationOptions,
    output: &'a mut Vec<XYZ<f32>>,
    work: &'a mut W,
}

/// 按边自身方向生成误差受控折线。
pub(super) fn sample_edge(
    brep: &BRepTopology,
    edge_id: EdgeId,
    options: TessellationOptions,
) -> Result<Vec<XYZ<f32>>, TessellationError> {
    sample_oriented_edge(brep, &OrientedEdge::forward(edge_id), options)
}

pub(super) fn sample_curve(
    curve: &CurveGeometry,
    parameter_range: (f32, f32),
    options: TessellationOptions,
) -> Result<Vec<XYZ<f32>>, TessellationError> {
    work::without_stop(sample_curve_with_work(
        curve,
        parameter_range,
        options,
        &mut |_| Ok::<(), Infallible>(()),
    ))
}

pub(super) fn sample_curve_with_work<E>(
    curve: &CurveGeometry,
    parameter_range: (f32, f32),
    options: TessellationOptions,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<XYZ<f32>>, TessellationWorkError<E>> {
    let (start, end) = parameter_range;
    // Line类型证明整段仿射；世界f32求值/平均的量化残差不是几何曲率。
    if matches!(curve, CurveGeometry::Line { .. }) {
        work::charge(work, None, 1)?;
        let first = evaluate(curve, start);
        work::charge(work, None, 1)?;
        let last = evaluate(curve, end);
        work::charge(work, None, 1)?;
        work::charge(work, None, 1)?;
        return Ok(vec![first, last]);
    }
    let parameters = curve_breakpoints(curve, start, end, work)?;
    work::charge(work, None, 1)?;
    let first = evaluate(curve, start);
    work::charge(work, None, 1)?;
    let mut output = vec![first];
    for interval in parameters.windows(2) {
        work::charge(work, None, 1)?;
        // 原unwrap_or的默认求值是eager，仍执行并按一次实际求值收费。
        work::charge(work, None, 1)?;
        let a = *output.last().unwrap_or(&evaluate(curve, interval[0]));
        work::charge(work, None, 1)?;
        let b = evaluate(curve, interval[1]);
        let mut subdivision = CurveSubdivision {
            curve,
            options,
            output: &mut output,
            work,
        };
        subdivide(&mut subdivision, interval[0], interval[1], a, b, 0)?;
    }
    Ok(output)
}

/// 每个非零节点跨度独立检查；保原筛选、稳定排序、EPS合并和反向顺序。
fn curve_breakpoints<E>(
    curve: &CurveGeometry,
    start: f32,
    end: f32,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<f32>, TessellationWorkError<E>> {
    work::charge(work, None, 1)?;
    let mut parameters = vec![start];
    if let CurveGeometry::Nurbs(value) = curve {
        let minimum = start.min(end);
        let maximum = start.max(end);
        for knot in value.knots().iter().copied() {
            work::charge(work, None, 1)?;
            if knot > minimum && knot < maximum {
                work::charge(work, None, 1)?;
                parameters.push(knot);
            }
        }
        // 标准库整体操作内部不承诺停止；只在原调用前后设置边界。
        work::charge(work, None, 1)?;
        parameters.sort_by(f32::total_cmp);
        work::charge(work, None, 1)?;
        parameters.dedup_by(|left, right| (*left - *right).abs() <= f32::EPSILON);
        work::charge(work, None, 1)?;
        if start > end {
            work::charge(work, None, 1)?;
            parameters.reverse();
            work::charge(work, None, 1)?;
        }
    }
    work::charge(work, None, 1)?;
    parameters.push(end);
    Ok(parameters)
}

pub(super) fn sample_oriented_edge(
    brep: &BRepTopology,
    use_edge: &OrientedEdge,
    options: TessellationOptions,
) -> Result<Vec<XYZ<f32>>, TessellationError> {
    work::without_stop(sample_oriented_edge_with_work(
        brep,
        use_edge,
        options,
        &mut |_| Ok::<(), Infallible>(()),
    ))
}

pub(super) fn sample_oriented_edge_with_work<E>(
    brep: &BRepTopology,
    use_edge: &OrientedEdge,
    options: TessellationOptions,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<XYZ<f32>>, TessellationWorkError<E>> {
    let edge = brep
        .get_edge(use_edge.edge_id)
        .ok_or(TessellationError::InvalidTopology("环引用的边不存在"))?;
    let (start, end) = match use_edge.orientation {
        EdgeOrientation::Forward => edge.parameter_range,
        EdgeOrientation::Reversed => (edge.parameter_range.1, edge.parameter_range.0),
    };
    sample_curve_with_work(&edge.curve, (start, end), options, work)
}

fn subdivide<E, W>(
    subdivision: &mut CurveSubdivision<'_, W>,
    start: f32,
    end: f32,
    a: XYZ<f32>,
    b: XYZ<f32>,
    depth: usize,
) -> Result<(), TessellationWorkError<E>>
where
    W: FnMut(usize) -> Result<(), E>,
{
    work::charge(subdivision.work, None, 1)?;
    let middle_parameter = (start + end) * 0.5;
    work::charge(subdivision.work, None, 1)?;
    let middle = evaluate(subdivision.curve, middle_parameter);
    let chord_middle = (a + b) * 0.5;
    if (middle - chord_middle).length() > subdivision.options.chord_tolerance {
        if depth >= subdivision.options.max_curve_depth
            || middle_parameter == start
            || middle_parameter == end
        {
            return Err(TessellationError::PrecisionLimit.into());
        }
        subdivide(subdivision, start, middle_parameter, a, middle, depth + 1)?;
        subdivide(subdivision, middle_parameter, end, middle, b, depth + 1)?;
    } else {
        work::charge(subdivision.work, None, 1)?;
        subdivision.output.push(b);
    }
    Ok(())
}

pub(super) fn evaluate(curve: &CurveGeometry, parameter: f32) -> XYZ<f32> {
    match curve {
        CurveGeometry::Nurbs(value) => value.evaluate(parameter),
        CurveGeometry::Line { start, end } => *start + (*end - *start) * parameter,
        CurveGeometry::Arc { center, radius, .. } => {
            *center + XYZ::new(parameter.cos() * *radius, parameter.sin() * *radius, 0.0)
        }
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            ..
        } => {
            let (x, y) = circular_arc_axes(*normal, *reference_direction);
            let angle = crate::pcurve::periodic::parameter(parameter);
            *center + x * (*radius * angle.cos()) + y * (*radius * angle.sin())
        }
        CurveGeometry::SweepRail {
            law,
            profile_offset,
        } => super::sweep::evaluate_rail(law, *profile_offset, parameter),
        CurveGeometry::LoftRail {
            section_points,
            closed,
            smooth,
        } => super::loft::evaluate_rail(section_points, *closed, *smooth, parameter),
    }
}
/// 原CircularArc求值使用的同一坐标架；保既有算序及退化回退行为。
pub fn circular_arc_axes(normal: XYZ<f32>, reference: XYZ<f32>) -> (XYZ<f32>, XYZ<f32>) {
    let (x, y, _) = arc_frame(normal, reference);
    (x, y)
}
/// 需要真实圆语义的作者/范围入口拒绝原求值器的退化归一化回退。
/// 阈值只属于原归一化Owner；调用方不另复制阈值或改求值行为。
pub fn try_circular_arc_axes(
    normal: XYZ<f32>,
    reference: XYZ<f32>,
) -> Option<(XYZ<f32>, XYZ<f32>)> {
    let (x, y, valid) = arc_frame(normal, reference);
    valid.then_some((x, y))
}
fn arc_frame(normal: XYZ<f32>, reference: XYZ<f32>) -> (XYZ<f32>, XYZ<f32>, bool) {
    let (x, x_ok) = normalized(reference);
    let (n, n_ok) = normalized(normal);
    let (y, y_ok) = normalized(n.cross(x));
    (x, y, x_ok && n_ok && y_ok)
}
fn normalized(value: XYZ<f32>) -> (XYZ<f32>, bool) {
    let length = value.length();
    if length <= 1.0e-12 {
        (value, false)
    } else {
        (value / length, length.is_finite())
    }
}

#[cfg(test)]
mod work_tests;

/// 显式严格边界只投影已验证Line的原拓扑端点；Metric仍调用原曲线采样正文。
pub(super) fn sample_oriented_edge_with_boundary<P: PolygonBoundaryPolicy>(
    brep: &BRepTopology,
    edge: &OrientedEdge,
    options: TessellationOptions,
) -> Result<Vec<XYZ<f32>>, TessellationError> {
    work::without_stop(sample_oriented_edge_with_work_and_boundary::<P, _>(
        brep,
        edge,
        options,
        &mut |_| Ok::<(), Infallible>(()),
    ))
}

pub(super) fn sample_oriented_edge_with_work_and_boundary<P: PolygonBoundaryPolicy, E>(
    brep: &BRepTopology,
    edge: &OrientedEdge,
    options: TessellationOptions,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<XYZ<f32>>, TessellationWorkError<E>> {
    if P::CERTIFIED_F32 {
        stored_line::sample(brep, edge, work)
    } else {
        sample_oriented_edge_with_work(brep, edge, options, work)
    }
}
