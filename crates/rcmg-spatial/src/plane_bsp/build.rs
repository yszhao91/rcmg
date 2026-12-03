use alloc::{boxed::Box, vec::Vec};
use rcmg_core::FloatScalar;

use super::{
    PlaneBspBuildError, PlaneBspBuildReport, PlaneBspNode, PlaneBspOptions,
    PlanePartitionPrimitive, PlaneRelation,
};

pub(crate) fn build_node<P: PlanePartitionPrimitive<T>, T: FloatScalar>(
    primitives: Vec<P>,
    depth: usize,
    options: PlaneBspOptions<T>,
    report: &mut PlaneBspBuildReport,
) -> Result<Option<Box<PlaneBspNode<P, T>>>, PlaneBspBuildError> {
    if primitives.is_empty() {
        return Ok(None);
    }
    if depth >= options.max_depth {
        return Err(PlaneBspBuildError::DepthBudgetExceeded);
    }
    if report.node_count >= options.max_nodes {
        return Err(PlaneBspBuildError::NodeBudgetExceeded);
    }
    report.node_count += 1;
    report.maximum_depth = report.maximum_depth.max(depth + 1);

    let plane = primitives[0].partition_plane()?;
    super::types::validate_plane(&plane)?;
    let mut coplanar = Vec::new();
    let mut front = Vec::new();
    let mut back = Vec::new();
    for (index, primitive) in primitives.into_iter().enumerate() {
        let relation = primitive.classify_against(&plane, options.tolerance)?;
        // 分割面必须在请求容差内支撑其来源；数值不自洽不能递归到预算耗尽。
        if index == 0 && relation != PlaneRelation::Coplanar {
            return Err(PlaneBspBuildError::NumericalFailure);
        }
        match relation {
            PlaneRelation::Front => front.push(primitive),
            PlaneRelation::Back => back.push(primitive),
            PlaneRelation::Coplanar => coplanar.push(primitive),
            PlaneRelation::Spanning => {
                let split = primitive.split_by_plane(&plane, options.tolerance)?;
                if split.front.is_empty() || split.back.is_empty() {
                    return Err(PlaneBspBuildError::UnproductiveSplit);
                }
                report.split_count += 1;
                report.output_fragments += split.front.len() + split.back.len();
                front.extend(split.front);
                back.extend(split.back);
            }
        }
    }

    Ok(Some(Box::new(PlaneBspNode {
        plane,
        coplanar,
        front: build_node(front, depth + 1, options, report)?,
        back: build_node(back, depth + 1, options, report)?,
    })))
}
