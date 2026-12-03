//! 有限闭区间内的互异实根隔离。

use crate::Expansion64;
use alloc::vec::Vec;

use super::sturm;
use super::{
    Polynomial64, PolynomialError, RealRootInterval, RootIsolationOptions, RootIsolationReport,
    RootIsolationTermination,
};

/// 使用展开式 Sturm 符号隔离闭区间内的全部互异实根，不用近似GCD改写近根。
/// 最多16次、单展开式128分量、总计2,000,000个分量运算；不足显式报错。
/// 展开乘法分量指数需在[-450,450]，超出安全算术范围不会以空根或完成返回。
pub fn isolate_real_roots(
    polynomial: &Polynomial64,
    minimum: f64,
    maximum: f64,
    options: RootIsolationOptions,
) -> Result<RootIsolationReport, PolynomialError> {
    if polynomial.degree() > 16 {
        return Err(PolynomialError::WorkLimit);
    }
    let coefficients: Vec<_> = polynomial
        .coefficients()
        .iter()
        .map(|value| Expansion64::scalar(*value))
        .collect();
    isolate_expansion_roots(&coefficients, minimum, maximum, options)
}

/// 隔离展开式系数多项式的全部互异实根，复用标量入口的同一Sturm与细分流程。
/// 系数按升幂传入，不先舍入为f64；精确符号受同样的次数、容量和算术预算约束。
/// residual是原展开式精确求值的f64近似绝对值；重数仍是导数残差诊断，非认证值。
pub fn isolate_expansion_roots(
    coefficients: &[Expansion64],
    minimum: f64,
    maximum: f64,
    options: RootIsolationOptions,
) -> Result<RootIsolationReport, PolynomialError> {
    validate(minimum, maximum, options)?;
    let mut sequence = sturm::sequence(coefficients)?;
    let polynomial = Polynomial64::new(
        coefficients.iter().map(Expansion64::estimate).collect(),
        0.0,
    )?;
    // Sturm 的右侧符号约定统计 (lower, upper]；闭区间仅额外登记初始下界，
    // 内部共享分割点始终只归左半区，不能在每个子区间重复补下界。
    let lower_is_root = sequence.is_root(minimum)?;
    let interior_count = sequence.root_count(minimum, maximum)?;
    let count = interior_count + usize::from(lower_is_root);
    let mut pending = alloc::vec![(minimum, maximum, interior_count, 0_u16)];
    let mut roots = Vec::with_capacity(count);
    if lower_is_root {
        roots.push(describe_root(
            &polynomial,
            minimum,
            minimum,
            options,
            &mut sequence,
        )?);
    }
    let mut subdivisions = 0;
    let mut limited = false;
    while let Some((lower, upper, root_count, depth)) = pending.pop() {
        if root_count == 0 {
            continue;
        }
        if root_count == 1 && sequence.is_root(upper)? {
            roots.push(describe_root(
                &polynomial,
                upper,
                upper,
                options,
                &mut sequence,
            )?);
            continue;
        }
        if root_count == 1 && upper - lower <= options.parameter_tolerance {
            roots.push(describe_root(
                &polynomial,
                lower,
                upper,
                options,
                &mut sequence,
            )?);
            continue;
        }
        if depth >= options.max_subdivisions {
            limited = true;
            roots.push(describe_root(
                &polynomial,
                lower,
                upper,
                options,
                &mut sequence,
            )?);
            continue;
        }
        let middle = lower.midpoint(upper);
        if middle == lower || middle == upper {
            limited = true;
            roots.push(describe_root(
                &polynomial,
                lower,
                upper,
                options,
                &mut sequence,
            )?);
            continue;
        }
        let left_count = sequence.root_count(lower, middle)?;
        let right_count = sequence.root_count(middle, upper)?;
        if left_count + right_count != root_count {
            return Err(PolynomialError::DegenerateSequence);
        }
        pending.push((middle, upper, right_count, depth + 1));
        pending.push((lower, middle, left_count, depth + 1));
        subdivisions += 1;
    }
    roots.sort_by(|left, right| left.estimate.total_cmp(&right.estimate));
    // 互异根来自互斥半开区间；不能再按请求容差把两个真实近根合并。
    if roots
        .iter()
        .any(|root| !root.estimate.is_finite() || !root.residual.is_finite())
    {
        return Err(PolynomialError::DegenerateSequence);
    }
    Ok(RootIsolationReport {
        distinct_root_count: count,
        roots,
        subdivisions,
        termination: if limited {
            RootIsolationTermination::SubdivisionLimit
        } else {
            RootIsolationTermination::Converged
        },
    })
}

fn describe_root(
    original: &Polynomial64,
    lower: f64,
    upper: f64,
    options: RootIsolationOptions,
    sequence: &mut sturm::Sequence,
) -> Result<RealRootInterval, PolynomialError> {
    let estimate = lower.midpoint(upper);
    let residual = sequence.residual(estimate)?;
    let mut multiplicity = 1;
    let mut derivative = original.clone();
    while derivative.degree() > 0 {
        let Ok(next) = derivative.derivative(options.coefficient_tolerance) else {
            break;
        };
        if next.evaluate(estimate).abs() > options.value_tolerance * next.evaluation_scale(estimate)
        {
            break;
        }
        multiplicity += 1;
        derivative = next;
    }
    Ok(RealRootInterval {
        lower,
        upper,
        estimate,
        residual,
        multiplicity,
    })
}

fn validate(
    minimum: f64,
    maximum: f64,
    options: RootIsolationOptions,
) -> Result<(), PolynomialError> {
    if !minimum.is_finite() || !maximum.is_finite() || minimum > maximum {
        return Err(PolynomialError::InvalidInterval);
    }
    if !options.parameter_tolerance.is_finite()
        || options.parameter_tolerance <= 0.0
        || !options.value_tolerance.is_finite()
        || options.value_tolerance <= 0.0
        || !options.coefficient_tolerance.is_finite()
        || options.coefficient_tolerance < 0.0
        || options.max_subdivisions == 0
    {
        return Err(PolynomialError::InvalidOptions);
    }
    Ok(())
}
