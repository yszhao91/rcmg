//! AP242 PMI 中间模型到 STEP DATA 实体的确定性编码。

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use super::bindings::{StepEntityCatalog, StepPmiTargetBinding};
use super::writer::{StepWriter, escape, refs, step_number_f64};
use super::{StepExportError, StepExportOptions};
use crate::exchange::{
    Ap242PmiItem, Ap242PmiMode, Ap242PmiPackage, Ap242ShapeAspectReference, Ap242ShapeAspectRole,
};
use crate::pmi::PmiSemantic;
use rcmg_topo::BRepTopology;

mod catalog;
mod measure;
mod native;
mod presentation;
mod semantic;
use catalog::PmiSemanticEntityCatalog;
use semantic::semantic_items;

/// STEP PMI 写入所需的产品、拓扑和单位上下文。
pub(super) struct PmiWriteContext<'a> {
    pub(super) bindings: &'a [StepPmiTargetBinding],
    pub(super) entities: &'a StepEntityCatalog,
    pub(super) topology: &'a BRepTopology,
    pub(super) options: &'a StepExportOptions,
    pub(super) product_shape: i32,
    pub(super) product_representation: i32,
    pub(super) representation_context: i32,
    pub(super) length_unit: i32,
    pub(super) angle_unit: i32,
}

/// 在现有产品形状表示中追加关联 PMI，不创建第二个产品树。
pub(super) fn write_package(
    writer: &mut StepWriter,
    package: &Ap242PmiPackage,
    context: PmiWriteContext<'_>,
) -> Result<(), StepExportError> {
    let PmiWriteContext {
        bindings,
        entities,
        topology,
        options,
        product_shape,
        product_representation,
        representation_context,
        length_unit,
        angle_unit,
    } = context;
    validate_package(package, options)?;
    let affected_measures = measure::build(package, bindings, topology)?;
    let mut prepared = Vec::new();
    let mut semantic_definitions = PmiSemanticEntityCatalog::default();
    for item in package.sorted_items() {
        let (aspects, fallback_definitions) = write_item(
            writer,
            item,
            bindings,
            entities,
            product_shape,
            product_representation,
            representation_context,
        )?;
        semantic_definitions.record_fallback(&item.id, fallback_definitions);
        semantic_definitions.record_targets(&item.id, aspects.clone());
        prepared.push(native::PreparedItem { item, aspects });
    }
    let semantic_definitions = native::write_all(
        writer,
        &prepared,
        product_shape,
        representation_context,
        length_unit,
        angle_unit,
        semantic_definitions,
    )?;
    debug_assert_eq!(semantic_definitions.len(), prepared.len());
    if package.mode == Ap242PmiMode::SemanticAndPresentation {
        presentation::write_all(
            writer,
            package,
            presentation::PresentationWriteContext {
                definitions: &semantic_definitions,
                bindings,
                entities,
                affected_measures: &affected_measures,
                product_shape,
                representation_context,
                length_unit,
            },
        )?;
    }
    Ok(())
}

fn validate_package(
    package: &Ap242PmiPackage,
    options: &StepExportOptions,
) -> Result<(), StepExportError> {
    let validation = package.validate();
    if !validation.valid {
        let message = validation
            .diagnostics
            .into_iter()
            .map(|item| item.message)
            .collect::<Vec<_>>()
            .join("; ");
        return Err(StepExportError::InvalidInput(format!(
            "AP242 PMI 校验失败: {message}"
        )));
    }
    if package.product_id != options.product_id {
        return Err(StepExportError::InvalidInput(
            "AP242 PMI product_id 必须与 STEP 产品 ID 一致".to_string(),
        ));
    }
    Ok(())
}

fn write_item(
    writer: &mut StepWriter,
    item: &Ap242PmiItem,
    bindings: &[StepPmiTargetBinding],
    entities: &StepEntityCatalog,
    product_shape: i32,
    product_representation: i32,
    representation_context: i32,
) -> Result<(Vec<i32>, Vec<i32>), StepExportError> {
    let mut representation_items = semantic_items(writer, &item.semantic);
    if let Some(presentation) = &item.presentation {
        let origin = point3(writer, presentation.origin);
        let normal = direction3(writer, presentation.normal);
        let text = direction3(writer, presentation.text_direction);
        representation_items.push(writer.add(format!(
            "AXIS2_PLACEMENT_3D('PMI_PLACEMENT',#{origin},#{normal},#{text})",
        )));
        for leader in &presentation.leader_lines {
            let points = leader
                .points
                .iter()
                .map(|point| point3(writer, point.position))
                .collect::<Vec<_>>();
            representation_items
                .push(writer.add(format!("POLYLINE('PMI_LEADER',{})", refs(&points),)));
        }
    }
    let representation = writer.add(format!(
        "REPRESENTATION('PMI:{}',{},#{representation_context})",
        escape(&item.id),
        refs(&representation_items),
    ));
    if item.targets.is_empty() {
        let property = attach_property(writer, item, product_shape, representation);
        return Ok((Vec::new(), vec![property]));
    }
    let datum_identifier = match &item.semantic {
        PmiSemantic::Datum(value) => Some(value.identifier.as_str()),
        _ => None,
    };
    let mut target_aspects = Vec::with_capacity(item.targets.len());
    let mut fallback_definitions = Vec::with_capacity(item.targets.len());
    for target in &item.targets {
        let aspect = shape_aspect(
            writer,
            target,
            bindings,
            entities,
            product_shape,
            product_representation,
            datum_identifier,
        )?;
        fallback_definitions.push(attach_property(writer, item, aspect, representation));
        target_aspects.push(aspect);
    }
    Ok((target_aspects, fallback_definitions))
}

fn shape_aspect(
    writer: &mut StepWriter,
    target: &Ap242ShapeAspectReference,
    bindings: &[StepPmiTargetBinding],
    entities: &StepEntityCatalog,
    product_shape: i32,
    product_representation: i32,
    datum_identifier: Option<&str>,
) -> Result<i32, StepExportError> {
    let aspect = if let Some(identifier) = datum_identifier {
        writer.add(format!(
            "DATUM_FEATURE('{}','',#{product_shape},.F.)",
            escape(identifier),
        ))
    } else {
        writer.add(format!(
            "SHAPE_ASPECT('{}','source={};role={:?}',#{product_shape},.T.)",
            escape(&target.persistent_name),
            escape(&target.source_id),
            target.role,
        ))
    };
    let binding = bindings.iter().find(|binding| {
        binding.source_id == target.source_id && binding.persistent_name == target.persistent_name
    });
    if let Some(binding) = binding {
        let entity = entities.resolve(binding.element).ok_or_else(|| {
            StepExportError::InvalidInput(format!(
                "PMI 目标没有对应的 STEP 拓扑实体: {}/{}",
                target.source_id, target.persistent_name,
            ))
        })?;
        writer.add(format!(
            "GEOMETRIC_ITEM_SPECIFIC_USAGE('PMI_TARGET','',#{aspect},#{product_representation},#{entity})",
        ));
    } else if topology_role(target.role) {
        return Err(StepExportError::InvalidInput(format!(
            "PMI 稳定拓扑引用没有导出绑定: {}/{}",
            target.source_id, target.persistent_name,
        )));
    }
    Ok(aspect)
}

const fn topology_role(role: Ap242ShapeAspectRole) -> bool {
    matches!(
        role,
        Ap242ShapeAspectRole::Vertex
            | Ap242ShapeAspectRole::Edge
            | Ap242ShapeAspectRole::Face
            | Ap242ShapeAspectRole::Solid
    )
}

fn attach_property(
    writer: &mut StepWriter,
    item: &Ap242PmiItem,
    definition: i32,
    representation: i32,
) -> i32 {
    let property = writer.add(format!(
        "PROPERTY_DEFINITION('PMI:{}','{}',#{definition})",
        escape(&item.id),
        escape(&item.name),
    ));
    writer.add(format!(
        "PROPERTY_DEFINITION_REPRESENTATION(#{property},#{representation})"
    ));
    property
}

fn point3(writer: &mut StepWriter, value: [f64; 3]) -> i32 {
    writer.add(format!("CARTESIAN_POINT('',{})", tuple3(value)))
}

fn direction3(writer: &mut StepWriter, value: [f64; 3]) -> i32 {
    writer.add(format!("DIRECTION('',{})", tuple3(value)))
}

fn tuple3(value: [f64; 3]) -> String {
    format!(
        "({},{},{})",
        step_number_f64(value[0]),
        step_number_f64(value[1]),
        step_number_f64(value[2])
    )
}
