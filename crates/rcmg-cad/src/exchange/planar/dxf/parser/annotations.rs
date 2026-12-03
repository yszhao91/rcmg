//! TEXT 与 MTEXT 的二维结构化解析。

use alloc::{string::ToString, vec::Vec};

use super::{GeometryParse, Pair, number, parse, point, text};
use crate::exchange::planar::dxf::{DxfError, error};
use crate::exchange::planar::model::{
    PlanarEntityGeometry, PlanarMText, PlanarMTextAttachment, PlanarMTextDirection,
    PlanarMTextLineSpacing, PlanarMTextLineSpacingStyle, PlanarMTextOrientation, PlanarText,
    PlanarTextHorizontalAlignment, PlanarTextVerticalAlignment,
};

pub(super) fn parse_text(record: &[Pair]) -> Result<GeometryParse, DxfError> {
    if !is_planar(record)? {
        return Ok(unsupported(
            "dxf.text_non_planar",
            "TEXT 含非二维厚度、Z 坐标或挤出方向，已跳过该实体",
        ));
    }
    let horizontal = horizontal(optional_integer(record, 72)?.unwrap_or(0))?;
    let vertical = vertical(optional_integer(record, 73)?.unwrap_or(0))?;
    let alignment_point = optional_point(record, 11, 21)?;
    if (horizontal != PlanarTextHorizontalAlignment::Left
        || vertical != PlanarTextVerticalAlignment::Baseline)
        && alignment_point.is_none()
    {
        return Err(error(
            "dxf.text_alignment_point_missing",
            "对齐 TEXT 缺少第二对齐点",
        ));
    }
    let flags = optional_integer(record, 71)?.unwrap_or(0);
    let height = positive(number(record, 40)?, "TEXT 字高")?;
    let width_factor = positive(optional_number(record, 41)?.unwrap_or(1.0), "TEXT 宽度因子")?;
    Ok(GeometryParse::supported(PlanarEntityGeometry::Text(
        PlanarText {
            value: text(record, 1).unwrap_or("").to_string(),
            insertion: point(record, 10, 20)?,
            alignment_point,
            height,
            rotation_degrees: optional_number(record, 50)?.unwrap_or(0.0),
            width_factor,
            oblique_degrees: optional_number(record, 51)?.unwrap_or(0.0),
            style: text(record, 7).unwrap_or("STANDARD").to_string(),
            horizontal_alignment: horizontal,
            vertical_alignment: vertical,
            mirrored_x: flags & 2 != 0,
            mirrored_y: flags & 4 != 0,
        },
    )))
}

pub(super) fn parse_mtext(record: &[Pair]) -> Result<GeometryParse, DxfError> {
    if !is_planar(record)? {
        return Ok(unsupported(
            "dxf.mtext_non_planar",
            "MTEXT 含非二维 Z 坐标或挤出方向，已跳过该实体",
        ));
    }
    if record.iter().any(|pair| {
        matches!(
            pair.code,
            45 | 63 | 75 | 76 | 78 | 79 | 90 | 420 | 421 | 430 | 431 | 440 | 441
        )
    }) || record.iter().filter(|pair| pair.code == 50).count() > 1
    {
        return Ok(unsupported(
            "dxf.mtext_layout_unsupported",
            "MTEXT 使用背景填充或分栏等尚未结构化的版式，已跳过该实体",
        ));
    }
    let rotation = optional_number(record, 50)?;
    let direction = optional_point(record, 11, 21)?;
    if rotation.is_some() && direction.is_some() {
        return Ok(unsupported(
            "dxf.mtext_orientation_ambiguous",
            "MTEXT 同时包含旋转角和方向向量，无法无损归一化，已跳过该实体",
        ));
    }
    let orientation = match (rotation, direction) {
        (Some(value), None) => PlanarMTextOrientation::RotationDegrees(value),
        (None, Some(value)) if length_squared(value) > 0.0 => {
            PlanarMTextOrientation::Direction(value)
        }
        (None, Some(_)) => {
            return Err(error(
                "dxf.mtext_direction_invalid",
                "MTEXT 方向向量不能为零",
            ));
        }
        (None, None) => PlanarMTextOrientation::RotationDegrees(0.0),
        _ => unreachable!(),
    };
    let factor = optional_number(record, 44)?.unwrap_or(1.0);
    if !(0.25..=4.0).contains(&factor) {
        return Err(error(
            "dxf.mtext_line_spacing_invalid",
            "MTEXT 行距因子必须位于 0.25 到 4.0",
        ));
    }
    let value = record
        .iter()
        .filter(|pair| pair.code == 1 || pair.code == 3)
        .map(|pair| pair.value.as_str())
        .collect::<Vec<_>>()
        .concat();
    Ok(GeometryParse::supported(PlanarEntityGeometry::MText(
        PlanarMText {
            value,
            insertion: point(record, 10, 20)?,
            nominal_height: positive(number(record, 40)?, "MTEXT 字高")?,
            reference_width: non_negative(
                optional_number(record, 41)?.unwrap_or(0.0),
                "MTEXT 参考宽度",
            )?,
            orientation,
            attachment: attachment(optional_integer(record, 71)?.unwrap_or(1))?,
            drawing_direction: direction_kind(optional_integer(record, 72)?.unwrap_or(1))?,
            style: text(record, 7).unwrap_or("STANDARD").to_string(),
            line_spacing: PlanarMTextLineSpacing {
                style: spacing_style(optional_integer(record, 73)?.unwrap_or(1))?,
                factor,
            },
        },
    )))
}

fn unsupported(code: &'static str, message: &'static str) -> GeometryParse {
    GeometryParse::Unsupported {
        code,
        message: message.to_string(),
    }
}

fn is_planar(record: &[Pair]) -> Result<bool, DxfError> {
    for pair in record
        .iter()
        .filter(|pair| matches!(pair.code, 30 | 31 | 39))
    {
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

fn optional_point(record: &[Pair], x: i16, y: i16) -> Result<Option<[f64; 2]>, DxfError> {
    match (optional_number(record, x)?, optional_number(record, y)?) {
        (None, None) => Ok(None),
        (Some(x), Some(y)) => Ok(Some([x, y])),
        _ => Err(error(
            "dxf.coordinate_incomplete",
            "DXF 二维点缺少 X 或 Y 分量",
        )),
    }
}
fn optional_number(record: &[Pair], code: i16) -> Result<Option<f64>, DxfError> {
    record
        .iter()
        .find(|pair| pair.code == code)
        .map(parse)
        .transpose()
}
fn optional_integer(record: &[Pair], code: i16) -> Result<Option<i32>, DxfError> {
    record
        .iter()
        .find(|pair| pair.code == code)
        .map(|pair| {
            pair.value.parse::<i32>().map_err(|_| {
                error(
                    "dxf.integer_invalid",
                    alloc::format!("组码 {code} 不是整数"),
                )
            })
        })
        .transpose()
}
fn positive(value: f64, label: &str) -> Result<f64, DxfError> {
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(error(
            "dxf.positive_value_required",
            alloc::format!("{label}必须为有限正数"),
        ))
    }
}
fn non_negative(value: f64, label: &str) -> Result<f64, DxfError> {
    if value.is_finite() && value >= 0.0 {
        Ok(value)
    } else {
        Err(error(
            "dxf.non_negative_value_required",
            alloc::format!("{label}不能为负数"),
        ))
    }
}
fn length_squared(value: [f64; 2]) -> f64 {
    value[0] * value[0] + value[1] * value[1]
}

fn horizontal(value: i32) -> Result<PlanarTextHorizontalAlignment, DxfError> {
    Ok(match value {
        0 => PlanarTextHorizontalAlignment::Left,
        1 => PlanarTextHorizontalAlignment::Center,
        2 => PlanarTextHorizontalAlignment::Right,
        3 => PlanarTextHorizontalAlignment::Aligned,
        4 => PlanarTextHorizontalAlignment::Middle,
        5 => PlanarTextHorizontalAlignment::Fit,
        _ => return Err(error("dxf.text_alignment_invalid", "TEXT 水平对齐值无效")),
    })
}
fn vertical(value: i32) -> Result<PlanarTextVerticalAlignment, DxfError> {
    Ok(match value {
        0 => PlanarTextVerticalAlignment::Baseline,
        1 => PlanarTextVerticalAlignment::Bottom,
        2 => PlanarTextVerticalAlignment::Middle,
        3 => PlanarTextVerticalAlignment::Top,
        _ => return Err(error("dxf.text_alignment_invalid", "TEXT 垂直对齐值无效")),
    })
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
        _ => return Err(error("dxf.mtext_attachment_invalid", "MTEXT 附着点值无效")),
    })
}
fn direction_kind(value: i32) -> Result<PlanarMTextDirection, DxfError> {
    Ok(match value {
        1 => PlanarMTextDirection::LeftToRight,
        3 => PlanarMTextDirection::TopToBottom,
        5 => PlanarMTextDirection::ByStyle,
        _ => return Err(error("dxf.mtext_direction_invalid", "MTEXT 绘制方向值无效")),
    })
}
fn spacing_style(value: i32) -> Result<PlanarMTextLineSpacingStyle, DxfError> {
    Ok(match value {
        1 => PlanarMTextLineSpacingStyle::AtLeast,
        2 => PlanarMTextLineSpacingStyle::Exact,
        _ => {
            return Err(error(
                "dxf.mtext_line_spacing_invalid",
                "MTEXT 行距样式值无效",
            ));
        }
    })
}
