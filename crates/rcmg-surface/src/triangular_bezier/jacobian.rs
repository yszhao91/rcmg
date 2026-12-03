//! 局部三角参数映射的一阶正则性证书。

mod algebra;

use super::{RationalTriangularBezierSurface, TriangularBezierError};

/// 一个局部子网在完整参数域上的参数 Jacobian 证书。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TriangularBezierJacobianCertificate {
    /// `|Su x Sv| / (|Su||Sv|)` 的最小值，越接近零越病态。
    pub minimum_normalized_jacobian: f32,
    /// 局部导数法向是否保持同一参数方向半球。
    pub orientation_consistent: bool,
}

impl TriangularBezierJacobianCertificate {
    /// 判断该局部证书是否满足无量纲正则阈值。
    pub fn is_regular(self, sine_tolerance: f32) -> bool {
        sine_tolerance.is_finite()
            && sine_tolerance > 0.0
            && self.minimum_normalized_jacobian > sine_tolerance
            && self.orientation_consistent
    }
}

impl RationalTriangularBezierSurface {
    /// 认证当前局部子网的 canonical 参数方向和一阶正则性。
    ///
    /// 证明在齐次有理形式下构造导数和叉积的 Bernstein 控制网。只有全部叉积
    /// 控制系数都严格位于同一开半空间时才签发证书，因此结论覆盖完整三角参数
    /// 域，不依赖有限采样、世界轴或根补片法向。调用方若尚不能接受证书，应
    /// 继续做精确子网细分。
    pub fn local_jacobian_certificate(
        &self,
    ) -> Result<TriangularBezierJacobianCertificate, TriangularBezierError> {
        let jet = self.evaluate_jet(1.0 / 3.0, 1.0 / 3.0)?;
        let cross = jet.derivative_u.cross(jet.derivative_v);
        let cross_length = cross.length();
        if !cross_length.is_finite() || cross_length <= f32::EPSILON {
            return Err(TriangularBezierError::SingularNormal);
        }
        let reference_normal = cross / cross_length;
        let minimum = algebra::rational_jacobian_lower_bound(
            self.degree(),
            self.control_points(),
            self.weights(),
            reference_normal,
        );
        Ok(TriangularBezierJacobianCertificate {
            minimum_normalized_jacobian: minimum.unwrap_or(0.0),
            orientation_consistent: minimum.is_some(),
        })
    }
}
