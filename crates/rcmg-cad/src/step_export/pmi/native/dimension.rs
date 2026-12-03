//! AP242 原生尺寸特征和单位化极限值。

use alloc::{format, vec::Vec};

use crate::pmi::{DimensionKind, DimensionSpecification, DimensionTolerance};

use super::super::super::StepExportError;
use super::super::super::writer::{StepWriter, escape, refs, step_number_f64};

#[allow(clippy::too_many_arguments)]
pub(super) fn write(
    writer: &mut StepWriter,
    id: &str,
    dimension: &DimensionSpecification,
    aspects: &[i32],
    representation_context: i32,
    length_unit: i32,
    angle_unit: i32,
) -> Result<i32, StepExportError> {
    if aspects.is_empty() {
        return Err(StepExportError::InvalidInput(format!(
            "原生 AP242 尺寸 {id} 缺少 shape aspect"
        )));
    }
    let characteristic = if aspects.len() == 1 {
        writer.add(format!(
            "DIMENSIONAL_SIZE(#{},'{}')",
            aspects[0],
            escape(id)
        ))
    } else {
        writer.add(format!(
            "DIMENSIONAL_LOCATION('{}','',#{},#{})",
            escape(id),
            aspects[0],
            aspects[1],
        ))
    };
    let values = dimension_values(writer, dimension, length_unit, angle_unit);
    let representation = writer.add(format!(
        "SHAPE_DIMENSION_REPRESENTATION('PMI:{}',{},#{representation_context})",
        escape(id),
        refs(&values),
    ));
    writer.add(format!(
        "DIMENSIONAL_CHARACTERISTIC_REPRESENTATION(#{characteristic},#{representation})",
    ));
    Ok(characteristic)
}

fn dimension_values(
    writer: &mut StepWriter,
    value: &DimensionSpecification,
    length_unit: i32,
    angle_unit: i32,
) -> Vec<i32> {
    let (unit, measure) = match value.kind {
        DimensionKind::Angular => (angle_unit, "PLANE_ANGLE_MEASURE"),
        _ => (length_unit, "LENGTH_MEASURE"),
    };
    let mut values = vec![measure_item(
        writer,
        "nominal",
        value.nominal,
        unit,
        measure,
    )];
    match &value.tolerance {
        DimensionTolerance::None | DimensionTolerance::Fit { .. } => {}
        DimensionTolerance::Symmetric { value: tolerance } => {
            values.push(measure_item(
                writer,
                "lower_limit",
                value.nominal - tolerance,
                unit,
                measure,
            ));
            values.push(measure_item(
                writer,
                "upper_limit",
                value.nominal + tolerance,
                unit,
                measure,
            ));
        }
        DimensionTolerance::Deviation { upper, lower } => {
            values.push(measure_item(
                writer,
                "lower_limit",
                value.nominal + lower,
                unit,
                measure,
            ));
            values.push(measure_item(
                writer,
                "upper_limit",
                value.nominal + upper,
                unit,
                measure,
            ));
        }
        DimensionTolerance::Limits { upper, lower } => {
            values.push(measure_item(writer, "lower_limit", *lower, unit, measure));
            values.push(measure_item(writer, "upper_limit", *upper, unit, measure));
        }
    }
    if let DimensionTolerance::Fit { designation } = &value.tolerance {
        values.push(writer.add(format!(
            "DESCRIPTIVE_REPRESENTATION_ITEM('fit_designation','{}')",
            escape(designation),
        )));
    }
    values
}

fn measure_item(writer: &mut StepWriter, name: &str, value: f64, unit: i32, measure: &str) -> i32 {
    writer.add(format!(
        "({measure}_WITH_UNIT() MEASURE_REPRESENTATION_ITEM() MEASURE_WITH_UNIT({measure}({}),#{unit}) REPRESENTATION_ITEM('{}'))",
        step_number_f64(value), escape(name),
    ))
}
