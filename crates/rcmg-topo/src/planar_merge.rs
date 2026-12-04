//! 显式共面分隔边的原子聚面；复用删边边界计划、参数域分类、区域装配及根压实。
//! 不焊点、不合并共线边，不把显示分类当作几何资格，也不自动处理作者分区。
mod region;
mod remap;
#[cfg(test)]
mod tests;
mod types;
pub use types::*;

use crate::{BRepTopology, EdgeId, ExactTopologyEntity, FaceId, SurfaceGeometry};
use alloc::{vec, vec::Vec};

/// 合并调用者明确授权的共面分隔边；错误时借用的原拓扑逐项不变。
/// 原面域须已通过调用者的完整几何审核；投影器负责原生曲线的整trim共面证书。
/// 原面域不重叠的排列资格由调用者提供；本函数不另做相交/布尔，输出提交前
/// 仍须完整几何/实体审计。CAD统一出口执行该审计，独立调用者也不得省略。
/// 图/边界计划使用唯一公共Owner，不吞掉未选边，也不把退役面声明为未变复制。
pub fn merge_planar_brep_faces<P: PlanarBRepProjection>(
    source: &BRepTopology,
    roots: &[ExactTopologyEntity],
    separators: &[EdgeId],
    options: PlanarBRepMergeOptions,
    projection: &mut P,
) -> Result<PlanarBRepMergeResult, PlanarBRepMergeError<P::Error>> {
    use PlanarBRepMergeError as Error;
    let count = crate::exact_brep_entry_count(source).map_err(Error::Compaction)?;
    if count
        .checked_add(roots.len())
        .is_none_or(|n| n > options.max_entries)
    {
        return Err(Error::Budget);
    }
    crate::exact_validation::validate_exact_brep_roots_with_policy(
        source,
        roots,
        options.root_policy,
    )
    .map_err(|_| Error::InvalidSelection)?;
    let plan = crate::plan_brep_edge_erase(source, separators, options.max_entries)
        .map_err(Error::Plan)?;
    if !plan.invalid_faces.is_empty() || plan.merged_domains.is_empty() {
        return Err(Error::InvalidSelection);
    }
    // 独立边、非共面边或同面缝不因共享擦除计划而获得“聚面”删除资格。
    let eligible = source.planar_partition_edges();
    if separators
        .iter()
        .any(|id| !eligible.get(id.0).copied().unwrap_or(false))
    {
        return Err(Error::InvalidSelection);
    }
    let mut candidate = source.clone();
    let mut replacements = (0..source.faces.len()).map(FaceId).collect::<Vec<_>>();
    let mut origins = (0..source.faces.len())
        .map(|i| vec![FaceId(i)])
        .collect::<Vec<_>>();
    for domain in &plan.merged_domains {
        let original = &source.faces[domain.sources[0].0];
        let SurfaceGeometry::Plane(plane) = original.surface else {
            return Err(Error::InvalidSelection);
        };
        let region = region::build(source, domain, plane, projection)?;
        // 异原生框的源面仍归入谱系；只有同框面可复用原Loop/native pcurve身份。
        let previous = domain
            .sources
            .iter()
            .copied()
            .filter(|id| {
                matches!(source.faces[id.0].surface, SurfaceGeometry::Plane(p) if p == plane)
                    && source.faces[id.0].orientation == original.orientation
            })
            .collect::<Vec<_>>();
        let assembled = crate::assemble_planar_brep_regions_in_place(
            &mut candidate,
            &original.surface,
            original.orientation,
            &previous,
            &[region],
            options.max_entries,
        )
        .map_err(Error::Assembly)?;
        let new_face = assembled.faces[0];
        if new_face.0 < source.faces.len() {
            return Err(Error::InvalidSelection);
        }
        origins.push(domain.sources.clone());
        for old in &domain.sources {
            replacements[old.0] = new_face;
        }
    }
    remap::finish(
        source,
        roots,
        separators,
        remap::Candidate {
            topology: candidate,
            replacements,
            origins,
        },
        options,
    )
}
