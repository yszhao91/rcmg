//! AP242 Edition 3 PMI 最小图形占位呈现。

use alloc::{format, vec::Vec};

use crate::exchange::{Ap242PmiItem, Ap242PmiPackage, Ap242PmiPresentation};
use crate::pmi::{GeometricCharacteristic, PmiSemantic};

use super::super::StepExportError;
use super::super::bindings::{StepEntityCatalog, StepPmiTargetBinding};
use super::super::writer::{StepWriter, escape, refs, step_number_f64};
use super::catalog::PmiSemanticEntityCatalog;
use super::measure::PmiAffectedMeasureCatalog;

mod leader;
mod semantic_validation;
mod validation_properties;
mod view;

struct PresentationLink {
    id: alloc::string::String,
    callout: i32,
    annotation_plane: i32,
    associations: Vec<(i32, i32)>,
    targets: Vec<i32>,
}

/// PMI 图形呈现写入所需的共享目录与 STEP 产品上下文。
pub(super) struct PresentationWriteContext<'a> {
    pub(super) definitions: &'a PmiSemanticEntityCatalog,
    pub(super) bindings: &'a [StepPmiTargetBinding],
    pub(super) entities: &'a StepEntityCatalog,
    pub(super) affected_measures: &'a PmiAffectedMeasureCatalog,
    pub(super) product_shape: i32,
    pub(super) representation_context: i32,
    pub(super) length_unit: i32,
}

struct ItemWriteContext<'a> {
    definitions: &'a [i32],
    targets: &'a [i32],
    bindings: &'a [StepPmiTargetBinding],
    entities: &'a StepEntityCatalog,
    style: i32,
}

/// 写入共享 draughting model 及语义定义到占位呈现的一对一关联。
pub(super) fn write_all(
    writer: &mut StepWriter,
    package: &Ap242PmiPackage,
    context: PresentationWriteContext<'_>,
) -> Result<(), StepExportError> {
    let PresentationWriteContext {
        definitions,
        bindings,
        entities,
        affected_measures,
        product_shape,
        representation_context,
        length_unit,
    } = context;
    let style = writer.add("PRESENTATION_STYLE_ASSIGNMENT((NULL_STYLE(.NULL.)))");
    let mut links = Vec::with_capacity(package.items.len());
    for item in package.sorted_items() {
        let presentation = item.presentation.as_ref().ok_or_else(|| {
            StepExportError::InvalidInput(format!("PMI {} 缺少占位呈现", item.id))
        })?;
        let semantic = definitions.definitions(&item.id).ok_or_else(|| {
            StepExportError::InvalidInput(format!("PMI {} 缺少语义定义实体", item.id))
        })?;
        let targets = definitions.targets(&item.id).ok_or_else(|| {
            StepExportError::InvalidInput(format!("PMI {} 缺少呈现目标目录", item.id))
        })?;
        links.push(write_item(
            writer,
            item,
            presentation,
            ItemWriteContext {
                definitions: semantic,
                targets,
                bindings,
                entities,
                style,
            },
        )?);
    }
    let planes = links
        .iter()
        .map(|link| link.annotation_plane)
        .collect::<Vec<_>>();
    let model = writer.add(format!(
        "DRAUGHTING_MODEL('PMI PRESENTATION',{},#{representation_context})",
        refs(&planes),
    ));
    let saved_views = view::write_all(
        writer,
        &package.saved_views,
        &links,
        model,
        product_shape,
        representation_context,
    );
    validation_properties::write_all(
        writer,
        package,
        validation_properties::ValidationPropertyContext {
            definitions,
            affected_measures,
            links: &saved_views,
            product_shape,
            representation_context,
            length_unit,
        },
    );
    semantic_validation::write_all(writer, package, definitions, representation_context);
    for link in links {
        for &(definition, placeholder) in &link.associations {
            writer.add(format!(
                "DRAUGHTING_MODEL_ITEM_ASSOCIATION_WITH_PLACEHOLDER('semantic PMI to presentation','',#{definition},#{model},#{},#{placeholder})",
                link.callout,
            ));
        }
        if link.targets.is_empty() {
            write_cross_highlight(writer, product_shape, model, link.callout);
        } else {
            for target in link.targets {
                write_cross_highlight(writer, target, model, link.callout);
            }
        }
    }
    Ok(())
}

fn write_item(
    writer: &mut StepWriter,
    item: &Ap242PmiItem,
    presentation: &Ap242PmiPresentation,
    context: ItemWriteContext<'_>,
) -> Result<PresentationLink, StepExportError> {
    let ItemWriteContext {
        definitions,
        targets,
        bindings,
        entities,
        style,
    } = context;
    let origin = point3(writer, presentation.origin);
    let normal = direction3(writer, presentation.normal);
    let text = direction3(writer, presentation.text_direction);
    let placement = writer.add(format!(
        "AXIS2_PLACEMENT_3D('PMI_PLACEMENT',#{origin},#{normal},#{text})",
    ));
    let point_count = presentation
        .leader_lines
        .iter()
        .map(|line| line.points.len())
        .sum::<usize>();
    let mut elements = Vec::with_capacity(point_count + 1);
    elements.push(placement);
    if presentation.leader_lines.is_empty() {
        elements.push(origin);
    } else {
        for line in &presentation.leader_lines {
            for point in &line.points {
                elements.push(point3(writer, point.position));
            }
        }
    }
    let role = placeholder_role(&item.semantic);
    let geometric_set = writer.add(format!("GEOMETRIC_SET('{}',{})", role, refs(&elements),));
    let name = if item.name.trim().is_empty() {
        &item.id
    } else {
        &item.name
    };
    let mut placeholders = Vec::with_capacity(definitions.len());
    for definition in definitions {
        let leader_lines =
            leader::write_all(writer, &presentation.leader_lines, bindings, entities)?;
        let placeholder = if leader_lines.is_empty() {
            writer.add(format!(
                "ANNOTATION_PLACEHOLDER_OCCURRENCE('{}',(#{style}),#{geometric_set},.GPS_DATA.,{})",
                escape(name),
                step_number_f64(presentation.line_spacing),
            ))
        } else {
            writer.add(format!(
                "ANNOTATION_PLACEHOLDER_OCCURRENCE_WITH_LEADER_LINE('{}',(#{style}),#{geometric_set},.GPS_DATA.,{},{})",
                escape(name), step_number_f64(presentation.line_spacing), refs(&leader_lines),
            ))
        };
        placeholders.push((*definition, placeholder));
    }
    let contents = placeholders
        .iter()
        .map(|(_, placeholder)| *placeholder)
        .collect::<Vec<_>>();
    let callout = writer.add(format!(
        "DRAUGHTING_CALLOUT('{}',{})",
        escape(name),
        refs(&contents),
    ));
    let plane = writer.add(format!("PLANE('{}',#{placement})", escape(name)));
    let annotation_plane = writer.add(format!(
        "ANNOTATION_PLANE('{}',(#{style}),#{plane},(#{callout}))",
        escape(name),
    ));
    Ok(PresentationLink {
        id: item.id.clone(),
        callout,
        annotation_plane,
        associations: placeholders,
        targets: targets.to_vec(),
    })
}

fn write_cross_highlight(writer: &mut StepWriter, target: i32, model: i32, callout: i32) {
    writer.add(format!(
        "DRAUGHTING_MODEL_ITEM_ASSOCIATION('cross highlighting','',#{target},#{model},#{callout})",
    ));
}

fn point3(writer: &mut StepWriter, value: [f64; 3]) -> i32 {
    writer.add(format!("CARTESIAN_POINT('',{})", tuple3(value)))
}

fn direction3(writer: &mut StepWriter, value: [f64; 3]) -> i32 {
    writer.add(format!("DIRECTION('',{})", tuple3(value)))
}

fn tuple3(value: [f64; 3]) -> alloc::string::String {
    format!(
        "({},{},{})",
        step_number_f64(value[0]),
        step_number_f64(value[1]),
        step_number_f64(value[2]),
    )
}

const fn placeholder_role(value: &PmiSemantic) -> &'static str {
    match value {
        PmiSemantic::Dimension(_) => "general dimension",
        PmiSemantic::Datum(_) => "datum",
        PmiSemantic::GeometricTolerance(frame) => tolerance_role(frame.characteristic),
        PmiSemantic::SurfaceTexture(_) => "surface roughness",
        PmiSemantic::Weld(_) | PmiSemantic::Note(_) => "note",
    }
}

const fn tolerance_role(value: GeometricCharacteristic) -> &'static str {
    match value {
        GeometricCharacteristic::Straightness => "straightness",
        GeometricCharacteristic::Flatness => "flatness",
        GeometricCharacteristic::Circularity => "circularity",
        GeometricCharacteristic::Cylindricity => "cylindricity",
        GeometricCharacteristic::ProfileOfLine => "profile of line",
        GeometricCharacteristic::ProfileOfSurface => "profile of surface",
        GeometricCharacteristic::Angularity => "angularity",
        GeometricCharacteristic::Perpendicularity => "perpendicularity",
        GeometricCharacteristic::Parallelism => "parallelism",
        GeometricCharacteristic::Position => "position",
        GeometricCharacteristic::Coaxiality => "coaxiality",
        GeometricCharacteristic::Symmetry => "symmetry",
        GeometricCharacteristic::CircularRunout => "circular runout",
        GeometricCharacteristic::TotalRunout => "total runout",
    }
}
