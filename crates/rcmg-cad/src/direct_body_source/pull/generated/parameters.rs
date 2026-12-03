//! 原native/Surface投影Owner的薄适配；periodic双use保原u端口，不以world同点选0/TAU。
use super::*;
use crate::exact_intersection_trim::FaceParameterization;
use rcmg_topo::{BRepBoundaryOccurrence, CurveGeometry, ParametricCurve2D};

pub(super) fn mapped(
    topology: &BRepTopology,
    keep: FaceId,
    row: BRepBoundaryOccurrence,
    tolerance: f32,
) -> Result<Option<ParametricCurve2D>, Error> {
    let source = topology
        .pcurve(row.face, row.loop_id, row.edge_index)
        .ok_or(Error::InvalidTopology("周期合域缺原pcurve出现位置"))?;
    if source.edge_id != row.edge.edge_id {
        return Err(Error::InvalidTopology("周期合域pcurve引用不匹配"));
    }
    if row.face == keep {
        return Ok(Some(source.curve.clone()));
    }
    let edge = &topology.edges[row.edge.edge_id.0];
    let frame = FaceParameterization::from_geometry(&topology.faces[keep.0].surface)
        .ok_or(Error::UnsupportedGeometry("周期合域缺代表面原参数框"))?;
    if matches!(edge.curve, CurveGeometry::CircularArc { .. }) {
        let Some(curve) = crate::exact_intersection_pcurve::exact_extrusion_circle(
            &edge.curve,
            edge.parameter_range,
            frame,
            tolerance,
        ) else {
            return Ok(None);
        };
        return certified(topology, keep, row, curve, tolerance);
    }
    let ParametricCurve2D::Line { origin, direction } = &source.curve else {
        return Ok(None);
    };
    if !matches!(edge.curve, CurveGeometry::Line { .. }) || direction[0] != 0. {
        return Ok(None);
    }
    let projected = crate::exact_intersection_pcurve::projected_pcurve_parameterized(
        &edge.curve,
        edge.parameter_range,
        frame,
        crate::IntersectionMaterializeOptions {
            geometric_tolerance: tolerance,
            surface_tolerance: tolerance,
            ..Default::default()
        },
    );
    let mut curve = match projected {
        Ok(ParametricCurve2D::Line { origin, direction }) => {
            ParametricCurve2D::Line { origin, direction }
        }
        Ok(_) => return Ok(None),
        Err(
            crate::IntersectionMaterializeError::Projection
            | crate::IntersectionMaterializeError::ProjectionDiagnostic(_)
            | crate::IntersectionMaterializeError::SubdivisionLimit,
        ) => return Ok(None),
        Err(_) => return Err(Error::InvalidTopology("周期合域原生投影出现内部错误")),
    };
    if let ParametricCurve2D::Line {
        origin: mapped,
        direction,
    } = &mut curve
    {
        if direction[0] != 0. {
            return Ok(None);
        }
        // 同normal/ref/radius的原u系数完全相同；两世界端口不能把TAU occurrence折成0。
        mapped[0] = origin[0];
    }
    certified(topology, keep, row, curve, tolerance)
}

/// 可选规整的Ready前借原v3全部wall关系；不把投影器内部恢复预算当作者准入。
fn certified(
    topology: &BRepTopology,
    keep: FaceId,
    row: BRepBoundaryOccurrence,
    curve: ParametricCurve2D,
    tolerance: f32,
) -> Result<Option<ParametricCurve2D>, Error> {
    let rcmg_topo::SurfaceGeometry::CurveExtrusion { profile, direction } =
        &topology.faces[keep.0].surface
    else {
        return Err(Error::InvalidTopology("周期合域代表支撑类型改变"));
    };
    match crate::direct_body_source::analytic::certify_wall_geometry(
        &topology.edges[row.edge.edge_id.0],
        &curve,
        profile,
        *direction,
        tolerance,
    ) {
        Ok(()) => Ok(Some(curve)),
        // 仅本次构造行相对代表框的额外残差未获Within；原Source/Boolean门从未绕开。
        Err(Error::InvalidTopology("解析支撑/顶点/pcurve未获距离Within证书")) => {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}
