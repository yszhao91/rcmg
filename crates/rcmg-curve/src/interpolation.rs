//! 三次多项式插值的权威实现；XYZ各分量与参数保留同一标量精度。
use rcmg_core::{FloatScalar, XYZ};

/// Catmull-Rom 样条插值（平滑曲线）
///
/// 用于相机路径、角色移动轨迹等
///
/// # 示例
///
/// ```
/// use rcmg_curve::interpolation::catmull_rom;
/// use rcmg_core::XYZ as Vec3;
///
/// let p0 = Vec3::new(0.0, 0.0, 0.0);
/// let p1 = Vec3::new(1.0, 1.0, 0.0);
/// let p2 = Vec3::new(2.0, 0.0, 0.0);
/// let p3 = Vec3::new(3.0, 1.0, 0.0);
///
/// let result = catmull_rom(p0, p1, p2, p3, 0.5);
/// ```
pub fn catmull_rom<T: FloatScalar>(p0: XYZ<T>, p1: XYZ<T>, p2: XYZ<T>, p3: XYZ<T>, t: T) -> XYZ<T> {
    // 均匀节点的相邻点差生成端点切线；真正插值区间为p1到p2。
    // 原展开式错误使用p0，使t=1时变成2*p1-p0；复用Hermite合同避免重复推导。
    hermite(
        p1,
        (p2 - p0) * T::from_f32(0.5),
        p2,
        (p3 - p1) * T::from_f32(0.5),
        t,
    )
}

/// Hermite 样条插值
///
/// 用于精确控制切线的曲线插值
///
/// # 参数
///
/// - `p0`: 起点
/// - `m0`: 起点切线
/// - `p1`: 终点
/// - `m1`: 终点切线
/// - `t`: 插值参数 [0, 1]
pub fn hermite<T: FloatScalar>(p0: XYZ<T>, m0: XYZ<T>, p1: XYZ<T>, m1: XYZ<T>, t: T) -> XYZ<T> {
    let t2 = t * t;
    let t3 = t2 * t;

    let h00 = T::from_f32(2.0) * t3 - T::from_f32(3.0) * t2 + T::from_f32(1.0);
    let h10 = t3 - T::from_f32(2.0) * t2 + t;
    let h01 = (T::ZERO - T::from_f32(2.0)) * t3 + T::from_f32(3.0) * t2;
    let h11 = t3 - t2;

    p0 * h00 + m0 * h10 + p1 * h01 + m1 * h11
}

/// Bezier 曲线插值（三次）
///
/// 用于动画曲线、UI 动画等
///
/// # 示例
///
/// ```
/// use rcmg_curve::interpolation::bezier_cubic;
/// use rcmg_core::XYZ as Vec3;
///
/// let p0 = Vec3::ZERO;
/// let p1 = Vec3::new(1.0, 2.0, 0.0);
/// let p2 = Vec3::new(2.0, 2.0, 0.0);
/// let p3 = Vec3::new(3.0, 0.0, 0.0);
///
/// let result = bezier_cubic(p0, p1, p2, p3, 0.5);
/// ```
pub fn bezier_cubic<T: FloatScalar>(
    p0: XYZ<T>,
    p1: XYZ<T>,
    p2: XYZ<T>,
    p3: XYZ<T>,
    t: T,
) -> XYZ<T> {
    let u = T::from_f32(1.0) - t;
    let tt = t * t;
    let uu = u * u;
    let uuu = uu * u;
    let ttt = tt * t;

    p0 * uuu + p1 * (T::from_f32(3.0) * uu * t) + p2 * (T::from_f32(3.0) * u * tt) + p3 * ttt
}

/// 线性插值，保留a+(b-a)*t的既有舍入及溢出语义。
#[inline]
pub fn linear<T: FloatScalar>(a: XYZ<T>, b: XYZ<T>, t: T) -> XYZ<T> {
    a + (b - a) * t
}
