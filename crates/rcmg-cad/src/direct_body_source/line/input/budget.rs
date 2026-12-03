//! Source/原生Topology同一中性表与引用计数；先于decode/clone与持久分配。
use super::{Budget, DirectBodySource, Error};
use alloc::vec::Vec;
use rcmg_topo::BRepTopology;
fn source_count(source: &DirectBodySource) -> Result<usize, Error> {
    crate::direct_body_source::entry_count::source(source).map_err(|_| Error::Budget)
}
pub(in crate::direct_body_source::line) fn check_source_budget(
    source: &DirectBodySource,
    budget: Budget,
) -> Result<(), Error> {
    limit(source_count(source)?, budget)
}
pub(in crate::direct_body_source::line) fn check_output_budget(
    topology: &BRepTopology,
    roots: usize,
    previous: &DirectBodySource,
    budget: Budget,
) -> Result<(), Error> {
    // Line保留全部旧解析支撑，不制造另一Circle池；其表项按与Source输入相同单位收费。
    let count = rcmg_topo::exact_brep_entry_count(topology)
        .map_err(|_| Error::Budget)?
        .checked_add(roots)
        .and_then(|n| n.checked_add(previous.analytic_curves.as_ref().map_or(0, Vec::len)))
        .and_then(|n| {
            n.checked_add(crate::direct_body_source::native_parameter_entry_count(previous).ok()?)
        })
        .ok_or(Error::Budget)?;
    limit(count, budget)
}
fn limit(count: usize, budget: Budget) -> Result<(), Error> {
    if count > budget.max_source_elements {
        Err(Error::Budget)
    } else {
        Ok(())
    }
}
#[cfg(test)]
#[path = "budget/tests.rs"]
mod tests;
