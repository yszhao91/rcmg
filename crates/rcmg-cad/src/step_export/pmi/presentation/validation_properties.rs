//! AP242 PMI 产品级与保存视图 validation properties。

use alloc::{format, string::String, vec::Vec};

use crate::exchange::{Ap242PmiPackage, Ap242SavedView};
use crate::pmi::PmiSemantic;
use crate::step_export::writer::{StepWriter, escape, refs, step_number_f64};

use super::super::catalog::PmiSemanticEntityCatalog;
use super::super::measure::PmiAffectedMeasureCatalog;
use super::view::SavedViewLink;

const WORLD_POINTS: [[f64; 3]; 8] = [
    [0.0, 0.0, 0.0],
    [10.0, 0.0, 0.0],
    [10.0, 10.0, 0.0],
    [0.0, 10.0, 0.0],
    [0.0, 0.0, 10.0],
    [10.0, 0.0, 10.0],
    [10.0, 10.0, 10.0],
    [0.0, 10.0, 10.0],
];

/// PMI validation properties 写入所需的产品与呈现上下文。
pub(super) struct ValidationPropertyContext<'a> {
    pub(super) definitions: &'a PmiSemanticEntityCatalog,
    pub(super) affected_measures: &'a PmiAffectedMeasureCatalog,
    pub(super) links: &'a [SavedViewLink],
    pub(super) product_shape: i32,
    pub(super) representation_context: i32,
    pub(super) length_unit: i32,
}

pub(super) fn write_all(
    writer: &mut StepWriter,
    package: &Ap242PmiPackage,
    context: ValidationPropertyContext<'_>,
) {
    let ValidationPropertyContext {
        definitions,
        affected_measures,
        links,
        product_shape,
        representation_context,
        length_unit,
    } = context;
    write_integer_property(
        writer,
        product_shape,
        "number of annotations",
        package.items.len(),
        representation_context,
    );
    write_affected_geometry(
        writer,
        package,
        definitions,
        affected_measures,
        representation_context,
        length_unit,
    );
    write_integer_property(
        writer,
        product_shape,
        "number of views",
        package.saved_views.len(),
        representation_context,
    );
    for link in links {
        let Some(view) = package.saved_views.iter().find(|view| view.id == link.id) else {
            continue;
        };
        write_view_counts(writer, package, view, link, representation_context);
        write_camera_position(writer, view, link, representation_context);
        write_camera_scale(writer, view, link, representation_context);
    }
}

fn write_affected_geometry(
    writer: &mut StepWriter,
    package: &Ap242PmiPackage,
    definitions: &PmiSemanticEntityCatalog,
    measures: &PmiAffectedMeasureCatalog,
    context: i32,
    length_unit: i32,
) {
    let area_unit = measures.has_area().then(|| {
        let exponent = writer.add(format!("DERIVED_UNIT_ELEMENT(#{length_unit},2.)"));
        writer.add(format!("(AREA_UNIT()DERIVED_UNIT((#{exponent})))"))
    });
    for item in &package.items {
        let Some(measure) = measures.get(&item.id) else {
            continue;
        };
        let Some(semantic_definitions) = definitions.definitions(&item.id) else {
            continue;
        };
        for definition in semantic_definitions {
            if measure.curve_length > 0.0 {
                let value = writer.add(format!(
                    "(LENGTH_MEASURE_WITH_UNIT()MEASURE_REPRESENTATION_ITEM()MEASURE_WITH_UNIT(LENGTH_MEASURE({}),#{length_unit})REPRESENTATION_ITEM('affected curve length'))",
                    step_number_f64(measure.curve_length),
                ));
                write_property_representation(writer, *definition, value, context);
            }
            if measure.area > 0.0 {
                let unit = area_unit.expect("存在面积度量时必须建立派生面积单位");
                let value = writer.add(format!(
                    "(AREA_MEASURE_WITH_UNIT()MEASURE_REPRESENTATION_ITEM()MEASURE_WITH_UNIT(AREA_MEASURE({}),#{unit})REPRESENTATION_ITEM('affected area'))",
                    step_number_f64(measure.area),
                ));
                write_property_representation(writer, *definition, value, context);
            }
        }
    }
}

fn write_view_counts(
    writer: &mut StepWriter,
    package: &Ap242PmiPackage,
    view: &Ap242SavedView,
    link: &SavedViewLink,
    context: i32,
) {
    let visible = package
        .items
        .iter()
        .filter(|item| view.visible_pmi_ids.iter().any(|id| id == &item.id))
        .collect::<Vec<_>>();
    let tolerance = visible
        .iter()
        .filter(|item| matches!(&item.semantic, PmiSemantic::GeometricTolerance(_)))
        .count();
    let dimension = visible
        .iter()
        .filter(|item| matches!(&item.semantic, PmiSemantic::Dimension(_)))
        .count();
    let datum = visible
        .iter()
        .filter(|item| matches!(&item.semantic, PmiSemantic::Datum(_)))
        .count();
    let values = [
        ("number of annotations", visible.len()),
        ("number of tolerance annotations", tolerance),
        ("number of dimension annotations", dimension),
        ("number of datum annotations", datum),
        (
            "number of other annotations",
            visible.len().saturating_sub(tolerance + dimension + datum),
        ),
    ];
    for (name, value) in values {
        write_integer_property(writer, link.draughting_model, name, value, context);
    }
}

fn write_camera_position(
    writer: &mut StepWriter,
    view: &Ap242SavedView,
    link: &SavedViewLink,
    context: i32,
) {
    let world = writer.add(coordinates_list(
        "saved view world coordinates",
        &WORLD_POINTS,
    ));
    let camera_points = camera_coordinates(view);
    let camera = writer.add(coordinates_list(
        "saved view camera coordinates",
        &camera_points,
    ));
    let representation = writer.add(format!(
        "TESSELLATED_SHAPE_REPRESENTATION('',{},#{context})",
        refs(&[world, camera]),
    ));
    attach_property(writer, link.model_geometric_view, representation);
}

fn write_camera_scale(
    writer: &mut StepWriter,
    view: &Ap242SavedView,
    link: &SavedViewLink,
    context: i32,
) {
    let [width, height] = view.camera.window_size;
    let radius = (width * width + height * height).sqrt() * 0.5;
    let scale = radius / view.camera.view_plane_distance;
    let item = writer.add(format!(
        "REAL_REPRESENTATION_ITEM('saved view scale',{})",
        step_number_f64(scale),
    ));
    write_property_representation(writer, link.model_geometric_view, item, context);
}

fn write_integer_property(
    writer: &mut StepWriter,
    definition: i32,
    name: &str,
    value: usize,
    context: i32,
) {
    let item = writer.add(format!(
        "INTEGER_REPRESENTATION_ITEM('{}',{value})",
        escape(name),
    ));
    write_property_representation(writer, definition, item, context);
}

pub(super) fn write_property_representation(
    writer: &mut StepWriter,
    definition: i32,
    item: i32,
    context: i32,
) {
    let representation = writer.add(format!("REPRESENTATION('',(#{item}),#{context})"));
    attach_property(writer, definition, representation);
}

fn attach_property(writer: &mut StepWriter, definition: i32, representation: i32) {
    let property = writer.add(format!(
        "PROPERTY_DEFINITION('pmi validation property','',#{definition})"
    ));
    writer.add(format!(
        "PROPERTY_DEFINITION_REPRESENTATION(#{property},#{representation})"
    ));
}

fn camera_coordinates(view: &Ap242SavedView) -> [[f64; 3]; 8] {
    let z = normalize(view.camera.view_direction);
    let x = normalize(view.camera.horizontal_direction);
    let y = cross(z, x);
    WORLD_POINTS.map(|point| {
        let relative = subtract(point, view.camera.position);
        [dot(relative, x), dot(relative, y), dot(relative, z)]
    })
}

fn coordinates_list(name: &str, values: &[[f64; 3]; 8]) -> String {
    let points = values
        .iter()
        .map(|point| {
            format!(
                "({},{},{})",
                step_number_f64(point[0]),
                step_number_f64(point[1]),
                step_number_f64(point[2]),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("COORDINATES_LIST('{}',8,({points}))", escape(name))
}

fn normalize(value: [f64; 3]) -> [f64; 3] {
    let inverse = 1.0 / dot(value, value).sqrt();
    value.map(|item| item * inverse)
}

fn subtract(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    [left[0] - right[0], left[1] - right[1], left[2] - right[2]]
}

fn cross(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    [
        left[1] * right[2] - left[2] * right[1],
        left[2] * right[0] - left[0] * right[2],
        left[0] * right[1] - left[1] * right[0],
    ]
}

fn dot(left: [f64; 3], right: [f64; 3]) -> f64 {
    left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
}
