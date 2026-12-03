//! 有限外拉的保守宽相；只跳过整面与本笔完整扫掠确证分离的来源面。
use super::Error;
use crate::exact_face_bounds::face_bounds;
use rcmg_core::XYZ;
use rcmg_geometry::AABB;
use rcmg_topo::{BRepFace, BRepTopology, CurveGeometry, FaceId, SurfaceGeometry};

/// 本片只消费已通过原结构/面域审核的Line/Plane壳及原ExactExtrude闭工具。
/// 包围盒相交/未知不授权相交修改，仍走原支撑半空间门；孔、凹域也只作保守宽相。
pub(super) fn certify(
    source: &BRepTopology,
    selected: FaceId,
    tool: &BRepTopology,
    tolerance: f32,
    signed: impl Fn(XYZ<f32>) -> f64,
) -> Result<(), Error> {
    certify_impl(source, selected, tool, tolerance, signed, |_| false)
}
/// 仅已完整相反覆盖的具体原Face可由同一次Plan授权；不接外部任意skip集合。
pub(super) fn certify_repartition(
    source: &BRepTopology,
    selected: FaceId,
    tool: &BRepTopology,
    tolerance: f32,
    signed: impl Fn(XYZ<f32>) -> f64,
    plan: &super::super::repartition::Plan,
) -> Result<(), Error> {
    certify_impl(source, selected, tool, tolerance, signed, |face| {
        plan.affected().contains(&face)
    })
}
/// 只在完整Frame分组后提前检查组外面；候选组不是已获准抵消的Face集合。
/// 本返回值只作拒绝前置，最终仍须certify_repartition消费完整Plan。
pub(super) fn reject_unpartitioned_obstacles(
    source: &BRepTopology,
    selected: FaceId,
    tool: &BRepTopology,
    tolerance: f32,
    signed: impl Fn(XYZ<f32>) -> f64,
    groups: &super::super::repartition::FaceGroups,
) -> Result<(), Error> {
    certify_impl(source, selected, tool, tolerance, signed, |face| {
        groups.contains(face)
    })
}
fn certify_impl(
    source: &BRepTopology,
    selected: FaceId,
    tool: &BRepTopology,
    tolerance: f32,
    signed: impl Fn(XYZ<f32>) -> f64,
    exempt: impl Fn(FaceId) -> bool,
) -> Result<(), Error> {
    let sweep = whole_bounds(tool, tolerance);
    for face in &source.faces {
        if exempt(face.id) {
            continue;
        }
        if face.id != selected
            && sweep
                .zip(planar_bounds(source, face, tolerance))
                .is_some_and(|(a, b)| !a.intersects(&b))
        {
            continue;
        }
        for id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
            let ring = source
                .loops
                .get(id.0)
                .ok_or(Error::InvalidTopology("来源环无效"))?;
            for occurrence in &ring.edges {
                let edge = source
                    .edges
                    .get(occurrence.edge_id.0)
                    .ok_or(Error::InvalidTopology("来源边无效"))?;
                for id in [edge.start_vertex, edge.end_vertex] {
                    let point = source
                        .vertices
                        .get(id.0)
                        .ok_or(Error::InvalidTopology("来源端点无效"))?
                        .point;
                    let distance = signed(point);
                    if !distance.is_finite() || distance > f64::from(tolerance) {
                        return Err(Error::OpenShellPullUnsupported(
                            "扫掠相关原表面未完全位于选面背侧；相交/裁剪尚未认证",
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

fn whole_bounds(topology: &BRepTopology, tolerance: f32) -> Option<AABB> {
    let mut faces = topology.faces.iter();
    let mut bounds = planar_bounds(topology, faces.next()?, tolerance)?;
    for face in faces {
        bounds = bounds.union(&planar_bounds(topology, face, tolerance)?);
    }
    Some(bounds)
}

fn planar_bounds(topology: &BRepTopology, face: &BRepFace, tolerance: f32) -> Option<AABB> {
    if !matches!(face.surface, SurfaceGeometry::Plane(_)) {
        return None;
    }
    for id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
        for occurrence in &topology.loops.get(id.0)?.edges {
            if !matches!(
                topology.edges.get(occurrence.edge_id.0)?.curve,
                CurveGeometry::Line { .. }
            ) {
                return None;
            }
        }
    }
    // 真实有限Line边界的凸包包住整个平面域；孔不能扩大此域。
    // 原native区间和曲线求值由公共face_bounds负责，不用投影角点或仅拓扑Vertex包围。
    // 沿原解析宽相政策只扩来源容差，不更改作者精度、端点或持久几何。
    let bounds = face_bounds(topology, face.id)?.aabb().expand(tolerance);
    let points = [bounds.min, bounds.max];
    if points
        .iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite())
        || bounds.min.x > bounds.max.x
        || bounds.min.y > bounds.max.y
        || bounds.min.z > bounds.max.z
    {
        return None;
    }
    Some(bounds)
}

#[cfg(test)]
mod tests;
