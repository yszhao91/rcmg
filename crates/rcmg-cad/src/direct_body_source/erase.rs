//! 任意原生边的统一擦除：真实删边、失效面退役、共面域合面与开放根。
use super::DirectBodySource;
use alloc::string::String;
mod materialize;
mod plan;
mod source_count;
pub use source_count::direct_body_erase_source_element_count;
mod types;
pub use types::*;

/// 一次作者候选；原来源、共享定义及历史由调用方原事务发布。
///
/// 曲边/散边与面边同等可删除；未选残线不清理，未闭合边界不造面。
/// 完整候选先通过原codec，再使用真实稳定身份分配器。
pub fn erase_body_edges(
    source: &DirectBodySource,
    edges: &[&str],
    budget: DirectBodyEraseBudget,
    allocate: &mut impl FnMut() -> String,
) -> Result<DirectBodyEraseChange, DirectBodyEraseError> {
    let plan = plan::prepare(source, edges, budget)?;
    materialize::apply(source, plan, allocate)
}

/// 一次删除六种真实稳定拓扑元素；显式Face不转换成Edge选择，旧Edge heal保留。
/// 容器独占下级/反向依赖由原Topo计划，完整候选/Native/Codec通过后才分配持久ID。
pub fn erase_body_elements(
    source: &DirectBodySource,
    elements: &[super::DirectBodyElementRef],
    budget: DirectBodyElementEraseBudget,
    allocate: &mut impl FnMut() -> String,
) -> Result<DirectBodyEraseChange, DirectBodyEraseError> {
    let plan = plan::prepare_elements(source, elements, budget)?;
    materialize::apply(source, plan, allocate)
}
