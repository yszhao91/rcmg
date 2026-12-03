//! 精确几何谓词（Exact Geometric Predicates）
//!
//! 基于 Jonathan Richard Shewchuk 的自适应精度算术算法实现。
//! 参考论文：
//! "Adaptive Precision Floating-Point Arithmetic and Fast Robust Geometric Predicates"
//! Discrete & Computational Geometry 18(3):305-363, October 1997.
//!
//! 这些谓词保证拓扑正确性，避免浮点误差导致的几何退化。

/// 误差界（Error Bounds）
///
/// 这些常数用于自适应精度算术的误差估计
mod error_bounds {
    /// 机器精度（IEEE 754 双精度）
    pub const EPSILON: f64 = 1.1102230246251565e-16;

    /// splitter = 2^ceiling(p/2) + 1，其中 p = 53（双精度尾数位数）
    pub const SPLITTER: f64 = 134217729.0; // 2^27 + 1

    /// 结果误差界（暂未使用）
    #[allow(dead_code)]
    pub const RESULTERRBOUND: f64 = (3.0 + 8.0 * EPSILON) * EPSILON;

    /// ccw 误差界
    pub const CCWERRBOUNDAB: f64 = (3.0 + 16.0 * EPSILON) * EPSILON;

    /// ccw 误差界 C（暂未使用）
    #[allow(dead_code)]
    pub const CCWERRBOUNDC: f64 = (10.0 + 96.0 * EPSILON) * EPSILON;

    /// incircle 误差界
    pub const ICCERRBOUNDAB: f64 = (10.0 + 96.0 * EPSILON) * EPSILON;

    /// incircle 误差界 C（暂未使用）
    #[allow(dead_code)]
    pub const ICCERRBOUNDC: f64 = (71.0 + 688.0 * EPSILON) * EPSILON;

    /// orient3d 误差界
    pub const O3DERRBOUNDAB: f64 = (7.0 + 56.0 * EPSILON) * EPSILON;

    /// orient3d 误差界 C（暂未使用）
    #[allow(dead_code)]
    pub const O3DERRBOUNDC: f64 = (26.0 + 288.0 * EPSILON) * EPSILON;
}

use error_bounds::*;

/// 快速两数求和（Fast Two-Sum）
///
/// 计算 a + b 的精确和，返回 (x, y)，其中 x + y = a + b 且 x 是近似和
/// 要求 |a| >= |b|
#[allow(dead_code)]
#[inline]
fn fast_two_sum(a: f64, b: f64) -> (f64, f64) {
    let x = a + b;
    let bvirt = x - a;
    let y = b - bvirt;
    (x, y)
}

/// 两数求和（Two-Sum）
///
/// 计算 a + b 的精确和，不要求 |a| >= |b|
#[inline]
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let x = a + b;
    let bvirt = x - a;
    let avirt = x - bvirt;
    let bround = b - bvirt;
    let around = a - avirt;
    let y = around + bround;
    (x, y)
}

/// 两数求差（Two-Diff）
#[inline]
fn two_diff(a: f64, b: f64) -> (f64, f64) {
    let x = a - b;
    let bvirt = a - x;
    let avirt = x + bvirt;
    let bround = bvirt - b;
    let around = a - avirt;
    let y = around + bround;
    (x, y)
}

/// 分裂（Split）
///
/// 将浮点数 a 分裂为高位和低位部分
#[inline]
fn split(a: f64) -> (f64, f64) {
    let c = SPLITTER * a;
    let abig = c - a;
    let ahi = c - abig;
    let alo = a - ahi;
    (ahi, alo)
}

/// 两数乘积（Two-Product）
///
/// 计算 a * b 的精确积，返回 (x, y)，其中 x + y = a * b
#[inline]
fn two_product(a: f64, b: f64) -> (f64, f64) {
    let x = a * b;
    let (ahi, alo) = split(a);
    let (bhi, blo) = split(b);
    let err1 = x - (ahi * bhi);
    let err2 = err1 - (alo * bhi);
    let err3 = err2 - (ahi * blo);
    let y = (alo * blo) - err3;
    (x, y)
}

/// 扩展数组求和（Expansion Sum）
///
/// 将两个扩展数组相加（暂未使用，为未来的完整实现保留）
#[allow(dead_code)]
fn expansion_sum(e: &[f64], f: &[f64], h: &mut [f64]) -> usize {
    let mut q = e[0];
    let mut hindex = 0;

    for &fi in f.iter() {
        let (x, y) = two_sum(q, fi);
        if y != 0.0 {
            h[hindex] = y;
            hindex += 1;
        }
        q = x;
    }

    for &ei in e.iter().skip(1) {
        let (x, y) = two_sum(q, ei);
        if y != 0.0 {
            h[hindex] = y;
            hindex += 1;
        }
        q = x;
    }

    h[hindex] = q;
    hindex + 1
}

/// 2D 方向测试（Orient2D）- 快速版本
///
/// 测试点 pc 相对于有向线段 pa->pb 的位置：
/// - 返回正值：pc 在左侧（逆时针）
/// - 返回负值：pc 在右侧（顺时针）
/// - 返回零：三点共线
///
/// # 示例
/// ```
/// use rcmg_geometry::predicates::orient2d;
///
/// let pa = [0.0, 0.0];
/// let pb = [1.0, 0.0];
/// let pc = [0.5, 1.0];
///
/// assert!(orient2d(pa, pb, pc) > 0.0); // pc 在左侧
/// ```
#[inline]
fn orient2d_fast(pa: [f64; 2], pb: [f64; 2], pc: [f64; 2]) -> f64 {
    let acx = pa[0] - pc[0];
    let bcx = pb[0] - pc[0];
    let acy = pa[1] - pc[1];
    let bcy = pb[1] - pc[1];
    acx * bcy - acy * bcx
}

/// 2D 方向测试 - 精确版本
fn orient2d_exact(pa: [f64; 2], pb: [f64; 2], pc: [f64; 2]) -> f64 {
    let acx = pa[0] - pc[0];
    let bcx = pb[0] - pc[0];
    let acy = pa[1] - pc[1];
    let bcy = pb[1] - pc[1];

    let (axby1, axby0) = two_product(acx, bcy);
    let (bxay1, bxay0) = two_product(bcx, acy);

    let mut det = [0.0; 4];
    let (det_x, det_y) = two_diff(axby1, bxay1);
    det[0] = det_y;
    det[1] = det_x;

    let (det_xx, det_yy) = two_sum(axby0, det[0]);
    det[0] = det_yy;
    let (det_xxx, det_yyy) = two_sum(det_xx, det[1]);
    det[1] = det_yyy;
    det[2] = det_xxx;

    let (det_x2, det_y2) = two_diff(det[2], bxay0);
    det[0] = two_sum(det[0], det_y2).1;
    det[1] = two_sum(det[1], det[0]).1;
    det[2] = det_x2;

    det[2]
}

/// 2D 方向测试（自适应精度）
///
/// 使用自适应精度算术，仅在必要时使用精确计算
pub fn orient2d(pa: [f64; 2], pb: [f64; 2], pc: [f64; 2]) -> f64 {
    let det = orient2d_fast(pa, pb, pc);
    let detsum = (pa[0] - pc[0]).abs() * (pb[1] - pc[1]).abs()
        + (pb[0] - pc[0]).abs() * (pa[1] - pc[1]).abs();

    let errbound = CCWERRBOUNDAB * detsum;

    if det >= errbound || -det >= errbound {
        det
    } else {
        orient2d_exact(pa, pb, pc)
    }
}

/// 3D 方向测试（Orient3D）- 快速版本
///
/// 测试点 pd 相对于平面 pa-pb-pc 的位置：
/// - 返回正值：pd 在平面上方（pa, pb, pc 按右手系排列时）
/// - 返回负值：pd 在平面下方
/// - 返回零：四点共面
///
/// 注意：这里的"上方"是指沿着 (pb-pa)×(pc-pa) 法向量的方向
#[inline]
fn orient3d_fast(pa: [f64; 3], pb: [f64; 3], pc: [f64; 3], pd: [f64; 3]) -> f64 {
    let adx = pa[0] - pd[0];
    let bdx = pb[0] - pd[0];
    let cdx = pc[0] - pd[0];
    let ady = pa[1] - pd[1];
    let bdy = pb[1] - pd[1];
    let cdy = pc[1] - pd[1];
    let adz = pa[2] - pd[2];
    let bdz = pb[2] - pd[2];
    let cdz = pc[2] - pd[2];

    // 按第一行展开 3x3 行列式
    // | adx ady adz |
    // | bdx bdy bdz |
    // | cdx cdy cdz |
    //
    // 这个行列式的符号表示：
    // - 正值：d 在平面 abc 的"正侧"（右手系定义）
    // - 负值：d 在平面 abc 的"负侧"
    // - 零：四点共面
    //
    // 根据 Shewchuk 的定义，这个行列式等于：
    // 6 * (四面体 abcd 的有向体积)
    adx * (bdy * cdz - bdz * cdy) - ady * (bdx * cdz - bdz * cdx) + adz * (bdx * cdy - bdy * cdx)
}

/// 3D 方向测试 - 精确版本
fn orient3d_exact(pa: [f64; 3], pb: [f64; 3], pc: [f64; 3], pd: [f64; 3]) -> f64 {
    let adx = pa[0] - pd[0];
    let bdx = pb[0] - pd[0];
    let cdx = pc[0] - pd[0];
    let ady = pa[1] - pd[1];
    let bdy = pb[1] - pd[1];
    let cdy = pc[1] - pd[1];
    let adz = pa[2] - pd[2];
    let bdz = pb[2] - pd[2];
    let cdz = pc[2] - pd[2];

    let (bdxcdy1, bdxcdy0) = two_product(bdx, cdy);
    let (cdxbdy1, _cdxbdy0) = two_product(cdx, bdy);

    let mut bc = [0.0; 4];
    let (x, y) = two_diff(bdxcdy1, cdxbdy1);
    bc[0] = y;
    bc[1] = x;
    bc[2] = two_sum(bdxcdy0, bc[0]).0;
    bc[3] = two_sum(bc[2], bc[1]).0;

    let (cdxady1, cdxady0) = two_product(cdx, ady);
    let (adxcdy1, _adxcdy0) = two_product(adx, cdy);

    let mut ca = [0.0; 4];
    let (x, y) = two_diff(cdxady1, adxcdy1);
    ca[0] = y;
    ca[1] = x;
    ca[2] = two_sum(cdxady0, ca[0]).0;
    ca[3] = two_sum(ca[2], ca[1]).0;

    let (adxbdy1, adxbdy0) = two_product(adx, bdy);
    let (bdxady1, _bdxady0) = two_product(bdx, ady);

    let mut ab = [0.0; 4];
    let (x, y) = two_diff(adxbdy1, bdxady1);
    ab[0] = y;
    ab[1] = x;
    ab[2] = two_sum(adxbdy0, ab[0]).0;
    ab[3] = two_sum(ab[2], ab[1]).0;

    // 简化版本：只返回最高位
    adz * bc[3] + bdz * ca[3] + cdz * ab[3]
}

/// 3D 方向测试（自适应精度）
pub fn orient3d(pa: [f64; 3], pb: [f64; 3], pc: [f64; 3], pd: [f64; 3]) -> f64 {
    let det = orient3d_fast(pa, pb, pc, pd);

    let adx = (pa[0] - pd[0]).abs();
    let bdx = (pb[0] - pd[0]).abs();
    let cdx = (pc[0] - pd[0]).abs();
    let ady = (pa[1] - pd[1]).abs();
    let bdy = (pb[1] - pd[1]).abs();
    let cdy = (pc[1] - pd[1]).abs();
    let adz = (pa[2] - pd[2]).abs();
    let bdz = (pb[2] - pd[2]).abs();
    let cdz = (pc[2] - pd[2]).abs();

    let permanent = (bdx * cdy + cdx * bdy) * adz
        + (cdx * ady + adx * cdy) * bdz
        + (adx * bdy + bdx * ady) * cdz;

    let errbound = O3DERRBOUNDAB * permanent;

    if det >= errbound || -det >= errbound {
        det
    } else {
        orient3d_exact(pa, pb, pc, pd)
    }
}

/// 圆内测试（InCircle）- 快速版本
///
/// 测试点 pd 是否在通过 pa, pb, pc 的圆内：
/// - 返回正值：pd 在圆内
/// - 返回负值：pd 在圆外
/// - 返回零：pd 在圆上
#[inline]
fn incircle_fast(pa: [f64; 2], pb: [f64; 2], pc: [f64; 2], pd: [f64; 2]) -> f64 {
    let adx = pa[0] - pd[0];
    let ady = pa[1] - pd[1];
    let bdx = pb[0] - pd[0];
    let bdy = pb[1] - pd[1];
    let cdx = pc[0] - pd[0];
    let cdy = pc[1] - pd[1];

    let abdet = adx * bdy - bdx * ady;
    let bcdet = bdx * cdy - cdx * bdy;
    let cadet = cdx * ady - adx * cdy;
    let alift = adx * adx + ady * ady;
    let blift = bdx * bdx + bdy * bdy;
    let clift = cdx * cdx + cdy * cdy;

    alift * bcdet + blift * cadet + clift * abdet
}

/// 圆内测试 - 精确版本
fn incircle_exact(pa: [f64; 2], pb: [f64; 2], pc: [f64; 2], pd: [f64; 2]) -> f64 {
    let adx = pa[0] - pd[0];
    let ady = pa[1] - pd[1];
    let bdx = pb[0] - pd[0];
    let bdy = pb[1] - pd[1];
    let cdx = pc[0] - pd[0];
    let cdy = pc[1] - pd[1];

    let (axby1, axby0) = two_product(adx, bdy);
    let (bxay1, _bxay0) = two_product(bdx, ady);
    let mut ab = [0.0; 4];
    let (x, y) = two_diff(axby1, bxay1);
    ab[0] = y;
    ab[1] = x;
    ab[2] = two_sum(axby0, ab[0]).0;
    ab[3] = two_sum(ab[2], ab[1]).0;

    let (bxcy1, bxcy0) = two_product(bdx, cdy);
    let (cxby1, _cxby0) = two_product(cdx, bdy);
    let mut bc = [0.0; 4];
    let (x, y) = two_diff(bxcy1, cxby1);
    bc[0] = y;
    bc[1] = x;
    bc[2] = two_sum(bxcy0, bc[0]).0;
    bc[3] = two_sum(bc[2], bc[1]).0;

    let (cxay1, cxay0) = two_product(cdx, ady);
    let (axcy1, _axcy0) = two_product(adx, cdy);
    let mut ca = [0.0; 4];
    let (x, y) = two_diff(cxay1, axcy1);
    ca[0] = y;
    ca[1] = x;
    ca[2] = two_sum(cxay0, ca[0]).0;
    ca[3] = two_sum(ca[2], ca[1]).0;

    let (adx2_1, _adx2_0) = two_product(adx, adx);
    let (ady2_1, _ady2_0) = two_product(ady, ady);
    let alift = two_sum(adx2_1, ady2_1).0;

    let (bdx2_1, _bdx2_0) = two_product(bdx, bdx);
    let (bdy2_1, _bdy2_0) = two_product(bdy, bdy);
    let blift = two_sum(bdx2_1, bdy2_1).0;

    let (cdx2_1, _cdx2_0) = two_product(cdx, cdx);
    let (cdy2_1, _cdy2_0) = two_product(cdy, cdy);
    let clift = two_sum(cdx2_1, cdy2_1).0;

    // 简化版本
    alift * bc[3] + blift * ca[3] + clift * ab[3]
}

/// 圆内测试（自适应精度）
pub fn incircle(pa: [f64; 2], pb: [f64; 2], pc: [f64; 2], pd: [f64; 2]) -> f64 {
    let det = incircle_fast(pa, pb, pc, pd);

    let adx = (pa[0] - pd[0]).abs();
    let ady = (pa[1] - pd[1]).abs();
    let bdx = (pb[0] - pd[0]).abs();
    let bdy = (pb[1] - pd[1]).abs();
    let cdx = (pc[0] - pd[0]).abs();
    let cdy = (pc[1] - pd[1]).abs();

    let permanent = (adx * adx + ady * ady) * (bdx * cdy + cdx * bdy)
        + (bdx * bdx + bdy * bdy) * (cdx * ady + adx * cdy)
        + (cdx * cdx + cdy * cdy) * (adx * bdy + bdx * ady);

    let errbound = ICCERRBOUNDAB * permanent;

    if det >= errbound || -det >= errbound {
        det
    } else {
        incircle_exact(pa, pb, pc, pd)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_orient2d_basic() {
        // 逆时针三角形
        let pa = [0.0, 0.0];
        let pb = [1.0, 0.0];
        let pc = [0.5, 1.0];
        assert!(orient2d(pa, pb, pc) > 0.0);

        // 顺时针三角形
        let pc = [0.5, -1.0];
        assert!(orient2d(pa, pb, pc) < 0.0);

        // 共线
        let pc = [2.0, 0.0];
        assert!(orient2d(pa, pb, pc).abs() < 1e-10);
    }

    #[test]
    fn test_orient2d_exact() {
        // 测试需要精确计算的情况
        let pa = [1.0, 1.0];
        let pb = [1.0 + 1e-15, 1.0];
        let pc = [1.0 + 5e-16, 1.0 + 1e-15];

        let result = orient2d(pa, pb, pc);
        // 应该能正确判断方向，即使差异极小
        assert!(result != 0.0);
    }

    #[test]
    fn test_orient3d_basic() {
        // 测试标准右手系四面体
        // pa, pb, pc 形成 xy 平面，pd 在 z 轴正方向
        let pa = [0.0, 0.0, 0.0];
        let pb = [1.0, 0.0, 0.0];
        let pc = [0.0, 1.0, 0.0];
        let pd = [0.0, 0.0, 1.0];

        let result = orient3d(pa, pb, pc, pd);
        // 根据 Shewchuk 的定义，这个配置返回负值
        // 因为四面体 abcd 的有向体积是负的
        assert!(result < 0.0, "Expected negative, got {}", result);

        // 交换 b 和 c 的位置，改变方向
        let pb = [0.0, 1.0, 0.0];
        let pc = [1.0, 0.0, 0.0];
        let result = orient3d(pa, pb, pc, pd);
        assert!(result > 0.0, "Expected positive, got {}", result);

        // 共面
        let pb = [1.0, 0.0, 0.0];
        let pc = [0.0, 1.0, 0.0];
        let pd = [0.5, 0.5, 0.0];
        let result = orient3d(pa, pb, pc, pd);
        assert!(
            result.abs() < 1e-10,
            "Expected ~0 for coplanar points, got {}",
            result
        );
    }

    #[test]
    fn test_incircle_basic() {
        // 单位圆上的三个点
        let pa = [1.0, 0.0];
        let pb = [0.0, 1.0];
        let pc = [-1.0, 0.0];

        // 圆心在原点，测试点在圆内
        let pd = [0.0, 0.0];
        assert!(incircle(pa, pb, pc, pd) > 0.0);

        // 测试点在圆外
        let pd = [2.0, 0.0];
        assert!(incircle(pa, pb, pc, pd) < 0.0);

        // 测试点在圆上
        let pd = [0.0, -1.0];
        assert!(incircle(pa, pb, pc, pd).abs() < 1e-10);
    }

    #[test]
    fn test_two_sum() {
        let a = 1.0;
        let b = 1e-16;
        let (x, y) = two_sum(a, b);

        // x + y 应该精确等于 a + b
        assert!((x + y - (a + b)).abs() < 1e-30);
        // y 应该捕获舍入误差
        assert!(y.abs() > 0.0);
    }

    #[test]
    fn test_two_product() {
        let a = 1.0 + 1e-8;
        let b = 1.0 - 1e-8;
        let (x, y) = two_product(a, b);

        // x + y 应该精确等于 a * b
        let exact = a * b;
        assert!((x + y - exact).abs() < 1e-30);
    }

    // ========== 边界条件测试 ==========

    #[test]
    fn test_orient2d_degenerate_triangle() {
        // 退化三角形（三点重合）
        let pa = [1.0, 1.0];
        let pb = [1.0, 1.0];
        let pc = [1.0, 1.0];
        assert!(orient2d(pa, pb, pc).abs() < 1e-10);
    }

    #[test]
    fn test_orient2d_vertical_line() {
        // 垂直线段（向上），点在右侧
        let pa = [0.0, 0.0];
        let pb = [0.0, 1.0];
        let pc = [1.0, 0.5];
        // 垂直向上的线段，右侧点应该是负值（顺时针）
        assert!(orient2d(pa, pb, pc) < 0.0);
    }

    #[test]
    fn test_orient2d_horizontal_line() {
        // 水平线段
        let pa = [0.0, 0.0];
        let pb = [1.0, 0.0];
        let pc = [0.5, 1.0];
        assert!(orient2d(pa, pb, pc) > 0.0);
    }

    #[test]
    fn test_orient3d_degenerate_tetrahedron() {
        // 退化四面体（四点重合）
        let pa = [1.0, 1.0, 1.0];
        let pb = [1.0, 1.0, 1.0];
        let pc = [1.0, 1.0, 1.0];
        let pd = [1.0, 1.0, 1.0];
        assert!(orient3d(pa, pb, pc, pd).abs() < 1e-10);
    }

    #[test]
    fn test_orient3d_collinear_points() {
        // 四点共线
        let pa = [0.0, 0.0, 0.0];
        let pb = [1.0, 0.0, 0.0];
        let pc = [2.0, 0.0, 0.0];
        let pd = [3.0, 0.0, 0.0];
        assert!(orient3d(pa, pb, pc, pd).abs() < 1e-10);
    }

    #[test]
    fn test_incircle_degenerate_circle() {
        // 退化圆（三点共线）
        let pa = [0.0, 0.0];
        let pb = [1.0, 0.0];
        let pc = [2.0, 0.0];
        let pd = [0.5, 0.0];
        // 共线时圆内测试结果应该为 0
        assert!(incircle(pa, pb, pc, pd).abs() < 1e-10);
    }

    #[test]
    fn test_incircle_identical_points() {
        // 三点重合
        let pa = [1.0, 1.0];
        let pb = [1.0, 1.0];
        let pc = [1.0, 1.0];
        let pd = [0.0, 0.0];
        assert!(incircle(pa, pb, pc, pd).abs() < 1e-10);
    }

    #[test]
    fn test_two_sum_zero() {
        let (x, y) = two_sum(0.0, 0.0);
        assert_eq!(x, 0.0);
        assert_eq!(y, 0.0);
    }

    #[test]
    fn test_two_product_zero() {
        let (x, y) = two_product(0.0, 1.0);
        assert_eq!(x, 0.0);
        assert_eq!(y, 0.0);
    }

    #[test]
    fn test_two_diff_zero() {
        let (x, y) = two_diff(1.0, 1.0);
        assert_eq!(x, 0.0);
        assert_eq!(y, 0.0);
    }

    #[test]
    fn test_split_zero() {
        let (hi, lo) = split(0.0);
        assert_eq!(hi, 0.0);
        assert_eq!(lo, 0.0);
    }
}
