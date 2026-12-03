//! 相邻钣金法兰的三维转角闭合数学。
//!
//! 两张法兰可以位于不同平面。算法以中性面交线为名义缝线，分别输出位于
//! 各自法兰平面内的修剪法向和有符号退距，B-Rep 层据此延伸或裁剪法兰。

use core::fmt;

use rcmg_core::XYZ;

const TOLERANCE: f32 = 1.0e-6;

/// 转角接缝材料布置方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CornerClosureKind {
    /// 两片都从名义缝线对称退让。
    Open,
    /// 第一片到达缝线，第二片按第一片厚度退让。
    Butt,
    /// 两片相对名义缝线对称修剪。
    Miter,
    /// 第一片跨过缝线，第二片位于其下方。
    FirstOverlap,
    /// 第二片跨过缝线，第一片位于其下方。
    SecondOverlap,
}

/// 两张相邻法兰的局部几何。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CornerClosureInput {
    #[doc = "两张法兰名义相交处的角点。"]
    pub corner: XYZ<f32>,
    #[doc = "第一张法兰所在平面的法向。"]
    pub first_plane_normal: XYZ<f32>,
    #[doc = "第二张法兰所在平面的法向。"]
    pub second_plane_normal: XYZ<f32>,
    /// 第一张法兰平面内，从角部边界指向现有材料内部的方向。
    pub first_interior_direction: XYZ<f32>,
    /// 第二张法兰平面内，从角部边界指向现有材料内部的方向。
    pub second_interior_direction: XYZ<f32>,
    #[doc = "第一张法兰的板厚。"]
    pub first_thickness: f32,
    #[doc = "第二张法兰的板厚。"]
    pub second_thickness: f32,
}

/// 转角闭合制造参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CornerClosureDefinition {
    #[doc = "转角接缝的材料布置方式。"]
    pub kind: CornerClosureKind,
    /// 两片材料之间要求的最小净间隙。
    pub gap: f32,
    /// 搭接长度相对上层板厚的比例，仅搭接类型使用。
    pub overlap_ratio: f32,
}

/// 一张法兰对应的修剪平面。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CornerTrimPlane {
    #[doc = "名义修剪平面的基准点。"]
    pub origin: XYZ<f32>,
    /// 位于法兰平面内并指向保留材料一侧。
    pub inward_normal: XYZ<f32>,
    /// 正值表示向材料内部退让，负值表示越过名义缝线延伸。
    pub signed_setback: f32,
}

/// 转角闭合的权威三维布局。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CornerClosureLayout {
    #[doc = "名义角缝上的基准点。"]
    pub seam_point: XYZ<f32>,
    #[doc = "名义角缝的规范化方向。"]
    pub seam_direction: XYZ<f32>,
    #[doc = "第一张法兰的修剪平面。"]
    pub first_trim: CornerTrimPlane,
    #[doc = "第二张法兰的修剪平面。"]
    pub second_trim: CornerTrimPlane,
    #[doc = "两张材料保留区之间的名义净间隙。"]
    pub nominal_clearance: f32,
    #[doc = "搭接类型使用的实际搭接长度。"]
    pub overlap_length: f32,
}

/// 转角闭合布局计算失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CornerClosureError {
    #[doc = "输入几何包含非有限数值。"]
    NonFinite,
    #[doc = "至少一张法兰的板厚不是有限正数。"]
    InvalidThickness,
    #[doc = "接缝间隙不是有限非负数。"]
    InvalidGap,
    #[doc = "搭接比例不是有限非负数。"]
    InvalidOverlap,
    #[doc = "两张法兰平行，无法确定唯一角缝。"]
    ParallelFlanges,
    #[doc = "材料内部方向不在对应法兰平面内或平行于角缝。"]
    InvalidInteriorDirection,
}

impl fmt::Display for CornerClosureError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NonFinite => "转角闭合输入包含非有限数值",
            Self::InvalidThickness => "转角闭合板厚必须为有限正数",
            Self::InvalidGap => "转角闭合间隙必须为有限非负数",
            Self::InvalidOverlap => "搭接比例必须为有限非负数",
            Self::ParallelFlanges => "两张共面或平行法兰不能定义唯一三维角缝",
            Self::InvalidInteriorDirection => "材料内部方向必须位于对应法兰平面内且不平行于角缝",
        })
    }
}

impl std::error::Error for CornerClosureError {}

/// 计算两张法兰的名义角缝和独立修剪平面。
pub fn calculate_corner_closure(
    input: CornerClosureInput,
    definition: CornerClosureDefinition,
) -> Result<CornerClosureLayout, CornerClosureError> {
    if !finite(input.corner)
        || !finite(input.first_plane_normal)
        || !finite(input.second_plane_normal)
        || !finite(input.first_interior_direction)
        || !finite(input.second_interior_direction)
    {
        return Err(CornerClosureError::NonFinite);
    }
    if !positive(input.first_thickness) || !positive(input.second_thickness) {
        return Err(CornerClosureError::InvalidThickness);
    }
    if !definition.gap.is_finite() || definition.gap < 0.0 {
        return Err(CornerClosureError::InvalidGap);
    }
    if !definition.overlap_ratio.is_finite() || definition.overlap_ratio < 0.0 {
        return Err(CornerClosureError::InvalidOverlap);
    }
    let first_normal = unit(input.first_plane_normal).ok_or(CornerClosureError::ParallelFlanges)?;
    let second_normal =
        unit(input.second_plane_normal).ok_or(CornerClosureError::ParallelFlanges)?;
    let seam = canonical(
        unit(first_normal.cross(second_normal)).ok_or(CornerClosureError::ParallelFlanges)?,
    );
    let first_interior = planar_interior(input.first_interior_direction, first_normal, seam)?;
    let second_interior = planar_interior(input.second_interior_direction, second_normal, seam)?;
    let first_trim_normal = oriented_trim_normal(first_normal, seam, first_interior)?;
    let second_trim_normal = oriented_trim_normal(second_normal, seam, second_interior)?;
    let overlap_length = match definition.kind {
        CornerClosureKind::FirstOverlap => input.first_thickness * definition.overlap_ratio,
        CornerClosureKind::SecondOverlap => input.second_thickness * definition.overlap_ratio,
        _ => 0.0,
    };
    let (first_setback, second_setback) = match definition.kind {
        CornerClosureKind::Open => (definition.gap, definition.gap),
        CornerClosureKind::Miter => (definition.gap * 0.5, definition.gap * 0.5),
        CornerClosureKind::Butt => (0.0, input.first_thickness + definition.gap),
        CornerClosureKind::FirstOverlap => {
            (-overlap_length, input.first_thickness + definition.gap)
        }
        CornerClosureKind::SecondOverlap => {
            (input.second_thickness + definition.gap, -overlap_length)
        }
    };
    Ok(CornerClosureLayout {
        seam_point: input.corner,
        seam_direction: seam,
        first_trim: trim(input.corner, first_trim_normal, first_setback),
        second_trim: trim(input.corner, second_trim_normal, second_setback),
        nominal_clearance: first_setback.max(0.0) + second_setback.max(0.0),
        overlap_length,
    })
}

fn planar_interior(
    value: XYZ<f32>,
    plane_normal: XYZ<f32>,
    seam: XYZ<f32>,
) -> Result<XYZ<f32>, CornerClosureError> {
    let planar = value - plane_normal * value.dot(plane_normal);
    let transverse = planar - seam * planar.dot(seam);
    unit(transverse).ok_or(CornerClosureError::InvalidInteriorDirection)
}

fn oriented_trim_normal(
    plane_normal: XYZ<f32>,
    seam: XYZ<f32>,
    interior: XYZ<f32>,
) -> Result<XYZ<f32>, CornerClosureError> {
    let mut normal =
        unit(plane_normal.cross(seam)).ok_or(CornerClosureError::InvalidInteriorDirection)?;
    if normal.dot(interior) < 0.0 {
        normal *= -1.0;
    }
    Ok(normal)
}

fn trim(corner: XYZ<f32>, normal: XYZ<f32>, setback: f32) -> CornerTrimPlane {
    CornerTrimPlane {
        origin: corner + normal * setback,
        inward_normal: normal,
        signed_setback: setback,
    }
}

fn canonical(mut value: XYZ<f32>) -> XYZ<f32> {
    let component = if value.x.abs() > TOLERANCE {
        value.x
    } else if value.y.abs() > TOLERANCE {
        value.y
    } else {
        value.z
    };
    if component < 0.0 {
        value *= -1.0;
    }
    value
}

fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length.is_finite() && length > TOLERANCE).then(|| value / length)
}
fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
fn positive(value: f32) -> bool {
    value.is_finite() && value > TOLERANCE
}
