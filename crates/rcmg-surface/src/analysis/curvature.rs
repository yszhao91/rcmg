//! 解析基本形式、QR白化、公共有符号特征分解与三维方向恢复。
use super::{PrincipalDirectionStatus, SurfaceAnalysisError, SurfaceCurvature, frame};
use crate::{NurbsSurface, nurbs_differential::evaluate_wide_jet};
use rcmg_linalg::Eigen2;

/// 曲面分析使用原生UV域，失败必须显式处理。
pub trait SurfaceAnalysis {
    /// 求有符号主曲率和对应三维单位方向，不以参数切线冒充主方向。
    fn curvature(&self, u: f32, v: f32) -> Result<SurfaceCurvature, SurfaceAnalysisError>;
    /// 第一基本形式(E,F,G)，以f64保存平方尺度，单位为模型长度平方/参数单位平方。
    fn first_fundamental_form(
        &self,
        u: f32,
        v: f32,
    ) -> Result<(f64, f64, f64), SurfaceAnalysisError>;
    /// 第二基本形式(L,M,N)，以f64保存，使用U×V法向。
    fn second_fundamental_form(
        &self,
        u: f32,
        v: f32,
    ) -> Result<(f64, f64, f64), SurfaceAnalysisError>;
}

impl SurfaceAnalysis for NurbsSurface {
    fn curvature(&self, u: f32, v: f32) -> Result<SurfaceCurvature, SurfaceAnalysisError> {
        // 一个原jet供基本形式和方向共用，不重复差分或越出原生参数域采样。
        let frame = frame::Frame::new(evaluate_wide_jet(self, u, v)?)?;
        let (spectrum, report) = Eigen2::try_new_symmetric(frame.shape_matrix()?, 32, 1e-12)?;
        let spectrum = spectrum.sort_descending();
        let k1 = spectrum.eigenvalues.x;
        let k2 = spectrum.eigenvalues.y;
        let scale = k1.abs().max(k2.abs());
        let resolution =
            (32.0 * f64::from(f32::EPSILON)).max(report.effective_relative_tolerance) * scale;
        let direction_status = if k1 - k2 > resolution {
            PrincipalDirectionStatus::Distinct
        } else {
            PrincipalDirectionStatus::Indeterminate
        };
        let d1 = spectrum.eigenvectors.x_axis;
        let d2 = spectrum.eigenvectors.y_axis;
        Ok(SurfaceCurvature {
            k1: frame::encode(k1)?,
            k2: frame::encode(k2)?,
            gaussian: frame::encode(k1 * k2)?,
            mean: frame::encode((k1 + k2) * 0.5)?,
            direction1: frame::direction(frame.q1 * d1.x + frame.q2 * d1.y)?,
            direction2: frame::direction(frame.q1 * d2.x + frame.q2 * d2.y)?,
            direction_status,
        })
    }

    fn first_fundamental_form(
        &self,
        u: f32,
        v: f32,
    ) -> Result<(f64, f64, f64), SurfaceAnalysisError> {
        Ok(frame::Frame::new(evaluate_wide_jet(self, u, v)?)?.first)
    }

    fn second_fundamental_form(
        &self,
        u: f32,
        v: f32,
    ) -> Result<(f64, f64, f64), SurfaceAnalysisError> {
        Ok(frame::Frame::new(evaluate_wide_jet(self, u, v)?)?.second)
    }
}
