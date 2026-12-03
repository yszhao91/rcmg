//! 原Opposite准入与共享图分析装配；Extension不复制求交/标签/数值证书。
use super::*;
mod analyze;
mod senses;
pub(super) use analyze::analyze;
use senses::{coverage_error, senses};
pub(super) struct Analysis {
    pub plan: Plan,
    pub uncovered: bool,
    pub any_cancelled: bool,
}
pub(in crate::direct_body_source::open_pull) fn prepare(
    decoded: &DecodedDirectBody,
    prepared: &profile::PreparedFace,
    extruded: &crate::ExactExtrudeResult,
    selected: FaceId,
    tolerance: f32,
    context: &super::super::eligibility::Context<'_>,
    distance: f32,
) -> Result<Option<Plan>, Error> {
    let Analysis {
        plan,
        uncovered,
        any_cancelled,
    } = analyze::analyze(
        decoded, prepared, extruded, selected, tolerance, context, distance,
    )?;
    if !any_cancelled {
        return Ok(None);
    }
    if uncovered
        || plan.groups.iter().any(|g| {
            g.cells.cancelled.is_empty()
                || g.cells.retained.is_empty()
                || g.cells
                    .retained
                    .iter()
                    .any(|c| c.origin != coverage::Origin::Existing)
        })
    {
        return Err(Error::OpenShellPullUnsupported(
            "仅支持新侧壁完整相反覆盖且原壁仍有剩余域",
        ));
    }
    Ok(Some(plan))
}
