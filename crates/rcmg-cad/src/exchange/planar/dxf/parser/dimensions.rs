//! DIMENSION 实体与 DIMASSOC 状态解析。

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use super::{GeometryParse, Pair, parse, text};
use crate::exchange::planar::dxf::{DxfError, DxfReadOptions, error};
use crate::exchange::planar::model::{
    PlanarDimension, PlanarDimensionAssociation, PlanarDimensionKind, PlanarDimensionPoint,
    PlanarDimensionPointRole, PlanarEntityGeometry, PlanarExchangeDiagnostic,
    PlanarExchangeDocument, PlanarExchangeSeverity, PlanarMTextAttachment, PlanarMTextLineSpacing,
    PlanarMTextLineSpacingStyle,
};

pub(super) struct PendingAssociation {
    object_handle: String,
    dimension_handle: String,
    reference_mask: u8,
}

pub(super) fn parse_dimension(record: &[Pair]) -> Result<GeometryParse, DxfError> {
    if record.iter().any(|pair| pair.code >= 1000) {
        return Ok(unsupported(
            "dxf.dimension_style_override_unsupported",
            "DIMENSION 含尚未结构化的 ACAD 扩展数据或 DIMSTYLE 覆盖，已跳过该实体",
        ));
    }
    if !is_planar(record)? {
        return Ok(unsupported(
            "dxf.dimension_non_planar",
            "DIMENSION 含非二维定义点或挤出方向，已跳过该实体",
        ));
    }
    let flags = integer(record, 70)?;
    if flags & !(15 | 32 | 64 | 128) != 0 {
        return Ok(unsupported(
            "dxf.dimension_flags_unsupported",
            "DIMENSION 含未知类型标志，已跳过该实体",
        ));
    }
    let kind = match flags & 15 {
        0 => PlanarDimensionKind::RotatedLinear,
        1 => PlanarDimensionKind::Aligned,
        2 => PlanarDimensionKind::AngularTwoLine,
        3 => PlanarDimensionKind::Diameter,
        4 => PlanarDimensionKind::Radius,
        5 => PlanarDimensionKind::AngularThreePoint,
        6 if flags & 64 != 0 => PlanarDimensionKind::OrdinateX,
        6 => PlanarDimensionKind::OrdinateY,
        _ => {
            return Ok(unsupported(
                "dxf.dimension_type_unsupported",
                "DIMENSION 类型不在二维结构化支持范围内，已跳过该实体",
            ));
        }
    };
    let points = collect_points(record)?;
    require_points(kind, &points)?;
    let line_spacing_factor = optional_number(record, 41)?.unwrap_or(1.0);
    if !(0.25..=4.0).contains(&line_spacing_factor) {
        return Err(error(
            "dxf.dimension_line_spacing_invalid",
            "尺寸文字行距因子必须位于 0.25 到 4.0",
        ));
    }
    let leader_length = if matches!(
        kind,
        PlanarDimensionKind::Diameter | PlanarDimensionKind::Radius
    ) {
        Some(non_negative(required_number(record, 40)?, "尺寸引线长度")?)
    } else {
        optional_number(record, 40)?
    };
    let rotation_degrees = if kind == PlanarDimensionKind::RotatedLinear {
        Some(required_number(record, 50)?)
    } else {
        optional_number(record, 50)?
    };
    Ok(GeometryParse::supported(PlanarEntityGeometry::Dimension(
        PlanarDimension {
            kind,
            points,
            style: required_text(record, 3, "DIMENSION 缺少 DIMSTYLE 名称")?.to_string(),
            anonymous_block: text(record, 2)
                .filter(|value| !value.is_empty())
                .map(ToString::to_string),
            text_override: text(record, 1).map(ToString::to_string),
            version: optional_integer(record, 280)?
                .unwrap_or(0)
                .try_into()
                .map_err(|_| {
                    error(
                        "dxf.dimension_version_invalid",
                        "DIMENSION 版本必须位于 0 到 255",
                    )
                })?,
            block_exclusive: flags & 32 != 0,
            text_position_user_defined: flags & 128 != 0,
            text_attachment: attachment(optional_integer(record, 71)?.unwrap_or(5))?,
            line_spacing: PlanarMTextLineSpacing {
                style: spacing_style(optional_integer(record, 72)?.unwrap_or(1))?,
                factor: line_spacing_factor,
            },
            text_rotation_degrees: optional_number(record, 53)?,
            horizontal_direction_degrees: optional_number(record, 51)?,
            actual_measurement: optional_number(record, 42)?,
            rotation_degrees,
            oblique_degrees: optional_number(record, 52)?,
            leader_length,
            association: PlanarDimensionAssociation::NonAssociative,
        },
    )))
}

pub(super) fn parse_associations(
    pairs: &[Pair],
    options: DxfReadOptions,
    document: &mut PlanarExchangeDocument,
) -> Result<Vec<PendingAssociation>, DxfError> {
    let mut result = Vec::new();
    let mut index = 0;
    while index < pairs.len() {
        if pairs[index].code != 0 {
            index += 1;
            continue;
        }
        let end = pairs[index + 1..]
            .iter()
            .position(|pair| pair.code == 0)
            .map(|offset| index + 1 + offset)
            .unwrap_or(pairs.len());
        if pairs[index].value.eq_ignore_ascii_case("DIMASSOC") {
            let record = &pairs[index + 1..end];
            let marker = record.iter().position(|pair| {
                pair.code == 100 && pair.value.eq_ignore_ascii_case("AcDbDimAssoc")
            });
            let dimension_handle = marker
                .and_then(|start| record[start + 1..].iter().find(|pair| pair.code == 330))
                .map(|pair| pair.value.clone());
            let parsed = dimension_handle.and_then(|dimension_handle| {
                let object_handle = text(record, 5)?.to_string();
                let mask = record
                    .iter()
                    .find(|pair| pair.code == 90)?
                    .value
                    .parse::<u8>()
                    .ok()?;
                Some(PendingAssociation {
                    object_handle,
                    dimension_handle,
                    reference_mask: mask,
                })
            });
            if let Some(value) = parsed {
                result.push(value);
            } else {
                diagnostic_or_fail(
                    options,
                    document,
                    "dxf.dimassoc_malformed",
                    "DIMASSOC 缺少对象句柄、尺寸句柄或关联掩码",
                )?;
            }
        }
        index = end;
    }
    Ok(result)
}

pub(super) fn apply_associations(
    associations: Vec<PendingAssociation>,
    options: DxfReadOptions,
    document: &mut PlanarExchangeDocument,
) -> Result<(), DxfError> {
    for association in associations {
        let source_id = format!("handle-{}", association.dimension_handle);
        let dimension = document
            .entities
            .iter_mut()
            .chain(
                document
                    .blocks
                    .iter_mut()
                    .flat_map(|block| block.entities.iter_mut()),
            )
            .find_map(|entity| {
                if !entity.source_id.eq_ignore_ascii_case(&source_id) {
                    return None;
                }
                match &mut entity.geometry {
                    PlanarEntityGeometry::Dimension(value) => Some(value),
                    _ => None,
                }
            });
        match dimension {
            Some(value) if value.association == PlanarDimensionAssociation::NonAssociative => {
                value.association = PlanarDimensionAssociation::Associative {
                    object_handle: association.object_handle,
                    reference_mask: association.reference_mask,
                };
            }
            Some(_) => diagnostic_or_fail(
                options,
                document,
                "dxf.dimassoc_duplicate",
                "同一 DIMENSION 存在多个 DIMASSOC，无法无损归一化",
            )?,
            None => diagnostic_or_fail(
                options,
                document,
                "dxf.dimassoc_orphan",
                "DIMASSOC 引用的 DIMENSION 不存在或未成功导入",
            )?,
        }
    }
    Ok(())
}

fn collect_points(record: &[Pair]) -> Result<Vec<PlanarDimensionPoint>, DxfError> {
    let roles = [
        (10, PlanarDimensionPointRole::Definition),
        (11, PlanarDimensionPointRole::TextMidpoint),
        (12, PlanarDimensionPointRole::CloneInsertion),
        (13, PlanarDimensionPointRole::ExtensionOne),
        (14, PlanarDimensionPointRole::ExtensionTwo),
        (15, PlanarDimensionPointRole::DefinitionTwo),
        (16, PlanarDimensionPointRole::DimensionArc),
    ];
    roles
        .into_iter()
        .filter_map(|(code, role)| match optional_point(record, code) {
            Ok(Some(point)) => Some(Ok(PlanarDimensionPoint { role, point })),
            Ok(None) => None,
            Err(error) => Some(Err(error)),
        })
        .collect()
}

fn require_points(
    kind: PlanarDimensionKind,
    points: &[PlanarDimensionPoint],
) -> Result<(), DxfError> {
    use PlanarDimensionPointRole as Role;
    let required: &[Role] = match kind {
        PlanarDimensionKind::RotatedLinear | PlanarDimensionKind::Aligned => &[
            Role::Definition,
            Role::TextMidpoint,
            Role::ExtensionOne,
            Role::ExtensionTwo,
        ],
        PlanarDimensionKind::AngularTwoLine => &[
            Role::Definition,
            Role::TextMidpoint,
            Role::ExtensionOne,
            Role::ExtensionTwo,
            Role::DefinitionTwo,
            Role::DimensionArc,
        ],
        PlanarDimensionKind::AngularThreePoint => &[
            Role::Definition,
            Role::TextMidpoint,
            Role::ExtensionOne,
            Role::ExtensionTwo,
            Role::DefinitionTwo,
        ],
        PlanarDimensionKind::Diameter | PlanarDimensionKind::Radius => {
            &[Role::Definition, Role::TextMidpoint, Role::DefinitionTwo]
        }
        PlanarDimensionKind::OrdinateX | PlanarDimensionKind::OrdinateY => &[
            Role::Definition,
            Role::TextMidpoint,
            Role::ExtensionOne,
            Role::ExtensionTwo,
        ],
    };
    if required
        .iter()
        .all(|role| points.iter().any(|point| point.role == *role))
    {
        Ok(())
    } else {
        Err(error(
            "dxf.dimension_definition_missing",
            "DIMENSION 缺少该类型所需定义点",
        ))
    }
}

fn diagnostic_or_fail(
    options: DxfReadOptions,
    document: &mut PlanarExchangeDocument,
    code: &'static str,
    message: &'static str,
) -> Result<(), DxfError> {
    if options.fail_on_unsupported_entity {
        return Err(error(code, message));
    }
    document.diagnostics.push(PlanarExchangeDiagnostic {
        severity: PlanarExchangeSeverity::Warning,
        code,
        message: message.to_string(),
        source_id: None,
    });
    Ok(())
}
fn unsupported(code: &'static str, message: &'static str) -> GeometryParse {
    GeometryParse::Unsupported {
        code,
        message: message.to_string(),
    }
}
fn is_planar(record: &[Pair]) -> Result<bool, DxfError> {
    for pair in record.iter().filter(|pair| (30..=36).contains(&pair.code)) {
        if parse(pair)?.abs() > 1.0e-12 {
            return Ok(false);
        }
    }
    let extrusion = [
        optional_number(record, 210)?.unwrap_or(0.0),
        optional_number(record, 220)?.unwrap_or(0.0),
        optional_number(record, 230)?.unwrap_or(1.0),
    ];
    Ok(extrusion[0].abs() <= 1.0e-12
        && extrusion[1].abs() <= 1.0e-12
        && (extrusion[2] - 1.0).abs() <= 1.0e-12)
}
fn optional_point(record: &[Pair], x: i16) -> Result<Option<[f64; 2]>, DxfError> {
    match (
        optional_number(record, x)?,
        optional_number(record, x + 10)?,
    ) {
        (None, None) => Ok(None),
        (Some(x), Some(y)) => Ok(Some([x, y])),
        _ => Err(error(
            "dxf.coordinate_incomplete",
            "DIMENSION 定义点缺少 X 或 Y 分量",
        )),
    }
}
fn required_number(record: &[Pair], code: i16) -> Result<f64, DxfError> {
    optional_number(record, code)?.ok_or_else(|| {
        error(
            "dxf.required_group_missing",
            format!("DIMENSION 缺少组码 {code}"),
        )
    })
}
fn optional_number(record: &[Pair], code: i16) -> Result<Option<f64>, DxfError> {
    record
        .iter()
        .find(|pair| pair.code == code)
        .map(parse)
        .transpose()
}
fn integer(record: &[Pair], code: i16) -> Result<i32, DxfError> {
    optional_integer(record, code)?.ok_or_else(|| {
        error(
            "dxf.required_group_missing",
            format!("DIMENSION 缺少组码 {code}"),
        )
    })
}
fn optional_integer(record: &[Pair], code: i16) -> Result<Option<i32>, DxfError> {
    record
        .iter()
        .find(|pair| pair.code == code)
        .map(|pair| {
            pair.value
                .parse::<i32>()
                .map_err(|_| error("dxf.integer_invalid", format!("组码 {code} 不是整数")))
        })
        .transpose()
}
fn required_text<'a>(
    record: &'a [Pair],
    code: i16,
    message: &'static str,
) -> Result<&'a str, DxfError> {
    text(record, code)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| error("dxf.required_group_missing", message))
}
fn non_negative(value: f64, label: &str) -> Result<f64, DxfError> {
    if value >= 0.0 {
        Ok(value)
    } else {
        Err(error(
            "dxf.non_negative_value_required",
            format!("{label}不能为负数"),
        ))
    }
}
fn attachment(value: i32) -> Result<PlanarMTextAttachment, DxfError> {
    Ok(match value {
        1 => PlanarMTextAttachment::TopLeft,
        2 => PlanarMTextAttachment::TopCenter,
        3 => PlanarMTextAttachment::TopRight,
        4 => PlanarMTextAttachment::MiddleLeft,
        5 => PlanarMTextAttachment::MiddleCenter,
        6 => PlanarMTextAttachment::MiddleRight,
        7 => PlanarMTextAttachment::BottomLeft,
        8 => PlanarMTextAttachment::BottomCenter,
        9 => PlanarMTextAttachment::BottomRight,
        _ => {
            return Err(error(
                "dxf.dimension_attachment_invalid",
                "尺寸文字附着点值无效",
            ));
        }
    })
}
fn spacing_style(value: i32) -> Result<PlanarMTextLineSpacingStyle, DxfError> {
    Ok(match value {
        1 => PlanarMTextLineSpacingStyle::AtLeast,
        2 => PlanarMTextLineSpacingStyle::Exact,
        _ => {
            return Err(error(
                "dxf.dimension_line_spacing_invalid",
                "尺寸文字行距样式值无效",
            ));
        }
    })
}
