//! 带原拓扑身份的内边界投影；材料域与退化点记录的语义明确区分。
use super::{ExactParameterLoop, PCurveDomainError, collapsed_boundary, topology::collect_loop};
use crate::{BRepTopology, FaceId, LoopId, SurfaceGeometry, VertexId};
use alloc::vec::Vec;

/// 原面内边界的参数投影，不创建第二份几何或改变原Loop身份。
#[derive(Debug, Clone, PartialEq)]
pub enum ParameterInnerBoundary {
    /// 贡献材料孔面积的原生参数环。
    Material {
        /// 原拓扑环身份。
        loop_id: LoopId,
        /// 原有参数环数据；不以采样多边形替代。
        boundary: ExactParameterLoop,
    },
    /// 前序Owner已声明的平面退化点边界；原完整记录继续保留于BRep。
    DeclaredPoint {
        /// 原拓扑环身份。
        loop_id: LoopId,
        /// 原顶点身份，不按相同坐标合并。
        vertex_id: VertexId,
        /// 原平面的native UV坐标；不是统一世界长度m。
        parameter_point: [f32; 2],
    },
}

/// 按原inner_loops顺序投影全部边界，保留材料孔及不贡献面积的点记录。
/// 已声明点资格消费同一Owner验证；损坏pcurve不会因其不贡献面积而被忽略。
pub fn project_face_inner_boundaries(
    topology: &BRepTopology,
    face_id: FaceId,
) -> Result<Vec<ParameterInnerBoundary>, PCurveDomainError> {
    let face = topology
        .get_face(face_id)
        .ok_or(PCurveDomainError::InvalidTopology)?;
    face.inner_loops
        .iter()
        .copied()
        .map(|loop_id| {
            if let Some(vertex_id) =
                collapsed_boundary::planar_loop_anchor(topology, face_id, loop_id)?
            {
                let SurfaceGeometry::Plane(plane) = &face.surface else {
                    return Err(PCurveDomainError::InvalidTopology);
                };
                let point = topology
                    .get_vertex(vertex_id)
                    .ok_or(PCurveDomainError::InvalidTopology)?
                    .point;
                let parameter_point = native_point(plane, point)?;
                Ok(ParameterInnerBoundary::DeclaredPoint {
                    loop_id,
                    vertex_id,
                    parameter_point,
                })
            } else {
                Ok(ParameterInnerBoundary::Material {
                    loop_id,
                    boundary: collect_loop(topology, face_id, loop_id)?,
                })
            }
        })
        .collect()
}

/// 原生轴可非单位或斜交；直接消费Core既有逆矩阵，不复制CAD的Gram逆正文。
fn native_point(
    plane: &rcmg_surface::PlaneSurface,
    point: rcmg_core::XYZ<f32>,
) -> Result<[f32; 2], PCurveDomainError> {
    let wide = |p: rcmg_core::XYZ<f32>| {
        rcmg_core::XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z))
    };
    let u = wide(plane.u_axis);
    let v = wide(plane.v_axis);
    let basis = rcmg_core::Mat3::from_cols(u, v, u.cross(v));
    let determinant = basis.determinant();
    if !determinant.is_finite() || determinant == 0. {
        return Err(PCurveDomainError::InvalidTopology);
    }
    let native = basis.inverse() * (wide(point) - wide(plane.origin));
    let uv = [native.x, native.y];
    let result = uv.map(|value| value as f32);
    if uv.into_iter().zip(result).any(|(wide, narrow)| {
        !wide.is_finite() || !narrow.is_finite() || (wide != 0. && narrow == 0.)
    }) {
        return Err(PCurveDomainError::InvalidTopology);
    }
    Ok(result)
}
