//! 固定次数/控制点空间内的最小二乘拟合，不伪造自适应迭代。
use super::{FitError, FitResult, basis, common, fit_interpolation, solve};
use crate::scalar::is_finite;
use alloc::{vec, vec::Vec};
use rcmg_core::{FloatScalar, XYZ};

/// 以弦长参数作Bezier最小二乘拟合，固定首尾控制点。
///
/// 至少需要degree+1个有限有序点、degree>=1，弦长参数必须严格递增。
/// 成功只表示完成指定次数的最小二乘求解；实际RMS/最大残差随结果返回。
/// 存储O(n*degree+degree²)，求解O(n*degree²+degree³)。
pub fn fit_bezier_least_squares<T: FloatScalar>(
    points: &[XYZ<T>],
    degree: usize,
) -> Result<FitResult<T>, FitError<T>> {
    let samples = common::prepare(points, degree)?;
    let count = degree + 1;
    common::check_size::<T>(points.len(), count, degree)?;
    let knots = basis::uniform_knots(count, degree);
    let mut controls = vec![samples.points[0]; count];
    controls[degree] = samples.points[points.len() - 1];
    if degree > 1 {
        let mut rows = Vec::with_capacity(points.len());
        let mut values = Vec::with_capacity(points.len());
        for (&point, &t) in samples.points.iter().zip(&samples.parameters) {
            let basis = basis::row(&knots, degree, count, t);
            values.push(point - controls[0] * basis[0] - controls[degree] * basis[degree]);
            rows.push(basis[1..degree].to_vec());
        }
        controls[1..degree].copy_from_slice(&solve::least_squares(&rows, &values)?);
    }
    common::finish(points, &samples, controls, degree, None, true)
}

/// 用固定数量的控制点逼近有序采样，限制最大样本距离（与输入相同长度单位）。
///
/// 要求degree < num_control_points <= points.len()，tolerance为正有限数。
/// 参数采用严格递增弦长；控制点少于样本时使用开放均匀节点的一次最小二乘解。
/// 控制点数等于样本数时作插值；两条路径都回算最大残差并执行tolerance。
/// 超标返回ToleranceNotMet，而不把残差停滞宣称为达标。
/// 存储O(n*m+m²)，求解O(n*m²+m³)；不保证整条连续曲线的距离上界。
pub fn fit_approximation<T: FloatScalar>(
    points: &[XYZ<T>],
    num_control_points: usize,
    degree: usize,
    tolerance: T,
) -> Result<FitResult<T>, FitError<T>> {
    let samples = common::prepare(points, degree)?;
    if num_control_points <= degree || num_control_points > points.len() {
        return Err(FitError::InvalidControlCount);
    }
    if !is_finite(tolerance) || tolerance <= T::zero() {
        return Err(FitError::InvalidTolerance);
    }
    common::check_size::<T>(points.len(), num_control_points, degree)?;
    let result = if num_control_points == points.len() {
        fit_interpolation(points, degree)?
    } else {
        let knots = basis::uniform_knots(num_control_points, degree);
        let rows: Vec<_> = samples
            .parameters
            .iter()
            .map(|&t| basis::row(&knots, degree, num_control_points, t))
            .collect();
        let controls = solve::least_squares(&rows, &samples.points)?;
        common::finish(points, &samples, controls, degree, Some(knots), false)?
    };
    common::enforce_tolerance(result, tolerance)
}
