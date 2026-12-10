//! 有限正向刚体姿态；Core负责四元数、矩阵和向量运算。
use rcmg_algo::pointcloud::PointCloudError;
use rcmg_core::{Mat4, Quat, XYZ, XYZW};

/// 从本地坐标到父坐标的姿态；空间长度 m，旋转为无量纲四元数。
#[derive(Debug, Clone, Copy)]
pub struct Pose {
    /// 父坐标系中的位置，m。
    pub position: XYZ<f64>,
    /// 本地到父坐标的旋转；求值时检查并归一化，零四元数明确拒绝。
    pub orientation: Quat<f64>,
}
impl Pose {
    /// 保存原始姿态数据；有效性在矩阵求值/组合边界统一检查。
    pub fn new(position: XYZ<f64>, orientation: Quat<f64>) -> Self {
        Self {
            position,
            orientation,
        }
    }
    /// 单位姿态。
    pub fn identity() -> Self {
        Self::new(XYZ::new(0., 0., 0.), Quat::identity())
    }
    fn rotation(&self) -> Result<Quat<f64>, PointCloudError> {
        let q = self.orientation;
        if [
            self.position.x,
            self.position.y,
            self.position.z,
            q.x,
            q.y,
            q.z,
            q.w,
        ]
        .iter()
        .any(|v| !v.is_finite())
        {
            return Err(PointCloudError::InvalidTransform);
        }
        q.try_normalize().ok_or(PointCloudError::InvalidTransform)
    }
    /// 检查并生成刚体矩阵；不忽略旋转，不将非法姿态替换成单位姿态。
    pub fn to_matrix(&self) -> Result<Mat4<f64>, PointCloudError> {
        Ok(Mat4::from_scale_rotation_translation(
            XYZ::new(1., 1., 1.),
            self.rotation()?,
            self.position,
        ))
    }
    /// 旋转后平移，输入/输出均为 m；非有限输入或溢出明确拒绝。
    pub fn transform_point(&self, point: &XYZ<f64>) -> Result<XYZ<f64>, PointCloudError> {
        if [point.x, point.y, point.z].iter().any(|v| !v.is_finite()) {
            return Err(PointCloudError::NonFiniteInput);
        }
        let p = self.to_matrix()? * XYZW::new(point.x, point.y, point.z, 1.);
        if [p.x, p.y, p.z].iter().any(|v| !v.is_finite()) {
            return Err(PointCloudError::NumericalFailure);
        }
        Ok(XYZ::new(p.x, p.y, p.z))
    }
    /// 组合 self * local_delta；平移增量位于当前本地坐标系，不能直接加世界位置。
    pub fn compose(&self, local_delta: Self) -> Result<Self, PointCloudError> {
        let position = self.transform_point(&local_delta.position)?;
        let orientation = self.rotation()? * local_delta.rotation()?;
        let result = Self::new(position, orientation);
        Ok(Self::new(position, result.rotation()?))
    }
}
impl Default for Pose {
    fn default() -> Self {
        Self::identity()
    }
}
