//! 重合布尔碎片的稳定唯一归属。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_topo::{
    BRepTopology, ExactParameterFaceDomain, FaceId, PCurveDomainOptions,
    ParameterFaceLocation, SurfaceGeometry, TessellatedParameterFace,
};

use super::{ClassifiedBooleanFragment, FragmentClassifierError, FragmentSelectionError};
use crate::{
    AnalyticFacePreparationCache, BooleanFragmentDecision, BooleanNeighborhoodClassifier,
    ExactBooleanOperation, OtherSolidNeighborhood, probe_analytic_face_with_cache,
    exact_intersection_trim::FaceParameterization,
};

struct PreparedFaceDomain<'a> {
    support: &'a SurfaceGeometry,
    parameterization: FaceParameterization<'a>,
    domain: TessellatedParameterFace,
    u_period: f32,
}

/// 重合碎片归属所需的具名输入。
pub(crate) struct CoincidentFragmentOwnershipRequest<'a, C> {
    /// 已完成分裂和交线焊接的组合拓扑。
    pub(crate) topology: &'a BRepTopology,
    /// 来源为目标操作数的碎片面。
    pub(crate) target_faces: &'a [FaceId],
    /// 来源为工具操作数的碎片面。
    pub(crate) tool_faces: &'a [FaceId],
    /// 当前布尔运算。
    pub(crate) operation: ExactBooleanOperation,
    /// 用于证明工具碎片局部邻域的目标实体分类器。
    pub(crate) target_solid: &'a C,
    /// 参数域探针选项。
    pub(crate) domain_options: PCurveDomainOptions,
    /// 法向两侧探测距离。
    pub(crate) probe_distance: f32,
    /// 几何比较容差。
    pub(crate) tolerance: f32,
}

/// 对同向重合边界执行稳定的目标操作数优先归属。
///
/// 成员关系真值无法区分普通工具外边界与同向重合边界。这里同时要求目标侧存在
/// 被保留的同支撑碎片，并由目标实体邻域证明工具面负侧为内、正侧为外，才允许
/// 丢弃重复工具面。
pub(crate) fn resolve_coincident_tool_fragment_ownership<C>(
    request: CoincidentFragmentOwnershipRequest<'_, C>,
    cache: &mut AnalyticFacePreparationCache,
    selections: &mut [ClassifiedBooleanFragment],
) -> Result<(), FragmentSelectionError>
where
    C: BooleanNeighborhoodClassifier,
    FragmentClassifierError: From<C::Error>,
{
    if !matches!(
        request.operation,
        ExactBooleanOperation::Union | ExactBooleanOperation::Intersection
    ) {
        return Ok(());
    }

    let retained_target_faces = request
        .target_faces
        .iter()
        .copied()
        .filter(|face_id| {
            selections.iter().any(|selection| {
                selection.face_id == *face_id
                    && selection.decision != BooleanFragmentDecision::Discard
            })
        })
        .collect::<Vec<_>>();
    let mut target_domains = Vec::new();
    for target_face in request.target_faces.iter().copied() {
        let target_support = face_support(request.topology, target_face)
            .ok_or(FragmentSelectionError::InvalidTopology)?;
        let could_cover_tool = request.tool_faces.iter().copied().any(|tool_face| {
            face_support(request.topology, tool_face).is_some_and(|tool_support| {
                crate::exact_face_support_intersection::supports_are_coincident(
                    target_support,
                    tool_support,
                    request.tolerance,
                )
            })
        });
        if could_cover_tool {
            target_domains.push(prepare_face_domain(
                request.topology,
                target_face,
                request.domain_options,
            )?);
        }
    }

    for tool_face in request.tool_faces.iter().copied() {
        let Some(selection_index) = selections.iter().position(|selection| {
            selection.face_id == tool_face
                && selection.decision == BooleanFragmentDecision::Keep
        }) else {
            continue;
        };
        let tool_support = face_support(request.topology, tool_face)
            .ok_or(FragmentSelectionError::InvalidTopology)?;
        let has_retained_coincident_target = retained_target_faces.iter().copied().any(|target| {
            face_support(request.topology, target).is_some_and(|target_support| {
                crate::exact_face_support_intersection::supports_are_coincident(
                    target_support,
                    tool_support,
                    request.tolerance,
                )
            })
        });
        if !has_retained_coincident_target {
            if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
                std::eprintln!(
                    "RCMG coincident fragment certificate: tool_face={:?}, skipped=no_retained_coincident_target",
                    tool_face,
                );
            }
            continue;
        }
        let coincident_target_domains = target_domains
            .iter()
            .filter(|target| {
                crate::exact_face_support_intersection::supports_are_coincident(
                    target.support,
                    tool_support,
                    request.tolerance,
                )
            })
            .collect::<Vec<_>>();
        if coincident_target_domains.is_empty() {
            if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
                std::eprintln!(
                    "RCMG coincident fragment certificate: tool_face={:?}, skipped=no_coincident_target_domain",
                    tool_face,
                );
            }
            continue;
        }

        let probe = probe_analytic_face_with_cache(
            request.topology,
            tool_face,
            request.domain_options,
            cache,
        )
        .map_err(|error| FragmentSelectionError::FaceProbe {
            face_id: tool_face,
            error,
        })?;
        let neighborhood = request
            .target_solid
            .classify_other_neighborhood(
                probe.point,
                probe.outward_normal,
                request.probe_distance,
                request.tolerance,
            )
            .map_err(|error| FragmentSelectionError::SolidClassification {
                face_id: tool_face,
                error: FragmentClassifierError::from(error),
            })?;
        let target_owns = target_owns_coincident_boundary(request.operation, neighborhood);
        let fully_covered = tool_fragment_is_fully_covered(
            request.topology,
            tool_face,
            request.domain_options,
            request.tolerance,
            &coincident_target_domains,
        )?;
        if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
            std::eprintln!(
                "RCMG coincident fragment certificate: tool_face={:?}, target_owns={}, fully_covered={}, target_domains={}, neighborhood={:?}",
                tool_face,
                target_owns,
                fully_covered,
                coincident_target_domains.len(),
                neighborhood,
            );
        }
        if target_owns && fully_covered {
            selections[selection_index].decision = BooleanFragmentDecision::Discard;
            if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
                std::eprintln!(
                    "RCMG coincident fragment ownership: tool_face={:?}, decision=Discard, neighborhood={:?}",
                    tool_face,
                    neighborhood,
                );
            }
        }
    }
    Ok(())
}

fn prepare_face_domain(
    topology: &BRepTopology,
    face_id: FaceId,
    options: PCurveDomainOptions,
) -> Result<PreparedFaceDomain<'_>, FragmentSelectionError> {
    let support = face_support(topology, face_id).ok_or(FragmentSelectionError::InvalidTopology)?;
    let parameterization =
        FaceParameterization::from_geometry(support).ok_or(FragmentSelectionError::InvalidTopology)?;
    let u_period = parameterization.u_period();
    let domain = ExactParameterFaceDomain::from_topology(topology, face_id)
        .and_then(|domain| domain.tessellate_periodic(options, u_period))
        .map_err(|error| FragmentSelectionError::FaceDomain { face_id, error })?;
    Ok(PreparedFaceDomain {
        support,
        parameterization,
        domain,
        u_period,
    })
}

fn tool_fragment_is_fully_covered(
    topology: &BRepTopology,
    tool_face: FaceId,
    options: PCurveDomainOptions,
    tolerance: f32,
    targets: &[&PreparedFaceDomain<'_>],
) -> Result<bool, FragmentSelectionError> {
    let tool = prepare_face_domain(topology, tool_face, options)?;
    let boundary_covered = tool
        .domain
        .boundary_samples()
        .all(|uv| sample_is_covered(tool.parameterization.evaluate(uv), tolerance, targets));
    if !boundary_covered {
        return Ok(false);
    }
    for boundary in core::iter::once(tool.domain.outer_points()).chain(tool.domain.hole_points()) {
        for index in 0..boundary.len() {
            let first = boundary[index];
            let second = boundary[(index + 1) % boundary.len()];
            let middle = [
                first[0] + (second[0] - first[0]) * 0.5,
                first[1] + (second[1] - first[1]) * 0.5,
            ];
            if !sample_is_covered(tool.parameterization.evaluate(middle), tolerance, targets) {
                return Ok(false);
            }
        }
    }
    Ok(tool.domain.interior_point().is_none_or(|uv| {
        sample_is_covered(tool.parameterization.evaluate(uv), tolerance, targets)
    }))
}

fn sample_is_covered(
    point: rcmg_core::XYZ<f32>,
    tolerance: f32,
    targets: &[&PreparedFaceDomain<'_>],
) -> bool {
    targets.iter().any(|target| {
        target
            .parameterization
            .project(point, tolerance)
            .is_ok_and(|uv| {
                target.domain.classify_periodic(uv, target.u_period)
                    != ParameterFaceLocation::Outside
            })
    })
}

fn face_support(topology: &BRepTopology, face_id: FaceId) -> Option<&SurfaceGeometry> {
    topology.faces.get(face_id.0).map(|face| &face.surface)
}

fn target_owns_coincident_boundary(
    operation: ExactBooleanOperation,
    neighborhood: OtherSolidNeighborhood,
) -> bool {
    matches!(
        operation,
        ExactBooleanOperation::Union | ExactBooleanOperation::Intersection
    ) && neighborhood.negative_inside
        && !neighborhood.positive_inside
}

#[cfg(test)]
mod tests {
    use super::target_owns_coincident_boundary;
    use crate::{ExactBooleanOperation, OtherSolidNeighborhood};

    #[test]
    fn only_same_direction_union_or_intersection_boundary_is_target_owned() {
        let same_direction = OtherSolidNeighborhood {
            negative_inside: true,
            positive_inside: false,
        };
        assert!(target_owns_coincident_boundary(
            ExactBooleanOperation::Union,
            same_direction,
        ));
        assert!(target_owns_coincident_boundary(
            ExactBooleanOperation::Intersection,
            same_direction,
        ));
        assert!(!target_owns_coincident_boundary(
            ExactBooleanOperation::Difference,
            same_direction,
        ));
        assert!(!target_owns_coincident_boundary(
            ExactBooleanOperation::Union,
            OtherSolidNeighborhood {
                negative_inside: false,
                positive_inside: true,
            },
        ));
    }
}
