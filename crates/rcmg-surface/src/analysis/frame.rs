//! 解析jet到正交切平面度量的最小适配；原谱核只接收实对称矩阵。
use super::SurfaceAnalysisError as Error;
use crate::NurbsSurfaceJet;
use rcmg_core::{Mat2, XY, XYZ, reduction::norm};

pub(super) struct Frame {
    pub first: (f64, f64, f64),
    pub second: (f64, f64, f64),
    pub q1: XYZ<f64>,
    pub q2: XYZ<f64>,
    r11: f64,
    r12: f64,
    r22: f64,
}

impl Frame {
    pub fn new(jet: NurbsSurfaceJet<f64>) -> Result<Self, Error> {
        let du = jet.derivative_u;
        let dv = jet.derivative_v;
        let q1 = unit(du)?;
        let normal = unit(q1.cross(unit(dv)?))?;
        let q2 = unit(normal.cross(q1))?;
        let r11 = length(du);
        let r12 = dv.dot(q1);
        let r22 = dv.dot(q2);
        if !r22.is_finite() || r22 <= 0.0 {
            return Err(Error::SingularMetric);
        }
        let first = (du.dot(du), du.dot(dv), dv.dot(dv));
        let second = (
            jet.derivative_uu.dot(normal),
            jet.derivative_uv.dot(normal),
            jet.derivative_vv.dot(normal),
        );
        if [first.0, first.1, first.2, second.0, second.1, second.2]
            .into_iter()
            .any(|value| !value.is_finite())
        {
            return Err(Error::NumericalRange);
        }
        Ok(Self {
            first,
            second,
            q1,
            q2,
            r11,
            r12,
            r22,
        })
    }

    pub fn shape_matrix(&self) -> Result<Mat2<f64>, Error> {
        let (l, m, n) = self.second;
        let shear = self.r12 / self.r11;
        // J=Q*R；R^-T*II*R^-1才是正交物理切平面中的对称shape矩阵。
        let a = l / self.r11 / self.r11;
        let b = (m - l * shear) / self.r11 / self.r22;
        let c = (n - 2.0 * m * shear + l * shear * shear) / self.r22 / self.r22;
        if [a, b, c].into_iter().any(|value| !value.is_finite()) {
            return Err(Error::NumericalRange);
        }
        Ok(Mat2::from_cols(XY::new(a, b), XY::new(b, c)))
    }
}

fn length(value: XYZ<f64>) -> f64 {
    norm([value.x, value.y, value.z].into_iter())
}
pub(super) fn unit(value: XYZ<f64>) -> Result<XYZ<f64>, Error> {
    let length = length(value);
    if !length.is_finite() || length == 0.0 {
        return Err(Error::SingularMetric);
    }
    Ok(value / length)
}
pub(super) fn encode(value: f64) -> Result<f32, Error> {
    let output = value as f32;
    if !value.is_finite() || !output.is_finite() || (value != 0.0 && output == 0.0) {
        Err(Error::NumericalRange)
    } else {
        Ok(output)
    }
}
pub(super) fn direction(value: XYZ<f64>) -> Result<XYZ<f32>, Error> {
    let value = unit(value)?;
    Ok(XYZ::new(
        encode(value.x)?,
        encode(value.y)?,
        encode(value.z)?,
    ))
}
