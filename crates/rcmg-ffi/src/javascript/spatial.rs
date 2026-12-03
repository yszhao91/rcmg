//! 原 BVH 的有界输入和只读树导出；不在 FFI 重建第二棵树或重写遍历。
use rcmg_core::XYZ;
use rcmg_geometry::AABB;
use rcmg_spatial::query_work::{SpatialQueryBudget, validate_bounds};
use rcmg_spatial::{BVHNode, BvhBuildOptions, BvhBuildStrategy, BvhIndex};

fn bounds(values: &[f64]) -> Result<AABB, String> {
    let values: &[f64; 6] = values.try_into().map_err(|_| "ExpectedBounds6")?;
    // 原 Median 使用中心(min+max)/2和全树size(max-min)；四分之一范围保证两者有限。
    // exact往返也拒绝非零下溢，输出绝不伪装为通用f64 BVH。
    if values.iter().any(|&value| {
        !value.is_finite()
            || value.abs() > f64::from(f32::MAX) / 4.0
            || f64::from(value as f32) != value
    }) {
        return Err("BvhCoordinateRequiresExactBoundedF32".into());
    }
    let bounds = AABB::from_min_max(
        XYZ::new(values[0] as f32, values[1] as f32, values[2] as f32),
        XYZ::new(values[3] as f32, values[4] as f32, values[5] as f32),
    );
    validate_bounds(&bounds).map_err(|error| format!("Bvh.{error:?}"))?;
    Ok(bounds)
}

pub(super) fn query_bvh(
    values: &[f64],
    query: &[f64],
    max_nodes: u32,
    max_candidates: u32,
) -> Result<Vec<f64>, String> {
    if !values.len().is_multiple_of(6) || values.len() / 6 > 4096 {
        return Err("BvhInputCapacityOrLayout".into());
    }
    let query = bounds(query)?;
    let mut entries = Vec::new();
    entries
        .try_reserve_exact(values.len() / 6)
        .map_err(|_| "Allocation")?;
    for (id, value) in values.as_chunks::<6>().0.iter().enumerate() {
        entries.push((id, bounds(value)?));
    }
    // 一个叶对应一个原输入盒，返回的是精确AABB重叠而非多物体叶宽相误报。
    // 构建无可中断接口：4096条硬上限独立于下面查询预算，不虚报逐构造工作计数。
    let index = BvhIndex::build_with_options(
        entries,
        BvhBuildOptions {
            max_leaf_size: 1,
            strategy: BvhBuildStrategy::Median,
        },
    );
    let mut budget = SpatialQueryBudget::new(max_nodes as usize, max_candidates as usize);
    let hits = index
        .query_intersections_budgeted(&query, &mut budget)
        .map_err(|error| format!("Bvh.{error:?}"))?;
    let nodes = index.tree().nodes();
    let mut output = Vec::new();
    output
        .try_reserve_exact(4 + nodes.len() * 9 + hits.len())
        .map_err(|_| "Allocation")?;
    output.extend_from_slice(&[
        nodes.len() as f64,
        hits.len() as f64,
        budget.nodes_used() as f64,
        budget.candidates_used() as f64,
    ]);
    for node in nodes {
        let aabb = node.aabb();
        output.extend_from_slice(&[
            aabb.min.x.into(),
            aabb.min.y.into(),
            aabb.min.z.into(),
            aabb.max.x.into(),
            aabb.max.y.into(),
            aabb.max.z.into(),
        ]);
        match node {
            BVHNode::Internal { left, right, .. } => {
                output.extend_from_slice(&[*left as f64, *right as f64, -1.0])
            }
            BVHNode::Leaf {
                primitive_indices, ..
            } => {
                let [id] = primitive_indices.as_slice() else {
                    return Err("BvhUnexpectedLeafLayout".into());
                };
                output.extend_from_slice(&[-1.0, -1.0, *id as f64]);
            }
        }
    }
    output.extend(hits.into_iter().map(|&id| id as f64));
    Ok(output)
}
