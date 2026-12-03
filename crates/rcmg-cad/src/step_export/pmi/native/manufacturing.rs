//! AP242 表面纹理和焊接制造属性表示。

use alloc::{format, vec::Vec};

use crate::pmi::{SurfaceTextureSpecification, WeldSpecification};

use super::super::super::StepExportError;
use super::super::super::writer::{StepWriter, escape, refs, step_number_f64};

pub(super) fn write_surface_texture(
    writer: &mut StepWriter,
    id: &str,
    value: &SurfaceTextureSpecification,
    aspects: &[i32],
    context: i32,
    length_unit: i32,
) -> Result<Vec<i32>, StepExportError> {
    let aspect = target(aspects, id, "表面纹理")?;
    let mut items = vec![measure(writer, "Ra", value.roughness_ra, length_unit)];
    optional_measure(writer, &mut items, "Rz", value.roughness_rz, length_unit);
    optional_measure(
        writer,
        &mut items,
        "sampling length",
        value.sampling_length,
        length_unit,
    );
    optional_measure(
        writer,
        &mut items,
        "machining allowance",
        value.machining_allowance,
        length_unit,
    );
    items.push(descriptive(writer, "measuring method", "unspecified"));
    let representation = writer.add(format!(
        "SURFACE_TEXTURE_REPRESENTATION('surface texture',{},#{context})",
        refs(&items),
    ));
    let general = general_property(writer, id, "surface_condition");
    let property = attach_general_property(
        writer,
        general,
        id,
        "surface texture",
        aspect,
        representation,
    );
    Ok(vec![property])
}

pub(super) fn write_weld(
    writer: &mut StepWriter,
    id: &str,
    value: &WeldSpecification,
    aspects: &[i32],
    context: i32,
    length_unit: i32,
) -> Result<Vec<i32>, StepExportError> {
    if aspects.is_empty() {
        return Err(StepExportError::InvalidInput(format!(
            "焊接 PMI {id} 缺少接合目标"
        )));
    }
    let mut items = vec![
        descriptive(writer, "weld type", &format!("{:?}", value.weld_type)),
        descriptive(writer, "weld side", &format!("{:?}", value.side)),
        descriptive(writer, "all around", bool_text(value.all_around)),
        descriptive(writer, "field weld", bool_text(value.field_weld)),
    ];
    optional_measure(writer, &mut items, "weld size", value.size, length_unit);
    optional_measure(writer, &mut items, "weld length", value.length, length_unit);
    optional_measure(writer, &mut items, "weld pitch", value.pitch, length_unit);
    if let Some(contour) = value.contour {
        items.push(descriptive(writer, "weld contour", &format!("{contour:?}")));
    }
    if let Some(process) = &value.process_reference {
        items.push(descriptive(writer, "process reference", process));
    }
    let representation = writer.add(format!(
        "REPRESENTATION('weld specification',{},#{context})",
        refs(&items),
    ));
    let general = general_property(writer, id, "weld specification");
    let mut definitions = Vec::with_capacity(aspects.len());
    for aspect in aspects {
        definitions.push(attach_general_property(
            writer,
            general,
            id,
            "weld specification",
            *aspect,
            representation,
        ));
    }
    Ok(definitions)
}

fn general_property(writer: &mut StepWriter, id: &str, name: &str) -> i32 {
    writer.add(format!(
        "GENERAL_PROPERTY('PMI:{}','{}','')",
        escape(id),
        escape(name),
    ))
}

fn attach_general_property(
    writer: &mut StepWriter,
    general: i32,
    id: &str,
    property_name: &str,
    aspect: i32,
    representation: i32,
) -> i32 {
    let property = writer.add(format!(
        "PROPERTY_DEFINITION('{}','PMI:{}',#{aspect})",
        escape(property_name),
        escape(id),
    ));
    writer.add(format!(
        "PROPERTY_DEFINITION_REPRESENTATION(#{property},#{representation})"
    ));
    writer.add(format!(
        "GENERAL_PROPERTY_ASSOCIATION('{}','',#{general},#{property})",
        escape(property_name),
    ));
    property
}

fn measure(writer: &mut StepWriter, name: &str, value: f64, unit: i32) -> i32 {
    writer.add(format!(
        "(LENGTH_MEASURE_WITH_UNIT() MEASURE_REPRESENTATION_ITEM() MEASURE_WITH_UNIT(LENGTH_MEASURE({}),#{unit}) REPRESENTATION_ITEM('{}'))",
        step_number_f64(value), escape(name),
    ))
}

fn optional_measure(
    writer: &mut StepWriter,
    output: &mut Vec<i32>,
    name: &str,
    value: Option<f64>,
    unit: i32,
) {
    if let Some(value) = value {
        output.push(measure(writer, name, value, unit));
    }
}

fn descriptive(writer: &mut StepWriter, name: &str, value: &str) -> i32 {
    writer.add(format!(
        "DESCRIPTIVE_REPRESENTATION_ITEM('{}','{}')",
        escape(name),
        escape(value),
    ))
}

fn target(aspects: &[i32], id: &str, kind: &str) -> Result<i32, StepExportError> {
    aspects.first().copied().ok_or_else(|| {
        StepExportError::InvalidInput(format!("{kind} PMI {id} 缺少目标 shape aspect"))
    })
}

const fn bool_text(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}
