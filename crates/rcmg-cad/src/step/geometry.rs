//! STEP 实体到精确曲线、曲面和 B-Rep 拓扑的语义映射。

use alloc::{string::ToString, vec::Vec};
use rcmg_core::{RcmgError, Result, XYZ};
use rcmg_curve::NurbsCurve;
use rcmg_surface::{
    ConicalSurface, CylindricalSurface, NurbsSurface, PlaneSurface, SphericalSurface,
    ToroidalSurface,
};

use super::{StepBrepImport, StepEntity, StepFile};

impl StepFile {
    /// Parse B-Rep topology from STEP entities
    pub fn parse_brep(&self) -> Result<crate::brep::BRepTopology> {
        crate::step_brep::parse_step_brep(self)
    }

    /// 解析 B-Rep 并保留 STEP 实体编号到拓扑元素的稳定来源映射。
    pub fn parse_brep_with_provenance(&self) -> Result<StepBrepImport> {
        crate::step_brep::parse_step_brep_with_provenance(self)
    }

    pub(crate) fn parse_surface_geometry(
        &self,
        surface_ref: i32,
    ) -> Result<crate::brep::SurfaceGeometry> {
        use crate::brep::SurfaceGeometry;

        match self.get_entity(surface_ref) {
            Some(StepEntity::Plane { position, .. }) => {
                let frame = crate::step_brep::axis_frame(self, *position)?;
                Ok(SurfaceGeometry::Plane(PlaneSurface::new(
                    frame.origin, frame.reference, frame.second,
                )))
            }
            Some(StepEntity::CylindricalSurface {
                position, radius, ..
            }) => {
                let frame = crate::step_brep::axis_frame(self, *position)?;
                Ok(SurfaceGeometry::Cylinder(CylindricalSurface::new(
                    frame.origin, frame.axis, *radius,
                )))
            }
            Some(StepEntity::SphericalSurface {
                position, radius, ..
            }) => {
                let origin = crate::step_brep::axis_frame(self, *position)?.origin;
                Ok(SurfaceGeometry::Sphere(SphericalSurface::new(
                    origin, *radius,
                )))
            }
            Some(StepEntity::ConicalSurface {
                position,
                radius,
                semi_angle,
                ..
            }) => {
                let frame = crate::step_brep::axis_frame(self, *position)?;
                let tangent = semi_angle.tan();
                if tangent.abs() <= 1.0e-8 || *radius < 0.0 {
                    return Err(RcmgError::ParseError("Invalid CONICAL_SURFACE dimensions".to_string()));
                }
                let apex = frame.origin - frame.axis * (*radius / tangent);
                Ok(SurfaceGeometry::Cone(ConicalSurface::new(
                    apex,
                    frame.axis,
                    *semi_angle,
                )))
            }
            Some(StepEntity::ToroidalSurface {
                position,
                major_radius,
                minor_radius,
                ..
            }) => {
                let frame = crate::step_brep::axis_frame(self, *position)?;
                Ok(SurfaceGeometry::Torus(ToroidalSurface::new(
                    frame.origin,
                    frame.axis,
                    *major_radius,
                    *minor_radius,
                )))
            }
            Some(StepEntity::BSplineSurface {
                u_degree, v_degree, control_points, u_knots, v_knots,
                u_multiplicities, v_multiplicities, ..
            }) => {
                let u_degree = usize::try_from(*u_degree)
                    .map_err(|_| RcmgError::ParseError("Invalid B-spline U degree".to_string()))?;
                let v_degree = usize::try_from(*v_degree)
                    .map_err(|_| RcmgError::ParseError("Invalid B-spline V degree".to_string()))?;
                let points = control_points.iter().map(|row| {
                    row.iter().map(|reference| self.get_point(*reference)).collect::<Result<Vec<_>>>()
                }).collect::<Result<Vec<_>>>()?;
                let columns = points.first().map(Vec::len).unwrap_or(0);
                let expanded_u = crate::step_brep::expand_step_knots(u_knots, u_multiplicities)?;
                let expanded_v = crate::step_brep::expand_step_knots(v_knots, v_multiplicities)?;
                if points.len() <= u_degree || columns <= v_degree
                    || columns == 0 || points.iter().any(|row| row.len() != columns)
                    || expanded_u.len() != points.len() + u_degree + 1
                    || expanded_v.len() != columns + v_degree + 1
                {
                    return Err(RcmgError::ParseError("Invalid B-spline surface layout".to_string()));
                }
                Ok(SurfaceGeometry::Nurbs(NurbsSurface::new(
                    points, expanded_u, expanded_v, u_degree, v_degree,
                )))
            }
            _ => Err(RcmgError::InvalidReference),
        }
    }

    pub(crate) fn parse_curve_geometry(
        &self,
        curve_ref: i32,
    ) -> Result<crate::brep::CurveGeometry> {
        use crate::brep::CurveGeometry;

        match self.get_entity(curve_ref) {
            Some(StepEntity::Line {
                point, direction, ..
            }) => {
                let start = self.get_point(*point)?;
                let dir_vec = self.get_vector(*direction)?;
                // 创建一个足够长的线段（使用方向向量的长度）
                let end = start + dir_vec;
                Ok(CurveGeometry::Line { start, end })
            }
            Some(StepEntity::Circle { axis, radius, .. }) => {
                let frame = crate::step_brep::axis_frame(self, *axis)?;
                Ok(CurveGeometry::CircularArc {
                    center: frame.origin,
                    normal: frame.axis,
                    reference_direction: frame.reference,
                    radius: *radius,
                    start_angle: 0.0,
                    end_angle: 2.0 * core::f32::consts::PI,
                })
            }
            Some(StepEntity::BSplineCurve {
                degree, control_points, knots, multiplicities, ..
            }) => {
                let degree = usize::try_from(*degree)
                    .map_err(|_| RcmgError::ParseError("Invalid B-spline degree".to_string()))?;
                let points = control_points.iter().map(|reference| self.get_point(*reference))
                    .collect::<Result<Vec<_>>>()?;
                let expanded = crate::step_brep::expand_step_knots(knots, multiplicities)?;
                if points.len() <= degree || expanded.len() != points.len() + degree + 1 {
                    return Err(RcmgError::ParseError("Invalid B-spline curve layout".to_string()));
                }
                let weights = alloc::vec![1.0; points.len()];
                Ok(CurveGeometry::Nurbs(NurbsCurve::new(points, weights, expanded, degree)))
            }
            _ => Err(RcmgError::InvalidReference),
        }
    }

    pub(crate) fn parse_vertex(&self, vertex_ref: i32) -> Result<XYZ<f32>> {
        match self.get_entity(vertex_ref) {
            Some(StepEntity::VertexPoint { point, .. }) => self.get_point(*point),
            _ => Err(RcmgError::InvalidReference),
        }
    }

    pub(crate) fn parse_face_bound_entity(
        &self,
        bound_ref: i32,
    ) -> Result<(Vec<i32>, bool, bool)> {
        match self.get_entity(bound_ref) {
            Some(StepEntity::FaceOuterBound { bound, orientation, .. }) => {
                let edges = self.parse_edge_loop_entity(*bound)?;
                Ok((edges, true, *orientation))
            }
            Some(StepEntity::FaceBound { bound, orientation, .. }) => {
                let edges = self.parse_edge_loop_entity(*bound)?;
                Ok((edges, false, *orientation))
            }
            _ => Err(RcmgError::InvalidReference),
        }
    }

    pub(crate) fn parse_edge_loop_entity(&self, loop_ref: i32) -> Result<Vec<i32>> {
        match self.get_entity(loop_ref) {
            Some(StepEntity::EdgeLoop { edges, .. }) => Ok(edges.clone()),
            _ => Err(RcmgError::InvalidReference),
        }
    }
}
