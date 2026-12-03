//! 原解析识别器证明Line拉伸为Plane后重建原p-curve，不改变三维几何。
use super::DirectBodySourceError as Error;
use rcmg_topo::{BRepTopology, FaceId, SurfaceGeometry};

pub(super) fn planes(topology: &mut BRepTopology, tolerance: f32) -> Result<(), Error> {
    family(topology, tolerance, false)
}
/// 原识别器仍唯一规范化Line侧壁；解析圆弧侧壁保持真实CurveExtrusion。
pub(super) fn family(
    topology: &mut BRepTopology,
    tolerance: f32,
    analytic: bool,
) -> Result<(), Error> {
    family_with_boundary::<rcmg_mesh::MetricBoundary>(topology, tolerance, analytic)
}

/// 获证工作域沿用同一边界策略，侧壁转Plane时不能回退到世界长度裁剪native参数。
pub(super) fn family_with_boundary<P: rcmg_mesh::PolygonBoundaryPolicy>(
    topology: &mut BRepTopology,
    tolerance: f32,
    analytic: bool,
) -> Result<(), Error> {
    if analytic {
        canonical_circles(topology)?;
    }
    for index in 0..topology.faces.len() {
        if matches!(topology.faces[index].surface, SurfaceGeometry::Plane(_)) {
            continue;
        }
        if analytic
            && matches!(
                &topology.faces[index].surface,
                SurfaceGeometry::CurveExtrusion {
                    profile: rcmg_topo::CurveGeometry::CircularArc { .. },
                    ..
                }
            )
        {
            continue;
        }
        let Some(SurfaceGeometry::Plane(plane)) =
            crate::exact_exchange_surface::canonical_exchange_surface(
                &topology.faces[index].surface,
            )
        else {
            return Err(Error::UnsupportedGeometry("不能证明为Plane的曲面"));
        };
        let face_id = FaceId(index);
        topology.faces[index].surface = SurfaceGeometry::Plane(plane);
        topology.pcurves.retain(|curve| curve.face_id != face_id);
        crate::exact_planar_pcurve::populate_planar_face_pcurves_with_boundary::<P>(
            topology,
            face_id,
            plane.origin,
            plane.u_axis,
            plane.v_axis,
            tolerance,
        )
        .map_err(Error::PlanarCoordinates)?;
    }
    if analytic {
        // 布尔保留的UV可能是端点拟合；原解析作者要求整条Arc采用唯一Plane投影。
        // 单次遍历原出现槽，仅替换曲线值，不重建环/边或改变native裁剪与身份。
        for pcurve in &mut topology.pcurves {
            let face = topology
                .faces
                .get(pcurve.face_id.0)
                .ok_or(Error::InvalidTopology("圆弧重投影面引用越界"))?;
            let edge = topology
                .edges
                .get(pcurve.edge_id.0)
                .ok_or(Error::InvalidTopology("圆弧重投影边引用越界"))?;
            if let SurfaceGeometry::Plane(plane) = face.surface
                && matches!(edge.curve, rcmg_topo::CurveGeometry::CircularArc { .. })
            {
                pcurve.curve = crate::exact_planar_pcurve::project_planar_curve(
                    &edge.curve,
                    edge.parameter_range,
                    plane,
                    tolerance,
                )
                .map_err(Error::PlanarCoordinates)?;
            } else if pcurve.parameter_range == edge.parameter_range
                && matches!(edge.curve, rcmg_topo::CurveGeometry::CircularArc { .. })
                && let Some(surface) =
                    crate::exact_intersection_trim::FaceParameterization::from_geometry(
                        &face.surface,
                    )
                && let Some(exact) = crate::exact_intersection_pcurve::exact_extrusion_circle(
                    &edge.curve,
                    edge.parameter_range,
                    surface,
                    tolerance,
                )
            {
                // 布尔端点锚定可改变UV表示；只由原whole系数/IntervalWithin证明恢复u=t。
                // 不拟合AdaptivePolyline、不接九样本入口；未知/Line/非同系数保持原准入错误。
                pcurve.curve = exact;
            }
        }
    }
    Ok(())
}

/// v3支撑声明统一0..TAU，实际边裁剪仍只由parameter_range及面域拥有。
/// 原CurveGeometry求值/Plane投影均不读取声明角；先完整只读验证后才更改声明。
fn canonical_circles(topology: &mut BRepTopology) -> Result<(), Error> {
    use rcmg_topo::CurveGeometry;
    let covered = |curve: &CurveGeometry, range: (f32, f32)| -> Result<(), Error> {
        let CurveGeometry::CircularArc {
            start_angle,
            end_angle,
            ..
        } = curve
        else {
            return Ok(());
        };
        if ![range.0, range.1, *start_angle, *end_angle]
            .into_iter()
            .all(f32::is_finite)
            || range.0 >= range.1
            || *start_angle >= *end_angle
            || range.0 < *start_angle
            || range.1 > *end_angle
            || range.0 < 0.
            || range.1 > core::f32::consts::TAU
            || rcmg_topo::analytic_curve_bounds(curve, range).is_none()
        {
            return Err(Error::UnsupportedGeometry(
                "圆弧原生裁剪不被原声明及v3完整支撑覆盖",
            ));
        }
        Ok(())
    };
    for edge in &topology.edges {
        covered(&edge.curve, edge.parameter_range)?;
    }
    for face in &topology.faces {
        if let SurfaceGeometry::CurveExtrusion { profile, .. } = &face.surface
            && let CurveGeometry::CircularArc {
                start_angle,
                end_angle,
                ..
            } = profile
        {
            covered(profile, (*start_angle, *end_angle))?;
        }
    }
    for p in &topology.pcurves {
        let face = topology
            .faces
            .get(p.face_id.0)
            .ok_or(Error::InvalidTopology("圆规范化面引用越界"))?;
        let edge = topology
            .edges
            .get(p.edge_id.0)
            .ok_or(Error::InvalidTopology("圆规范化边引用越界"))?;
        if let SurfaceGeometry::CurveExtrusion { profile, .. } = &face.surface
            && matches!(edge.curve, CurveGeometry::CircularArc { .. })
        {
            covered(profile, edge.parameter_range)?;
        }
    }
    let normalize = |curve: &mut CurveGeometry| {
        if let CurveGeometry::CircularArc {
            start_angle,
            end_angle,
            ..
        } = curve
        {
            *start_angle = 0.;
            *end_angle = core::f32::consts::TAU;
        }
    };
    for edge in &mut topology.edges {
        normalize(&mut edge.curve);
    }
    for face in &mut topology.faces {
        if let SurfaceGeometry::CurveExtrusion { profile, .. } = &mut face.surface {
            normalize(profile);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
