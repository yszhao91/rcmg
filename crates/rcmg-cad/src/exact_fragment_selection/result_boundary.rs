//! 基于两个完整操作数成员关系的最终结果边界分类。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_topo::{BRepTopology, FaceId, PCurveDomainOptions};

use super::{
    ClassifiedBooleanFragment, FragmentClassifierError, FragmentSelectionError, probe_fragment,
};
use crate::{
    AnalyticFacePreparationCache, BooleanNeighborhoodClassifier, BooleanOperandSide,
    BooleanFragmentDecision, ExactBooleanOperation, classify_boolean_fragment,
};

/// 最终结果边界分类所需的完整双操作数输入。
pub(crate) struct ResultBoundarySelectionRequest<'a, C> {
    /// 已完成交线分裂与焊接的组合拓扑。
    pub(crate) topology: &'a BRepTopology,
    /// 来源为目标操作数的候选面。
    pub(crate) target_faces: &'a [FaceId],
    /// 来源为工具操作数的候选面。
    pub(crate) tool_faces: &'a [FaceId],
    /// 当前集合运算。
    pub(crate) operation: ExactBooleanOperation,
    /// 完整目标实体区域分类器。
    pub(crate) target_solid: &'a C,
    /// 完整工具实体区域分类器。
    pub(crate) tool_solid: &'a C,
    /// 参数域内部探针选项。
    pub(crate) domain_options: PCurveDomainOptions,
    /// 面法向两侧探测距离。
    pub(crate) probe_distance: f32,
    /// 几何分类容差。
    pub(crate) tolerance: f32,
}

/// 按来源拓扑所有权和另一操作数成员关系分类全部候选面。
pub(crate) fn classify_result_boundary_fragments_with_cache<C>(
    request: ResultBoundarySelectionRequest<'_, C>,
    cache: &mut AnalyticFacePreparationCache,
) -> Result<Vec<ClassifiedBooleanFragment>, FragmentSelectionError>
where
    C: BooleanNeighborhoodClassifier,
    FragmentClassifierError: From<C::Error>,
{
    let mut classified = Vec::with_capacity(
        request.target_faces.len() + request.tool_faces.len(),
    );
    classify_operand_faces(
        &request,
        request.target_faces,
        BooleanOperandSide::Target,
        cache,
        &mut classified,
    )?;
    classify_operand_faces(
        &request,
        request.tool_faces,
        BooleanOperandSide::Tool,
        cache,
        &mut classified,
    )?;
    Ok(classified)
}

fn classify_operand_faces<C>(
    request: &ResultBoundarySelectionRequest<'_, C>,
    face_ids: &[FaceId],
    owner: BooleanOperandSide,
    cache: &mut AnalyticFacePreparationCache,
    classified: &mut Vec<ClassifiedBooleanFragment>,
) -> Result<(), FragmentSelectionError>
where
    C: BooleanNeighborhoodClassifier,
    FragmentClassifierError: From<C::Error>,
{
    for (index, face_id) in face_ids.iter().copied().enumerate() {
        if request.topology.faces.get(face_id.0).is_none() {
            return Err(FragmentSelectionError::InvalidTopology);
        }
        if face_ids[..index].contains(&face_id) {
            return Err(FragmentSelectionError::DuplicateFace(face_id));
        }
        let Some(probe) = probe_fragment(
            request.topology,
            face_id,
            request.domain_options,
            cache,
        )? else {
            classified.push(ClassifiedBooleanFragment {
                face_id,
                decision: BooleanFragmentDecision::Discard,
            });
            continue;
        };
        let other = match owner {
            BooleanOperandSide::Target => {
                classify_neighborhood(request.tool_solid, face_id, probe, request)?
            }
            BooleanOperandSide::Tool => {
                classify_neighborhood(request.target_solid, face_id, probe, request)?
            }
        };
        let decision = classify_boolean_fragment(request.operation, owner, other);
        if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
            std::eprintln!(
                "RCMG result boundary classification: face={face_id:?}, owner={owner:?}, point={:?}, normal={:?}, other={other:?}, decision={decision:?}",
                probe.point,
                probe.outward_normal,
            );
        }
        classified.push(ClassifiedBooleanFragment { face_id, decision });
    }
    Ok(())
}

fn classify_neighborhood<C>(
    solid: &C,
    face_id: FaceId,
    probe: crate::ExactFaceProbe,
    request: &ResultBoundarySelectionRequest<'_, C>,
) -> Result<crate::OtherSolidNeighborhood, FragmentSelectionError>
where
    C: BooleanNeighborhoodClassifier,
    FragmentClassifierError: From<C::Error>,
{
    solid
        .classify_other_neighborhood(
            probe.point,
            probe.outward_normal,
            request.probe_distance,
            request.tolerance,
        )
        .map_err(|error| FragmentSelectionError::SolidClassification {
            face_id,
            error: FragmentClassifierError::from(error),
        })
}
