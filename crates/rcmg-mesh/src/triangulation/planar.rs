//! 原二维环规范化与装配；兼容入口和受控入口复用同一循环。

use alloc::vec::Vec;
use core::convert::Infallible;

use super::boundary::{self, MetricBoundary, PolygonBoundaryPolicy};
use super::bridge::bridge;
use super::bridge_numeric::BridgeNumericQualification;
use super::control::{PolygonWorkError, charge};
use super::{PlanarPolygonVertex, PolygonTriangulationError, PolygonTriangulationOptions};
use super::{ear_clipping, predicates::distance2};

/// 对二维外环和孔环确定性三角化，保持原payload与错误合同。
pub fn triangulate_planar_polygon<T: Clone>(
    outer: &[PlanarPolygonVertex<T>],
    holes: &[Vec<PlanarPolygonVertex<T>>],
    options: PolygonTriangulationOptions,
) -> Result<Vec<[T; 3]>, PolygonTriangulationError> {
    triangulate_planar_polygon_with_boundary::<MetricBoundary, _>(outer, holes, options)
}

/// 选择离散边界准入策略；简单多孔域复用原CDT，其他轮廓保留原孔桥/耳切。
/// 两种路径保留边界payload和材料域，不承诺CDT与耳切的三角序列相同。
pub fn triangulate_planar_polygon_with_boundary<P: PolygonBoundaryPolicy, T: Clone>(
    outer: &[PlanarPolygonVertex<T>],
    holes: &[Vec<PlanarPolygonVertex<T>>],
    options: PolygonTriangulationOptions,
) -> Result<Vec<[T; 3]>, PolygonTriangulationError> {
    match triangulate_planar_polygon_with_work_and_boundary::<P, _, _>(
        outer,
        holes,
        options,
        &mut |_| Ok::<(), Infallible>(()),
    ) {
        Ok(output) => Ok(output),
        Err(PolygonWorkError::Geometry(error)) => Err(error),
        Err(PolygonWorkError::Stopped(error)) => match error {},
    }
}

/// 在原二维内核的遍历、谓词批和复制前借用调用方工作检查点。
///
/// 回调成功代表该批获准执行，失败原样返回Stopped且不重试；调用方自己累计，
/// 本核不拥有或重置账本。amount是高层访问/谓词/搬移项，不是机器指令、字节或时间。
/// 原稳定孔排序只在前后检查，批内比较及隐藏分配不具备细粒度停止/计费保证；
/// 原绕数按已知边数预付。任意payload的Clone/Drop及原分配也不是可中断或fallible合同。
/// CDT资格走线按推进尝试收费；单次Spade插点/加约束内部的翻边与分配不可中断。
/// 本接口不为旧入口、三维投影、Topo或App自动提供总预算。
pub fn triangulate_planar_polygon_with_work<T: Clone, E>(
    outer: &[PlanarPolygonVertex<T>],
    holes: &[Vec<PlanarPolygonVertex<T>>],
    options: PolygonTriangulationOptions,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<[T; 3]>, PolygonWorkError<E>> {
    triangulate_planar_polygon_with_work_and_boundary::<MetricBoundary, _, _>(
        outer, holes, options, work,
    )
}

/// 同一规范化后按明确资格装配原CDT或孔桥；不适用保留输入和已经消耗的工作。
/// 不吞停止、容量、分配或已准入后的数值/内部错误；不因CDT失败无区别重跑耳切。
/// 严格f32策略在原逐点/边/面积检查点前收费，单次公共精确谓词内不另提供中断。
pub fn triangulate_planar_polygon_with_work_and_boundary<P: PolygonBoundaryPolicy, T: Clone, E>(
    outer: &[PlanarPolygonVertex<T>],
    holes: &[Vec<PlanarPolygonVertex<T>>],
    options: PolygonTriangulationOptions,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<[T; 3]>, PolygonWorkError<E>> {
    let _trace = rcmg_core::diagnostics::stage("mesh-polygon-total");
    let normalization_trace = rcmg_core::diagnostics::stage("mesh-polygon-normalization");
    charge(work, 1)?;
    validate_options(options)?;
    if outer.is_empty() {
        return Err(PolygonTriangulationError::EmptyOuterLoop.into());
    }
    let mut qualification = BridgeNumericQualification::default();
    let mut polygon = oriented::<P, _, _>(
        outer,
        true,
        options.distance_tolerance,
        &mut qualification,
        work,
    )?;
    charge(work, holes.len())?;
    let mut normalized_holes = holes
        .iter()
        .map(|hole| {
            oriented::<P, _, _>(
                hole,
                false,
                options.distance_tolerance,
                &mut qualification,
                work,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    qualification.include_bridge_copies(normalized_holes.len());
    // 此批保原排序、rightmost重扫和±0行为；参与项计数不是比较次数上界。
    charge(work, normalized_holes.len())?;
    normalized_holes.sort_by(|left, right| rightmost_x(right).total_cmp(&rightmost_x(left)));
    drop(normalization_trace);
    if rcmg_core::diagnostics::timing_enabled() {
        rcmg_core::diagnostics::data(format_args!(
            "mesh-polygon outer_vertices={} holes={} hole_vertices={}",
            polygon.len(),
            normalized_holes.len(),
            normalized_holes.iter().map(Vec::len).sum::<usize>(),
        ));
    }
    match super::cdt::try_triangulate(&polygon, &normalized_holes, work)? {
        super::cdt::CdtRoute::Accepted(triangles) => return Ok(triangles),
        super::cdt::CdtRoute::NotApplicable(reason) => {
            if rcmg_core::diagnostics::timing_enabled() {
                rcmg_core::diagnostics::data(format_args!(
                    "mesh-polygon-cdt not_applicable={reason:?}"
                ));
            }
        }
    }
    let bridges_trace = rcmg_core::diagnostics::stage("mesh-polygon-bridges");
    charge(work, 1)?;
    for index in 0..normalized_holes.len() {
        charge(work, 1)?;
        let hole = &normalized_holes[index];
        let pending_holes = &normalized_holes[index + 1..];
        polygon = bridge::<P, _, _>(
            polygon,
            hole,
            pending_holes,
            options.distance_tolerance,
            &qualification,
            work,
        )?;
    }
    drop(bridges_trace);
    let _trace = rcmg_core::diagnostics::stage("mesh-polygon-ear-clipping");
    ear_clipping::triangulate(&polygon, normalized_holes.is_empty(), work)
}

fn oriented<P: PolygonBoundaryPolicy, T: Clone, E>(
    source: &[PlanarPolygonVertex<T>],
    counter_clockwise: bool,
    tolerance: f64,
    qualification: &mut BridgeNumericQualification,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<PlanarPolygonVertex<T>>, PolygonWorkError<E>> {
    if source.len() < 3 {
        return Err(PolygonTriangulationError::DegenerateLoop.into());
    }
    qualification.observe_ring(source.len());
    for vertex in source {
        charge(work, 1)?;
        boundary::validate_point::<P>(vertex.point)?;
        qualification.observe_point(vertex.point);
    }
    for index in 0..source.len() {
        charge(work, 1)?;
        let a = source[index].point;
        let b = source[(index + 1) % source.len()].point;
        let degenerate = if P::CERTIFIED_F32 {
            boundary::edge_is_degenerate(a, b)?
        } else {
            distance2(a, b) <= tolerance * tolerance
        };
        if degenerate {
            return Err(PolygonTriangulationError::DegenerateLoop.into());
        }
    }
    charge(work, source.len())?;
    let positive = if P::CERTIFIED_F32 {
        let sign = boundary::represented_area_sign(source)?;
        if sign == 0 {
            return Err(PolygonTriangulationError::DegenerateLoop.into());
        }
        sign > 0
    } else {
        let area = signed_area(source);
        if area.abs() <= tolerance * tolerance {
            return Err(PolygonTriangulationError::DegenerateLoop.into());
        }
        area > 0.0
    };
    charge(work, source.len())?;
    let mut output = source.to_vec();
    if positive != counter_clockwise {
        charge(work, output.len())?;
        output.reverse();
    }
    Ok(output)
}

fn validate_options(options: PolygonTriangulationOptions) -> Result<(), PolygonTriangulationError> {
    if options.distance_tolerance.is_finite() && options.distance_tolerance > 0.0 {
        Ok(())
    } else {
        Err(PolygonTriangulationError::NonFiniteInput)
    }
}

fn rightmost_x<T>(vertices: &[PlanarPolygonVertex<T>]) -> f64 {
    vertices
        .iter()
        .map(|vertex| vertex.point[0])
        .fold(f64::NEG_INFINITY, f64::max)
}

fn signed_area<T>(vertices: &[PlanarPolygonVertex<T>]) -> f64 {
    (0..vertices.len())
        .map(|index| {
            let a = vertices[index].point;
            let b = vertices[(index + 1) % vertices.len()].point;
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        * 0.5
}
