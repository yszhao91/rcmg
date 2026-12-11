use crate::{CircleArc, scalar::is_finite};
use rcmg_core::{FloatScalar, XYZ};

/// 相邻直边圆角失败；共线直行使用 `Ok(None)`，不与非法几何混淆。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilletError {
    /// 半径不是正有限长度。
    InvalidRadius,
    /// 非有限、零长、折返或无法稳定表达的几何。
    InvalidGeometry,
    /// 圆角切点超出任一相邻线段。
    RadiusTooLarge,
    /// 分段数或长度容差无效。
    InvalidSampling,
    /// 需要的采样点超过显式预算。
    SampleBudget,
    /// 输出缓冲区分配失败。
    Allocation,
}

impl core::fmt::Display for FilletError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::InvalidRadius => "圆角半径必须是正有限长度",
            Self::InvalidGeometry => "圆角输入几何无效或超出可表达数值域",
            Self::RadiusTooLarge => "圆角切距越界或相邻圆角相互重叠",
            Self::InvalidSampling => "圆角弦高或采样参数无效",
            Self::SampleBudget => "圆角输出点数超过显式预算",
            Self::Allocation => "圆角输出缓冲区分配失败",
        })
    }
}
impl core::error::Error for FilletError {}

/// 三点定义的局部圆角；无实体拓扑或作者状态。
/// 采样前置条件：由 `constant_fillet` 有效构造且未改写字段。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConstantFillet<T: FloatScalar> {
    /// 从第一条边走向第二条边的真实圆弧，参数为 `[0, 1]`。
    pub arc: CircleArc<T>,
    /// 第一条边的切点。
    pub start: XYZ<T>,
    /// 第二条边的切点。
    pub end: XYZ<T>,
    /// 两条边上从拐角到切点的距离，用于邻角重叠检查。
    pub tangent_distance: T,
}

/// 构造 `first → corner → last` 的内侧恒半径圆角。
///
/// 切点必须位于给定相邻线段内。完全直行返回 `Ok(None)`；折返、零长、
/// 非有限或中间运算溢出返回错误，不创建任意替代平面/圆弧。
pub fn constant_fillet<T: FloatScalar>(
    first: XYZ<T>,
    corner: XYZ<T>,
    last: XYZ<T>,
    radius: T,
) -> Result<Option<ConstantFillet<T>>, FilletError> {
    if !is_finite(radius) || radius <= T::zero() {
        return Err(FilletError::InvalidRadius);
    }
    if ![first, corner, last].into_iter().all(finite_point) {
        return Err(FilletError::InvalidGeometry);
    }
    let first_edge = first - corner;
    let last_edge = last - corner;
    let first_length = first_edge.length();
    let last_length = last_edge.length();
    if ![first_length, last_length]
        .into_iter()
        .all(|v| is_finite(v) && v > T::zero())
    {
        return Err(FilletError::InvalidGeometry);
    }
    let a = first_edge * (T::one() / first_length);
    let b = last_edge * (T::one() / last_length);
    let dot = a.dot(b).clamp(T::zero() - T::one(), T::one());
    let cross_length = a.cross(b).length();
    if cross_length == T::zero() {
        return if dot < T::zero() {
            Ok(None)
        } else {
            Err(FilletError::InvalidGeometry)
        };
    }
    // atan2 保留接近直行/折返时的小角度，不以 acos(dot) 的舍入制造共线。
    let half_angle = cross_length.atan2(dot) / T::from_f32(2.0);
    // cot(θ/2) 的两个等价式分别避开直行端的 1+cosθ 相消和折返端分母。
    let cot_half = if dot < T::zero() {
        cross_length / (T::one() - dot)
    } else {
        (T::one() + dot) / cross_length
    };
    let tangent_distance = radius * cot_half;
    if !is_finite(tangent_distance) {
        return Err(FilletError::RadiusTooLarge);
    }
    let tangent_distance =
        super::fit_tangent_distance(tangent_distance, first_length.min(last_length))?;
    let start = corner + a * tangent_distance;
    let end = corner + b * tangent_distance;
    let bisector = a + b;
    let bisector_length = bisector.length();
    if bisector_length <= T::zero() || !is_finite(bisector_length) {
        return Err(FilletError::InvalidGeometry);
    }
    let center = corner + bisector * ((radius / half_angle.sin()) / bisector_length);
    if ![start, end, center].into_iter().all(finite_point) {
        return Err(FilletError::InvalidGeometry);
    }
    let radial_start = (start - center) * (T::one() / radius);
    let radial_end = (end - center) * (T::one() / radius);
    let cross = radial_start.cross(radial_end);
    let sin_sweep = cross.length();
    if sin_sweep <= T::zero() || !is_finite(sin_sweep) {
        return Err(FilletError::InvalidGeometry);
    }
    let normal = cross * (T::one() / sin_sweep);
    // 从既有 CircleArc 取得规范局部轴；在原点求值避免大坐标减法丢精度。
    let unit = CircleArc::new(
        XYZ::new(T::zero(), T::zero(), T::zero()),
        T::one(),
        T::zero(),
        T::zero(),
        normal,
    );
    let u = unit.evaluate(T::zero());
    let v = normal.cross(u);
    let start_angle = radial_start.dot(v).atan2(radial_start.dot(u));
    let sweep = sin_sweep.atan2(radial_start.dot(radial_end));
    Ok(Some(ConstantFillet {
        arc: CircleArc::new(center, radius, start_angle, start_angle + sweep, normal),
        start,
        end,
        tangent_distance,
    }))
}

pub(super) fn finite_point<T: FloatScalar>(point: XYZ<T>) -> bool {
    [point.x, point.y, point.z].into_iter().all(is_finite)
}
