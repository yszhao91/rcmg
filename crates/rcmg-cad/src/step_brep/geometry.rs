//! STEP 顶点、边载体曲线和裁剪参数转换。

use alloc::format;

use rcmg_core::{Result, XYZ};
use rcmg_topo::{CurveGeometry, EdgeId, VertexId};

use crate::step::StepEntity;

use super::{StepBrepBuilder, parse_error};

impl StepBrepBuilder<'_> {
    pub(super) fn edge(&mut self, reference: i32) -> Result<EdgeId> {
        if let Some(id) = self.edges.get(&reference) { return Ok(*id) }
        let Some(StepEntity::EdgeCurve {
            start_vertex, end_vertex, curve, same_sense, ..
        }) = self.file.get_entity(reference) else {
            return Err(parse_error(format!("实体 #{reference} 不是 EDGE_CURVE")));
        };
        let start_reference = *start_vertex;
        let end_reference = *end_vertex;
        let curve_reference = *curve;
        let same_sense = *same_sense;
        let start_id = self.vertex(start_reference)?;
        let end_id = self.vertex(end_reference)?;
        let start = self.topology.vertices[start_id.0].point;
        let end = self.topology.vertices[end_id.0].point;
        let (geometry, range) = self.edge_geometry(curve_reference, start, end, same_sense)?;
        let edge_id = self.topology.add_edge(start_id, end_id, geometry, range);
        self.edges.insert(reference, edge_id);
        Ok(edge_id)
    }

    fn vertex(&mut self, reference: i32) -> Result<VertexId> {
        if let Some(id) = self.vertices.get(&reference) { return Ok(*id) }
        let id = self.topology.add_vertex(self.file.parse_vertex(reference)?);
        self.vertices.insert(reference, id);
        Ok(id)
    }

    fn edge_geometry(
        &self,
        curve_reference: i32,
        start: XYZ<f32>,
        end: XYZ<f32>,
        same_sense: bool,
    ) -> Result<(CurveGeometry, (f32, f32))> {
        let geometry = self.file.parse_curve_geometry(curve_reference)?;
        match geometry {
            CurveGeometry::Nurbs(curve) => {
                let knots = curve.knots();
                let degree = curve.degree();
                let start_parameter = *knots.get(degree)
                    .ok_or_else(|| parse_error("STEP NURBS 曲线缺少起始参数"))?;
                let end_parameter = *knots.get(knots.len().saturating_sub(degree + 1))
                    .ok_or_else(|| parse_error("STEP NURBS 曲线缺少终止参数"))?;
                let range = if same_sense {
                    (start_parameter, end_parameter)
                } else {
                    (end_parameter, start_parameter)
                };
                Ok((CurveGeometry::Nurbs(curve), range))
            }
            CurveGeometry::Line { .. } => {
                Ok((CurveGeometry::Line { start, end }, (0.0, 1.0)))
            }
            CurveGeometry::CircularArc {
                center, normal, reference_direction, radius, ..
            } => {
                let second = normal.cross(reference_direction);
                let start_angle = circle_angle(start, center, reference_direction, second);
                let mut end_angle = circle_angle(end, center, reference_direction, second);
                if (start - end).length() <= 1.0e-6 {
                    end_angle = start_angle + if same_sense {
                        core::f32::consts::TAU
                    } else {
                        -core::f32::consts::TAU
                    };
                } else if same_sense {
                    while end_angle <= start_angle { end_angle += core::f32::consts::TAU; }
                } else {
                    while end_angle >= start_angle { end_angle -= core::f32::consts::TAU; }
                }
                Ok((CurveGeometry::CircularArc {
                    center, normal, reference_direction, radius,
                    start_angle, end_angle,
                }, (start_angle, end_angle)))
            }
            _ => Err(parse_error(format!(
                "EDGE_CURVE #{curve_reference} 的曲线类型尚不受 STEP 适配器支持",
            ))),
        }
    }

}

fn circle_angle(
    point: XYZ<f32>,
    center: XYZ<f32>,
    reference: XYZ<f32>,
    second: XYZ<f32>,
) -> f32 {
    let radial = point - center;
    radial.dot(second).atan2(radial.dot(reference))
}
