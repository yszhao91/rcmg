//! 所有 PMI 类型共有的确定性结构化属性回退编码。

use alloc::{format, vec::Vec};

use crate::pmi::{DimensionTolerance, PmiSemantic, SurfaceTextureSpecification, WeldSpecification};

use super::super::writer::{StepWriter, escape, step_number_f64};

pub(super) fn semantic_items(writer: &mut StepWriter, semantic: &PmiSemantic) -> Vec<i32> {
    let mut values = Vec::new();
    match semantic {
        PmiSemantic::Dimension(value) => {
            push(writer, &mut values, "semantic_kind", "dimension");
            push(
                writer,
                &mut values,
                "dimension_kind",
                &format!("{:?}", value.kind),
            );
            push_number(writer, &mut values, "nominal", value.nominal);
            dimension_tolerance(writer, &mut values, &value.tolerance);
        }
        PmiSemantic::Datum(value) => {
            push(writer, &mut values, "semantic_kind", "datum");
            push(writer, &mut values, "identifier", &value.identifier);
            push(
                writer,
                &mut values,
                "target_reference",
                &value.target_reference,
            );
        }
        PmiSemantic::GeometricTolerance(value) => {
            push(writer, &mut values, "semantic_kind", "geometric_tolerance");
            push(
                writer,
                &mut values,
                "characteristic",
                &format!("{:?}", value.characteristic),
            );
            push_number(writer, &mut values, "tolerance", value.tolerance);
            push(
                writer,
                &mut values,
                "zone_shape",
                &format!("{:?}", value.zone_shape),
            );
            push(
                writer,
                &mut values,
                "material_condition",
                &format!("{:?}", value.material_condition),
            );
            push(
                writer,
                &mut values,
                "datums",
                &value
                    .datums
                    .iter()
                    .map(|datum| datum.identifier.as_str())
                    .collect::<Vec<_>>()
                    .join("|"),
            );
            optional_number(
                writer,
                &mut values,
                "projected_zone_height",
                value.projected_zone_height,
            );
            push(
                writer,
                &mut values,
                "free_state",
                bool_text(value.free_state),
            );
            push(
                writer,
                &mut values,
                "tangent_plane",
                bool_text(value.tangent_plane),
            );
            optional_number(
                writer,
                &mut values,
                "unequal_profile_offset",
                value.unequal_profile_offset,
            );
        }
        PmiSemantic::SurfaceTexture(value) => surface_texture(writer, &mut values, value),
        PmiSemantic::Weld(value) => weld(writer, &mut values, value),
        PmiSemantic::Note(value) => {
            push(writer, &mut values, "semantic_kind", "note");
            push(writer, &mut values, "text", value);
        }
    }
    values
}

fn dimension_tolerance(writer: &mut StepWriter, output: &mut Vec<i32>, value: &DimensionTolerance) {
    match value {
        DimensionTolerance::None => push(writer, output, "tolerance_kind", "none"),
        DimensionTolerance::Symmetric { value } => {
            push(writer, output, "tolerance_kind", "symmetric");
            push_number(writer, output, "tolerance", *value);
        }
        DimensionTolerance::Deviation { upper, lower } => {
            push(writer, output, "tolerance_kind", "deviation");
            push_number(writer, output, "upper_deviation", *upper);
            push_number(writer, output, "lower_deviation", *lower);
        }
        DimensionTolerance::Limits { upper, lower } => {
            push(writer, output, "tolerance_kind", "limits");
            push_number(writer, output, "upper_limit", *upper);
            push_number(writer, output, "lower_limit", *lower);
        }
        DimensionTolerance::Fit { designation } => {
            push(writer, output, "tolerance_kind", "fit");
            push(writer, output, "designation", designation);
        }
    }
}

fn surface_texture(
    writer: &mut StepWriter,
    output: &mut Vec<i32>,
    value: &SurfaceTextureSpecification,
) {
    push(writer, output, "semantic_kind", "surface_texture");
    push_number(writer, output, "roughness_ra", value.roughness_ra);
    optional_number(writer, output, "roughness_rz", value.roughness_rz);
    optional_number(writer, output, "sampling_length", value.sampling_length);
    optional_number(
        writer,
        output,
        "machining_allowance",
        value.machining_allowance,
    );
    push(
        writer,
        output,
        "material_removal_required",
        &format!("{:?}", value.material_removal_required),
    );
    push(writer, output, "lay", &format!("{:?}", value.lay));
    if let Some(process) = &value.process {
        push(writer, output, "process", process);
    }
}

fn weld(writer: &mut StepWriter, output: &mut Vec<i32>, value: &WeldSpecification) {
    push(writer, output, "semantic_kind", "weld");
    push(
        writer,
        output,
        "weld_type",
        &format!("{:?}", value.weld_type),
    );
    push(writer, output, "side", &format!("{:?}", value.side));
    optional_number(writer, output, "size", value.size);
    optional_number(writer, output, "length", value.length);
    optional_number(writer, output, "pitch", value.pitch);
    push(writer, output, "contour", &format!("{:?}", value.contour));
    push(writer, output, "all_around", bool_text(value.all_around));
    push(writer, output, "field_weld", bool_text(value.field_weld));
    if let Some(process) = &value.process_reference {
        push(writer, output, "process_reference", process);
    }
}

fn push(writer: &mut StepWriter, output: &mut Vec<i32>, name: &str, value: &str) {
    output.push(writer.add(format!(
        "DESCRIPTIVE_REPRESENTATION_ITEM('{}','{}')",
        escape(name),
        escape(value),
    )));
}

fn push_number(writer: &mut StepWriter, output: &mut Vec<i32>, name: &str, value: f64) {
    push(writer, output, name, &step_number_f64(value));
}

fn optional_number(writer: &mut StepWriter, output: &mut Vec<i32>, name: &str, value: Option<f64>) {
    if let Some(value) = value {
        push_number(writer, output, name, value);
    }
}

const fn bool_text(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}
