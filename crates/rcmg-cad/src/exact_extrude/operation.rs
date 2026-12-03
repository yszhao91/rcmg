//! 原精确拉伸事务与最终拓扑验证；公开入口和默认数值合同不变。
use super::{
    loop_build::{ExtrudeLoopBuildRequest, build_loop},
    types::*,
};
use alloc::{collections::BTreeSet, vec::Vec};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepTopology, ExactBRepValidationOptions, FaceOrientation, SurfaceGeometry, validate_exact_brep,
};
/// 将共面精确区域沿非零向量拉伸为一个或多个封闭实体。
pub fn extrude_exact_regions(
    regions: &[ExactProfileRegion],
    plane_origin: XYZ<f32>,
    plane_u: XYZ<f32>,
    plane_v: XYZ<f32>,
    extrusion: XYZ<f32>,
    tolerance: f32,
) -> Result<ExactExtrudeResult, &'static str> {
    extrude_exact_regions_with_boundary::<rcmg_mesh::MetricBoundary>(
        regions,
        plane_origin,
        plane_u,
        plane_v,
        extrusion,
        tolerance,
    )
}

pub(crate) fn extrude_exact_regions_with_boundary<P: rcmg_mesh::PolygonBoundaryPolicy>(
    regions: &[ExactProfileRegion],
    plane_origin: XYZ<f32>,
    plane_u: XYZ<f32>,
    plane_v: XYZ<f32>,
    extrusion: XYZ<f32>,
    tolerance: f32,
) -> Result<ExactExtrudeResult, &'static str> {
    if regions.is_empty() {
        return Err("精确拉伸至少需要一个区域");
    }
    if !tolerance.is_finite() || tolerance <= 0.0 || extrusion.length() <= tolerance {
        return Err("精确拉伸向量或容差无效");
    }
    let u = unit(plane_u).ok_or("精确拉伸平面 U 轴退化")?;
    let v = unit(plane_v).ok_or("精确拉伸平面 V 轴退化")?;
    let extrusion_orientation = u.cross(v).dot(extrusion);
    if extrusion_orientation.abs() <= tolerance {
        return Err("精确拉伸向量不得与草图平面共面");
    }
    // 轮廓绕向以调用方传入的草图坐标架为准，禁止通过交换 U/V 轴隐式改写参数域。
    // 负向拉伸只反转生成面的方向，否则盖板、侧壁和原始轮廓会采用互相冲突的绕序。
    let reverse_extrusion_faces = extrusion_orientation < 0.0;
    let mut topology = BRepTopology::new();
    let mut edge_provenance = Vec::new();
    let mut loop_provenance = Vec::new();
    let mut region_provenance = Vec::new();
    for region in regions {
        let mut loops = Vec::new();
        loops.push(build_loop::<P>(
            &mut topology,
            ExtrudeLoopBuildRequest {
                profile: &region.outer,
                is_outer: true,
                plane_origin,
                plane_u: u,
                plane_v: v,
                extrusion,
                reverse_extrusion_faces,
                tolerance,
            },
            &mut edge_provenance,
            &mut loop_provenance,
        )?);
        for hole in &region.holes {
            loops.push(build_loop::<P>(
                &mut topology,
                ExtrudeLoopBuildRequest {
                    profile: hole,
                    is_outer: false,
                    plane_origin,
                    plane_u: u,
                    plane_v: v,
                    extrusion,
                    reverse_extrusion_faces,
                    tolerance,
                },
                &mut edge_provenance,
                &mut loop_provenance,
            )?);
        }
        let base_face = topology.add_face(
            SurfaceGeometry::Plane(PlaneSurface::new(plane_origin, u, v)),
            loops[0].0,
        );
        let top_face = topology.add_face(
            SurfaceGeometry::Plane(PlaneSurface::new(plane_origin + extrusion, u, v)),
            loops[0].1,
        );
        if reverse_extrusion_faces {
            topology.faces[top_face.0].orientation = FaceOrientation::Reversed;
        } else {
            topology.faces[base_face.0].orientation = FaceOrientation::Reversed;
        }
        for &(base_loop, top_loop) in loops.iter().skip(1) {
            topology.faces[base_face.0].add_inner_loop(base_loop);
            topology.faces[top_face.0].add_inner_loop(top_loop);
        }
        crate::exact_planar_pcurve::populate_planar_face_pcurves_with_boundary::<P>(
            &mut topology,
            base_face,
            plane_origin,
            u,
            v,
            tolerance,
        )
        .map_err(|_| "精确拉伸底面 p-curve 生成失败")?;
        crate::exact_planar_pcurve::populate_planar_face_pcurves_with_boundary::<P>(
            &mut topology,
            top_face,
            plane_origin + extrusion,
            u,
            v,
            tolerance,
        )
        .map_err(|_| "精确拉伸顶面 p-curve 生成失败")?;
        let shell = topology.add_shell(true);
        topology.shells[shell.0].add_face(base_face);
        topology.shells[shell.0].add_face(top_face);
        let side_start = region_edge_start(&edge_provenance, region);
        // 多个原Arc裁剪段可对应同一周期侧Face；壳只拥有每个真实Face一次。
        let sides = edge_provenance
            .iter()
            .skip(side_start)
            .map(|row| row.side_face)
            .collect::<BTreeSet<_>>();
        for side in sides {
            topology.shells[shell.0].add_face(side);
        }
        let solid_index = topology.add_solid(shell);
        region_provenance.push(ExtrudedRegionProvenance {
            source_name: region.source_name.clone(),
            base_face,
            top_face,
            shell,
            solid_index,
        });
    }
    topology
        .validate()
        .map_err(|_| "精确拉伸结果拓扑引用无效")?;
    let validation = validate_exact_brep(
        &topology,
        ExactBRepValidationOptions {
            parameter_tolerance: tolerance,
            reject_orphans: true,
            ..ExactBRepValidationOptions::default()
        },
    );
    if !validation.is_valid() {
        return Err("精确拉伸结果不满足闭合可定向二流形契约");
    }
    Ok(ExactExtrudeResult {
        topology,
        edges: edge_provenance,
        loops: loop_provenance,
        regions: region_provenance,
    })
}

fn region_edge_start(provenance: &[ExtrudedEdgeProvenance], region: &ExactProfileRegion) -> usize {
    provenance.len().saturating_sub(
        region.outer.edges.len()
            + region
                .holes
                .iter()
                .map(|value| value.edges.len())
                .sum::<usize>(),
    )
}
fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length > 1.0e-8).then(|| value / length)
}
