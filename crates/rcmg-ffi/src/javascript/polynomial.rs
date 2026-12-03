//! 多项式可视化只编码原求值和 Sturm 报告；不在绑定层重复求根。
use super::batch;
use rcmg_scalar::polynomial::{
    Polynomial64, RootIsolationOptions, RootIsolationTermination, isolate_real_roots,
};

fn polynomial(coefficients: &[f64]) -> Result<Polynomial64, String> {
    if coefficients.is_empty() || coefficients.len() > 9 {
        return Err("PolynomialDegreeCapacity".into());
    }
    // 零阈值不按演示容差改写输入多项式；第三容差只用于原重数诊断。
    Polynomial64::new(coefficients.to_vec(), 0.0).map_err(|error| format!("Polynomial.{error:?}"))
}

pub(super) fn sample(
    coefficients: &[f64],
    parameters: &[f64],
    max_work: u32,
) -> Result<Vec<f64>, String> {
    if coefficients.is_empty() || coefficients.len() > 9 {
        return Err("PolynomialDegreeCapacity".into());
    }
    let mut output = batch::output(
        coefficients.len() + parameters.len(),
        parameters.len(),
        1,
        max_work,
    )?;
    let polynomial = polynomial(coefficients)?;
    batch::finite(parameters)?;
    for &parameter in parameters {
        let value = polynomial.evaluate(parameter);
        batch::finite(&[value])?;
        output.push(value);
    }
    Ok(output)
}

pub(super) fn isolate_roots(
    coefficients: &[f64],
    interval: &[f64],
    tolerances: &[f64],
    max_depth: u32,
) -> Result<Vec<f64>, String> {
    let interval: &[f64; 2] = interval.try_into().map_err(|_| "ExpectedInterval")?;
    let tol: &[f64; 3] = tolerances
        .try_into()
        .map_err(|_| "ExpectedThreeTolerances")?;
    if !(1..=128).contains(&max_depth) {
        return Err("RootDepthCapacity".into());
    }
    let report = isolate_real_roots(
        &polynomial(coefficients)?,
        interval[0],
        interval[1],
        RootIsolationOptions {
            parameter_tolerance: tol[0],
            value_tolerance: tol[1],
            coefficient_tolerance: tol[2],
            max_subdivisions: max_depth as u16,
        },
    )
    .map_err(|error| format!("Polynomial.{error:?}"))?;
    let status = match report.termination {
        RootIsolationTermination::Converged => 0.0,
        RootIsolationTermination::SubdivisionLimit => 1.0,
    };
    let mut output = Vec::new();
    output
        .try_reserve_exact(4 + report.roots.len() * 5)
        .map_err(|_| "Allocation")?;
    output.extend_from_slice(&[
        status,
        report.distinct_root_count as f64,
        report.subdivisions as f64,
        report.roots.len() as f64,
    ]);
    for root in report.roots {
        output.extend_from_slice(&[
            root.lower,
            root.upper,
            root.estimate,
            root.residual,
            root.multiplicity as f64,
        ]);
    }
    batch::finite(&output)?;
    Ok(output)
}
