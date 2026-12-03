//! 确定性 ASCII DXF 写出器。

use alloc::{format, string::{String, ToString}};

use super::{DxfError, DxfWriteOptions, error};
use crate::exchange::planar::model::{
    PlanarEntityGeometry, PlanarExchangeDocument, PlanarExchangeEntity,
};

mod annotations;
mod dimensions;

/// 将协议无关二维交换文档编码为 ASCII DXF。
pub fn write_dxf(document: &PlanarExchangeDocument, options: DxfWriteOptions)
    -> Result<String, DxfError> {
    if options.acad_version.trim().is_empty() {
        return Err(error("dxf.version_invalid", "DXF ACAD 版本不能为空"));
    }
    let mut output = String::new();
    pair(&mut output, 0, "SECTION"); pair(&mut output, 2, "HEADER");
    pair(&mut output, 9, "$ACADVER"); pair(&mut output, 1, options.acad_version);
    if let Some(unit) = &document.embedded_unit {
        let code = unit_code(unit.meters_per_model_unit).ok_or_else(|| error(
            "dxf.unit_unsupported", format!("DXF 不支持单位 {}", unit.name)))?;
        pair(&mut output, 9, "$INSUNITS"); pair(&mut output, 70, code);
    }
    pair(&mut output, 0, "ENDSEC");
    if !document.blocks.is_empty() {
        pair(&mut output, 0, "SECTION"); pair(&mut output, 2, "BLOCKS");
        let mut sequence = 1_usize;
        for block in &document.blocks {
            pair(&mut output, 0, "BLOCK"); pair(&mut output, 5, format!("B{sequence:X}"));
            pair(&mut output, 2, &block.name); pair(&mut output, 70, 0);
            point(&mut output, 10, 20, block.base_point);
            for entity in &block.entities { sequence += 1; write_entity(&mut output, entity, sequence)?; }
            pair(&mut output, 0, "ENDBLK"); sequence += 1;
        }
        pair(&mut output, 0, "ENDSEC");
    }
    pair(&mut output, 0, "SECTION"); pair(&mut output, 2, "ENTITIES");
    for (index, entity) in document.entities.iter().enumerate() {
        write_entity(&mut output, entity, index + 1)?;
    }
    pair(&mut output, 0, "ENDSEC"); pair(&mut output, 0, "EOF");
    Ok(output)
}

fn write_entity(output: &mut String, entity: &PlanarExchangeEntity, index: usize)
    -> Result<(), DxfError> {
    let layer = if entity.layer.trim().is_empty() { "0" } else { entity.layer.as_str() };
    match &entity.geometry {
        PlanarEntityGeometry::Point { point: value } => {
            head(output, "POINT", index, layer); point(output, 10, 20, *value);
        }
        PlanarEntityGeometry::Line { start, end } => {
            head(output, "LINE", index, layer); point(output, 10, 20, *start); point(output, 11, 21, *end);
        }
        PlanarEntityGeometry::Ray { origin, direction } => {
            head(output, "RAY", index, layer); point(output, 10, 20, *origin); point(output, 11, 21, *direction);
        }
        PlanarEntityGeometry::InfiniteLine { origin, direction } => {
            head(output, "XLINE", index, layer); point(output, 10, 20, *origin); point(output, 11, 21, *direction);
        }
        PlanarEntityGeometry::Circle { center, radius } => {
            positive(*radius, "圆半径")?; head(output, "CIRCLE", index, layer);
            point(output, 10, 20, *center); pair(output, 40, number(*radius));
        }
        PlanarEntityGeometry::Arc { center, radius, start_degrees, end_degrees } => {
            positive(*radius, "圆弧半径")?; head(output, "ARC", index, layer); point(output, 10, 20, *center);
            pair(output, 40, number(*radius)); pair(output, 50, number(*start_degrees));
            pair(output, 51, number(*end_degrees));
        }
        PlanarEntityGeometry::Polyline { vertices, closed } => {
            if vertices.len() < 2 { return Err(error("dxf.polyline_degenerate", "折线至少需要两个顶点")); }
            head(output, "LWPOLYLINE", index, layer); pair(output, 90, vertices.len()); pair(output, 70, usize::from(*closed));
            for vertex in vertices {
                point(output, 10, 20, vertex.point);
                if vertex.bulge.abs() > 1.0e-12 { pair(output, 42, number(vertex.bulge)); }
            }
        }
        PlanarEntityGeometry::Ellipse { center, major_axis, ratio,
            start_parameter, end_parameter } => {
            positive(*ratio, "椭圆轴比")?; head(output, "ELLIPSE", index, layer);
            point(output, 10, 20, *center); point(output, 11, 21, *major_axis);
            pair(output, 40, number(*ratio)); pair(output, 41, number(*start_parameter));
            pair(output, 42, number(*end_parameter));
        }
        PlanarEntityGeometry::Spline { degree, control_points, knots, weights, closed } => {
            if *degree == 0 || control_points.len() <= *degree {
                return Err(error("dxf.spline_degree_invalid", "样条次数必须小于控制点数量"));
            }
            head(output, "SPLINE", index, layer); pair(output, 70, usize::from(*closed)); pair(output, 71, *degree);
            pair(output, 72, knots.len()); pair(output, 73, control_points.len());
            for knot in knots { pair(output, 40, number(*knot)); }
            for weight in weights { pair(output, 41, number(*weight)); }
            for value in control_points { point(output, 10, 20, *value); }
        }
        PlanarEntityGeometry::Insert { block_name, insertion, scale, rotation_degrees,
            columns, rows, column_spacing, row_spacing } => {
            if block_name.trim().is_empty() { return Err(error("dxf.insert_block_missing", "INSERT 块名称不能为空")); }
            head(output, "INSERT", index, layer); pair(output, 2, block_name);
            point(output, 10, 20, *insertion); pair(output, 41, number(scale[0]));
            pair(output, 42, number(scale[1])); pair(output, 50, number(*rotation_degrees));
            pair(output, 70, *columns); pair(output, 71, *rows);
            pair(output, 44, number(*column_spacing)); pair(output, 45, number(*row_spacing));
        }
        PlanarEntityGeometry::Text(value) => annotations::write_text(output, value, index, layer)?,
        PlanarEntityGeometry::MText(value) => annotations::write_mtext(output, value, index, layer)?,
        PlanarEntityGeometry::Dimension(value) => dimensions::write_dimension(
            output, value, index, layer,
        )?,
        PlanarEntityGeometry::Hatch(_) => return Err(error(
            "dxf.hatch_write_unsupported",
            "HATCH 尚未实现边界环、岛检测和图案语义的无损 DXF 写出",
        )),
    }
    Ok(())
}

pub(super) fn head(output: &mut String, kind: &str, index: usize, layer: &str) {
    pair(output, 0, kind);
    pair(output, 5, format!("{index:X}"));
    pair(output, 8, layer);
}

pub(super) fn pair(output: &mut String, code: impl ToString, value: impl ToString) {
    output.push_str(&code.to_string()); output.push('\n');
    output.push_str(&value.to_string()); output.push('\n');
}
pub(super) fn point(output: &mut String, x: i32, y: i32, value: [f64; 2]) {
    pair(output, x, number(value[0])); pair(output, y, number(value[1]));
}
pub(super) fn number(value: f64) -> String {
    let mut value = format!("{value:.12}");
    while value.contains('.') && value.ends_with('0') { value.pop(); }
    if value.ends_with('.') { value.push('0'); }
    value
}
pub(super) fn positive(value: f64, label: &str) -> Result<(), DxfError> {
    if value.is_finite() && value > 0.0 { Ok(()) }
    else { Err(error("dxf.positive_value_required", format!("{label}必须为有限正数"))) }
}
fn unit_code(meters: f64) -> Option<i32> {
    [(1, 0.0254), (2, 0.3048), (4, 0.001), (5, 0.01), (6, 1.0)]
        .into_iter().find(|(_, value)| (meters - value).abs() <= 1.0e-12).map(|(code, _)| code)
}
