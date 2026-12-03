//! 原精确区域填充适配；多边形与解析圆共享同一Plane/pcurve恢复正文。
use super::{
    DirectBodyPlane, DirectBodySource, DirectBodySourceError as Error, PlanarFaceRequest, profile,
    validate,
};
use alloc::string::String;

/// 凹外环及孔环沿原Line/v2严格入口；不暗中升级既有来源版本。
pub fn create_planar_face(
    request: PlanarFaceRequest<'_>,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodySource, Error> {
    let region = profile::requested(&request)?;
    let topology = fill(&region, request.plane, request.tolerance)?;
    DirectBodySource::from_brep(&topology, request.tolerance, allocator)
}

/// 唯一直接作者填充适配，解析/折线轮廓只提供原ExactProfileRegion。
pub(super) fn fill(
    region: &crate::ExactProfileRegion,
    native: DirectBodyPlane,
    tolerance: f32,
) -> Result<rcmg_topo::BRepTopology, Error> {
    let mut result = crate::exact_planar_surface::fill_exact_planar_regions(
        core::slice::from_ref(region),
        validate::xyz(native.origin),
        validate::xyz(native.u_axis),
        validate::xyz(native.v_axis),
        tolerance,
    )
    .map_err(Error::Kernel)?;
    // 原fill内核为其新面选择正交坐标架。直接作者显式声明native UV时，
    // 在同一几何平面恢复原参数架，并由唯一公共投影器重建pcurve，不改变任何端点。
    let plane = rcmg_surface::PlaneSurface {
        origin: validate::xyz(native.origin),
        u_axis: validate::xyz(native.u_axis),
        v_axis: validate::xyz(native.v_axis),
    };
    result.topology.pcurves.clear();
    for index in 0..result.topology.faces.len() {
        let face = rcmg_topo::FaceId(index);
        result.topology.faces[index].surface = rcmg_topo::SurfaceGeometry::Plane(plane);
        crate::populate_planar_face_pcurves(
            &mut result.topology,
            face,
            plane.origin,
            plane.u_axis,
            plane.v_axis,
            tolerance,
        )
        .map_err(Error::PlanarCoordinates)?;
    }
    Ok(result.topology)
}
