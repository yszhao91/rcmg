//! 非关联二维 DIMENSION 的确定性写出。

use alloc::string::String;

use super::{head, number, pair, point};
use crate::exchange::planar::dxf::{DxfError, error};
use crate::exchange::planar::model::{
    PlanarDimension, PlanarDimensionAssociation, PlanarDimensionKind, PlanarDimensionPoint,
    PlanarDimensionPointRole, PlanarMTextAttachment, PlanarMTextLineSpacingStyle,
};

pub(super) fn write_dimension(
    output: &mut String, value: &PlanarDimension, index: usize, layer: &str,
) -> Result<(), DxfError> {
    if let PlanarDimensionAssociation::Associative { .. } = value.association {
        return Err(error("dxf.dimension_association_write_unsupported",
            "关联 DIMENSION 需要稳定实体句柄和 DIMASSOC OBJECTS 映射，拒绝生成失效关联"));
    }
    validate(value)?;
    head(output, "DIMENSION", index, layer);
    pair(output, 100, "AcDbDimension");
    pair(output, 280, value.version);
    if let Some(block) = &value.anonymous_block { pair(output, 2, block); }
    write_role(output, value, PlanarDimensionPointRole::Definition);
    write_role(output, value, PlanarDimensionPointRole::TextMidpoint);
    let mut flags = kind_code(value.kind);
    if value.block_exclusive { flags |= 32; }
    if matches!(value.kind, PlanarDimensionKind::OrdinateX) { flags |= 64; }
    if value.text_position_user_defined { flags |= 128; }
    pair(output, 70, flags);
    pair(output, 71, attachment(value.text_attachment));
    pair(output, 72, spacing_style(value.line_spacing.style));
    pair(output, 41, number(value.line_spacing.factor));
    if let Some(actual) = value.actual_measurement { pair(output, 42, number(actual)); }
    if let Some(text) = &value.text_override { pair(output, 1, text); }
    if let Some(rotation) = value.text_rotation_degrees { pair(output, 53, number(rotation)); }
    if let Some(direction) = value.horizontal_direction_degrees { pair(output, 51, number(direction)); }
    pair(output, 3, &value.style);
    write_subclass(output, value);
    for role in [PlanarDimensionPointRole::CloneInsertion, PlanarDimensionPointRole::ExtensionOne,
        PlanarDimensionPointRole::ExtensionTwo, PlanarDimensionPointRole::DefinitionTwo,
        PlanarDimensionPointRole::DimensionArc] {
        write_role(output, value, role);
    }
    if let Some(length) = value.leader_length { pair(output, 40, number(length)); }
    if let Some(rotation) = value.rotation_degrees { pair(output, 50, number(rotation)); }
    if let Some(oblique) = value.oblique_degrees { pair(output, 52, number(oblique)); }
    if value.kind == PlanarDimensionKind::RotatedLinear {
        pair(output, 100, "AcDbRotatedDimension");
    }
    Ok(())
}

fn validate(value: &PlanarDimension) -> Result<(), DxfError> {
    if value.style.is_empty() {
        return Err(error("dxf.dimension_style_missing", "DIMENSION 的 DIMSTYLE 名称不能为空"));
    }
    if !(0.25..=4.0).contains(&value.line_spacing.factor) {
        return Err(error("dxf.dimension_line_spacing_invalid", "尺寸文字行距因子必须位于 0.25 到 4.0"));
    }
    for point in &value.points {
        if !point.point[0].is_finite() || !point.point[1].is_finite() {
            return Err(error("dxf.number_invalid", "DIMENSION 定义点必须为有限数"));
        }
    }
    let required: &[PlanarDimensionPointRole] = match value.kind {
        PlanarDimensionKind::RotatedLinear | PlanarDimensionKind::Aligned => &[
            PlanarDimensionPointRole::Definition, PlanarDimensionPointRole::TextMidpoint,
            PlanarDimensionPointRole::ExtensionOne, PlanarDimensionPointRole::ExtensionTwo],
        PlanarDimensionKind::AngularTwoLine => &[
            PlanarDimensionPointRole::Definition, PlanarDimensionPointRole::TextMidpoint,
            PlanarDimensionPointRole::ExtensionOne, PlanarDimensionPointRole::ExtensionTwo,
            PlanarDimensionPointRole::DefinitionTwo, PlanarDimensionPointRole::DimensionArc],
        PlanarDimensionKind::AngularThreePoint => &[
            PlanarDimensionPointRole::Definition, PlanarDimensionPointRole::TextMidpoint,
            PlanarDimensionPointRole::ExtensionOne, PlanarDimensionPointRole::ExtensionTwo,
            PlanarDimensionPointRole::DefinitionTwo],
        PlanarDimensionKind::Diameter | PlanarDimensionKind::Radius => &[
            PlanarDimensionPointRole::Definition, PlanarDimensionPointRole::TextMidpoint,
            PlanarDimensionPointRole::DefinitionTwo],
        PlanarDimensionKind::OrdinateX | PlanarDimensionKind::OrdinateY => &[
            PlanarDimensionPointRole::Definition, PlanarDimensionPointRole::TextMidpoint,
            PlanarDimensionPointRole::ExtensionOne, PlanarDimensionPointRole::ExtensionTwo],
    };
    if required.iter().any(|role| point_for(value, *role).is_none()) {
        return Err(error("dxf.dimension_definition_missing", "DIMENSION 缺少该类型所需定义点"));
    }
    if value.kind == PlanarDimensionKind::RotatedLinear && value.rotation_degrees.is_none() {
        return Err(error("dxf.dimension_rotation_missing", "旋转线性尺寸缺少旋转角"));
    }
    if matches!(value.kind, PlanarDimensionKind::Diameter | PlanarDimensionKind::Radius)
        && value.leader_length.is_none() {
        return Err(error("dxf.dimension_leader_missing", "半径或直径尺寸缺少引线长度"));
    }
    Ok(())
}

fn write_subclass(output: &mut String, value: &PlanarDimension) {
    let subclass = match value.kind {
        PlanarDimensionKind::RotatedLinear | PlanarDimensionKind::Aligned => "AcDbAlignedDimension",
        PlanarDimensionKind::AngularTwoLine => "AcDb2LineAngularDimension",
        PlanarDimensionKind::AngularThreePoint => "AcDb3PointAngularDimension",
        PlanarDimensionKind::Diameter => "AcDbDiametricDimension",
        PlanarDimensionKind::Radius => "AcDbRadialDimension",
        PlanarDimensionKind::OrdinateX | PlanarDimensionKind::OrdinateY => "AcDbOrdinateDimension",
    };
    pair(output, 100, subclass);
}
fn write_role(output: &mut String, value: &PlanarDimension, role: PlanarDimensionPointRole) {
    if let Some(value) = point_for(value, role) {
        let code = match role {
            PlanarDimensionPointRole::Definition => 10,
            PlanarDimensionPointRole::TextMidpoint => 11,
            PlanarDimensionPointRole::CloneInsertion => 12,
            PlanarDimensionPointRole::ExtensionOne => 13,
            PlanarDimensionPointRole::ExtensionTwo => 14,
            PlanarDimensionPointRole::DefinitionTwo => 15,
            PlanarDimensionPointRole::DimensionArc => 16,
        };
        point(output, code, code + 10, value.point);
    }
}
fn point_for(value: &PlanarDimension, role: PlanarDimensionPointRole) -> Option<&PlanarDimensionPoint> {
    value.points.iter().find(|point| point.role == role)
}
fn kind_code(value: PlanarDimensionKind) -> i32 { match value {
    PlanarDimensionKind::RotatedLinear => 0, PlanarDimensionKind::Aligned => 1,
    PlanarDimensionKind::AngularTwoLine => 2, PlanarDimensionKind::Diameter => 3,
    PlanarDimensionKind::Radius => 4, PlanarDimensionKind::AngularThreePoint => 5,
    PlanarDimensionKind::OrdinateX | PlanarDimensionKind::OrdinateY => 6,
} }
fn attachment(value: PlanarMTextAttachment) -> i32 { match value {
    PlanarMTextAttachment::TopLeft => 1, PlanarMTextAttachment::TopCenter => 2,
    PlanarMTextAttachment::TopRight => 3, PlanarMTextAttachment::MiddleLeft => 4,
    PlanarMTextAttachment::MiddleCenter => 5, PlanarMTextAttachment::MiddleRight => 6,
    PlanarMTextAttachment::BottomLeft => 7, PlanarMTextAttachment::BottomCenter => 8,
    PlanarMTextAttachment::BottomRight => 9,
} }
fn spacing_style(value: PlanarMTextLineSpacingStyle) -> i32 { match value {
    PlanarMTextLineSpacingStyle::AtLeast => 1, PlanarMTextLineSpacingStyle::Exact => 2,
} }
