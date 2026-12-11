//! 曲面网格化调度与统一质量边界。

extern crate alloc;
use alloc::vec::Vec;
use core::convert::Infallible;

mod alignment;
use alignment::align_to_effective_outer_boundary;

use super::{
    TessellatedBRep, TessellatedTriangleEdgeSource, TessellationError, TessellationOptions,
    analytic, curve, loft, nurbs, offset, plane, polygon, quality, revolution, sweep, triangular,
    work::{self, TessellationWorkError},
};
use crate::{BRepTopology, FaceId, FaceOrientation, SurfaceGeometry};
use rcmg_core::XYZ;
use rcmg_mesh::{MetricBoundary, PolygonBoundaryPolicy};

/// 将精确 B-Rep 网格化，兼容入口复用受控入口的同一实现。
pub fn tessellate_brep(
    brep: &BRepTopology,
    options: TessellationOptions,
) -> Result<TessellatedBRep, TessellationError> {
    work::without_stop(tessellate_brep_with_work(brep, options, &mut |_| {
        Ok::<(), Infallible>(())
    }))
}

/// 跨整份 B-Rep 借用同一工作检查点，不在各面重置调用方状态。
///
/// Plane 的节点扫描、曲线递归采样、点转存/投影与多边形内核含深层检查点。
/// NURBS 矩形网格也含内部检查；其余曲面只在面前后检查。
/// 排序等整体操作、质量清理、边界对齐没有内部检查。
/// 工作单位不是时间、内存或全部操作的上界，也不提供硬期限保证。
pub fn tessellate_brep_with_work<E>(
    brep: &BRepTopology,
    options: TessellationOptions,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<TessellatedBRep, TessellationWorkError<E>> {
    tessellate_brep_with_work_and_boundary::<MetricBoundary, E>(brep, options, work)
}

/// 已完整验证的全Line/Plane拓扑可显式保留真实存储端点；默认入口仍为Metric。
/// 本接口不重写曲线或原生参数，不能用来授予任意Arc/NURBS来源资格。
pub fn tessellate_brep_with_boundary<P: PolygonBoundaryPolicy>(
    brep: &BRepTopology,
    options: TessellationOptions,
) -> Result<TessellatedBRep, TessellationError> {
    work::without_stop(tessellate_brep_with_work_and_boundary::<P, _>(
        brep,
        options,
        &mut |_| Ok::<(), Infallible>(()),
    ))
}

/// 同一受控正文的静态边界选择；Metric原账本不变，严格Line按原端口访问收费。
pub fn tessellate_brep_with_work_and_boundary<P: PolygonBoundaryPolicy, E>(
    brep: &BRepTopology,
    options: TessellationOptions,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<TessellatedBRep, TessellationWorkError<E>> {
    validate_options(options)?;
    if P::CERTIFIED_F32 {
        for edge in &brep.edges {
            work::charge(work, None, 1)?;
            if !matches!(edge.curve, crate::CurveGeometry::Line { .. }) {
                return Err(TessellationError::UnsupportedSurface(
                    "严格存储边界仅接受完整Line/Plane拓扑",
                )
                .into());
            }
        }
        for face in &brep.faces {
            work::charge(work, Some(face.id), 1)?;
            if !matches!(face.surface, SurfaceGeometry::Plane(_)) {
                return Err(TessellationError::UnsupportedSurface(
                    "严格存储边界仅接受完整Line/Plane拓扑",
                )
                .into());
            }
        }
    }
    let mut output = TessellatedBRep::default();
    for index in 0..brep.faces.len() {
        let face_id = FaceId(index);
        let triangles =
            tessellate_face_with_work_and_boundary::<P, E>(brep, face_id, options, work)
                .map_err(|error| error.brep_face(face_id))?;
        for triangle in triangles {
            let offset = output.vertices.len();
            output.vertices.extend(triangle.vertices);
            output.triangles.push([offset, offset + 1, offset + 2]);
            output.triangle_faces.push(face_id);
            let triangle_index = output.triangles.len() - 1;
            for side in 0..3 {
                if let Some(edge_id) = triangle.edge_source(side) {
                    output
                        .triangle_edge_sources
                        .push(TessellatedTriangleEdgeSource {
                            triangle_index,
                            side: side as u8,
                            edge_id,
                        });
                }
            }
        }
    }
    Ok(output)
}

/// 将精确面离散；零面积参数缝片不进入显示/拾取，整片退化仍报错。
pub fn tessellate_face(
    brep: &BRepTopology,
    face_id: FaceId,
    options: TessellationOptions,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationError> {
    work::without_stop(tessellate_face_with_work(
        brep,
        face_id,
        options,
        &mut |_| Ok::<(), Infallible>(()),
    ))
}

/// 保留所有原曲面族与容差，仅借用调用方协作停止检查点。
///
/// Plane 曲线/polygon 与 NURBS 矩形网格借同一回调；限度同整份 B-Rep 入口。
pub fn tessellate_face_with_work<E>(
    brep: &BRepTopology,
    face_id: FaceId,
    options: TessellationOptions,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationWorkError<E>> {
    Ok(
        tessellate_face_with_work_and_boundary::<MetricBoundary, E>(brep, face_id, options, work)?
            .into_iter()
            .map(|triangle| triangle.vertices)
            .collect(),
    )
}

fn tessellate_face_with_work_and_boundary<P: PolygonBoundaryPolicy, E>(
    brep: &BRepTopology,
    face_id: FaceId,
    options: TessellationOptions,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<polygon::SourceTriangle>, TessellationWorkError<E>> {
    let _trace = rcmg_core::diagnostics::stage("topo-face-total");
    validate_options(options)?;
    let face = brep
        .get_face(face_id)
        .ok_or(TessellationError::InvalidTopology("面不存在"))?;
    rcmg_core::diagnostics::data(format_args!(
        "topo-face id={} holes={} planar={}",
        face_id.0,
        face.inner_loops.len(),
        matches!(face.surface, SurfaceGeometry::Plane(_)),
    ));
    work::charge(work, Some(face_id), 1)?;
    let generation_trace = rcmg_core::diagnostics::stage("topo-face-generation");
    let triangles = match &face.surface {
        SurfaceGeometry::Plane(surface) => {
            plane::tessellate_with_boundary_and_sources::<P, E>(brep, face, surface, options, work)
                .map_err(|error| error.stopped_in_face(face_id))?
        }
        SurfaceGeometry::Offset { base, distance } => {
            plain_sources(offset::tessellate(brep, face_id, base, *distance, options)?)
        }
        SurfaceGeometry::Nurbs(surface) => {
            plain_sources(nurbs::tessellate(brep, face_id, surface, options, work)?)
        }
        SurfaceGeometry::RationalTriangularBezier(surface) => {
            plain_sources(triangular::tessellate(brep, face_id, surface, options)?)
        }
        SurfaceGeometry::Cylinder(_)
        | SurfaceGeometry::Sphere(_)
        | SurfaceGeometry::Cone(_)
        | SurfaceGeometry::Torus(_)
        | SurfaceGeometry::Revolution(_)
        | SurfaceGeometry::Loft(_)
        | SurfaceGeometry::Extrusion(_)
        | SurfaceGeometry::Ruled(_) => {
            plain_sources(analytic::tessellate(brep, face_id, &face.surface, options)?)
        }
        SurfaceGeometry::CurveExtrusion { .. } => {
            plain_sources(analytic::tessellate(brep, face_id, &face.surface, options)?)
        }
        SurfaceGeometry::CurveRevolution {
            profile,
            profile_parameter_range,
            axis_origin,
            axis_direction,
            start_angle,
            end_angle,
        } => plain_sources(revolution::tessellate(
            profile,
            *profile_parameter_range,
            *axis_origin,
            *axis_direction,
            *start_angle,
            *end_angle,
            options,
        )?),
        SurfaceGeometry::CurveSweep {
            profile,
            profile_parameter_range,
            law,
        } => plain_sources(sweep::tessellate(
            profile,
            *profile_parameter_range,
            law,
            options,
        )?),
        SurfaceGeometry::CurveLoft {
            sections,
            section_parameter_ranges,
            section_parameters,
            closed,
            ruled,
            start_condition,
            end_condition,
        } => {
            let context = loft::LoftEvaluationContext::new(
                sections,
                section_parameter_ranges,
                section_parameters,
                *closed,
                *ruled,
                *start_condition,
                *end_condition,
            );
            plain_sources(loft::tessellate(&context, options)?)
        }
    };
    drop(generation_trace);
    let quality_trace = rcmg_core::diagnostics::stage("topo-face-quality");
    let mut triangles = quality::clean_with_sources(triangles)?;
    drop(quality_trace);
    if face.orientation == FaceOrientation::Reversed {
        for triangle in &mut triangles {
            triangle.reverse_winding();
        }
    }
    if !P::CERTIFIED_F32 && !matches!(face.surface, SurfaceGeometry::Plane(_)) {
        let _trace = rcmg_core::diagnostics::stage("topo-face-alignment");
        let mut positions = triangles
            .iter()
            .map(|triangle| triangle.vertices)
            .collect::<Vec<_>>();
        let reversed = align_to_effective_outer_boundary(
            brep,
            face_id,
            face.orientation,
            &mut positions,
            options,
        )?;
        if reversed {
            for triangle in &mut triangles {
                triangle.reverse_winding();
            }
        }
        for (triangle, vertices) in triangles.iter_mut().zip(positions) {
            triangle.vertices = vertices;
        }
    }
    work::charge(work, Some(face_id), 1)?;
    Ok(triangles)
}

fn plain_sources(triangles: Vec<[XYZ<f32>; 3]>) -> Vec<polygon::SourceTriangle> {
    triangles
        .into_iter()
        .map(polygon::SourceTriangle::plain)
        .collect()
}

fn validate_options(options: TessellationOptions) -> Result<(), TessellationError> {
    if !options.chord_tolerance.is_finite() || options.chord_tolerance <= 0.0 {
        return Err(TessellationError::InvalidTopology("弦高容差必须为正有限数"));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
