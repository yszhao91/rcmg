//! 有限种子发现：两面各采样一次，VP近邻配对，公共局部精化与双向追踪。
use super::{
    IntersectionError as Error, Surface, SurfaceBranch, SurfaceIntersectionSeed,
    SurfaceSearchOptions, SurfaceSearchReport, SurfaceSearchTermination as Stop,
    SurfaceTraceTermination as End,
};
use super::{
    branch,
    sampling::{self, Distance},
    trace,
};
use alloc::vec::Vec;
use rcmg_core::FloatScalar;
use rcmg_spatial::vp_tree::VpTree;

/// 搜索正则横截分支的有限候选。空集、种子耗尽均不构成无交证明。
/// 相切、重合和退化计入欠秩；未收敛与追踪失败明确保留。全局完整性恒未认证。
/// 网格及邻近配对避免旧 O(resolution^4) 求值，但 VP-tree 在退化分布下不保证对数查询。
pub fn discover_surface_intersections<T: FloatScalar + Into<f64>>(
    a: &dyn Surface<T>,
    b: &dyn Surface<T>,
    options: SurfaceSearchOptions<T>,
) -> Result<SurfaceSearchReport<T>, Error> {
    let count = sampling::validate(a, b, &options)?;
    let first = sampling::grid(a, options.resolution)?;
    let second = sampling::grid(b, options.resolution)?;
    let step = match options.step_length {
        Some(s) => s,
        None => sampling::default_step(&first, &second, options.resolution)?,
    };
    let tree = VpTree::build(
        second.into_iter().enumerate().map(|(i, s)| (i as u64, s)),
        Distance,
    )
    .map_err(|_| Error::NonFinite)?;
    let mut candidates = Vec::new();
    candidates
        .try_reserve(count * 2)
        .map_err(|_| Error::Allocation)?;
    for sample in first {
        for hit in tree.k_nearest(&sample, 2).map_err(|_| Error::NonFinite)? {
            candidates.push((
                hit.distance,
                SurfaceIntersectionSeed {
                    surface1: sample.uv,
                    surface2: hit.value.uv,
                },
            ));
        }
    }
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut report = SurfaceSearchReport {
        branches: Vec::new(),
        globally_complete: false,
        termination: Stop::SeedScheduleExhausted,
        seeds_attempted: 0,
        singular_seeds: 0,
        non_converged_seeds: 0,
        failed_traces: 0,
    };
    for (_, seed) in candidates {
        if report.seeds_attempted == options.seed_budget {
            report.termination = Stop::SeedBudget;
            break;
        }
        if report.branches.len() == options.branch_budget {
            report.termination = Stop::BranchBudget;
            break;
        }
        report.seeds_attempted += 1;
        let x = match trace::refine_seed(a, b, seed, options.tolerance) {
            Ok(x) => x,
            Err(Error::SingularJacobian) => {
                report.singular_seeds += 1;
                continue;
            }
            Err(Error::NoConvergence) => {
                report.non_converged_seeds += 1;
                continue;
            }
            Err(error) => return Err(error),
        };
        let branch = branch::from_refined(
            a,
            b,
            x,
            options.tolerance,
            step,
            options.points_per_direction,
        )?;
        if matches!(branch.start, End::RefinementFailed(_))
            || matches!(branch.end, End::RefinementFailed(_))
        {
            report.failed_traces += 1;
        }
        // 仅整段两端都在域边界时按两面的端点参数去重，不以空间同点合并交叉分支。
        if !report
            .branches
            .iter()
            .any(|old| same_boundary_branch(old, &branch))
        {
            report
                .branches
                .try_reserve(1)
                .map_err(|_| Error::Allocation)?;
            report.branches.push(branch);
        }
    }
    Ok(report)
}
fn same_boundary_branch<T: FloatScalar>(a: &SurfaceBranch<T>, b: &SurfaceBranch<T>) -> bool {
    if [a.start, a.end, b.start, b.end]
        .into_iter()
        .any(|e| e != End::ParameterBoundary)
    {
        return false;
    }
    let a = &a.intersection;
    let b = &b.intersection;
    // 精确原生参数相等才去重；不使用几何容差吞掉靠近但不同的分支。
    let direct = a.params1.first() == b.params1.first()
        && a.params1.last() == b.params1.last()
        && a.params2.first() == b.params2.first()
        && a.params2.last() == b.params2.last();
    let reverse = a.params1.first() == b.params1.last()
        && a.params1.last() == b.params1.first()
        && a.params2.first() == b.params2.last()
        && a.params2.last() == b.params2.first();
    direct || reverse
}
