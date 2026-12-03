//! 有理三角 Bezier Jacobian 的 Bernstein 控制网代数。

use alloc::vec;
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 给出完整三角参数域上的归一化 Jacobian 保守下界。
///
/// 对有理曲面 `R = X / W`，其两个参数导数的分子分别为
/// `A = Xu W - X Wu` 与 `B = Xv W - X Wv`。本模块在 Bernstein 基中
/// 精确构造 `A`、`B` 及 `A x B` 的控制网。若叉积的全部控制系数在参考
/// 法向一侧，则凸包性质证明整个参数域方向一致且无奇点。
pub(super) fn rational_jacobian_lower_bound(
    degree: usize,
    control_points: &[XYZ<f32>],
    weights: &[f32],
    reference_normal: XYZ<f32>,
) -> Option<f32> {
    if degree == 0 || control_points.len() != triangular_size(degree) {
        return None;
    }
    if weights.len() != control_points.len()
        || weights
            .iter()
            .any(|weight| !weight.is_finite() || *weight <= 0.0)
    {
        return None;
    }

    let position = VectorNet {
        degree,
        coefficients: control_points
            .iter()
            .zip(weights)
            .map(|(point, weight)| *point * *weight)
            .collect(),
    };
    let weight = ScalarNet {
        degree,
        coefficients: weights.to_vec(),
    };
    let position_u = derivative_vector(&position, ParameterAxis::U);
    let position_v = derivative_vector(&position, ParameterAxis::V);
    let weight_u = derivative_scalar(&weight, ParameterAxis::U);
    let weight_v = derivative_scalar(&weight, ParameterAxis::V);
    let numerator_u = subtract_vector(
        multiply_vector_scalar(&position_u, &weight),
        multiply_vector_scalar(&position, &weight_u),
    )?;
    let numerator_v = subtract_vector(
        multiply_vector_scalar(&position_v, &weight),
        multiply_vector_scalar(&position, &weight_v),
    )?;
    let jacobian = cross_product(&numerator_u, &numerator_v);

    let minimum_projection = jacobian
        .coefficients
        .iter()
        .map(|coefficient| coefficient.dot(reference_normal))
        .try_fold(f32::INFINITY, |minimum, projection| {
            (projection.is_finite() && projection > 0.0).then_some(minimum.min(projection))
        })?;
    let maximum_u = maximum_length(&numerator_u.coefficients)?;
    let maximum_v = maximum_length(&numerator_v.coefficients)?;
    let denominator = maximum_u * maximum_v;
    if !denominator.is_finite() || denominator <= 0.0 {
        return None;
    }
    let lower_bound = minimum_projection / denominator;
    (lower_bound.is_finite() && lower_bound > 0.0).then_some(lower_bound)
}

#[derive(Clone, Copy)]
enum ParameterAxis {
    U,
    V,
}

struct ScalarNet {
    degree: usize,
    coefficients: Vec<f32>,
}

struct VectorNet {
    degree: usize,
    coefficients: Vec<XYZ<f32>>,
}

fn derivative_scalar(net: &ScalarNet, axis: ParameterAxis) -> ScalarNet {
    let degree = net.degree - 1;
    let scale = net.degree as f32;
    let mut coefficients = vec![0.0; triangular_size(degree)];
    for i in 0..=degree {
        for j in 0..=degree - i {
            let base = net.coefficients[triangular_index(net.degree, i, j)];
            let next = match axis {
                ParameterAxis::U => net.coefficients[triangular_index(net.degree, i + 1, j)],
                ParameterAxis::V => net.coefficients[triangular_index(net.degree, i, j + 1)],
            };
            coefficients[triangular_index(degree, i, j)] = (next - base) * scale;
        }
    }
    ScalarNet {
        degree,
        coefficients,
    }
}

fn derivative_vector(net: &VectorNet, axis: ParameterAxis) -> VectorNet {
    let degree = net.degree - 1;
    let scale = net.degree as f32;
    let mut coefficients = vec![XYZ::new(0.0, 0.0, 0.0); triangular_size(degree)];
    for i in 0..=degree {
        for j in 0..=degree - i {
            let base = net.coefficients[triangular_index(net.degree, i, j)];
            let next = match axis {
                ParameterAxis::U => net.coefficients[triangular_index(net.degree, i + 1, j)],
                ParameterAxis::V => net.coefficients[triangular_index(net.degree, i, j + 1)],
            };
            coefficients[triangular_index(degree, i, j)] = (next - base) * scale;
        }
    }
    VectorNet {
        degree,
        coefficients,
    }
}

fn multiply_vector_scalar(vector: &VectorNet, scalar: &ScalarNet) -> VectorNet {
    let degree = vector.degree + scalar.degree;
    let mut coefficients = vec![XYZ::new(0.0, 0.0, 0.0); triangular_size(degree)];
    for_each_product_term(
        vector.degree,
        scalar.degree,
        |left, right, output, factor| {
            coefficients[output] += vector.coefficients[left] * scalar.coefficients[right] * factor;
        },
    );
    VectorNet {
        degree,
        coefficients,
    }
}

fn subtract_vector(left: VectorNet, right: VectorNet) -> Option<VectorNet> {
    if left.degree != right.degree || left.coefficients.len() != right.coefficients.len() {
        return None;
    }
    Some(VectorNet {
        degree: left.degree,
        coefficients: left
            .coefficients
            .into_iter()
            .zip(right.coefficients)
            .map(|(left, right)| left - right)
            .collect(),
    })
}

fn cross_product(left: &VectorNet, right: &VectorNet) -> VectorNet {
    let degree = left.degree + right.degree;
    let mut coefficients = vec![XYZ::new(0.0, 0.0, 0.0); triangular_size(degree)];
    for_each_product_term(left.degree, right.degree, |a, b, output, factor| {
        coefficients[output] += left.coefficients[a].cross(right.coefficients[b]) * factor;
    });
    VectorNet {
        degree,
        coefficients,
    }
}

fn for_each_product_term(
    left_degree: usize,
    right_degree: usize,
    mut visit: impl FnMut(usize, usize, usize, f32),
) {
    let output_degree = left_degree + right_degree;
    for left_i in 0..=left_degree {
        for left_j in 0..=left_degree - left_i {
            let left_index = triangular_index(left_degree, left_i, left_j);
            let left_basis = multinomial(left_degree, left_i, left_j);
            for right_i in 0..=right_degree {
                for right_j in 0..=right_degree - right_i {
                    let right_index = triangular_index(right_degree, right_i, right_j);
                    let output_i = left_i + right_i;
                    let output_j = left_j + right_j;
                    let output_index = triangular_index(output_degree, output_i, output_j);
                    let factor = left_basis * multinomial(right_degree, right_i, right_j)
                        / multinomial(output_degree, output_i, output_j);
                    visit(left_index, right_index, output_index, factor);
                }
            }
        }
    }
}

fn maximum_length(coefficients: &[XYZ<f32>]) -> Option<f32> {
    coefficients
        .iter()
        .map(|coefficient| coefficient.length())
        .try_fold(0.0_f32, |maximum, length| {
            length.is_finite().then_some(maximum.max(length))
        })
}

fn multinomial(degree: usize, i: usize, j: usize) -> f32 {
    let k = degree - i - j;
    (factorial(degree) / (factorial(i) * factorial(j) * factorial(k))) as f32
}

fn factorial(value: usize) -> f64 {
    (2..=value).fold(1.0, |product, factor| product * factor as f64)
}

const fn triangular_size(degree: usize) -> usize {
    (degree + 1) * (degree + 2) / 2
}

const fn triangular_index(degree: usize, i: usize, j: usize) -> usize {
    i * (degree + 1) - i * i.saturating_sub(1) / 2 + j
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planar_triangle_has_global_unit_jacobian_bound() {
        let points = [
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
        ];
        let bound = rational_jacobian_lower_bound(1, &points, &[1.0; 3], XYZ::new(0.0, 0.0, 1.0))
            .expect("平面三角形应可签发全域证书");
        assert!((bound - 1.0).abs() <= 1.0e-6);
    }

    #[test]
    fn opposite_reference_direction_is_not_certified() {
        let points = [
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
        ];
        assert!(
            rational_jacobian_lower_bound(1, &points, &[1.0; 3], XYZ::new(0.0, 0.0, -1.0),)
                .is_none()
        );
    }
}
