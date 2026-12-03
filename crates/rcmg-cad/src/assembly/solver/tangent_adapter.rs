//! 装配配合引用到纯相切几何评估的适配层。
//!
//! 该模块拥有稳定配合引用、局部几何和刚体位姿之间的装配语义，
//! 纯解析算法仍由 `tangent_geometry` 唯一实现。

use super::*;

/// 使用装配体中的当前组件位姿评估相切配合。
pub(super) fn evaluate_current_mate_tangent(
    assembly: &Assembly,
    mate: &MateConstraint,
    alignment: Alignment,
    contact_mode: TangentContactMode,
) -> AssemblyResult<tangent_geometry::TangentEvaluation> {
    let first = mate
        .entities
        .first()
        .ok_or_else(|| AssemblyError::InvalidMateEntity("相切配合缺少第一个实体".into()))?;
    let second = mate
        .entities
        .get(1)
        .ok_or_else(|| AssemblyError::InvalidMateEntity("相切配合缺少第二个实体".into()))?;
    let first_transform = assembly
        .get_component(first.component_id())
        .ok_or(AssemblyError::ComponentNotFound(first.component_id()))?
        .transform;
    let second_transform = assembly
        .get_component(second.component_id())
        .ok_or(AssemblyError::ComponentNotFound(second.component_id()))?
        .transform;
    evaluate_mate_tangent(
        assembly,
        mate,
        first_transform,
        second_transform,
        alignment,
        contact_mode,
    )
}

/// 在指定的两个组件位姿下评估相切配合。
pub(super) fn evaluate_mate_tangent(
    assembly: &Assembly,
    mate: &MateConstraint,
    first_transform: CoordinateSystem,
    second_transform: CoordinateSystem,
    alignment: Alignment,
    contact_mode: TangentContactMode,
) -> AssemblyResult<tangent_geometry::TangentEvaluation> {
    let first = mate
        .entities
        .first()
        .ok_or_else(|| AssemblyError::InvalidMateEntity("相切配合缺少第一个实体".into()))?;
    let second = mate
        .entities
        .get(1)
        .ok_or_else(|| AssemblyError::InvalidMateEntity("相切配合缺少第二个实体".into()))?;
    let first_local = assembly
        .get_mate_entity_geometry(first.component_id(), first.entity_id())
        .ok_or_else(|| AssemblyError::InvalidMateEntity("相切配合第一个实体没有解析几何".into()))?;
    let second_local = assembly
        .get_mate_entity_geometry(second.component_id(), second.entity_id())
        .ok_or_else(|| AssemblyError::InvalidMateEntity("相切配合第二个实体没有解析几何".into()))?;
    let first_world = super::super::transform_geometry_data(first_local, &first_transform);
    let second_world = super::super::transform_geometry_data(second_local, &second_transform);
    evaluate_tangent(&first_world, &second_world, alignment, contact_mode)
}
