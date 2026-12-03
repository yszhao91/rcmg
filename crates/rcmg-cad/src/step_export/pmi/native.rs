//! AP242 原生尺寸特征及数值表示编码。

use alloc::{collections::BTreeMap, format, string::String, vec::Vec};

use crate::exchange::Ap242PmiItem;
use crate::pmi::{
    DatumReference, GeometricCharacteristic, GeometricToleranceFrame, MaterialCondition,
    PmiSemantic,
};

use super::super::StepExportError;
use super::super::writer::{StepWriter, escape, refs, step_number_f64};
use super::catalog::PmiSemanticEntityCatalog;

mod dimension;
mod manufacturing;

pub(super) struct PreparedItem<'a> {
    pub item: &'a Ap242PmiItem,
    pub aspects: Vec<i32>,
}

pub(super) fn write_all(
    writer: &mut StepWriter,
    items: &[PreparedItem<'_>],
    product_shape: i32,
    representation_context: i32,
    length_unit: i32,
    angle_unit: i32,
    mut definitions: PmiSemanticEntityCatalog,
) -> Result<PmiSemanticEntityCatalog, StepExportError> {
    let datums = write_datums(writer, items, product_shape, &mut definitions)?;
    for prepared in items {
        let native = match &prepared.item.semantic {
            PmiSemantic::Dimension(value) => vec![dimension::write(
                writer,
                &prepared.item.id,
                value,
                &prepared.aspects,
                representation_context,
                length_unit,
                angle_unit,
            )?],
            PmiSemantic::GeometricTolerance(value) => vec![write_tolerance(
                writer,
                &prepared.item.id,
                value,
                &prepared.aspects,
                &datums,
                product_shape,
                length_unit,
            )?],
            PmiSemantic::SurfaceTexture(value) => manufacturing::write_surface_texture(
                writer,
                &prepared.item.id,
                value,
                &prepared.aspects,
                representation_context,
                length_unit,
            )?,
            PmiSemantic::Weld(value) => manufacturing::write_weld(
                writer,
                &prepared.item.id,
                value,
                &prepared.aspects,
                representation_context,
                length_unit,
            )?,
            PmiSemantic::Datum(_) | PmiSemantic::Note(_) => continue,
        };
        definitions.replace_with_native(&prepared.item.id, native);
    }
    Ok(definitions)
}

fn write_datums(
    writer: &mut StepWriter,
    items: &[PreparedItem<'_>],
    product_shape: i32,
    definitions: &mut PmiSemanticEntityCatalog,
) -> Result<BTreeMap<String, i32>, StepExportError> {
    let mut output = BTreeMap::new();
    for prepared in items {
        let PmiSemantic::Datum(definition) = &prepared.item.semantic else {
            continue;
        };
        let feature = *prepared.aspects.first().ok_or_else(|| {
            StepExportError::InvalidInput(format!(
                "原生 AP242 基准 {} 缺少 datum feature",
                definition.identifier
            ))
        })?;
        let datum = writer.add(format!(
            "DATUM('','',#{product_shape},.F.,'{}')",
            escape(&definition.identifier),
        ));
        writer.add(format!(
            "SHAPE_ASPECT_RELATIONSHIP('datum identification','',#{feature},#{datum})",
        ));
        definitions.replace_with_native(&prepared.item.id, vec![datum]);
        output.insert(definition.identifier.clone(), datum);
    }
    Ok(output)
}

fn write_tolerance(
    writer: &mut StepWriter,
    id: &str,
    value: &GeometricToleranceFrame,
    aspects: &[i32],
    datums: &BTreeMap<String, i32>,
    product_shape: i32,
    length_unit: i32,
) -> Result<i32, StepExportError> {
    let target = *aspects.first().ok_or_else(|| {
        StepExportError::InvalidInput(format!("原生 AP242 几何公差 {id} 缺少目标 shape aspect"))
    })?;
    let magnitude = writer.add(format!(
        "LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE({}),#{length_unit})",
        step_number_f64(value.tolerance),
    ));
    let datum_system = if value.datums.is_empty() {
        None
    } else {
        Some(write_datum_system(
            writer,
            id,
            &value.datums,
            datums,
            product_shape,
        )?)
    };
    let modifiers = tolerance_modifiers(value);
    let entity = tolerance_entity(value.characteristic);
    if datum_system.is_none() && modifiers.is_empty() {
        return Ok(writer.add(format!(
            "{entity}('{}','',#{magnitude},#{target})",
            escape(id),
        )));
    }
    let mut components = vec![
        format!("{entity}()"),
        format!(
            "GEOMETRIC_TOLERANCE('{}','',#{magnitude},#{target})",
            escape(id),
        ),
    ];
    if let Some(system) = datum_system {
        components.push(format!(
            "GEOMETRIC_TOLERANCE_WITH_DATUM_REFERENCE((#{system}))"
        ));
    }
    if !modifiers.is_empty() {
        components.push(format!(
            "GEOMETRIC_TOLERANCE_WITH_MODIFIERS(({}))",
            modifiers.join(","),
        ));
    }
    components.sort_unstable();
    Ok(writer.add(format!("({})", components.join(" "))))
}

fn write_datum_system(
    writer: &mut StepWriter,
    id: &str,
    references: &[DatumReference],
    datums: &BTreeMap<String, i32>,
    product_shape: i32,
) -> Result<i32, StepExportError> {
    let mut compartments = Vec::with_capacity(references.len());
    for reference in references {
        let datum = datums.get(&reference.identifier).copied().ok_or_else(|| {
            StepExportError::InvalidInput(format!(
                "几何公差 {id} 引用了未写出的基准 {}",
                reference.identifier,
            ))
        })?;
        let modifiers = datum_modifiers(reference.material_condition);
        compartments.push(writer.add(format!(
            "DATUM_REFERENCE_COMPARTMENT('{}','',#{product_shape},.F.,#{datum},({}))",
            escape(&reference.identifier),
            modifiers.join(","),
        )));
    }
    Ok(writer.add(format!(
        "DATUM_SYSTEM('DS:{}','',#{product_shape},.F.,{})",
        escape(id),
        refs(&compartments),
    )))
}

fn datum_modifiers(value: Option<MaterialCondition>) -> Vec<&'static str> {
    match value {
        Some(MaterialCondition::MaximumMaterialCondition) => vec![".MAXIMUM_MATERIAL_REQUIREMENT."],
        Some(MaterialCondition::LeastMaterialCondition) => vec![".LEAST_MATERIAL_REQUIREMENT."],
        _ => Vec::new(),
    }
}

fn tolerance_modifiers(value: &GeometricToleranceFrame) -> Vec<&'static str> {
    let mut output = Vec::new();
    match value.material_condition {
        Some(MaterialCondition::MaximumMaterialCondition) => {
            output.push(".MAXIMUM_MATERIAL_REQUIREMENT.")
        }
        Some(MaterialCondition::LeastMaterialCondition) => {
            output.push(".LEAST_MATERIAL_REQUIREMENT.")
        }
        _ => {}
    }
    if value.free_state {
        output.push(".FREE_STATE.");
    }
    if value.tangent_plane {
        output.push(".TANGENT_PLANE.");
    }
    output
}

const fn tolerance_entity(value: GeometricCharacteristic) -> &'static str {
    match value {
        GeometricCharacteristic::Straightness => "STRAIGHTNESS_TOLERANCE",
        GeometricCharacteristic::Flatness => "FLATNESS_TOLERANCE",
        GeometricCharacteristic::Circularity => "ROUNDNESS_TOLERANCE",
        GeometricCharacteristic::Cylindricity => "CYLINDRICITY_TOLERANCE",
        GeometricCharacteristic::ProfileOfLine => "LINE_PROFILE_TOLERANCE",
        GeometricCharacteristic::ProfileOfSurface => "SURFACE_PROFILE_TOLERANCE",
        GeometricCharacteristic::Angularity => "ANGULARITY_TOLERANCE",
        GeometricCharacteristic::Perpendicularity => "PERPENDICULARITY_TOLERANCE",
        GeometricCharacteristic::Parallelism => "PARALLELISM_TOLERANCE",
        GeometricCharacteristic::Position => "POSITION_TOLERANCE",
        GeometricCharacteristic::Coaxiality => "COAXIALITY_TOLERANCE",
        GeometricCharacteristic::Symmetry => "SYMMETRY_TOLERANCE",
        GeometricCharacteristic::CircularRunout => "CIRCULAR_RUNOUT_TOLERANCE",
        GeometricCharacteristic::TotalRunout => "TOTAL_RUNOUT_TOLERANCE",
    }
}
