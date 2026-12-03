//! Plane仅在ArcExtrusion的原native极界上相交时，影响才全由原边界成员/同Split覆盖。
use super::super::*;
use super::members::Members;
use alloc::vec::Vec;
use rcmg_scalar::Expansion64 as Exact;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{BRepPCurve, CurveGeometry, ParametricCurve2D, SurfaceGeometry};

pub(super) fn boundary_only(
    decoded: &DecodedDirectBody,
    face: FaceId,
    plane: PlaneSurface<f32>,
    members: &Members,
    curves: &[&BRepPCurve],
) -> Result<bool, Error> {
    let t = &decoded.topology;
    let SurfaceGeometry::CurveExtrusion {
        profile:
            CurveGeometry::CircularArc {
                center,
                normal,
                reference_direction,
                ..
            },
        direction,
    } = &t.faces[face.0].surface
    else {
        return Ok(false);
    };
    let (x, y) = rcmg_topo::tessellation::circular_arc_axes(*normal, *reference_direction);
    let zero = XYZ::new(0., 0., 0.);
    if !super::super::native_uv::same_support(
        PlaneSurface {
            origin: zero,
            u_axis: x,
            v_axis: y,
        },
        PlaneSurface {
            origin: zero,
            u_axis: plane.u_axis,
            v_axis: plane.v_axis,
        },
    )? {
        return Ok(false);
    }
    let mut levels = Vec::new();
    for p in curves {
        if !matches!(
            t.edges[p.edge_id.0].curve,
            CurveGeometry::CircularArc { .. }
        ) {
            continue;
        }
        let ParametricCurve2D::Line { origin, direction } = p.curve else {
            return Ok(false);
        };
        if direction[1] == 0. && members.edges.contains(&p.edge_id) && !levels.contains(&origin[1])
        {
            levels.push(origin[1]);
        }
    }
    for level in levels {
        if !rcmg_geometry::plane_frame_relation::affine_point_on_plane_support_f32(
            [plane.origin, plane.u_axis, plane.v_axis],
            *center,
            *direction,
            level,
        )
        .map_err(|_| Error::UncertifiedPlaneGroup)?
        {
            continue;
        }
        let mut all_positive = true;
        let mut all_negative = true;
        let mut boundary_covered = true;
        for p in curves {
            let ParametricCurve2D::Line { origin, direction } = p.curve else {
                return Ok(false);
            };
            for native in [p.parameter_range.0, p.parameter_range.1] {
                // 只投影原native线性系数；符号/乘加仍在唯一Scalar Expansion Owner。
                // f32二次积界[-298,259]，不把RN值与level比较当真实极界证明。
                let sign = exact(origin[1])
                    .add(&exact(direction[1]).mul(&exact(native)))
                    .sub(&exact(level))
                    .sign();
                all_positive &= sign >= 0;
                all_negative &= sign <= 0;
            }
            if direction[1] == 0. && origin[1] == level && !members.edges.contains(&p.edge_id) {
                boundary_covered = false;
            }
        }
        if boundary_covered && (all_positive || all_negative) {
            return Ok(true);
        }
    }
    Ok(false)
}
fn exact(v: f32) -> Exact {
    Exact::scalar(f64::from(v))
}
