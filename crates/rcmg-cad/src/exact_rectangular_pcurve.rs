//! 四边程序化曲面面域的精确参数矩形关联。

use core::fmt;
use rcmg_topo::{BRepPCurve, BRepTopology, FaceId, LoopId, ParametricCurve2D};

/// 参数矩形 p-curve 生成错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RectangularPCurveError {
    /// 面、环或边引用失效。
    InvalidTopology,
    /// 环不是四边环。
    InvalidLoop,
    /// 参数矩形角点包含非有限值。
    NonFiniteParameter,
    /// 三维边参数范围退化。
    InvalidParameterRange,
    /// 某条二维参数边退化。
    DegeneratePCurve,
}

impl fmt::Display for RectangularPCurveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidTopology => "参数矩形拓扑引用失效",
            Self::InvalidLoop => "程序化曲面面域必须是四边环",
            Self::NonFiniteParameter => "参数矩形包含非有限值",
            Self::InvalidParameterRange => "程序化曲面边参数范围退化",
            Self::DegeneratePCurve => "程序化曲面二维参数边退化",
        };
        formatter.write_str(message)
    }
}

/// 为四边面登记参数矩形 p-curve。
///
/// 角点顺序为底部起点、底部终点、顶部终点、顶部起点。环的第三条边在
/// 三维边规范方向上从顶部起点走向顶部终点，尽管面环中使用反向方向。
pub fn populate_rectangular_face_pcurves(
    topology: &mut BRepTopology,
    face_id: FaceId,
    loop_id: LoopId,
    corners: [[f32; 2]; 4],
) -> Result<(), RectangularPCurveError> {
    if corners.iter().flatten().any(|value| !value.is_finite()) {
        return Err(RectangularPCurveError::NonFiniteParameter);
    }
    let face = topology
        .faces
        .get(face_id.0)
        .ok_or(RectangularPCurveError::InvalidTopology)?;
    if face.outer_loop != loop_id && !face.inner_loops.contains(&loop_id) {
        return Err(RectangularPCurveError::InvalidTopology);
    }
    let occurrences = topology
        .loops
        .get(loop_id.0)
        .ok_or(RectangularPCurveError::InvalidTopology)?
        .edges
        .clone();
    if occurrences.len() != 4 {
        return Err(RectangularPCurveError::InvalidLoop);
    }
    let endpoints = [
        (corners[0], corners[1]),
        (corners[1], corners[2]),
        (corners[3], corners[2]),
        (corners[0], corners[3]),
    ];
    for (edge_index, occurrence) in occurrences.iter().enumerate() {
        if topology.pcurve(face_id, loop_id, edge_index).is_some() {
            continue;
        }
        let edge = topology
            .edges
            .get(occurrence.edge_id.0)
            .ok_or(RectangularPCurveError::InvalidTopology)?;
        let range = edge.parameter_range;
        if !range.0.is_finite() || !range.1.is_finite() || (range.1 - range.0).abs() <= f32::EPSILON
        {
            return Err(RectangularPCurveError::InvalidParameterRange);
        }
        let (start, end) = endpoints[edge_index];
        let inverse = 1.0 / (range.1 - range.0);
        let direction = [(end[0] - start[0]) * inverse, (end[1] - start[1]) * inverse];
        if direction[0] * direction[0] + direction[1] * direction[1] <= f32::EPSILON {
            return Err(RectangularPCurveError::DegeneratePCurve);
        }
        topology.add_pcurve(BRepPCurve {
            face_id,
            loop_id,
            edge_index,
            edge_id: occurrence.edge_id,
            curve: ParametricCurve2D::Line {
                origin: [
                    start[0] - direction[0] * range.0,
                    start[1] - direction[1] * range.0,
                ],
                direction,
            },
            parameter_range: range,
        });
    }
    Ok(())
}
