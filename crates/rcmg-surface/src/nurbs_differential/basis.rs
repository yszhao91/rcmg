//! 同一局部B样条基函数供位置及微分使用，重复节点按零项规则处理。
use super::NurbsSurfaceDifferentialError as Error;
use alloc::{vec, vec::Vec};
use rcmg_curve::spline_basis::{knot_span, local_basis};

pub(super) struct Basis {
    pub first: usize,
    pub values: [Vec<f64>; 3],
}
impl Basis {
    pub fn new(
        t: f32,
        degree: usize,
        knots: &[f32],
        count: usize,
        order: usize,
    ) -> Result<Self, Error> {
        if count <= degree
            || knots.len()
                != count
                    .checked_add(degree)
                    .and_then(|n| n.checked_add(1))
                    .ok_or(Error::InvalidLayout)?
        {
            return Err(Error::InvalidLayout);
        }
        if !t.is_finite() {
            return Err(Error::NonFiniteData);
        }
        // 作者布局已由原validation准入；曲线与曲面共享原生端点/重复节点语义。
        let span = knot_span(count, degree, knots, t);
        let first = span - degree;
        let values = local_basis(span, degree, knots, f64::from(t));
        let mut first_derivative = if order > 0 {
            vec![0.0; degree + 1]
        } else {
            Vec::new()
        };
        let mut second = if order > 1 {
            vec![0.0; degree + 1]
        } else {
            Vec::new()
        };
        if order > 0 && degree > 0 {
            let lower = local_basis(span, degree - 1, knots, f64::from(t));
            let lower2 = if degree > 1 {
                local_basis(span, degree - 2, knots, f64::from(t))
            } else {
                Vec::new()
            };
            let at = |values: &[f64], basis_first: usize, index: usize| {
                index
                    .checked_sub(basis_first)
                    .and_then(|i| values.get(i))
                    .copied()
                    .unwrap_or(0.0)
            };
            for local in 0..=degree {
                let i = first + local;
                first_derivative[local] = coefficient(degree, knots, i) * at(&lower, first + 1, i)
                    - coefficient(degree, knots, i + 1) * at(&lower, first + 1, i + 1);
                if order > 1 && degree > 1 {
                    let lower_derivative = |j| {
                        coefficient(degree - 1, knots, j) * at(&lower2, first + 2, j)
                            - coefficient(degree - 1, knots, j + 1) * at(&lower2, first + 2, j + 1)
                    };
                    second[local] = coefficient(degree, knots, i) * lower_derivative(i)
                        - coefficient(degree, knots, i + 1) * lower_derivative(i + 1);
                }
            }
        }
        Ok(Self {
            first,
            values: [values, first_derivative, second],
        })
    }
}
fn coefficient(degree: usize, knots: &[f32], index: usize) -> f64 {
    let denominator = f64::from(knots[index + degree]) - f64::from(knots[index]);
    if denominator == 0.0 {
        0.0
    } else {
        degree as f64 / denominator
    }
}
