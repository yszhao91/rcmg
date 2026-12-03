//! 已获原sweep准入的完整相邻侧壁延长；未知资格保原Sewing，不作全局删线。
use super::*;
use rcmg_topo::{EdgeOrientation, OrientedEdge};
mod admission;
mod carrier;
mod publish;
mod ring;

pub(in crate::direct_body_source::open_pull) struct Request<'a> {
    pub source: &'a DirectBodySource,
    pub decoded: &'a DecodedDirectBody,
    pub prepared: &'a profile::PreparedFace,
    pub extruded: &'a crate::ExactExtrudeResult,
    pub selected: FaceId,
    pub protected: &'a [String],
}
struct Pair {
    old: FaceId,
    tool: FaceId,
    seam: EdgeId,
    base: EdgeId,
}
#[derive(Clone, Copy)]
struct Longitudinal {
    old: EdgeId,
    tool: EdgeId,
    base: VertexId,
    top: VertexId,
    parameter: f32,
}
pub(in crate::direct_body_source::open_pull) struct Extension {
    plan: Plan,
    pairs: Vec<Pair>,
    longitudinal: Vec<Longitudinal>,
}
/// 额外规整准入不替代原合法pull；NotApplied保原Sewing并保留typed诊断原因。
/// 完整旧support域/精确同carrier/单一材料owner不获证时明确不规整。
pub(in crate::direct_body_source::open_pull) fn prepare(
    r: &Request<'_>,
    context: &super::super::eligibility::Context<'_>,
    distance: f32,
) -> Result<Admission, Error> {
    classify(admission::prepare(r, context, distance))
}
pub(in crate::direct_body_source::open_pull) fn run(
    r: Request<'_>,
    extension: Extension,
    allocate: &mut impl FnMut() -> String,
) -> Result<DirectBodyEditResult, Error> {
    publish::run(r, extension, allocate)
}

/// 额外规整准入结果；不会替代原pull/Sewing结果，也不持久保存第二状态。
pub(in crate::direct_body_source::open_pull) enum Admission {
    Ready(Extension),
    NotApplied(Reason),
}
#[derive(Debug)]
pub(in crate::direct_body_source::open_pull) enum Reason {
    ContractNotCovered,
    ExtraCertificate(Error),
}
impl Reason {
    fn category(&self) -> &'static str {
        match self {
            Self::ContractNotCovered => "contract_not_covered",
            Self::ExtraCertificate(Error::Repartition(cause)) => match cause.as_ref() {
                LineError::Budget => "extra_certificate_budget",
                LineError::UncertifiedJunction => "extra_certificate_uncertain",
                LineError::UnsupportedIntersection => "extra_intersection_not_covered",
                _ => "extra_certificate_not_covered",
            },
            Self::ExtraCertificate(_) => "extra_sweep_policy_not_covered",
        }
    }
    pub(in crate::direct_body_source::open_pull) fn trace(&self) {
        let category = self.category();
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::enabled() {
            eprintln!("RCMG sidewall extension not_applied: {category}");
        }
        #[cfg(not(feature = "std"))]
        let _ = category;
    }
}

fn classify(result: Result<Option<Extension>, Error>) -> Result<Admission, Error> {
    match result {
        Ok(Some(plan)) => Ok(Admission::Ready(plan)),
        Ok(None) => Ok(Admission::NotApplied(Reason::ContractNotCovered)),
        Err(error) if soft(&error) => Ok(Admission::NotApplied(Reason::ExtraCertificate(error))),
        Err(error) => Err(error),
    }
}
fn soft(error: &Error) -> bool {
    match error {
        Error::Repartition(cause) => matches!(
            cause.as_ref(),
            LineError::Budget | LineError::UncertifiedJunction | LineError::UnsupportedIntersection
        ),
        Error::OpenShellPullUnsupported(_) => true,
        _ => false,
    }
}
#[cfg(all(test, feature = "std", feature = "serde_json"))]
mod tests;
