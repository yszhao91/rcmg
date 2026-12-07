//! 材料域公共准入与流水线；具体阶段各归一处。
use super::{atoms, boundary, index::EdgeIndex, selection, split, types::*};
use crate::BooleanOp;
use alloc::{vec, vec::Vec};
use rcmg_core::XY;
use rcmg_geometry::Polygon2;

/// 对两组闭合直边轮廓执行并/交/差/XOR。允许凹形、孔、自交与重合；输入不修改。
/// 点/边接触不生成零面积材料；成功返回正规外环/孔环，任何失败无部分输出。
/// f64计算不量化；焊接仅使用显式m容差。空间候选消费原f64区间树；稠密重叠仍受工作预算约束。
pub fn polygon_boolean(
    a: &[Polygon2<f64>],
    b: &[Polygon2<f64>],
    operation: BooleanOp,
    options: PolygonOptions,
) -> Result<PolygonSet, PolygonError> {
    polygon_boolean_with(a, b, operation, options, |_| true)
}
/// 同一材料域运算的可取消入口；回调接收累计工作数，false明确返回Cancelled。
/// 借用输入不修改；预算或取消失败不返回部分拓扑。构建空间索引受max_intermediate_records限制。
pub fn polygon_boolean_with(
    a: &[Polygon2<f64>],
    b: &[Polygon2<f64>],
    operation: BooleanOp,
    options: PolygonOptions,
    control: impl FnMut(usize) -> bool,
) -> Result<PolygonSet, PolygonError> {
    let mut work = Work::new(options, control)?;
    run(a, b, operation, options.max_input_vertices, &mut work)
}
// 组合操作复用同一Work，不为正规化/笔划裁剪重置预算或取消状态。
pub(super) fn run(
    a: &[Polygon2<f64>],
    b: &[Polygon2<f64>],
    operation: BooleanOp,
    input_limit: usize,
    work: &mut Work<impl FnMut(usize) -> bool>,
) -> Result<PolygonSet, PolygonError> {
    let count = a.iter().chain(b).try_fold(0usize, |n, r| {
        n.checked_add(r.vertices.len())
            .ok_or(PolygonError::BudgetExceeded)
    })?;
    if count > input_limit {
        return Err(PolygonError::BudgetExceeded);
    }
    work.capacity(
        count.max(
            a.len()
                .checked_add(b.len())
                .ok_or(PolygonError::BudgetExceeded)?,
        ),
    )?;
    work.add(
        a.len()
            .checked_add(b.len())
            .and_then(|n| n.checked_add(count))
            .ok_or(PolygonError::BudgetExceeded)?,
    )?;
    if a.iter()
        .chain(b)
        .flat_map(|r| &r.vertices)
        .any(|p| !p.x.is_finite() || !p.y.is_finite())
    {
        return Err(PolygonError::InvalidInput);
    }
    let origin = a
        .iter()
        .chain(b)
        .find_map(|r| r.vertices.first())
        .copied()
        .unwrap_or(XY::new(0., 0.));
    let translate = |input: &[Polygon2<f64>]| -> Vec<_> {
        input
            .iter()
            .map(|r| Polygon2::new(r.vertices.iter().map(|p| *p - origin).collect()))
            .collect()
    };
    let (a, b) = (translate(a), translate(b));
    if a.iter()
        .chain(&b)
        .flat_map(|r| &r.vertices)
        .any(|p| !p.x.is_finite() || !p.y.is_finite())
    {
        return Err(PolygonError::NumericResolution);
    }
    let mut edges = Vec::new();
    for (operand, rings) in [(0, &a), (1, &b)] {
        for (contour, ring) in rings.iter().enumerate() {
            for (edge, (&start, &end)) in ring
                .vertices
                .iter()
                .zip(ring.vertices.iter().cycle().skip(1))
                .enumerate()
            {
                if start == end {
                    continue;
                }
                edges.push(Edge {
                    a: start,
                    b: end,
                    source: PolygonEdgeSource {
                        operand,
                        contour,
                        edge,
                        parameters: [0., 1.],
                    },
                    cuts: vec![(0., start), (1., end)],
                });
            }
        }
    }
    // 原边几何在分割中不变，切点/来源另存；同一索引供求交、材料射线与种子净空复用。
    let index = EdgeIndex::new(edges.iter().map(|e| (e.a, e.b)))?;
    split::run(&mut edges, &index, work)?;
    let (nodes, atoms) = atoms::build(&edges, work)?;
    drop(index);
    let selected = selection::select(&nodes, atoms, operation, work)?;
    let mut result = boundary::assemble(&nodes, selected, work)?;
    for region in &mut result.regions {
        for ring in core::iter::once(&mut region.outer).chain(&mut region.holes) {
            for point in &mut ring.polygon.vertices {
                *point += origin;
                if !point.x.is_finite() || !point.y.is_finite() {
                    return Err(PolygonError::NumericResolution);
                }
            }
        }
    }
    result.work_units = work.count;
    Ok(result)
}
/// 正规化一组闭合轮廓，按subject_fill消解自交/重合，输出净材料边界。
pub fn normalize_polygons(
    rings: &[Polygon2<f64>],
    options: PolygonOptions,
) -> Result<PolygonSet, PolygonError> {
    polygon_boolean(rings, &[], BooleanOp::Union, options)
}
