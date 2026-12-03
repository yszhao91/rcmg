use super::{
    TorusIntersectionError as Error, TorusIntersectionOptions, conditioning::ConditionedLine,
};
use crate::Ray;
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_scalar::{
    ExpansionArithmetic, RootIsolationOptions, RootIsolationTermination, isolate_expansion_roots,
};

/// 返回直线与任意轴环面支撑面的全部互异实参数，包含负值。
///
/// 使用已有 Ray 数据但保持其原方向参数化，不暗中改变 t 的单位。
/// 两半径正有限；r >= R 的角接触/自交环面也只按参数支撑面处理，
/// 不为其实体合法性或壳体包含关系背书。非法输入、预算不足、残差不合格
/// 与 f32 输出不能表示的情况显式返回错误，不伪装为未命中。
pub fn torus_line_intersections(
    ray: &Ray,
    center: XYZ<f32>,
    axis: XYZ<f32>,
    major_radius: f32,
    minor_radius: f32,
    options: TorusIntersectionOptions,
) -> Result<Vec<f32>, Error> {
    let line = ConditionedLine::new(ray, center, axis, major_radius, minor_radius, options)?;
    let mut arithmetic = ExpansionArithmetic::new();
    let polynomial = line
        .polynomial(&mut arithmetic)
        .map_err(Error::RootIsolation)?;
    let parameter_tolerance = (options.parameter_tolerance / line.parameter_scale)
        .min(options.geometric_tolerance / (line.direction_length * line.parameter_scale) * 0.25)
        .clamp(16.0 * f64::EPSILON, 1e-10);
    let report = isolate_expansion_roots(
        &polynomial.coefficients,
        -polynomial.extent,
        polynomial.extent,
        RootIsolationOptions {
            parameter_tolerance,
            value_tolerance: options.value_tolerance.min(1e-12),
            coefficient_tolerance: 32.0 * f64::EPSILON,
            max_subdivisions: options.max_subdivisions,
        },
    )
    .map_err(Error::RootIsolation)?;
    if report.termination != RootIsolationTermination::Converged {
        return Err(Error::SubdivisionLimit);
    }
    if report.distinct_root_count != report.roots.len() || report.roots.len() > 4 {
        return Err(Error::InconsistentRoots);
    }
    let mut parameters = Vec::with_capacity(report.roots.len());
    for root in report.roots {
        if !root.estimate.is_finite()
            || root.estimate < -polynomial.extent
            || root.estimate > polynomial.extent
            || root.residual > options.value_tolerance * polynomial.evaluation_scale(root.estimate)
        {
            return Err(Error::InconsistentRoots);
        }
        let parameter = root
            .estimate
            .mul_add(line.parameter_scale, line.parameter_origin) as f32;
        if !parameter.is_finite() {
            return Err(Error::UnrepresentableOutput);
        }
        let parameter_error = line
            .parameter_error(parameter, root.lower, root.upper, &mut arithmetic)
            .map_err(Error::RootIsolation)?;
        let within_surface = line
            .surface_within_tolerance(parameter, options.geometric_tolerance, &mut arithmetic)
            .map_err(Error::RootIsolation)?;
        if parameter_error > options.parameter_tolerance
            || !within_surface
            || parameters
                .last()
                .is_some_and(|previous| *previous >= parameter)
        {
            return Err(Error::UnrepresentableOutput);
        }
        parameters.push(parameter);
    }
    Ok(parameters)
}
