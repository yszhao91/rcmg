//! 切距边界的浮点舍入处理，不是可配置的几何公差。
use super::FilletError;
use crate::scalar::is_finite;
use rcmg_core::FloatScalar;

/// 仅接纳最多16个相对机器精度的端点误差，返回端点夹持后的切距。
/// 正常内点不计算机器精度；归一化、点积/叉积及半角比值的数次舍入
/// 需要区别于真实几何越界。两个邻角的共边截距也遵守同一边界策略。
pub(crate) fn fit_tangent_distance<T: FloatScalar>(
    distance: T,
    available: T,
) -> Result<T, FilletError> {
    if !is_finite(distance)
        || !is_finite(available)
        || distance < T::zero()
        || available <= T::zero()
    {
        return Err(FilletError::InvalidGeometry);
    }
    if distance <= available {
        return Ok(distance);
    }
    // 使用Core原生精度合同，不在每次邻角检查重复推算机器epsilon。
    let roundoff = available * (T::from_f32(16.0) * T::EPSILON);
    if distance - available <= roundoff {
        Ok(available)
    } else {
        Err(FilletError::RadiusTooLarge)
    }
}
