//! 有理三角 Bezier 局部限制与保守平坦度界。

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

use super::{RationalTriangularBezierSurface, TriangularBezierError, finite};

/// 保持正向的父参数域子三角，顶点顺序固定为 `[W, U, V]`。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TriangularBezierSubtriangle {
    vertices: [[f32; 2]; 3],
}

impl TriangularBezierSubtriangle {
    /// 创建位于 canonical 三角域内、面积非零且方向为正的子三角。
    pub fn new(vertices: [[f32; 2]; 3]) -> Result<Self, TriangularBezierError> {
        if vertices.iter().flatten().any(|value| !value.is_finite())
            || vertices.iter().any(|point| {
                point[0] < -1.0e-7 || point[1] < -1.0e-7 || point[0] + point[1] > 1.0 + 1.0e-7
            })
        {
            return Err(TriangularBezierError::ParameterOutOfDomain);
        }
        let first = [
            vertices[1][0] - vertices[0][0],
            vertices[1][1] - vertices[0][1],
        ];
        let second = [
            vertices[2][0] - vertices[0][0],
            vertices[2][1] - vertices[0][1],
        ];
        if first[0] * second[1] - first[1] * second[0] <= 1.0e-10 {
            return Err(TriangularBezierError::SingularNormal);
        }
        Ok(Self { vertices })
    }

    /// 返回父参数域中的 `[W, U, V]` 三个顶点。
    pub const fn vertices(self) -> [[f32; 2]; 3] {
        self.vertices
    }

    fn quarters() -> [Self; 4] {
        let wu = [0.5, 0.0];
        let uv = [0.5, 0.5];
        let vw = [0.0, 0.5];
        [
            Self {
                vertices: [[0.0, 0.0], wu, vw],
            },
            Self {
                vertices: [wu, [1.0, 0.0], uv],
            },
            Self {
                vertices: [vw, uv, [0.0, 1.0]],
            },
            Self {
                vertices: [wu, uv, vw],
            },
        ]
    }
}

/// 曲面相对同参数线性角点三角的保守误差和方向证书。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TriangularBezierFlatness {
    /// `|S(u,v)-L(u,v)|` 在完整 canonical 三角域上的保守上界。
    pub chord_bound: f32,
    /// 由 `[W,U,V]` 角点线性三角确定的单位法向。
    pub corner_normal: XYZ<f32>,
}

#[derive(Clone, Copy)]
struct HomogeneousPoint {
    weighted_point: XYZ<f32>,
    weight: f32,
}

impl RationalTriangularBezierSurface {
    /// 将曲面精确限制并重参数化到一个正向子三角。
    ///
    /// 实现使用三角 Bezier blossom。父网权重严格为正且子三角重心坐标非负，
    /// 因而每个子网齐次权重都是父权重的凸组合，严格正权不变量得到保持。
    pub fn restrict_to_subtriangle(
        &self,
        subtriangle: TriangularBezierSubtriangle,
    ) -> Result<Self, TriangularBezierError> {
        let degree = self.degree();
        let source = self
            .control_points()
            .iter()
            .copied()
            .zip(self.weights().iter().copied())
            .map(|(point, weight)| HomogeneousPoint {
                weighted_point: point * weight,
                weight,
            })
            .collect::<Vec<_>>();
        let [parent_w, parent_u, parent_v] = subtriangle.vertices().map(barycentric);
        let mut controls = Vec::with_capacity(triangular_count(degree));
        let mut weights = Vec::with_capacity(triangular_count(degree));
        for i in 0..=degree {
            for j in 0..=degree - i {
                let k = degree - i - j;
                let mut arguments = Vec::with_capacity(degree);
                arguments.extend(core::iter::repeat_n(parent_u, i));
                arguments.extend(core::iter::repeat_n(parent_v, j));
                arguments.extend(core::iter::repeat_n(parent_w, k));
                let value = blossom(&source, degree, &arguments);
                if !value.weight.is_finite() || value.weight <= f32::EPSILON {
                    return Err(TriangularBezierError::SingularWeight);
                }
                let point = value.weighted_point / value.weight;
                if !finite(point) {
                    return Err(TriangularBezierError::NonFiniteData);
                }
                controls.push(point);
                weights.push(value.weight);
            }
        }
        Self::new(degree, controls, weights)
    }

    /// 返回四个保持方向的精确四分子网。
    pub fn quarter_subdivision(&self) -> Result<[Self; 4], TriangularBezierError> {
        let [first, second, third, fourth] = TriangularBezierSubtriangle::quarters();
        Ok([
            self.restrict_to_subtriangle(first)?,
            self.restrict_to_subtriangle(second)?,
            self.restrict_to_subtriangle(third)?,
            self.restrict_to_subtriangle(fourth)?,
        ])
    }

    /// 计算相对角点线性三角的保守 pointwise chord bound。
    ///
    /// 对正权有理曲面 `S=A/W`，构造 `N=A-WL` 的次数 `n+1` Bernstein
    /// 控制向量。Bernstein 凸包性质给出 `|N| <= max |N_i|`，同时正权给出
    /// `W >= min w_i > 0`，因此返回的 `max |N_i| / min w_i` 对任意次数均为
    /// 保守界。该证明依赖构造器维持的有限严格正权不变量。
    pub fn conservative_flatness_bound(
        &self,
    ) -> Result<TriangularBezierFlatness, TriangularBezierError> {
        let corners = [
            self.evaluate(1.0, 0.0)?,
            self.evaluate(0.0, 1.0)?,
            self.evaluate(0.0, 0.0)?,
        ];
        let normal = (corners[0] - corners[2]).cross(corners[1] - corners[2]);
        let normal_length = normal.length();
        if !normal_length.is_finite() || normal_length <= 1.0e-10 {
            return Err(TriangularBezierError::SingularNormal);
        }
        let degree = self.degree();
        let elevated_degree = degree + 1;
        let mut numerator = vec![XYZ::new(0.0, 0.0, 0.0); triangular_count(elevated_degree)];
        for i in 0..=degree {
            for j in 0..=degree - i {
                let k = degree - i - j;
                let source_index = triangular_index(degree, i, j);
                let point = self.control_points()[source_index];
                let weight = self.weights()[source_index];
                for (axis, coordinate) in [i, j, k].into_iter().enumerate() {
                    let mut target = [i, j, k];
                    target[axis] += 1;
                    let factor = (coordinate + 1) as f32 / elevated_degree as f32;
                    let target_index = triangular_index(elevated_degree, target[0], target[1]);
                    numerator[target_index] += (point - corners[axis]) * (weight * factor);
                }
            }
        }
        let minimum_weight = self.weights().iter().copied().fold(f32::INFINITY, f32::min);
        let maximum_numerator = numerator
            .into_iter()
            .map(|value| value.length())
            .fold(0.0_f32, f32::max);
        let chord_bound = maximum_numerator / minimum_weight;
        if !chord_bound.is_finite() {
            return Err(TriangularBezierError::NonFiniteData);
        }
        Ok(TriangularBezierFlatness {
            chord_bound,
            corner_normal: normal / normal_length,
        })
    }
}

fn blossom(source: &[HomogeneousPoint], degree: usize, arguments: &[[f32; 3]]) -> HomogeneousPoint {
    let mut current = source.to_vec();
    let mut current_degree = degree;
    for argument in arguments {
        let mut next = Vec::with_capacity(triangular_count(current_degree - 1));
        for i in 0..current_degree {
            for j in 0..current_degree - i {
                let u = current[triangular_index(current_degree, i + 1, j)];
                let v = current[triangular_index(current_degree, i, j + 1)];
                let w = current[triangular_index(current_degree, i, j)];
                next.push(HomogeneousPoint {
                    weighted_point: u.weighted_point * argument[0]
                        + v.weighted_point * argument[1]
                        + w.weighted_point * argument[2],
                    weight: u.weight * argument[0]
                        + v.weight * argument[1]
                        + w.weight * argument[2],
                });
            }
        }
        current = next;
        current_degree -= 1;
    }
    current[0]
}

fn barycentric(point: [f32; 2]) -> [f32; 3] {
    [point[0], point[1], 1.0 - point[0] - point[1]]
}

fn triangular_count(degree: usize) -> usize {
    (degree + 1) * (degree + 2) / 2
}

fn triangular_index(degree: usize, i: usize, j: usize) -> usize {
    i * (degree + 1) - i * i.saturating_sub(1) / 2 + j
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hidden_degree_four_bump() -> RationalTriangularBezierSurface {
        let degree = 4;
        let mut controls = Vec::new();
        for i in 0..=degree {
            for j in 0..=degree - i {
                let z = match (i, j) {
                    (2, 1) => 1.0,
                    (1, 2) => -1.0,
                    _ => 0.0,
                };
                controls.push(XYZ::new(i as f32 / 4.0, j as f32 / 4.0, z));
            }
        }
        RationalTriangularBezierSurface::polynomial(degree, controls).expect("四次控制网应有效")
    }

    #[test]
    fn control_net_bound_detects_bump_missed_by_legacy_samples() {
        let surface = hidden_degree_four_bump();
        for uv in [[0.5, 0.0], [0.5, 0.5], [0.0, 0.5], [1.0 / 3.0; 2]] {
            assert!(surface.evaluate(uv[0], uv[1]).expect("采样应有效").z.abs() <= 1.0e-6);
        }
        let report = surface
            .conservative_flatness_bound()
            .expect("正权曲面应具有误差界");
        let interior = surface.evaluate(0.5, 0.2).expect("内部参数应有效");
        assert!(interior.z.abs() > 0.1);
        assert!(report.chord_bound >= interior.z.abs());

        let children = surface.quarter_subdivision().expect("四分子网应有效");
        let child_point = children[0].evaluate(0.2, 0.3).expect("子网参数应有效");
        let parent_point = surface.evaluate(0.1, 0.15).expect("父网映射参数应有效");
        assert!((child_point - parent_point).length() <= 1.0e-6);
    }
}
