//! AP242 语义 PMI validation properties。

use alloc::{format, string::String, vec::Vec};

use crate::{
    exchange::Ap242PmiPackage,
    pmi::{PmiSemantic, PmiTextFormatter},
    step_export::writer::{StepWriter, escape},
};

use super::{
    super::catalog::PmiSemanticEntityCatalog, validation_properties::write_property_representation,
};

/// 写出可由权威语义模型无歧义推导的 AP242 验证属性。
pub(super) fn write_all(
    writer: &mut StepWriter,
    package: &Ap242PmiPackage,
    definitions: &PmiSemanticEntityCatalog,
    representation_context: i32,
) {
    let formatter = PmiTextFormatter::default();
    for item in &package.items {
        let Some(native_definitions) = definitions.definitions(&item.id) else {
            continue;
        };
        for definition in native_definitions {
            write_equivalent_unicode(
                writer,
                *definition,
                representation_context,
                &formatter.format(&item.semantic),
            );
            write_linked_presentation_count(writer, *definition, representation_context);
            if let PmiSemantic::GeometricTolerance(frame) = &item.semantic {
                write_datum_references(
                    writer,
                    *definition,
                    representation_context,
                    frame
                        .datums
                        .iter()
                        .map(|reference| reference.identifier.as_str()),
                );
            }
        }
    }
}

fn write_equivalent_unicode(
    writer: &mut StepWriter,
    definition: i32,
    representation_context: i32,
    value: &str,
) {
    let item = writer.add(format!(
        "DESCRIPTIVE_REPRESENTATION_ITEM('equivalent Unicode string','{}')",
        escape(value)
    ));
    write_property_representation(writer, definition, item, representation_context);
}

fn write_linked_presentation_count(
    writer: &mut StepWriter,
    definition: i32,
    representation_context: i32,
) {
    // 当前呈现生成契约为每个 native semantic definition 创建一个呈现元素。
    let item = writer.add("INTEGER_REPRESENTATION_ITEM('number of PMI presentation elements',1)");
    write_property_representation(writer, definition, item, representation_context);
}

fn write_datum_references<'a>(
    writer: &mut StepWriter,
    definition: i32,
    representation_context: i32,
    identifiers: impl Iterator<Item = &'a str>,
) {
    let identifiers = identifiers.collect::<Vec<_>>();
    let value = if identifiers.is_empty() {
        String::from("none")
    } else {
        identifiers.join(",")
    };
    let item = writer.add(format!(
        "DESCRIPTIVE_REPRESENTATION_ITEM('datum references','{}')",
        escape(&value)
    ));
    write_property_representation(writer, definition, item, representation_context);
}
