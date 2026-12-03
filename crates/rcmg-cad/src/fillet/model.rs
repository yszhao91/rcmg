//! 圆角参数与错误模型。

/// 圆角类型。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FilletType {
    /// 恒定半径圆角。
    ConstantRadius,
    /// 变半径圆角。
    VariableRadius,
    /// 直线倒角。
    Chamfer,
    /// 滚球圆角。
    RollingBall,
    /// 高阶连续混合曲线。
    BlendSurface,
}

/// 圆角轮廓离散参数。
#[derive(Debug, Clone)]
pub struct FilletParams {
    /// 基准圆角半径。
    pub radius: f32,
    /// 圆角类型。
    pub fillet_type: FilletType,
    /// 轮廓离散段数。
    pub segments: usize,
    /// 变半径圆角起始半径。
    pub start_radius: Option<f32>,
    /// 变半径圆角结束半径。
    pub end_radius: Option<f32>,
    /// 混合轮廓连续性阶数，`0`、`1`、`2` 分别表示 G0、G1、G2。
    pub continuity: u8,
}

impl Default for FilletParams {
    fn default() -> Self {
        Self {
            radius: 0.1,
            fillet_type: FilletType::ConstantRadius,
            segments: 8,
            start_radius: None,
            end_radius: None,
            continuity: 1,
        }
    }
}

impl FilletParams {
    pub(super) fn validate(&self) -> Result<(), FilletError> {
        if !self.radius.is_finite() || self.radius <= 0.0 {
            return Err(FilletError::InvalidRadius);
        }
        if self.segments == 0 || self.continuity > 2 {
            return Err(FilletError::InvalidGeometry);
        }
        if [self.start_radius, self.end_radius]
            .into_iter()
            .flatten()
            .any(|radius| !radius.is_finite() || radius <= 0.0)
        {
            return Err(FilletError::InvalidRadius);
        }
        Ok(())
    }
}

/// 圆角构造错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilletError {
    /// 半径不是正有限值。
    InvalidRadius,
    /// 输入点、离散参数或连续性无效。
    InvalidGeometry,
    /// 切点超出相邻边范围。
    RadiusTooLarge,
}

impl core::fmt::Display for FilletError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidRadius => write!(f, "无效的圆角半径"),
            Self::InvalidGeometry => write!(f, "无效的圆角几何"),
            Self::RadiusTooLarge => write!(f, "圆角半径超出相邻边范围"),
        }
    }
}
