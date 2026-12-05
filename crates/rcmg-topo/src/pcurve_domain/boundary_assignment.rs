//! 内边界归属唯一正文；面积环检查全部离散点，已声明点保留原身份参与分类。
use super::{
    ExactParameterLoop, PCurveDomainError, PCurveDomainOptions, ParameterFaceLocation,
    ParameterInnerBoundary, PreparedParameterLoop, project_face_inner_boundaries,
};
use crate::{BRepTopology, FaceId, LoopId};
use alloc::vec::Vec;

/// 原内边界相对分隔环的归属错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterBoundaryAssignmentError {
    /// 原拓扑、参数环或选项无效，保留具体原因。
    Domain(PCurveDomainError),
    /// 环跨过分隔边界或落在容差带中，无法唯一归属。
    Ambiguous(LoopId),
}

impl core::fmt::Display for ParameterBoundaryAssignmentError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Domain(error) => write!(f, "内边界参数域无效: {error}"),
            Self::Ambiguous(id) => write!(f, "原内边界{id:?}相对分隔环的归属不唯一"),
        }
    }
}
impl core::error::Error for ParameterBoundaryAssignmentError {}

/// 返回分隔环内的原LoopId；其它内边界留在原侧，不删除退化记录。
/// 调用方负责分隔环在原面的操作资格；这里只执行参数空间归属。
/// UV及u_period沿原参数域；options.tolerance同域，不能冒充世界m容差。
pub fn assign_face_inner_boundaries(
    topology: &BRepTopology,
    face_id: FaceId,
    separator: &ExactParameterLoop,
    u_period: f32,
    options: PCurveDomainOptions,
) -> Result<Vec<LoopId>, ParameterBoundaryAssignmentError> {
    // 原归属入口先构造完整面域；保留外环关联准入，不因只查询内环而放过损坏外环。
    let face = topology
        .get_face(face_id)
        .ok_or(ParameterBoundaryAssignmentError::Domain(
            PCurveDomainError::InvalidTopology,
        ))?;
    super::topology::collect_loop(topology, face_id, face.outer_loop)
        .map_err(ParameterBoundaryAssignmentError::Domain)?;
    let boundaries = project_face_inner_boundaries(topology, face_id)
        .map_err(ParameterBoundaryAssignmentError::Domain)?;
    let points = separator
        .tessellate_periodic(options, u_period)
        .map_err(ParameterBoundaryAssignmentError::Domain)?;
    let prepared = PreparedParameterLoop::new(&points, u_period, options.tolerance);
    let mut captured = Vec::new();
    for item in boundaries {
        let (loop_id, points) = match item {
            ParameterInnerBoundary::Material { loop_id, boundary } => (
                loop_id,
                boundary
                    .tessellate_periodic(options, u_period)
                    .map_err(ParameterBoundaryAssignmentError::Domain)?,
            ),
            ParameterInnerBoundary::DeclaredPoint {
                loop_id,
                parameter_point,
                ..
            } => (loop_id, alloc::vec![parameter_point]),
        };
        let mut location = None;
        for point in points {
            let sample = prepared.classify(point);
            if sample == ParameterFaceLocation::Boundary
                || location.is_some_and(|old| old != sample)
            {
                return Err(ParameterBoundaryAssignmentError::Ambiguous(loop_id));
            }
            location = Some(sample);
        }
        match location.ok_or(ParameterBoundaryAssignmentError::Domain(
            PCurveDomainError::InvalidTopology,
        ))? {
            ParameterFaceLocation::Inside => captured.push(loop_id),
            ParameterFaceLocation::Outside => {}
            ParameterFaceLocation::Boundary => {
                return Err(ParameterBoundaryAssignmentError::Ambiguous(loop_id));
            }
        }
    }
    Ok(captured)
}
