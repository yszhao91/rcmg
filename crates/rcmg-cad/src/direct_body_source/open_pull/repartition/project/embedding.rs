//! Graph临时边界表示：同Key借同stored World，不改作者native/支撑或参数域。
use super::*;
use rcmg_geometry::projection::PreparedPlanarParameterRelationsF32;
use rcmg_topo::{BRepEdge, ParametricCurve2D};

pub(super) struct Embedding<'a> {
    coordinates: &'a PlanarCoordinates,
    relations: PreparedPlanarParameterRelationsF32<'a>,
}
impl<'a> Embedding<'a> {
    pub fn new(
        coordinates: &'a PlanarCoordinates,
        frame: &'a [XYZ<f32>; 3],
        tolerance: f32,
    ) -> Result<Self, Error> {
        Ok(Self {
            coordinates,
            relations: PreparedPlanarParameterRelationsF32::new(frame, tolerance)
                .map_err(|_| rejected())?,
        })
    }
    /// points是原Key唯一stored值；declared是只读旧native在本工作Frame的原声明。
    /// 每点及完整原有向native区间均按Source长度预算认证，不以UV差充世界距离。
    pub fn line(
        &self,
        edge: &BRepEdge,
        points: [XYZ<f32>; 2],
        declared: [Option<[f32; 2]>; 2],
    ) -> Result<[[f32; 2]; 2], Error> {
        let CurveGeometry::Line { start, end } = edge.curve else {
            return Err(rejected());
        };
        let uv = [
            self.coordinates.project_point(points[0]),
            self.coordinates.project_point(points[1]),
        ];
        let uv = [
            uv[0].as_ref().copied().map_err(|_| rejected())?,
            uv[1].as_ref().copied().map_err(|_| rejected())?,
        ];
        for (at, point) in points.into_iter().enumerate() {
            if !self
                .relations
                .certify_point(uv[at], point)
                .map_err(|_| rejected())?
                || declared[at]
                    .is_some_and(|old| self.relations.certify_parameters(uv[at], old) != Ok(true))
            {
                return Err(rejected());
            }
        }
        // 仅临时Graph弦的alpha→原native域映射；唯一仿射Owner负责有限/非零表示。
        // 未获证或系数消去超限就拒绝，绝不回写native或用近点归并掩盖。
        let range = [edge.parameter_range.0, edge.parameter_range.1];
        let scale = 1. / (range[1] - range[0]);
        let chord = ParametricCurve2D::Line {
            origin: uv[0],
            direction: [uv[1][0] - uv[0][0], uv[1][1] - uv[0][1]],
        };
        let mapped = chord
            .affine_reparameterized(scale, -range[0] * scale)
            .map_err(|_| rejected())?;
        let ParametricCurve2D::Line { origin, direction } = mapped else {
            return Err(rejected());
        };
        if !self
            .relations
            .certify_line([origin, direction], [start, end], range)
            .map_err(|_| rejected())?
        {
            return Err(rejected());
        }
        Ok(uv)
    }
}
fn rejected() -> Error {
    partition_error(LineError::UncertifiedJunction)
}

#[cfg(test)]
mod tests;
