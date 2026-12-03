//! BRep显式根提取与稠密压实的唯一Owner；Solid/开放面/散线/独立点共用正文。
use crate::{BRepTopology, ExactTopologyEntity, exact_validation::ExactBRepRootPolicy};
use alloc::{format, vec::Vec};
mod counts;
pub use counts::ExactBRepTableCounts;
mod rebuild;
mod retain;
mod seed_closure;
pub use seed_closure::exact_brep_seed_closure;
#[cfg(test)]
mod root_tests;
#[cfg(test)]
mod seed_tests;
mod types;
mod validation;
pub use types::*;

/// 统计完整BRep表及父子关联访问量，不含调用者根列表；溢出时明确返回Budget。
/// 计数不分配、不授予几何/所有权准入，输入与输出预算复用同一公式。
pub fn exact_brep_entry_count(topology: &BRepTopology) -> Result<usize, ExactCompactionError> {
    validation::entry_count(topology)
}

/// 从显式根子集提取闭包；被排除的原元素不会被自动当根收留。
/// 原拓扑只读，先核表/关联预算后分配；只复制保留几何，所有映射基于完整原稠密域。
/// 此函数只负责引用/所有权，不代替调用者的流形、精度及实体几何准入。
pub fn extract_exact_brep_from_roots(
    topology: &BRepTopology,
    roots: &[ExactTopologyEntity],
    policy: ExactBRepRootPolicy,
    max_entries: usize,
) -> Result<ExactBRepExtraction, ExactCompactionError> {
    extract(topology, roots, policy, max_entries, false)
}
/// 只保显式seed的闭包并集，再推导其中极大roots；seed允许父子重叠与重复。
/// seed外原孤儿不被收留；不改变严格from_roots或源codec/流形资格。
/// report.mapped_inputs逐输入保序（含重复），report.roots是输出极大根。
pub fn extract_exact_brep_from_seeds(
    topology: &BRepTopology,
    seeds: &[ExactTopologyEntity],
    policy: ExactBRepRootPolicy,
    max_entries: usize,
) -> Result<ExactBRepExtraction, ExactCompactionError> {
    extract(topology, seeds, policy, max_entries, true)
}
fn extract(
    topology: &BRepTopology,
    roots: &[ExactTopologyEntity],
    policy: ExactBRepRootPolicy,
    max_entries: usize,
    from_seeds: bool,
) -> Result<ExactBRepExtraction, ExactCompactionError> {
    use ExactCompactionError as Error;
    validation::preflight(topology, roots.len(), max_entries)?;
    topology
        .validate()
        .map_err(|e| Error::InvalidSource(format!("{e:?}")))?;
    validation::pcurves(topology)?;
    let keep = retain::from_roots(topology, roots, from_seeds)?;
    let (rebuilt, map) = rebuild::apply(topology, &keep)?;
    rebuilt
        .validate()
        .map_err(|e| Error::InvalidResult(format!("{e:?}")))?;
    validation::pcurves(&rebuilt).map_err(|e| Error::InvalidResult(format!("{e}")))?;
    let mapped_inputs = roots
        .iter()
        .map(|&r| {
            map.entity(r)
                .ok_or_else(|| Error::InvalidRoots(format!("根丢失映射 {r:?}")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let roots = if from_seeds {
        crate::exact_validation::infer_exact_brep_roots_with_policy(&rebuilt, policy)
            .map_err(|e| Error::InvalidRoots(format!("{e:?}")))?
            .roots()
            .to_vec()
    } else {
        mapped_inputs.clone()
    };
    crate::exact_validation::validate_exact_brep_roots_with_policy(&rebuilt, &roots, policy)
        .map_err(|e| Error::InvalidRoots(format!("{e:?}")))?;
    validation::preflight(&rebuilt, roots.len(), max_entries)?;
    let report = ExactCompactionReport {
        removed_vertices: removed(&map.vertices),
        removed_edges: removed(&map.edges),
        removed_loops: removed(&map.loops),
        removed_faces: removed(&map.faces),
        removed_shells: removed(&map.shells),
        removed_solids: removed(&map.solids),
        removed_pcurves: removed(&map.pcurves),
        roots,
        mapped_inputs,
        map,
    };
    Ok(ExactBRepExtraction {
        topology: rebuilt,
        report,
    })
}

/// 沿同一只读提取正文构建完成后再替换；错误时调用者原拓扑保持不变。
pub fn compact_exact_brep_from_roots(
    topology: &mut BRepTopology,
    roots: &[ExactTopologyEntity],
    policy: ExactBRepRootPolicy,
    max_entries: usize,
) -> Result<ExactCompactionReport, ExactCompactionError> {
    let extracted = extract_exact_brep_from_roots(topology, roots, policy, max_entries)?;
    *topology = extracted.topology;
    Ok(extracted.report)
}

/// 沿同一seed提取正文构建成功后替换；失败原拓扑逐字不变。
pub fn compact_exact_brep_from_seeds(
    topology: &mut BRepTopology,
    seeds: &[ExactTopologyEntity],
    policy: ExactBRepRootPolicy,
    max_entries: usize,
) -> Result<ExactCompactionReport, ExactCompactionError> {
    let extracted = extract_exact_brep_from_seeds(topology, seeds, policy, max_entries)?;
    *topology = extracted.topology;
    Ok(extracted.report)
}

/// 兼容原Solid压实入口；保MissingSolid语义，根遍历与重建不再单独实现。
pub fn compact_exact_solid_brep(
    topology: &mut BRepTopology,
) -> Result<ExactSolidCompactionReport, ExactSolidCompactionError> {
    if topology.solids.is_empty() {
        return Err(ExactCompactionError::MissingSolid);
    }
    let roots = (0..topology.solids.len())
        .map(ExactTopologyEntity::Solid)
        .collect::<Vec<_>>();
    compact_exact_brep_from_roots(
        topology,
        &roots,
        ExactBRepRootPolicy::RequireSolidOwner,
        usize::MAX,
    )
}
fn removed<T>(mapping: &[Option<T>]) -> usize {
    mapping.iter().filter(|v| v.is_none()).count()
}
