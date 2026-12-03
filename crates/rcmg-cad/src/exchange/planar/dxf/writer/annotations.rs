//! TEXT 与 MTEXT 的确定性写出。

use alloc::{string::String, vec::Vec};

use super::{head, number, pair, point, positive};
use crate::exchange::planar::dxf::{DxfError, error};
use crate::exchange::planar::model::{
    PlanarMText, PlanarMTextAttachment, PlanarMTextDirection, PlanarMTextLineSpacingStyle,
    PlanarMTextOrientation, PlanarText, PlanarTextHorizontalAlignment,
    PlanarTextVerticalAlignment,
};

pub(super) fn write_text(
    output: &mut String, value: &PlanarText, index: usize, layer: &str,
) -> Result<(), DxfError> {
    positive(value.height, "TEXT 字高")?;
    positive(value.width_factor, "TEXT 宽度因子")?;
    let horizontal = horizontal(value.horizontal_alignment);
    let vertical = vertical(value.vertical_alignment);
    if (horizontal != 0 || vertical != 0) && value.alignment_point.is_none() {
        return Err(error("dxf.text_alignment_point_missing", "对齐 TEXT 缺少第二对齐点"));
    }
    finite(value.rotation_degrees, "TEXT 旋转角")?;
    finite(value.oblique_degrees, "TEXT 倾斜角")?;
    head(output, "TEXT", index, layer);
    pair(output, 1, &value.value);
    point(output, 10, 20, value.insertion);
    pair(output, 40, number(value.height));
    if let Some(alignment) = value.alignment_point { point(output, 11, 21, alignment); }
    if value.rotation_degrees != 0.0 { pair(output, 50, number(value.rotation_degrees)); }
    if value.width_factor != 1.0 { pair(output, 41, number(value.width_factor)); }
    if value.oblique_degrees != 0.0 { pair(output, 51, number(value.oblique_degrees)); }
    if !value.style.is_empty() { pair(output, 7, &value.style); }
    let flags = i32::from(value.mirrored_x) * 2 + i32::from(value.mirrored_y) * 4;
    if flags != 0 { pair(output, 71, flags); }
    if horizontal != 0 { pair(output, 72, horizontal); }
    if vertical != 0 { pair(output, 73, vertical); }
    Ok(())
}

pub(super) fn write_mtext(
    output: &mut String, value: &PlanarMText, index: usize, layer: &str,
) -> Result<(), DxfError> {
    positive(value.nominal_height, "MTEXT 字高")?;
    if !value.reference_width.is_finite() || value.reference_width < 0.0 {
        return Err(error("dxf.non_negative_value_required", "MTEXT 参考宽度不能为负数"));
    }
    if !(0.25..=4.0).contains(&value.line_spacing.factor) {
        return Err(error("dxf.mtext_line_spacing_invalid", "MTEXT 行距因子必须位于 0.25 到 4.0"));
    }
    head(output, "MTEXT", index, layer);
    point(output, 10, 20, value.insertion);
    pair(output, 40, number(value.nominal_height));
    if value.reference_width != 0.0 { pair(output, 41, number(value.reference_width)); }
    write_value(output, &value.value);
    pair(output, 71, attachment(value.attachment));
    pair(output, 72, direction(value.drawing_direction));
    if !value.style.is_empty() { pair(output, 7, &value.style); }
    match value.orientation {
        PlanarMTextOrientation::RotationDegrees(rotation) => {
            finite(rotation, "MTEXT 旋转角")?;
            if rotation != 0.0 { pair(output, 50, number(rotation)); }
        }
        PlanarMTextOrientation::Direction(vector) => {
            if !vector[0].is_finite() || !vector[1].is_finite()
                || vector[0] * vector[0] + vector[1] * vector[1] <= 0.0 {
                return Err(error("dxf.mtext_direction_invalid", "MTEXT 方向向量必须有限且非零"));
            }
            point(output, 11, 21, vector);
        }
    }
    pair(output, 73, spacing_style(value.line_spacing.style));
    pair(output, 44, number(value.line_spacing.factor));
    Ok(())
}

fn write_value(output: &mut String, value: &str) {
    let characters = value.chars().collect::<Vec<_>>();
    if characters.is_empty() { pair(output, 1, ""); return; }
    let chunks = characters.chunks(250).collect::<Vec<_>>();
    for (index, chunk) in chunks.iter().enumerate() {
        let value = chunk.iter().collect::<String>();
        pair(output, if index + 1 == chunks.len() { 1 } else { 3 }, value);
    }
}

fn finite(value: f64, label: &str) -> Result<(), DxfError> {
    if value.is_finite() { Ok(()) }
    else { Err(error("dxf.number_invalid", alloc::format!("{label}必须为有限数"))) }
}
fn horizontal(value: PlanarTextHorizontalAlignment) -> i32 { match value {
    PlanarTextHorizontalAlignment::Left => 0, PlanarTextHorizontalAlignment::Center => 1,
    PlanarTextHorizontalAlignment::Right => 2, PlanarTextHorizontalAlignment::Aligned => 3,
    PlanarTextHorizontalAlignment::Middle => 4, PlanarTextHorizontalAlignment::Fit => 5,
} }
fn vertical(value: PlanarTextVerticalAlignment) -> i32 { match value {
    PlanarTextVerticalAlignment::Baseline => 0, PlanarTextVerticalAlignment::Bottom => 1,
    PlanarTextVerticalAlignment::Middle => 2, PlanarTextVerticalAlignment::Top => 3,
} }
fn attachment(value: PlanarMTextAttachment) -> i32 { match value {
    PlanarMTextAttachment::TopLeft => 1, PlanarMTextAttachment::TopCenter => 2,
    PlanarMTextAttachment::TopRight => 3, PlanarMTextAttachment::MiddleLeft => 4,
    PlanarMTextAttachment::MiddleCenter => 5, PlanarMTextAttachment::MiddleRight => 6,
    PlanarMTextAttachment::BottomLeft => 7, PlanarMTextAttachment::BottomCenter => 8,
    PlanarMTextAttachment::BottomRight => 9,
} }
fn direction(value: PlanarMTextDirection) -> i32 { match value {
    PlanarMTextDirection::LeftToRight => 1, PlanarMTextDirection::TopToBottom => 3,
    PlanarMTextDirection::ByStyle => 5,
} }
fn spacing_style(value: PlanarMTextLineSpacingStyle) -> i32 { match value {
    PlanarMTextLineSpacingStyle::AtLeast => 1, PlanarMTextLineSpacingStyle::Exact => 2,
} }
