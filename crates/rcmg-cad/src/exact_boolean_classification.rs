//! 精确布尔分裂面片的统一成员关系判定。

use crate::ExactBooleanOperation;
use crate::{
    AnalyticSolidError, ExactAnalyticSolid, ExactShellClassifierError, ExactShellPointLocation,
    PreparedAnalyticRegion, PreparedAnalyticShell,
};
use rcmg_core::XYZ;

/// 面片来自哪个布尔操作数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BooleanOperandSide {
    /// 目标实体 A。
    Target,
    /// 工具体 B。
    Tool,
}

/// 对分裂面片的最终处理决定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BooleanFragmentDecision {
    /// 保留面片原有朝向。
    Keep,
    /// 保留面片并反转朝向。
    KeepReversed,
    /// 面片不属于结果边界。
    Discard,
}

/// 面片法向两侧在另一个实体中的成员关系。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OtherSolidNeighborhood {
    /// 沿面片负法向微偏移的位置是否位于另一个实体内。
    pub negative_inside: bool,
    /// 沿面片正法向微偏移的位置是否位于另一个实体内。
    pub positive_inside: bool,
}

/// 为布尔面片提供另一个实体在法向两侧的成员关系。
///
/// 解析原语、混合解析 B-Rep 和后续精确 NURBS 壳都通过此端口接入统一决策逻辑。
pub trait BooleanNeighborhoodClassifier {
    /// 分类器实现返回的错误类型。
    type Error;

    /// 分类采样点沿法向两侧相对于另一操作数的位置。
    fn classify_other_neighborhood(
        &self,
        point: XYZ<f32>,
        outward_normal: XYZ<f32>,
        probe_distance: f32,
        tolerance: f32,
    ) -> Result<OtherSolidNeighborhood, Self::Error>;
}

/// 根据两侧成员关系决定分裂面片是否构成结果边界。
///
/// 输入面片必须使用实体外向法线，因此其负侧属于自身实体、正侧不属于自身实体。
/// 该层只依据集合成员关系决定边界朝向；重合面的唯一归属必须由持有几何重合证据的
/// 上层策略裁决，禁止在成员关系真值表中猜测重合关系。
pub fn classify_boolean_fragment(
    operation: ExactBooleanOperation,
    owner: BooleanOperandSide,
    other: OtherSolidNeighborhood,
) -> BooleanFragmentDecision {
    let (target, tool) = match owner {
        BooleanOperandSide::Target => (
            OtherSolidNeighborhood {
                negative_inside: true,
                positive_inside: false,
            },
            other,
        ),
        BooleanOperandSide::Tool => (
            other,
            OtherSolidNeighborhood {
                negative_inside: true,
                positive_inside: false,
            },
        ),
    };
    classify_boolean_result_neighborhoods(operation, target, tool)
}

/// 根据面片两侧相对于两个完整操作数的成员关系决定最终结果边界。
///
/// 与 [`classify_boolean_fragment`] 不同，本函数不假设候选面仍是其来源操作数的
/// 外边界。复合体经过连续布尔后可能暂时携带内部面，双操作数查询可在下一次事务
/// 中稳定淘汰这些两侧都属于结果域的片段。
pub fn classify_boolean_result_neighborhoods(
    operation: ExactBooleanOperation,
    target: OtherSolidNeighborhood,
    tool: OtherSolidNeighborhood,
) -> BooleanFragmentDecision {
    let negative_result = membership(
        operation,
        target.negative_inside,
        tool.negative_inside,
    );
    let positive_result = membership(
        operation,
        target.positive_inside,
        tool.positive_inside,
    );
    match (negative_result, positive_result) {
        (true, false) => BooleanFragmentDecision::Keep,
        (false, true) => BooleanFragmentDecision::KeepReversed,
        (false, false) | (true, true) => BooleanFragmentDecision::Discard,
    }
}

/// 使用任意成员关系分类器执行统一布尔面片决策。
pub fn classify_boolean_fragment_with<C: BooleanNeighborhoodClassifier>(
    operation: ExactBooleanOperation,
    owner: BooleanOperandSide,
    other_solid: &C,
    point: XYZ<f32>,
    outward_normal: XYZ<f32>,
    probe_distance: f32,
    tolerance: f32,
) -> Result<BooleanFragmentDecision, C::Error> {
    let neighborhood = other_solid.classify_other_neighborhood(
        point,
        outward_normal,
        probe_distance,
        tolerance,
    )?;
    Ok(classify_boolean_fragment(operation, owner, neighborhood))
}

/// 使用解析实体的法向两侧探针直接分类一个布尔面片。
pub fn classify_analytic_boolean_fragment(
    operation: ExactBooleanOperation,
    owner: BooleanOperandSide,
    other_solid: ExactAnalyticSolid,
    point: XYZ<f32>,
    outward_normal: XYZ<f32>,
    probe_distance: f32,
    tolerance: f32,
) -> Result<BooleanFragmentDecision, AnalyticSolidError> {
    classify_boolean_fragment_with(
        operation,
        owner,
        &other_solid,
        point,
        outward_normal,
        probe_distance,
        tolerance,
    )
}

impl BooleanNeighborhoodClassifier for ExactAnalyticSolid {
    type Error = AnalyticSolidError;

    fn classify_other_neighborhood(
        &self,
        point: XYZ<f32>,
        outward_normal: XYZ<f32>,
        probe_distance: f32,
        tolerance: f32,
    ) -> Result<OtherSolidNeighborhood, Self::Error> {
        ExactAnalyticSolid::classify_neighborhood(
            self,
            point,
            outward_normal,
            probe_distance,
            tolerance,
        )
    }
}

impl BooleanNeighborhoodClassifier for PreparedAnalyticShell {
    type Error = ExactShellClassifierError;

    fn classify_other_neighborhood(
        &self,
        point: XYZ<f32>,
        outward_normal: XYZ<f32>,
        probe_distance: f32,
        tolerance: f32,
    ) -> Result<OtherSolidNeighborhood, Self::Error> {
        classify_prepared_neighborhood(point, outward_normal, probe_distance, tolerance, |sample| {
            self.classify_point(sample)
        })
    }
}

impl BooleanNeighborhoodClassifier for PreparedAnalyticRegion {
    type Error = ExactShellClassifierError;

    fn classify_other_neighborhood(
        &self,
        point: XYZ<f32>,
        outward_normal: XYZ<f32>,
        probe_distance: f32,
        tolerance: f32,
    ) -> Result<OtherSolidNeighborhood, Self::Error> {
        classify_prepared_neighborhood(point, outward_normal, probe_distance, tolerance, |sample| {
            self.classify_point(sample)
        })
    }
}

fn classify_prepared_neighborhood(
    point: XYZ<f32>,
    outward_normal: XYZ<f32>,
    probe_distance: f32,
    tolerance: f32,
    classify: impl Fn(XYZ<f32>) -> Result<ExactShellPointLocation, ExactShellClassifierError>,
) -> Result<OtherSolidNeighborhood, ExactShellClassifierError> {
    let normal_length = outward_normal.length();
    if !finite(point)
        || !normal_length.is_finite()
        || normal_length <= 1.0e-12
        || !probe_distance.is_finite()
        || probe_distance <= 0.0
        || !tolerance.is_finite()
        || tolerance < 0.0
    {
        return Err(ExactShellClassifierError::InvalidInput);
    }
    let normal = outward_normal / normal_length;
    let negative = classify(point - normal * probe_distance)?;
    let positive = classify(point + normal * probe_distance)?;
    Ok(OtherSolidNeighborhood {
        negative_inside: shell_inside(negative)?,
        positive_inside: shell_inside(positive)?,
    })
}

fn shell_inside(location: ExactShellPointLocation) -> Result<bool, ExactShellClassifierError> {
    match location {
        ExactShellPointLocation::Inside => Ok(true),
        ExactShellPointLocation::Outside => Ok(false),
        ExactShellPointLocation::Boundary => Err(ExactShellClassifierError::AmbiguousPoint),
    }
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}

const fn membership(operation: ExactBooleanOperation, target: bool, tool: bool) -> bool {
    match operation {
        ExactBooleanOperation::Union => target || tool,
        ExactBooleanOperation::Intersection => target && tool,
        ExactBooleanOperation::Difference => target && !tool,
        ExactBooleanOperation::SymmetricDifference => target != tool,
    }
}

#[cfg(test)]
mod tests;
