//! 27邻格高斯响应及六参数解析一阶导数；没有第二套优化器。
use super::{NdtScore, NdtTarget, grid, parameters::Increment};
use crate::pointcloud::PointCloudError;
use alloc::vec::Vec;
#[cfg(not(feature = "std"))]
use rcmg_core::FloatScalar;
use rcmg_core::XYZ;

pub(super) struct Evaluation {
    pub residuals: Vec<f64>,
    pub derivatives: Vec<[f64; 6]>,
    pub score: NdtScore,
}

/// 移除 PCL 中与参数无关的正振幅，只保留相同极值的高斯宽度。
pub(super) fn width(resolution: f64, outlier: f64) -> Result<f64, PointCloudError> {
    if !outlier.is_finite() || outlier <= 0. || outlier >= 1. {
        return Err(PointCloudError::InvalidOptions);
    }
    // log(softplus(z)) 避免 resolution³ 和极小离群项先上溢/下溢。
    let log_softplus = |z: f64| {
        if z < -40. {
            z
        } else if z > 40. {
            (z + (-z).exp().ln_1p()).ln()
        } else {
            z.exp().ln_1p().ln()
        }
    };
    let z = 10_f64.ln() + (1. - outlier).ln() - outlier.ln() + 3. * resolution.ln();
    let value = -2. * (log_softplus(z - 0.5) - log_softplus(z));
    if !value.is_finite() || value <= 0. {
        return Err(PointCloudError::NumericalFailure);
    }
    Ok(value)
}

pub(super) fn evaluate(
    target: &NdtTarget,
    source: &[XYZ<f64>],
    p: &[f64],
    width: f64,
) -> Result<Evaluation, PointCloudError> {
    let increment = Increment::new(p)?;
    let mut residuals = Vec::with_capacity(source.len());
    let mut derivatives = Vec::with_capacity(source.len());
    let mut total = 0.;
    let mut matched = 0;
    for &q0 in source {
        let (q, dq) = increment.point_and_derivatives(q0);
        let k = grid::key(q)?;
        let mut response = 0.;
        let mut gradient = [0.; 6];
        let mut covered = false;
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    let Some(g) = target.cells.get(&[k[0] + x, k[1] + y, k[2] + z]) else {
                        continue;
                    };
                    covered = true;
                    let d = q - g.mean;
                    let v = g.inverse * d;
                    let distance = d.dot(v);
                    if !distance.is_finite() || distance < 0. {
                        return Err(PointCloudError::NumericalFailure);
                    }
                    let s = (-0.5 * width * distance).exp();
                    response += s;
                    for j in 0..6 {
                        gradient[j] -= width * s * v.dot(dq[j]);
                    }
                }
            }
        }
        let r = (27. - response).sqrt();
        let row = gradient.map(|v| -v / (2. * r));
        if !r.is_finite() || row.iter().any(|x| !x.is_finite()) {
            return Err(PointCloudError::NumericalFailure);
        }
        residuals.push(r);
        derivatives.push(row);
        total += response;
        matched += usize::from(covered);
    }
    Ok(Evaluation {
        residuals,
        derivatives,
        score: NdtScore {
            mean_response: total / source.len() as f64,
            matched_points: matched,
            source_points: source.len(),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pointcloud::ndt::NdtTargetOptions;
    #[test]
    fn analytic_jacobian_matches_independent_central_difference() {
        let points: Vec<_> = (0..30)
            .map(|i| {
                XYZ::new(
                    0.2 + (i % 3) as f64 * 0.1,
                    0.2 + (i / 3 % 3) as f64 * 0.1,
                    0.2 + (i / 9) as f64 * 0.1,
                )
            })
            .collect();
        let target = NdtTarget::new(&points, NdtTargetOptions::default()).unwrap();
        let source = [XYZ::new(0.31, 0.29, 0.28), XYZ::new(0.4, 0.3, 0.2)];
        let p = [0.02, 0.03, 0.01, 0.03, -0.02, 0.01];
        let w = width(1., 0.55).unwrap();
        let analytic = evaluate(&target, &source, &p, w).unwrap();
        for j in 0..6 {
            let mut a = p;
            a[j] += 1e-5;
            let mut b = p;
            b[j] -= 1e-5;
            let a = evaluate(&target, &source, &a, w).unwrap();
            let b = evaluate(&target, &source, &b, w).unwrap();
            for i in 0..source.len() {
                let numeric = (a.residuals[i] - b.residuals[i]) / 2e-5;
                assert!(
                    (numeric - analytic.derivatives[i][j]).abs() < 1e-7,
                    "{i}/{j}: {numeric}"
                );
            }
        }
    }
}
