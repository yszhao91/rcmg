//! 钣金统一厚度、中性层和折弯补偿数学。

use core::fmt::{Display, Formatter};

/// 折弯卸料槽类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BendReliefKind {
    /// 不生成折弯卸料槽。
    None,
    /// 矩形卸料槽。
    Rectangular,
    /// 撕裂式卸料槽。
    Tear,
    /// 长圆形卸料槽。
    Obround,
}

/// 一个钣金零件使用的制造规则。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SheetMetalRule {
    /// 公称板厚。
    pub thickness: f32,
    /// 未单独覆盖时使用的默认折弯内半径。
    pub default_inside_radius: f32,
    /// 中性层位于板厚中的比例。
    pub k_factor: f32,
    /// 默认折弯卸料槽类型。
    pub relief_kind: BendReliefKind,
    /// 默认卸料槽宽度。
    pub relief_width: f32,
    /// 默认卸料槽深度。
    pub relief_depth: f32,
    /// 撕裂口和相邻边之间的最小制造间隙。
    pub minimum_gap: f32,
}

impl SheetMetalRule {
    /// 验证规则是否满足稳定制造计算的基本范围。
    pub fn validate(self) -> Result<(), SheetMetalError> {
        if !positive(self.thickness) { return Err(SheetMetalError::InvalidThickness) }
        if !positive(self.default_inside_radius) { return Err(SheetMetalError::InvalidRadius) }
        if !self.k_factor.is_finite() || !(0.0..=1.0).contains(&self.k_factor) {
            return Err(SheetMetalError::InvalidKFactor);
        }
        let valid_relief = if self.relief_kind == BendReliefKind::None {
            non_negative(self.relief_width) && non_negative(self.relief_depth)
        } else {
            positive(self.relief_width) && positive(self.relief_depth)
        };
        if !valid_relief {
            return Err(SheetMetalError::InvalidRelief);
        }
        if !self.minimum_gap.is_finite() || self.minimum_gap < 0.0 {
            return Err(SheetMetalError::InvalidGap);
        }
        Ok(())
    }

    /// 按中性层公式计算指定折弯角的展开长度。
    pub fn bend_allowance(self, angle_radians: f32, inside_radius: f32) -> Result<f32, SheetMetalError> {
        self.validate()?; validate_bend(angle_radians, inside_radius)?;
        Ok(angle_radians.abs() * (inside_radius + self.k_factor * self.thickness))
    }

    /// 计算从理论尖角到外轮廓切点的外侧退距。
    pub fn outside_setback(self, angle_radians: f32, inside_radius: f32) -> Result<f32, SheetMetalError> {
        self.validate()?; validate_bend(angle_radians, inside_radius)?;
        let half = angle_radians.abs() * 0.5;
        if half >= core::f32::consts::FRAC_PI_2 - 1.0e-5 {
            return Err(SheetMetalError::InvalidAngle);
        }
        Ok((inside_radius + self.thickness) * half.tan())
    }

    /// 计算两侧法兰尺寸转换为展开尺寸时使用的折弯扣除量。
    pub fn bend_deduction(self, angle_radians: f32, inside_radius: f32) -> Result<f32, SheetMetalError> {
        Ok(2.0 * self.outside_setback(angle_radians, inside_radius)?
            - self.bend_allowance(angle_radians, inside_radius)?)
    }
}

/// 钣金规则或折弯参数错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetMetalError {
    /// 板厚无效。
    InvalidThickness,
    /// 折弯内半径无效。
    InvalidRadius,
    /// K 因子超出范围。
    InvalidKFactor,
    /// 卸料槽尺寸无效。
    InvalidRelief,
    /// 最小间隙无效。
    InvalidGap,
    /// 折弯角退化或超出开放范围。
    InvalidAngle,
}

impl Display for SheetMetalError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidThickness => "钣金厚度必须是有限正数",
            Self::InvalidRadius => "折弯内半径必须是有限正数",
            Self::InvalidKFactor => "K 因子必须位于 0..=1",
            Self::InvalidRelief => "卸料槽宽度和深度必须是有限正数",
            Self::InvalidGap => "最小间隙必须是有限非负数",
            Self::InvalidAngle => "折弯角必须位于有效开放区间",
        })
    }
}

fn validate_bend(angle: f32, radius: f32) -> Result<(), SheetMetalError> {
    if !positive(radius) { return Err(SheetMetalError::InvalidRadius) }
    if !angle.is_finite() || angle.abs() <= 1.0e-6 || angle.abs() >= core::f32::consts::PI {
        return Err(SheetMetalError::InvalidAngle);
    }
    Ok(())
}

fn positive(value: f32) -> bool { value.is_finite() && value > 0.0 }
fn non_negative(value: f32) -> bool { value.is_finite() && value >= 0.0 }
