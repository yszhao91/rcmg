//! 任意次数有理三角 Bezier 参数曲面。

extern crate alloc;

mod boundary;
mod boundary_control;
mod jacobian;
mod projection;
mod subdivision;
#[cfg(test)]
mod tests;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;

pub use boundary::{TriangularBezierBoundary, TriangularBezierBoundaryJet};
pub use boundary_control::TriangularBezierBoundaryControlNet;
pub use jacobian::TriangularBezierJacobianCertificate;
pub use projection::{TriangularSurfaceProjection, TriangularSurfaceProjectionOptions};
pub use subdivision::{TriangularBezierFlatness, TriangularBezierSubtriangle};

const PARAMETER_EPSILON: f32 = 1.0e-6;

/// 有理三角 Bezier 曲面。
///
/// 控制点按 `i=0..n`、`j=0..n-i` 排列，隐含 `k=n-i-j`；参数采用
/// `(u, v, w=1-u-v)` 重心坐标。
#[derive(Debug, Clone, PartialEq)]
pub struct RationalTriangularBezierSurface {
    degree: usize,
    control_points: Vec<XYZ<f32>>,
    weights: Vec<f32>,
}

/// 三角曲面参数点的一阶解析射流。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TriangularBezierSurfaceJet {
    /// 曲面位置。
    pub point: XYZ<f32>,
    /// U 重心参数偏导。
    pub derivative_u: XYZ<f32>,
    /// V 重心参数偏导。
    pub derivative_v: XYZ<f32>,
    /// `derivative_u × derivative_v` 的单位法向。
    pub normal: XYZ<f32>,
}

/// 三角 Bezier 曲面输入或求值错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriangularBezierError {
    /// 次数小于一或控制点数量溢出。
    InvalidDegree,
    /// 控制点或权重数量不符合三角控制网格布局。
    InvalidControlNet,
    /// 控制点、权重、参数或投影输入含非有限数。
    NonFiniteData,
    /// 参数不在 `u>=0, v>=0, u+v<=1` 三角域内。
    ParameterOutOfDomain,
    /// 权重非正或齐次求值分母退化。
    SingularWeight,
    /// 一阶偏导无法形成有效切平面。
    SingularNormal,
    /// 投影容差或迭代预算无效。
    InvalidProjectionOptions,
}

impl fmt::Display for TriangularBezierError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidDegree => "三角 Bezier 曲面次数无效",
            Self::InvalidControlNet => "三角 Bezier 控制网格布局无效",
            Self::NonFiniteData => "三角 Bezier 曲面包含非有限数据",
            Self::ParameterOutOfDomain => "参数超出三角重心参数域",
            Self::SingularWeight => "三角 Bezier 齐次权重退化",
            Self::SingularNormal => "三角 Bezier 一阶切标架退化",
            Self::InvalidProjectionOptions => "三角曲面投影选项无效",
        })
    }
}

#[cfg(feature = "std")]
impl std::error::Error for TriangularBezierError {}

#[derive(Debug, Clone, Copy)]
struct HomogeneousPoint {
    numerator: XYZ<f32>,
    weight: f32,
}

impl RationalTriangularBezierSurface {
    /// 创建有理三角 Bezier 曲面。
    pub fn new(
        degree: usize,
        control_points: Vec<XYZ<f32>>,
        weights: Vec<f32>,
    ) -> Result<Self, TriangularBezierError> {
        let count = control_count(degree).ok_or(TriangularBezierError::InvalidDegree)?;
        if control_points.len() != count || weights.len() != count {
            return Err(TriangularBezierError::InvalidControlNet);
        }
        if control_points.iter().any(|point| !finite(*point))
            || weights.iter().any(|weight| !weight.is_finite())
        {
            return Err(TriangularBezierError::NonFiniteData);
        }
        if weights.iter().any(|weight| *weight <= 0.0) {
            return Err(TriangularBezierError::SingularWeight);
        }
        Ok(Self {
            degree,
            control_points,
            weights,
        })
    }

    /// 创建全部权重为一的多项式三角 Bezier 曲面。
    pub fn polynomial(
        degree: usize,
        control_points: Vec<XYZ<f32>>,
    ) -> Result<Self, TriangularBezierError> {
        let count = control_count(degree).ok_or(TriangularBezierError::InvalidDegree)?;
        Self::new(degree, control_points, alloc::vec![1.0; count])
    }

    /// 曲面次数。
    pub const fn degree(&self) -> usize {
        self.degree
    }

    /// 规范顺序的控制点。
    pub fn control_points(&self) -> &[XYZ<f32>] {
        &self.control_points
    }

    /// 与控制点一一对应的正权重。
    pub fn weights(&self) -> &[f32] {
        &self.weights
    }

    /// 在三角参数域内求值。
    pub fn evaluate(&self, u: f32, v: f32) -> Result<XYZ<f32>, TriangularBezierError> {
        let barycentric = barycentric(u, v)?;
        let value = evaluate_net(self.homogeneous_net(), self.degree, barycentric);
        if !value.weight.is_finite() || value.weight.abs() <= f32::EPSILON {
            return Err(TriangularBezierError::SingularWeight);
        }
        let point = value.numerator / value.weight;
        if !finite(point) {
            return Err(TriangularBezierError::NonFiniteData);
        }
        Ok(point)
    }

    /// 解析计算 U 重心参数偏导。
    pub fn derivative_u(&self, u: f32, v: f32) -> Result<XYZ<f32>, TriangularBezierError> {
        self.evaluate_jet(u, v).map(|jet| jet.derivative_u)
    }

    /// 解析计算 V 重心参数偏导。
    pub fn derivative_v(&self, u: f32, v: f32) -> Result<XYZ<f32>, TriangularBezierError> {
        self.evaluate_jet(u, v).map(|jet| jet.derivative_v)
    }

    /// 解析计算单位法向。
    pub fn normal(&self, u: f32, v: f32) -> Result<XYZ<f32>, TriangularBezierError> {
        self.evaluate_jet(u, v).map(|jet| jet.normal)
    }

    /// 解析计算位置、一阶偏导与单位法向。
    pub fn evaluate_jet(
        &self,
        u: f32,
        v: f32,
    ) -> Result<TriangularBezierSurfaceJet, TriangularBezierError> {
        let barycentric = barycentric(u, v)?;
        let net = self.homogeneous_net();
        let value = evaluate_net(net.clone(), self.degree, barycentric);
        if !value.weight.is_finite() || value.weight.abs() <= f32::EPSILON {
            return Err(TriangularBezierError::SingularWeight);
        }
        let derivative_u = derivative_net(&net, self.degree, true);
        let derivative_v = derivative_net(&net, self.degree, false);
        let derivative_u = evaluate_net(derivative_u, self.degree - 1, barycentric);
        let derivative_v = evaluate_net(derivative_v, self.degree - 1, barycentric);
        let point = value.numerator / value.weight;
        let tangent_u = (derivative_u.numerator - point * derivative_u.weight) / value.weight;
        let tangent_v = (derivative_v.numerator - point * derivative_v.weight) / value.weight;
        let cross = tangent_u.cross(tangent_v);
        let length = cross.length();
        if !finite(point)
            || !finite(tangent_u)
            || !finite(tangent_v)
            || !length.is_finite()
            || length <= f32::EPSILON
        {
            return Err(TriangularBezierError::SingularNormal);
        }
        Ok(TriangularBezierSurfaceJet {
            point,
            derivative_u: tangent_u,
            derivative_v: tangent_v,
            normal: cross / length,
        })
    }

    fn homogeneous_net(&self) -> Vec<HomogeneousPoint> {
        self.control_points
            .iter()
            .copied()
            .zip(self.weights.iter().copied())
            .map(|(point, weight)| HomogeneousPoint {
                numerator: point * weight,
                weight,
            })
            .collect()
    }
}

fn control_count(degree: usize) -> Option<usize> {
    (degree >= 1).then_some(degree.checked_add(1)?.checked_mul(degree.checked_add(2)?)? / 2)
}

fn barycentric(u: f32, v: f32) -> Result<[f32; 3], TriangularBezierError> {
    if !u.is_finite() || !v.is_finite() {
        return Err(TriangularBezierError::NonFiniteData);
    }
    let w = 1.0 - u - v;
    if u < -PARAMETER_EPSILON || v < -PARAMETER_EPSILON || w < -PARAMETER_EPSILON {
        return Err(TriangularBezierError::ParameterOutOfDomain);
    }
    let mut values = [u.max(0.0), v.max(0.0), w.max(0.0)];
    let sum = values.iter().sum::<f32>();
    values.iter_mut().for_each(|value| *value /= sum);
    Ok(values)
}

fn derivative_net(net: &[HomogeneousPoint], degree: usize, along_u: bool) -> Vec<HomogeneousPoint> {
    let mut result = Vec::with_capacity(degree * (degree + 1) / 2);
    for i in 0..degree {
        for j in 0..(degree - i) {
            let base = net[index(degree, i, j)];
            let advanced = if along_u {
                net[index(degree, i + 1, j)]
            } else {
                net[index(degree, i, j + 1)]
            };
            result.push(HomogeneousPoint {
                numerator: (advanced.numerator - base.numerator) * degree as f32,
                weight: (advanced.weight - base.weight) * degree as f32,
            });
        }
    }
    result
}

fn evaluate_net(
    mut net: Vec<HomogeneousPoint>,
    mut degree: usize,
    barycentric: [f32; 3],
) -> HomogeneousPoint {
    while degree > 0 {
        let mut reduced = Vec::with_capacity(degree * (degree + 1) / 2);
        for i in 0..degree {
            for j in 0..(degree - i) {
                let w = net[index(degree, i, j)];
                let v = net[index(degree, i, j + 1)];
                let u = net[index(degree, i + 1, j)];
                reduced.push(HomogeneousPoint {
                    numerator: u.numerator * barycentric[0]
                        + v.numerator * barycentric[1]
                        + w.numerator * barycentric[2],
                    weight: u.weight * barycentric[0]
                        + v.weight * barycentric[1]
                        + w.weight * barycentric[2],
                });
            }
        }
        net = reduced;
        degree -= 1;
    }
    net[0]
}

fn index(degree: usize, i: usize, j: usize) -> usize {
    i * (degree + 1) - i * i.saturating_sub(1) / 2 + j
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
