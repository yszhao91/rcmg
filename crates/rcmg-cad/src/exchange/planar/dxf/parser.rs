//! 资源受限的 ASCII DXF 组码解析器。

use alloc::{
    boxed::Box,
    format,
    string::{String, ToString},
    vec::Vec,
};

use super::{DxfError, DxfReadOptions, error};
use crate::exchange::EmbeddedLengthUnit;
use crate::exchange::planar::model::{
    PlanarEntityGeometry, PlanarExchangeDiagnostic, PlanarExchangeDocument, PlanarExchangeEntity,
    PlanarExchangeSeverity, PlanarPolylineVertex,
};

mod annotations;
mod blocks;
mod dimensions;

#[derive(Debug)]
pub(super) struct Pair {
    pub(super) code: i16,
    pub(super) value: String,
    pub(super) line: usize,
}

pub(super) enum EntityParse {
    Supported(Box<PlanarExchangeEntity>),
    Unsupported { code: &'static str, message: String },
}

impl EntityParse {
    fn supported(entity: PlanarExchangeEntity) -> Self {
        Self::Supported(Box::new(entity))
    }
}

pub(super) enum GeometryParse {
    Supported(Box<PlanarEntityGeometry>),
    Unsupported { code: &'static str, message: String },
}

impl GeometryParse {
    pub(super) fn supported(geometry: PlanarEntityGeometry) -> Self {
        Self::Supported(Box::new(geometry))
    }
}

/// 按给定资源与兼容性策略解析 ASCII DXF 文档。
pub fn read_dxf(
    content: &str,
    options: DxfReadOptions,
) -> Result<PlanarExchangeDocument, DxfError> {
    if content.len() > options.maximum_input_bytes {
        return Err(error("dxf.resource_limit", "DXF 文本超过最大字节数"));
    }
    let pairs = tokenize(content, options.maximum_group_pairs)?;
    let mut document = PlanarExchangeDocument::default();
    let mut dimension_associations = Vec::new();
    let mut index = 0;
    let mut entity_index = 0_usize;
    while index < pairs.len() {
        if pairs[index].code == 0 && pairs[index].value.eq_ignore_ascii_case("SECTION") {
            let Some(name) = pairs.get(index + 1).filter(|pair| pair.code == 2) else {
                return Err(error(
                    "dxf.section_name_missing",
                    "DXF SECTION 缺少组码 2 名称",
                ));
            };
            index += 2;
            let end = pairs[index..]
                .iter()
                .position(|pair| pair.code == 0 && pair.value.eq_ignore_ascii_case("ENDSEC"))
                .map(|offset| index + offset)
                .unwrap_or(pairs.len());
            if name.value.eq_ignore_ascii_case("HEADER") {
                document.embedded_unit = parse_unit(&pairs[index..end]);
            } else if name.value.eq_ignore_ascii_case("BLOCKS") {
                blocks::parse_blocks(
                    &pairs[index..end],
                    options,
                    &mut entity_index,
                    &mut document,
                )?;
            } else if name.value.eq_ignore_ascii_case("ENTITIES") {
                parse_entities(
                    &pairs[index..end],
                    options,
                    &mut entity_index,
                    &mut document,
                )?;
            } else if name.value.eq_ignore_ascii_case("OBJECTS") {
                dimension_associations.extend(dimensions::parse_associations(
                    &pairs[index..end],
                    options,
                    &mut document,
                )?);
            }
            index = end.saturating_add(1);
        } else {
            index += 1;
        }
    }
    dimensions::apply_associations(dimension_associations, options, &mut document)?;
    if document.entities.is_empty() {
        document.diagnostics.push(PlanarExchangeDiagnostic {
            severity: PlanarExchangeSeverity::Warning,
            code: "dxf.entities_empty",
            message: "DXF ENTITIES 段没有可导入的二维实体".to_string(),
            source_id: None,
        });
    }
    Ok(document)
}

fn tokenize(content: &str, maximum: usize) -> Result<Vec<Pair>, DxfError> {
    let lines = content.lines().collect::<Vec<_>>();
    if lines.len() % 2 != 0 {
        return Err(error(
            "dxf.unpaired_group_code",
            "DXF 最后一项组码缺少对应值",
        ));
    }
    if lines.len() / 2 > maximum {
        return Err(error("dxf.resource_limit", "DXF 组码对数量超过限制"));
    }
    lines
        .as_chunks::<2>()
        .0
        .iter()
        .enumerate()
        .map(|(index, pair)| {
            let line = index * 2 + 1;
            let code = pair[0].trim().parse::<i16>().map_err(|_| {
                error(
                    "dxf.group_code_invalid",
                    format!("第 {line} 行不是有效 DXF 组码"),
                )
            })?;
            let raw_value = pair[1].trim_end_matches('\r');
            let value = if matches!(code, 1 | 3) {
                raw_value.to_string()
            } else {
                raw_value.trim().to_string()
            };
            Ok(Pair { code, value, line })
        })
        .collect()
}

fn parse_entities(
    pairs: &[Pair],
    options: DxfReadOptions,
    sequence: &mut usize,
    document: &mut PlanarExchangeDocument,
) -> Result<(), DxfError> {
    let mut index = 0;
    while index < pairs.len() {
        if pairs[index].code != 0 {
            index += 1;
            continue;
        }
        let kind = pairs[index].value.to_ascii_uppercase();
        let end = pairs[index + 1..]
            .iter()
            .position(|pair| pair.code == 0)
            .map(|offset| index + 1 + offset)
            .unwrap_or(pairs.len());
        *sequence += 1;
        let record = &pairs[index + 1..end];
        match parse_entity(&kind, record, *sequence)? {
            EntityParse::Supported(entity) => document.entities.push(*entity),
            EntityParse::Unsupported { code, message } => {
                let source_id = source_id(record, *sequence);
                if options.fail_on_unsupported_entity {
                    return Err(error(code, format!("{message} ({source_id})")));
                }
                document.diagnostics.push(PlanarExchangeDiagnostic {
                    severity: PlanarExchangeSeverity::Warning,
                    code,
                    message,
                    source_id: Some(source_id),
                });
            }
        }
        index = end;
    }
    Ok(())
}

pub(super) fn parse_entity(
    kind: &str,
    record: &[Pair],
    sequence: usize,
) -> Result<EntityParse, DxfError> {
    let source_id = source_id(record, sequence);
    let layer = text(record, 8).unwrap_or("0").to_string();
    let geometry = match kind {
        "POINT" => GeometryParse::supported(PlanarEntityGeometry::Point {
            point: point(record, 10, 20)?,
        }),
        "LINE" => GeometryParse::supported(PlanarEntityGeometry::Line {
            start: point(record, 10, 20)?,
            end: point(record, 11, 21)?,
        }),
        "RAY" | "XLINE" => {
            let origin = point(record, 10, 20)?;
            let direction = point(record, 11, 21)?;
            GeometryParse::supported(if kind == "RAY" {
                PlanarEntityGeometry::Ray { origin, direction }
            } else {
                PlanarEntityGeometry::InfiniteLine { origin, direction }
            })
        }
        "CIRCLE" => GeometryParse::supported(PlanarEntityGeometry::Circle {
            center: point(record, 10, 20)?,
            radius: positive(record, 40, "圆半径")?,
        }),
        "ARC" => GeometryParse::supported(PlanarEntityGeometry::Arc {
            center: point(record, 10, 20)?,
            radius: positive(record, 40, "圆弧半径")?,
            start_degrees: number(record, 50)?,
            end_degrees: number(record, 51)?,
        }),
        "LWPOLYLINE" => GeometryParse::supported(polyline(record)?),
        "ELLIPSE" => GeometryParse::supported(PlanarEntityGeometry::Ellipse {
            center: point(record, 10, 20)?,
            major_axis: point(record, 11, 21)?,
            ratio: positive(record, 40, "椭圆轴比")?,
            start_parameter: optional_number(record, 41).unwrap_or(0.0),
            end_parameter: optional_number(record, 42).unwrap_or(core::f64::consts::TAU),
        }),
        "SPLINE" => GeometryParse::supported(spline(record)?),
        "INSERT" => GeometryParse::supported(PlanarEntityGeometry::Insert {
            block_name: text(record, 2)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| error("dxf.insert_block_missing", "INSERT 缺少块名称"))?
                .to_string(),
            insertion: point(record, 10, 20)?,
            scale: [
                optional_number(record, 41).unwrap_or(1.0),
                optional_number(record, 42).unwrap_or(1.0),
            ],
            rotation_degrees: optional_number(record, 50).unwrap_or(0.0),
            columns: optional_integer(record, 70).unwrap_or(1).max(1) as usize,
            rows: optional_integer(record, 71).unwrap_or(1).max(1) as usize,
            column_spacing: optional_number(record, 44).unwrap_or(0.0),
            row_spacing: optional_number(record, 45).unwrap_or(0.0),
        }),
        "TEXT" => annotations::parse_text(record)?,
        "MTEXT" => annotations::parse_mtext(record)?,
        "DIMENSION" => dimensions::parse_dimension(record)?,
        "HATCH" => GeometryParse::Unsupported {
            code: "dxf.hatch_semantics_unsupported",
            message: "HATCH 的边界环、岛检测和图案语义尚未完整保持，已跳过该实体".to_string(),
        },
        _ => GeometryParse::Unsupported {
            code: "dxf.entity_unsupported",
            message: format!("已跳过不支持的 DXF 实体 {kind}"),
        },
    };
    Ok(match geometry {
        GeometryParse::Supported(geometry) => EntityParse::supported(PlanarExchangeEntity {
            source_id,
            layer,
            geometry: *geometry,
        }),
        GeometryParse::Unsupported { code, message } => EntityParse::Unsupported { code, message },
    })
}

fn polyline(record: &[Pair]) -> Result<PlanarEntityGeometry, DxfError> {
    let mut vertices: Vec<PlanarPolylineVertex> = Vec::new();
    for pair in record {
        match pair.code {
            10 => vertices.push(PlanarPolylineVertex {
                point: [parse(pair)?, 0.0],
                bulge: 0.0,
            }),
            20 => {
                vertices
                    .last_mut()
                    .ok_or_else(|| {
                        error(
                            "dxf.polyline_coordinate_order",
                            "LWPOLYLINE 的 Y 坐标先于 X 坐标",
                        )
                    })?
                    .point[1] = parse(pair)?
            }
            42 => {
                vertices
                    .last_mut()
                    .ok_or_else(|| error("dxf.polyline_bulge_order", "LWPOLYLINE bulge 先于顶点"))?
                    .bulge = parse(pair)?
            }
            _ => {}
        }
    }
    if vertices.len() < 2 {
        return Err(error(
            "dxf.polyline_degenerate",
            "LWPOLYLINE 至少需要两个顶点",
        ));
    }
    let flags = optional_integer(record, 70).unwrap_or(0);
    Ok(PlanarEntityGeometry::Polyline {
        vertices,
        closed: flags & 1 != 0,
    })
}

fn spline(record: &[Pair]) -> Result<PlanarEntityGeometry, DxfError> {
    let degree = integer(record, 71)?
        .try_into()
        .map_err(|_| error("dxf.spline_degree_invalid", "SPLINE 次数不能为负数"))?;
    let mut control_points: Vec<[f64; 2]> = Vec::new();
    for pair in record {
        match pair.code {
            10 => control_points.push([parse(pair)?, 0.0]),
            20 => {
                control_points.last_mut().ok_or_else(|| {
                    error("dxf.spline_coordinate_order", "SPLINE 的 Y 坐标先于 X 坐标")
                })?[1] = parse(pair)?
            }
            _ => {}
        }
    }
    if degree == 0 || control_points.len() <= degree {
        return Err(error(
            "dxf.spline_degree_invalid",
            "SPLINE 次数必须小于控制点数量",
        ));
    }
    let knots = repeated_numbers(record, 40)?;
    let weights = repeated_numbers(record, 41)?;
    let flags = optional_integer(record, 70).unwrap_or(0);
    Ok(PlanarEntityGeometry::Spline {
        degree,
        control_points,
        knots,
        weights,
        closed: flags & 1 != 0,
    })
}

fn parse_unit(record: &[Pair]) -> Option<EmbeddedLengthUnit> {
    let index = record
        .iter()
        .position(|pair| pair.code == 9 && pair.value.eq_ignore_ascii_case("$INSUNITS"))?;
    let code = record[index + 1..]
        .iter()
        .find(|pair| pair.code == 70)?
        .value
        .parse::<i32>()
        .ok()?;
    let (name, meters) = match code {
        1 => ("inch", 0.0254),
        2 => ("foot", 0.3048),
        4 => ("millimeter", 0.001),
        5 => ("centimeter", 0.01),
        6 => ("meter", 1.0),
        _ => return None,
    };
    Some(EmbeddedLengthUnit {
        name: name.to_string(),
        meters_per_model_unit: meters,
    })
}

pub(super) fn source_id(record: &[Pair], sequence: usize) -> String {
    text(record, 5)
        .filter(|value| !value.is_empty())
        .map_or_else(
            || format!("entity-{sequence}"),
            |value| format!("handle-{value}"),
        )
}
pub(super) fn text(record: &[Pair], code: i16) -> Option<&str> {
    record
        .iter()
        .find(|pair| pair.code == code)
        .map(|pair| pair.value.as_str())
}
pub(super) fn point(record: &[Pair], x: i16, y: i16) -> Result<[f64; 2], DxfError> {
    Ok([number(record, x)?, number(record, y)?])
}
pub(super) fn number(record: &[Pair], code: i16) -> Result<f64, DxfError> {
    let pair = record
        .iter()
        .find(|pair| pair.code == code)
        .ok_or_else(|| {
            error(
                "dxf.required_group_missing",
                format!("DXF 实体缺少组码 {code}"),
            )
        })?;
    parse(pair)
}
fn optional_number(record: &[Pair], code: i16) -> Option<f64> {
    record
        .iter()
        .find(|pair| pair.code == code)?
        .value
        .parse()
        .ok()
}
fn repeated_numbers(record: &[Pair], code: i16) -> Result<Vec<f64>, DxfError> {
    record
        .iter()
        .filter(|pair| pair.code == code)
        .map(parse)
        .collect()
}
fn positive(record: &[Pair], code: i16, label: &str) -> Result<f64, DxfError> {
    let value = number(record, code)?;
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(error(
            "dxf.positive_value_required",
            format!("{label}必须为有限正数"),
        ))
    }
}
fn integer(record: &[Pair], code: i16) -> Result<i32, DxfError> {
    record
        .iter()
        .find(|pair| pair.code == code)
        .ok_or_else(|| {
            error(
                "dxf.required_group_missing",
                format!("DXF 实体缺少组码 {code}"),
            )
        })?
        .value
        .parse()
        .map_err(|_| error("dxf.integer_invalid", format!("组码 {code} 不是整数")))
}
fn optional_integer(record: &[Pair], code: i16) -> Option<i32> {
    record
        .iter()
        .find(|pair| pair.code == code)?
        .value
        .parse()
        .ok()
}
pub(super) fn parse(pair: &Pair) -> Result<f64, DxfError> {
    pair.value
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| {
            error(
                "dxf.number_invalid",
                format!("第 {} 行不是有限数", pair.line + 1),
            )
        })
}
