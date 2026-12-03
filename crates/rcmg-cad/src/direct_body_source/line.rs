//! 同源native Plane线网的逐笔作者适配；Root/Face共用区域排列、证书和事务发布。
use super::{DirectBodySource, identity};
use alloc::string::String;
mod arrangement;
mod context;
mod input;
mod junctions;
mod materialize;
mod patch;
mod regions;
mod root;
mod spatial;
pub use regions::{
    DirectBodyPlanarLineEdge, DirectBodyPlanarLineScope, DirectBodyPlanarLineVertex,
};
pub use root::{DirectBodyRootLineRequest, insert_planar_root_line};
pub use spatial::{
    DirectBodySpatialLineParameter, DirectBodySpatialLineRequest, insert_spatial_line,
};
mod types;
pub use types::{
    DirectBodyLineBudget, DirectBodyLineChange, DirectBodyLineEditResult, DirectBodyLineError,
};

/// 以指定真实Face选择源owner/native Plane，插入一笔Line；UV可越出原polygon。
/// 同Plane材料域/新净闭区交给唯一Region核，原孔/旧void闭网和其它Plane保真。
/// 当前统一Region首片为原生Line及同native框，未认证的Frame组合明确拒绝；
/// 原能力类型的兼容路径仍复用既有数学与publish正文，不新增作者/历史。
/// 重复NoOp与可预知几何拒绝先于persistent ID申请，具体输出仍走原完整codec验证。
pub fn insert_planar_face_line(
    source: &DirectBodySource,
    face_id: &str,
    start: [f32; 2],
    end: [f32; 2],
    budget: DirectBodyLineBudget,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyLineEditResult, DirectBodyLineError> {
    match regions::Scope::face(source, face_id, budget) {
        Ok(scope) => {
            return regions::insert(source, scope, [start, end], [None, None], budget, allocator);
        }
        // 原能力类型的兼容适配仍委托旧原核；未授予新区域资格的来源不能半提交。
        Err(DirectBodyLineError::UnsupportedSource) => {}
        Err(error) => return Err(error),
    }
    let prepared = match input::prepare(source, face_id, [start, end], budget) {
        Ok(prepared) => prepared,
        Err(error) => {
            let coplanar_candidate = matches!(&error, DirectBodyLineError::UnsupportedSource)
                || matches!(&error, DirectBodyLineError::Source(inner)
                    if matches!(&**inner, super::DirectBodySourceError::BoundaryCrossing));
            if coplanar_candidate {
                return patch::insert(source, face_id, [start, end], budget, allocator);
            }
            return Err(error);
        }
    };
    if prepared.is_duplicate() {
        return Ok(DirectBodyLineEditResult::NoOp);
    }
    input::check_insertion_budget(prepared.loose.len(), budget)?;
    let plan = arrangement::plan(&prepared, budget)?;
    let mut preserved = identity::old_slots(source)?;
    let change = if plan.network {
        junctions::apply(source, prepared, plan, budget, &mut preserved, allocator)?
    } else {
        materialize::apply(source, prepared, plan, budget, &mut preserved, allocator)?
    };
    Ok(DirectBodyLineEditResult::Changed(alloc::boxed::Box::new(
        change,
    )))
}

pub(in crate::direct_body_source) use regions::RepartitionParameters;

pub(in crate::direct_body_source) fn certify_repartition_length(
    points: [rcmg_core::XYZ<f32>; 2],
    tolerance: f32,
) -> Result<(), DirectBodyLineError> {
    input::LineLengthPolicy::RepresentedNonzero.certify(points, tolerance)
}
