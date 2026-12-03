//! 三角参数域三条边的一阶微分访问协议。

use rcmg_core::XYZ;

use super::{RationalTriangularBezierSurface, TriangularBezierError};

/// 三角重心参数域的一条边。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriangularBezierBoundary {
    /// `u=0`，参数从 W 顶点走向 V 顶点。
    UZero,
    /// `v=0`，参数从 W 顶点走向 U 顶点。
    VZero,
    /// `w=1-u-v=0`，参数从 V 顶点走向 U 顶点。
    WZero,
}

/// 边界位置、沿边切向和朝参数域内部的横向导数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TriangularBezierBoundaryJet {
    /// 边界参数，范围为 0..1。
    pub parameter: f32,
    /// 对应三角域 `(u,v)` 参数。
    pub surface_parameters: [f32; 2],
    /// 曲面边界位置。
    pub point: XYZ<f32>,
    /// 沿规范边界方向的一阶导数。
    pub boundary_tangent: XYZ<f32>,
    /// 朝三角参数域内部的一阶横向导数。
    pub inward_derivative: XYZ<f32>,
    /// 曲面单位法向。
    pub normal: XYZ<f32>,
}

impl RationalTriangularBezierSurface {
    /// 求值一条三角边界的一阶微分数据。
    pub fn evaluate_boundary_jet(
        &self,
        boundary: TriangularBezierBoundary,
        parameter: f32,
    ) -> Result<TriangularBezierBoundaryJet, TriangularBezierError> {
        if !parameter.is_finite() {
            return Err(TriangularBezierError::NonFiniteData);
        }
        if !(0.0..=1.0).contains(&parameter) {
            return Err(TriangularBezierError::ParameterOutOfDomain);
        }
        let surface_parameters = match boundary {
            TriangularBezierBoundary::UZero => [0.0, parameter],
            TriangularBezierBoundary::VZero => [parameter, 0.0],
            TriangularBezierBoundary::WZero => [parameter, 1.0 - parameter],
        };
        let jet = self.evaluate_jet(surface_parameters[0], surface_parameters[1])?;
        let (boundary_tangent, inward_derivative) = match boundary {
            TriangularBezierBoundary::UZero => (jet.derivative_v, jet.derivative_u),
            TriangularBezierBoundary::VZero => (jet.derivative_u, jet.derivative_v),
            TriangularBezierBoundary::WZero => (
                jet.derivative_u - jet.derivative_v,
                (jet.derivative_u + jet.derivative_v) * -0.5,
            ),
        };
        Ok(TriangularBezierBoundaryJet {
            parameter,
            surface_parameters,
            point: jet.point,
            boundary_tangent,
            inward_derivative,
            normal: jet.normal,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn affine_boundary_jets_follow_canonical_directions() {
        let surface = RationalTriangularBezierSurface::polynomial(
            1,
            alloc::vec![
                XYZ::new(0.0, 0.0, 0.0),
                XYZ::new(0.0, 1.0, 0.0),
                XYZ::new(1.0, 0.0, 0.0),
            ],
        )
        .expect("一次三角面应有效");
        let u_zero = surface
            .evaluate_boundary_jet(TriangularBezierBoundary::UZero, 0.4)
            .expect("U=0 边应可求值");
        assert!((u_zero.point - XYZ::new(0.0, 0.4, 0.0)).length() < 1.0e-6);
        assert!((u_zero.boundary_tangent - XYZ::new(0.0, 1.0, 0.0)).length() < 1.0e-6);
        assert!((u_zero.inward_derivative - XYZ::new(1.0, 0.0, 0.0)).length() < 1.0e-6);
        let w_zero = surface
            .evaluate_boundary_jet(TriangularBezierBoundary::WZero, 0.25)
            .expect("W=0 边应可求值");
        assert!((w_zero.point - XYZ::new(0.25, 0.75, 0.0)).length() < 1.0e-6);
        assert!((w_zero.boundary_tangent - XYZ::new(1.0, -1.0, 0.0)).length() < 1.0e-6);
    }
}
