//! IGES 几何实体、列表顶点和共享边转换。

use alloc::format;

use rcmg_core::{Result, XYZ};
use rcmg_curve::NurbsCurve;
use rcmg_surface::{
    ConicalSurface, CylindricalSurface, NurbsSurface, PlaneSurface, SphericalSurface,
    ToroidalSurface,
};
use rcmg_topo::{CurveGeometry, EdgeId, SurfaceGeometry, VertexId};

use crate::iges::{IgesEdgeEntry, IgesEntity, IgesTransformation};

use super::{IgesBrepBuilder, IgesSubentityRef, parse_error, record_context};

impl IgesBrepBuilder<'_> {
    pub(super) fn vertex(
        &mut self,
        reference: IgesSubentityRef,
        inherited: IgesTransformation,
    ) -> Result<VertexId> {
        let transform = inherited.compose(self.file.entity_transformation(reference.entity)?);
        record_context(&mut self.vertex_contexts, reference, transform, "顶点")?;
        if let Some(id) = self.vertices.get(&reference) { return Ok(*id) }
        let Some(IgesEntity::VertexList { vertices, .. }) = self.file.get_entity(reference.entity) else {
            return Err(parse_error(format!("IGES D{} 不是 Type 502 顶点列表", reference.entity)));
        };
        let point = *vertices.get(reference.index.saturating_sub(1))
            .ok_or_else(|| parse_error(format!("IGES 顶点子索引越界: D{}[{}]", reference.entity, reference.index)))?;
        let point = transform.transform_point(point);
        let id = self.topology.add_vertex(point);
        self.vertices.insert(reference, id);
        Ok(id)
    }

    pub(super) fn edge(
        &mut self,
        reference: IgesSubentityRef,
        inherited: IgesTransformation,
    ) -> Result<EdgeId> {
        let transform = inherited.compose(self.file.entity_transformation(reference.entity)?);
        record_context(&mut self.edge_contexts, reference, transform, "边")?;
        if let Some(id) = self.edges.get(&reference) { return Ok(*id) }
        let Some(IgesEntity::EdgeList { edges, .. }) = self.file.get_entity(reference.entity) else {
            return Err(parse_error(format!("IGES D{} 不是 Type 504 边列表", reference.entity)));
        };
        let source = edges.get(reference.index.saturating_sub(1)).cloned()
            .ok_or_else(|| parse_error(format!("IGES 边子索引越界: D{}[{}]", reference.entity, reference.index)))?;
        let start_key = vertex_key(&source, true);
        let end_key = vertex_key(&source, false);
        let start_id = self.vertex(start_key, transform)?;
        let end_id = self.vertex(end_key, transform)?;
        let start = self.topology.vertices[start_id.0].point;
        let end = self.topology.vertices[end_id.0].point;
        let (curve, range) = self.curve(source.curve, start, end, transform)?;
        let id = self.topology.add_edge(start_id, end_id, curve, range);
        self.edges.insert(reference, id);
        Ok(id)
    }

    fn curve(
        &self,
        reference: i32,
        start: XYZ<f32>,
        end: XYZ<f32>,
        inherited: IgesTransformation,
    ) -> Result<(CurveGeometry, (f32, f32))> {
        let transform = inherited.compose(self.file.entity_transformation(reference)?);
        match self.file.get_entity(reference) {
            Some(IgesEntity::Line { start: curve_start, end: curve_end, .. }) => {
                let curve_start = transform.transform_point(*curve_start);
                let curve_end = transform.transform_point(*curve_end);
                if !(near(start, curve_start) && near(end, curve_end)
                    || near(start, curve_end) && near(end, curve_start))
                {
                    return Err(parse_error("IGES 直线端点与 Type 504 边不一致"));
                }
                Ok((CurveGeometry::Line { start, end }, (0.0, 1.0)))
            }
            Some(IgesEntity::CircularArc { center, start: curve_start, end: curve_end, .. }) => {
                let scale = similarity_scale(transform, reference, "圆弧")?;
                let center = transform.transform_point(*center);
                let curve_start = transform.transform_point(*curve_start);
                let curve_end = transform.transform_point(*curve_end);
                let radial = curve_start - center;
                let radius = radial.length();
                if radius <= 1.0e-12 { return Err(parse_error("IGES 圆弧半径退化")); }
                let reference_direction = radial / radius;
                let normal = transform.transform_normal(XYZ::new(0.0, 0.0, 1.0))?;
                let second = normal.cross(reference_direction);
                let mut angle = (curve_end - center).dot(second)
                    .atan2((curve_end - center).dot(reference_direction));
                if angle <= 0.0 { angle += core::f32::consts::TAU; }
                let forward = near(start, curve_start) && near(end, curve_end);
                let reversed = near(start, curve_end) && near(end, curve_start);
                if !forward && !reversed { return Err(parse_error("IGES 圆弧端点与 Type 504 边不一致")); }
                let range = if forward { (0.0, angle) } else { (angle, 0.0) };
                Ok((CurveGeometry::CircularArc {
                    center, normal, reference_direction, radius: radius.max(scale * 1.0e-12),
                    start_angle: 0.0, end_angle: angle,
                }, range))
            }
            Some(IgesEntity::NurbsCurve {
                degree, control_points, weights, knots, u_min, u_max, ..
            }) => {
                let degree = usize::try_from(*degree).map_err(|_| parse_error("IGES NURBS 次数无效"))?;
                if control_points.len() <= degree || weights.len() != control_points.len()
                    || knots.len() != control_points.len() + degree + 1
                {
                    return Err(parse_error("IGES NURBS 曲线布局无效"));
                }
                let points = control_points.iter().map(|point| transform.transform_point(*point)).collect();
                let curve = NurbsCurve::new(points, weights.clone(), knots.clone(), degree);
                let first = curve.evaluate(*u_min); let last = curve.evaluate(*u_max);
                let range = if near(start, first) && near(end, last) { (*u_min, *u_max) }
                    else if near(start, last) && near(end, first) { (*u_max, *u_min) }
                    else { return Err(parse_error("IGES NURBS 端点与 Type 504 边不一致")); };
                Ok((CurveGeometry::Nurbs(curve), range))
            }
            _ => Err(parse_error(format!("IGES 边引用不支持的曲线: D{reference}"))),
        }
    }

    pub(super) fn surface_with_context(
        &self,
        reference: i32,
        inherited: IgesTransformation,
    ) -> Result<SurfaceGeometry> {
        let transform = inherited.compose(self.file.entity_transformation(reference)?);
        match self.file.get_entity(reference) {
            Some(IgesEntity::Plane { a, b, c, d, .. }) => {
                let normal = XYZ::new(*a, *b, *c);
                let squared = normal.dot(normal);
                if squared <= 1.0e-20 { return Err(parse_error("IGES 平面法向退化")); }
                let local_normal = normal / squared.sqrt();
                let local_u = perpendicular(local_normal);
                let origin = transform.transform_point(local_normal * (*d / squared.sqrt()));
                let normal = transform.transform_normal(local_normal)?;
                let candidate = transform.transform_vector(local_u);
                let u = unit(candidate - normal * candidate.dot(normal))?;
                let v = normal.cross(u);
                Ok(SurfaceGeometry::Plane(PlaneSurface::new(origin, u, v)))
            }
            Some(IgesEntity::CylindricalSurface { axis_point, axis_direction, radius, .. }) => {
                let scale = similarity_scale(transform, reference, "圆柱面")?;
                Ok(SurfaceGeometry::Cylinder(CylindricalSurface::new(
                    transform.transform_point(*axis_point), unit(transform.transform_vector(*axis_direction))?, *radius * scale,
                )))
            }
            Some(IgesEntity::SphericalSurface { center, radius, .. }) => {
                let scale = similarity_scale(transform, reference, "球面")?;
                Ok(SurfaceGeometry::Sphere(SphericalSurface::new(transform.transform_point(*center), *radius * scale)))
            }
            Some(IgesEntity::ConicalSurface { apex, axis_direction, semi_angle, .. }) => {
                let _ = similarity_scale(transform, reference, "圆锥面")?;
                Ok(SurfaceGeometry::Cone(ConicalSurface::new(
                    transform.transform_point(*apex), unit(transform.transform_vector(*axis_direction))?, *semi_angle,
                )))
            }
            Some(IgesEntity::ToroidalSurface { center, axis_direction, major_radius, minor_radius, .. }) => {
                let scale = similarity_scale(transform, reference, "环面")?;
                Ok(SurfaceGeometry::Torus(ToroidalSurface::new(
                    transform.transform_point(*center), unit(transform.transform_vector(*axis_direction))?,
                    *major_radius * scale, *minor_radius * scale,
                )))
            }
            Some(IgesEntity::NurbsSurface {
                u_degree, v_degree, control_points, weights, u_knots, v_knots, ..
            }) => {
                let u_degree = usize::try_from(*u_degree).map_err(|_| parse_error("IGES NURBS U 次数无效"))?;
                let v_degree = usize::try_from(*v_degree).map_err(|_| parse_error("IGES NURBS V 次数无效"))?;
                let points = control_points.iter().map(|row| row.iter()
                    .map(|point| transform.transform_point(*point)).collect()).collect();
                Ok(SurfaceGeometry::Nurbs(NurbsSurface::new_with_weights(
                    points, weights.clone(), u_knots.clone(), v_knots.clone(),
                    u_degree, v_degree,
                )))
            }
            Some(IgesEntity::TrimmedParametricSurface { surface, .. }) =>
                self.surface_with_context(*surface, transform),
            _ => Err(parse_error(format!("IGES 面引用不支持的曲面: D{reference}"))),
        }
    }
}

fn similarity_scale(transform: IgesTransformation, reference: i32, label: &str) -> Result<f32> {
    transform.similarity_scale(1.0e-5).ok_or_else(|| parse_error(format!(
        "IGES {label} D{reference} 使用非相似 Type 124 变换，不能保持解析类型"
    )))
}

fn vertex_key(edge: &IgesEdgeEntry, start: bool) -> IgesSubentityRef {
    if start {
        IgesSubentityRef { entity: edge.start_vertex_list, index: edge.start_vertex_index }
    } else {
        IgesSubentityRef { entity: edge.end_vertex_list, index: edge.end_vertex_index }
    }
}

fn unit(value: XYZ<f32>) -> Result<XYZ<f32>> {
    let length = value.length();
    if !length.is_finite() || length <= 1.0e-12 { return Err(parse_error("IGES 轴方向退化")); }
    Ok(value / length)
}

fn perpendicular(axis: XYZ<f32>) -> XYZ<f32> {
    let seed = if axis.x.abs() < 0.8 { XYZ::new(1.0, 0.0, 0.0) } else { XYZ::new(0.0, 1.0, 0.0) };
    (seed - axis * seed.dot(axis)).normalize()
}

fn near(first: XYZ<f32>, second: XYZ<f32>) -> bool { (first - second).length() <= 1.0e-4 }
