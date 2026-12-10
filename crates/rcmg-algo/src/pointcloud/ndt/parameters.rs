//! 归一化局部参数到原刚体矩阵的投影；旋转/矩阵运算复用 Core。
use super::NdtTarget;
use crate::pointcloud::{PointCloudError, numerics, rigid};
use rcmg_core::{Mat3, Mat4, Quat, XYZ};

pub(super) struct Increment {
    pub rotation: Mat3<f64>,
    pub translation: XYZ<f64>,
    rx: Mat3<f64>,
    ry: Mat3<f64>,
    rz: Mat3<f64>,
}
impl Increment {
    pub fn new(p: &[f64]) -> Result<Self, PointCloudError> {
        if p.len() != 6 || p.iter().any(|x| !x.is_finite()) {
            return Err(PointCloudError::NumericalFailure);
        }
        let rx = Quat::from_rotation_x(p[3]).to_mat3();
        let ry = Quat::from_rotation_y(p[4]).to_mat3();
        let rz = Quat::from_rotation_z(p[5]).to_mat3();
        Ok(Self {
            rotation: rz * ry * rx,
            translation: XYZ::new(p[0], p[1], p[2]),
            rx,
            ry,
            rz,
        })
    }
    pub fn point_and_derivatives(&self, q0: XYZ<f64>) -> (XYZ<f64>, [XYZ<f64>; 6]) {
        let [ex, ey, ez] = [
            XYZ::new(1., 0., 0.),
            XYZ::new(0., 1., 0.),
            XYZ::new(0., 0., 1.),
        ];
        let x = self.rx * q0;
        let y = self.ry * x;
        (
            self.rotation * q0 + self.translation,
            [
                ex,
                ey,
                ez,
                self.rotation * ex.cross(q0),
                self.rz * self.ry * ey.cross(x),
                self.rz * ez.cross(y),
            ],
        )
    }
    pub fn matrix(
        &self,
        target: &NdtTarget,
        initial: Mat4<f64>,
    ) -> Result<Mat4<f64>, PointCloudError> {
        let t =
            target.origin + self.translation * target.resolution - self.rotation * target.origin;
        let matrix = rigid::from_rotation_translation(self.rotation, t) * initial;
        rigid::validate_rigid(&matrix, f64::EPSILON)?;
        Ok(matrix)
    }
}
pub(super) fn normalize(target: &NdtTarget, p: XYZ<f64>) -> Result<XYZ<f64>, PointCloudError> {
    let q = (p - target.origin) / target.resolution;
    if !numerics::finite(q) {
        return Err(PointCloudError::NumericalFailure);
    }
    Ok(q)
}
