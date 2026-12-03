//! 框架构件端部裁切的精确凸体布尔内核。

use rcmg_topo::BRepTopology;

use crate::ExactBooleanOperation;
use crate::exact_convex::ExactConvexSolid;
use crate::exact_convex_boolean::{ExactConvexBooleanError, boolean_convex_sets};
use crate::exact_convex_brep::{ConvexBRepError, brep_from_convex_solid, convex_solids_from_brep};

/// 框架端部裁切结果。
#[derive(Debug, Clone)]
pub struct ExactFrameEndTrimResult {
    /// 裁切后的单实体拓扑。
    pub topology: BRepTopology,
    /// 重建面到输入面的来源映射。
    pub face_sources: Vec<Vec<String>>,
}

/// 框架端部裁切失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactFrameEndTrimError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 目标或工具来源标识为空。
    MissingSource,
    /// 目标 B-Rep 不能转换为受支持的凸平面实体。
    TargetAdapter(ConvexBRepError),
    /// 工具 B-Rep 不能转换为受支持的凸平面实体。
    ToolAdapter(ConvexBRepError),
    /// 当前阶段只接受目标和工具各一个凸实体。
    RequiresSingleConvexSolid,
    /// 精确差集失败。
    Boolean(ExactConvexBooleanError),
    /// 目标与工具没有相交。
    NoIntersection,
    /// 差集没有保持单实体。
    ResultIsNotSingleSolid,
    /// 结果凸体不能重建为有效 B-Rep。
    Rebuild(ConvexBRepError),
}

/// 使用单个凸平面工具体裁切单个凸平面目标构件。
///
/// 当前内核有意限制为单实体凸多面体。非凸、空心和曲面构件必须由更高层
/// 先分解为受支持的精确实体，不能在此处静默退化为近似裁切。
pub fn trim_frame_member_by_convex_tool(
    target: &BRepTopology,
    tool: &BRepTopology,
    target_source: &str,
    tool_source: &str,
    tolerance: f32,
) -> Result<ExactFrameEndTrimResult, ExactFrameEndTrimError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(ExactFrameEndTrimError::InvalidTolerance);
    }
    if target_source.trim().is_empty() || tool_source.trim().is_empty() {
        return Err(ExactFrameEndTrimError::MissingSource);
    }

    let target_solids = convex_solids_from_brep(target, target_source, tolerance)
        .map_err(ExactFrameEndTrimError::TargetAdapter)?;
    let tool_solids = convex_solids_from_brep(tool, tool_source, tolerance)
        .map_err(ExactFrameEndTrimError::ToolAdapter)?;
    if target_solids.len() != 1 || tool_solids.len() != 1 {
        return Err(ExactFrameEndTrimError::RequiresSingleConvexSolid);
    }

    let original: Vec<ExactConvexSolid> = target_solids.clone();
    let result = boolean_convex_sets(
        target_solids,
        vec![tool_solids],
        ExactBooleanOperation::Difference,
        target_source,
        tolerance,
    )
    .map_err(ExactFrameEndTrimError::Boolean)?;
    if result.solids == original {
        return Err(ExactFrameEndTrimError::NoIntersection);
    }
    if result.solids.len() != 1 {
        return Err(ExactFrameEndTrimError::ResultIsNotSingleSolid);
    }

    let rebuilt = brep_from_convex_solid(&result.solids[0], tolerance)
        .map_err(ExactFrameEndTrimError::Rebuild)?;
    Ok(ExactFrameEndTrimResult {
        topology: rebuilt.topology,
        face_sources: rebuilt.face_sources,
    })
}
