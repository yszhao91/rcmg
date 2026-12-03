//! 多凸体集合的完整精确布尔组合。

extern crate alloc;

use alloc::{format, string::String, vec, vec::Vec};
use core::fmt;

use crate::{
    ExactBooleanOperation, ExactConvexIntersection, ExactConvexSolid, ExactConvexSplitError,
    intersect_convex_solids, split_convex_solid,
};

/// 凸平面实体集合的精确布尔结果。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactConvexBooleanResult {
    /// 执行的操作。
    pub operation: ExactBooleanOperation,
    /// 互不重叠的结果凸体单元。
    pub solids: Vec<ExactConvexSolid>,
}

/// 凸实体集合布尔失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactConvexBooleanError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 目标实体集合为空。
    MissingTarget,
    /// 工具特征集合为空或某个工具特征没有实体。
    MissingTool,
    /// 实体平面分割失败。
    Split(ExactConvexSplitError),
    /// 凸实体交集重建失败。
    Intersection(String),
}

impl fmt::Display for ExactConvexBooleanError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTolerance => formatter.write_str("凸布尔容差必须是有限正数"),
            Self::MissingTarget => formatter.write_str("凸布尔目标实体集合为空"),
            Self::MissingTool => formatter.write_str("凸布尔工具特征没有实体"),
            Self::Split(error) => write!(formatter, "凸布尔实体分割失败: {error}"),
            Self::Intersection(error) => write!(formatter, "凸布尔交集失败: {error}"),
        }
    }
}

/// 顺序执行一个目标特征与多个工具特征的凸平面精确布尔。
///
/// 每个外层工具项代表一个特征，其内部凸体按并集语义组成该特征。
pub fn boolean_convex_sets(
    target: Vec<ExactConvexSolid>,
    tools: Vec<Vec<ExactConvexSolid>>,
    operation: ExactBooleanOperation,
    source_prefix: &str,
    tolerance: f32,
) -> Result<ExactConvexBooleanResult, ExactConvexBooleanError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(ExactConvexBooleanError::InvalidTolerance);
    }
    if target.is_empty() {
        return Err(ExactConvexBooleanError::MissingTarget);
    }
    if tools.is_empty() || tools.iter().any(Vec::is_empty) {
        return Err(ExactConvexBooleanError::MissingTool);
    }
    let mut current = target;
    for (tool_index, tool) in tools.into_iter().enumerate() {
        let prefix = format!("{source_prefix}/tool/{tool_index}");
        current = match operation {
            ExactBooleanOperation::Union => union_sets(current, tool, &prefix, tolerance)?,
            ExactBooleanOperation::Intersection => intersection_sets(&current, &tool, tolerance)?,
            ExactBooleanOperation::Difference => {
                difference_sets(current, &tool, &prefix, tolerance)?
            }
            ExactBooleanOperation::SymmetricDifference => {
                symmetric_difference_sets(current, tool, &prefix, tolerance)?
            }
        };
        if current.is_empty() && operation != ExactBooleanOperation::Union {
            break;
        }
    }
    Ok(ExactConvexBooleanResult {
        operation,
        solids: current,
    })
}

fn intersection_sets(
    first: &[ExactConvexSolid],
    second: &[ExactConvexSolid],
    tolerance: f32,
) -> Result<Vec<ExactConvexSolid>, ExactConvexBooleanError> {
    let mut result = Vec::new();
    for a in first {
        for b in second {
            match intersect_convex_solids(a, b, tolerance)
                .map_err(|error| ExactConvexBooleanError::Intersection(error.to_string()))?
            {
                ExactConvexIntersection::Solid(solid) => result.push(solid),
                ExactConvexIntersection::Empty | ExactConvexIntersection::LowerDimensional => {}
            }
        }
    }
    Ok(result)
}

fn difference_sets(
    minuends: Vec<ExactConvexSolid>,
    subtrahends: &[ExactConvexSolid],
    source_prefix: &str,
    tolerance: f32,
) -> Result<Vec<ExactConvexSolid>, ExactConvexBooleanError> {
    let mut current = minuends;
    for (subtrahend_index, subtrahend) in subtrahends.iter().enumerate() {
        let mut next = Vec::new();
        for (minuend_index, minuend) in current.into_iter().enumerate() {
            let prefix = format!("{source_prefix}/subtract/{subtrahend_index}/{minuend_index}");
            next.extend(subtract_convex(minuend, subtrahend, &prefix, tolerance)?);
        }
        current = next;
        if current.is_empty() {
            break;
        }
    }
    Ok(current)
}

fn subtract_convex(
    minuend: ExactConvexSolid,
    subtrahend: &ExactConvexSolid,
    source_prefix: &str,
    tolerance: f32,
) -> Result<Vec<ExactConvexSolid>, ExactConvexBooleanError> {
    match intersect_convex_solids(&minuend, subtrahend, tolerance)
        .map_err(|error| ExactConvexBooleanError::Intersection(error.to_string()))?
    {
        ExactConvexIntersection::Empty | ExactConvexIntersection::LowerDimensional => {
            return Ok(vec![minuend]);
        }
        ExactConvexIntersection::Solid(_) => {}
    }
    let mut inside_candidates = vec![minuend];
    let mut outside_pieces = Vec::new();
    for (plane_index, face) in subtrahend.faces.iter().enumerate() {
        let mut next_inside = Vec::new();
        for (candidate_index, candidate) in inside_candidates.into_iter().enumerate() {
            let source = format!("{source_prefix}/plane/{plane_index}/{candidate_index}");
            let mut split = split_convex_solid(&candidate, face.boundary.plane, &source, tolerance)
                .map_err(ExactConvexBooleanError::Split)?;
            // 刀具平面形成的封盖继承原始刀具面的来源，而非临时步骤名称。
            for piece in [&mut split.positive, &mut split.negative]
                .into_iter()
                .flatten()
            {
                for cap in &mut piece.faces {
                    if cap.source_names.iter().any(|name| name == &source) {
                        cap.source_names.clone_from(&face.source_names);
                    }
                }
            }
            if let Some(outside) = split.positive {
                outside_pieces.push(outside);
            }
            if let Some(inside) = split.negative {
                next_inside.push(inside);
            }
        }
        inside_candidates = next_inside;
        if inside_candidates.is_empty() {
            break;
        }
    }
    Ok(outside_pieces)
}

fn union_sets(
    mut first: Vec<ExactConvexSolid>,
    second: Vec<ExactConvexSolid>,
    source_prefix: &str,
    tolerance: f32,
) -> Result<Vec<ExactConvexSolid>, ExactConvexBooleanError> {
    for (index, solid) in second.into_iter().enumerate() {
        let source = format!("{source_prefix}/union/{index}");
        let uncovered = difference_sets(vec![solid], &first, &source, tolerance)?;
        first.extend(uncovered);
    }
    Ok(first)
}

fn symmetric_difference_sets(
    first: Vec<ExactConvexSolid>,
    second: Vec<ExactConvexSolid>,
    source_prefix: &str,
    tolerance: f32,
) -> Result<Vec<ExactConvexSolid>, ExactConvexBooleanError> {
    let first_only = difference_sets(
        first.clone(),
        &second,
        &format!("{source_prefix}/target"),
        tolerance,
    )?;
    let mut second_only =
        difference_sets(second, &first, &format!("{source_prefix}/tool"), tolerance)?;
    let mut result = first_only;
    result.append(&mut second_only);
    Ok(result)
}
