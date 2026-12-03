//! 精确 B-Rep 布尔运算的公共契约与分离体快速路径。
//!
//! 本模块不使用三角网格冒充精确结果。严格分离的实体可以直接给出可证明正确的
//! 多实体结果；存在接触或包围盒重叠时，必须进入后续曲面求交、面分裂和分类阶段。

extern crate alloc;

use alloc::{string::String, vec, vec::Vec};
use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::BRepTopology;

/// 精确实体布尔类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactBooleanOperation {
    /// 并集。
    Union,
    /// 交集。
    Intersection,
    /// 目标体减去工具体。
    Difference,
    /// 对称差。
    SymmetricDifference,
}

/// 精确实体的轴对齐包围盒。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactBounds {
    /// 最小角点。
    pub min: XYZ<f32>,
    /// 最大角点。
    pub max: XYZ<f32>,
}

impl ExactBounds {
    /// 创建经过有限值和范围验证的包围盒。
    pub fn new(min: XYZ<f32>, max: XYZ<f32>) -> Result<Self, ExactBooleanError> {
        let values = [min.x, min.y, min.z, max.x, max.y, max.z];
        if values.iter().any(|value| !value.is_finite())
            || min.x > max.x
            || min.y > max.y
            || min.z > max.z
        {
            return Err(ExactBooleanError::InvalidBounds);
        }
        Ok(Self { min, max })
    }
}

/// 布尔操作数，保留来源名称与原始精确拓扑。
#[derive(Debug, Clone)]
pub struct ExactBooleanOperand {
    /// 稳定来源名称。
    pub source_name: String,
    /// 权威 B-Rep 拓扑。
    pub topology: BRepTopology,
    /// 拓扑的保守包围盒。
    pub bounds: ExactBounds,
}

/// 包围盒阶段对两个操作数的关系判定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactBoundsRelation {
    /// 存在严格分离轴，不可能相交。
    Disjoint,
    /// 至少一个轴只在容差范围内接触。
    TouchingCandidate,
    /// 三个轴均有正重叠，需要曲面求交。
    OverlapCandidate,
}

/// 一次宽相位关系记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactBooleanRelation {
    /// 目标体来源。
    pub target_source: String,
    /// 工具体来源。
    pub tool_source: String,
    /// 判定关系。
    pub relation: ExactBoundsRelation,
}

/// 精确布尔产生的一个独立实体体块。
#[derive(Debug, Clone)]
pub struct ExactBooleanBody {
    /// 对此体块有贡献的来源。
    pub source_names: Vec<String>,
    /// 未离散化的 B-Rep 拓扑。
    pub topology: BRepTopology,
}

/// 精确布尔结果，可自然表达零体、单体和多体。
#[derive(Debug, Clone)]
pub struct ExactBooleanResult {
    /// 执行的布尔类型。
    pub operation: ExactBooleanOperation,
    /// 结果体块。
    pub bodies: Vec<ExactBooleanBody>,
    /// 宽相位判定记录。
    pub relations: Vec<ExactBooleanRelation>,
}

/// 精确布尔失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactBooleanError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 包围盒非法。
    InvalidBounds,
    /// 来源名称为空或重复。
    InvalidSource,
    /// 至少需要一个工具体。
    MissingTool,
    /// 必须继续执行曲面求交、面分裂和内外分类。
    SurfaceIntersectionRequired {
        /// 目标体来源。
        target_source: String,
        /// 工具体来源。
        tool_source: String,
        /// 宽相位候选关系。
        relation: ExactBoundsRelation,
    },
}

impl fmt::Display for ExactBooleanError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTolerance => write!(formatter, "精确布尔容差必须是有限正数"),
            Self::InvalidBounds => write!(formatter, "精确布尔包围盒非法"),
            Self::InvalidSource => write!(formatter, "精确布尔来源名称为空或重复"),
            Self::MissingTool => write!(formatter, "精确布尔至少需要一个工具体"),
            Self::SurfaceIntersectionRequired {
                target_source,
                tool_source,
                relation,
            } => write!(
                formatter,
                "实体 {target_source} 与 {tool_source} 的关系为 {relation:?}，需要曲面求交与面分裂"
            ),
        }
    }
}

/// 精确布尔执行器。
#[derive(Debug, Clone, Copy)]
pub struct ExactBooleanEngine {
    tolerance: f32,
}

impl ExactBooleanEngine {
    /// 创建执行器。
    pub fn new(tolerance: f32) -> Result<Self, ExactBooleanError> {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            return Err(ExactBooleanError::InvalidTolerance);
        }
        Ok(Self { tolerance })
    }

    /// 执行严格分离体的精确布尔快速路径。
    pub fn execute(
        &self,
        target: ExactBooleanOperand,
        tools: Vec<ExactBooleanOperand>,
        operation: ExactBooleanOperation,
    ) -> Result<ExactBooleanResult, ExactBooleanError> {
        validate_sources(&target, &tools)?;
        if tools.is_empty() {
            return Err(ExactBooleanError::MissingTool);
        }
        let relations = tools
            .iter()
            .map(|tool| ExactBooleanRelation {
                target_source: target.source_name.clone(),
                tool_source: tool.source_name.clone(),
                relation: relation(target.bounds, tool.bounds, self.tolerance),
            })
            .collect::<Vec<_>>();
        if let Some(item) = relations
            .iter()
            .find(|item| item.relation != ExactBoundsRelation::Disjoint)
        {
            return Err(ExactBooleanError::SurfaceIntersectionRequired {
                target_source: item.target_source.clone(),
                tool_source: item.tool_source.clone(),
                relation: item.relation,
            });
        }
        let bodies = disjoint_result(target, tools, operation);
        Ok(ExactBooleanResult {
            operation,
            bodies,
            relations,
        })
    }
}

fn validate_sources(
    target: &ExactBooleanOperand,
    tools: &[ExactBooleanOperand],
) -> Result<(), ExactBooleanError> {
    if target.source_name.trim().is_empty()
        || tools.iter().any(|tool| tool.source_name.trim().is_empty())
    {
        return Err(ExactBooleanError::InvalidSource);
    }
    let mut names = vec![target.source_name.as_str()];
    for tool in tools {
        if names.contains(&tool.source_name.as_str()) {
            return Err(ExactBooleanError::InvalidSource);
        }
        names.push(tool.source_name.as_str());
    }
    Ok(())
}

fn relation(a: ExactBounds, b: ExactBounds, tolerance: f32) -> ExactBoundsRelation {
    let overlaps = [
        a.max.x.min(b.max.x) - a.min.x.max(b.min.x),
        a.max.y.min(b.max.y) - a.min.y.max(b.min.y),
        a.max.z.min(b.max.z) - a.min.z.max(b.min.z),
    ];
    if overlaps.iter().any(|value| *value < -tolerance) {
        ExactBoundsRelation::Disjoint
    } else if overlaps.iter().any(|value| *value <= tolerance) {
        ExactBoundsRelation::TouchingCandidate
    } else {
        ExactBoundsRelation::OverlapCandidate
    }
}

fn disjoint_result(
    target: ExactBooleanOperand,
    tools: Vec<ExactBooleanOperand>,
    operation: ExactBooleanOperation,
) -> Vec<ExactBooleanBody> {
    match operation {
        ExactBooleanOperation::Intersection => Vec::new(),
        ExactBooleanOperation::Difference => vec![body(target)],
        ExactBooleanOperation::Union | ExactBooleanOperation::SymmetricDifference => {
            let mut bodies = Vec::with_capacity(tools.len() + 1);
            bodies.push(body(target));
            bodies.extend(tools.into_iter().map(body));
            bodies
        }
    }
}

fn body(operand: ExactBooleanOperand) -> ExactBooleanBody {
    ExactBooleanBody {
        source_names: vec![operand.source_name],
        topology: operand.topology,
    }
}
