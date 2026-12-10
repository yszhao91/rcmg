//! 全点对应的 Kabsch 正向刚体最小二乘；SVD 只调用原数值 Owner。
extern crate alloc;
use super::super::{PointCloudError, numerics};
use super::{pairing::Correspondence, transform::from_rotation_translation};
use alloc::vec::Vec;
use rcmg_core::{Mat3, Mat4, XYZ};
use rcmg_linalg::DenseMatrix;

pub(super) fn compute_transform(pairs: &[Correspondence]) -> Result<Mat4<f64>, PointCloudError> {
    let source: Vec<_> = pairs.iter().map(|p| p.source).collect();
    let target: Vec<_> = pairs.iter().map(|p| p.target).collect();
    let (source_center, source_scale) = numerics::frame(&source)?;
    let (target_center, target_scale) = numerics::frame(&target)?;
    let mut h = DenseMatrix::zeros(3, 3);
    for pair in pairs {
        let s = (pair.source - source_center) / source_scale;
        let t = (pair.target - target_center) / target_scale;
        let a = [s.x, s.y, s.z];
        let b = [t.x, t.y, t.z];
        for row in 0..3 {
            for col in 0..3 {
                h[(row, col)] += a[row] * b[col];
            }
        }
    }
    let svd = numerics::decompose(&h)?;
    if svd.rank() < 2 {
        return Err(PointCloudError::Degenerate);
    }
    let columns = |m: &DenseMatrix| {
        core::array::from_fn::<_, 3, _>(|i| XYZ::new(m[(0, i)], m[(1, i)], m[(2, i)]))
    };
    let mut u = columns(svd.left_vectors());
    let mut v = columns(svd.right_vectors());
    if svd.rank() == 2 {
        // 合法平面点集仍能确定刚体旋转；不能把 SVD 的零 U 列用作旋转轴。
        u[2] = u[0].cross(u[1]).normalize();
        v[2] = v[0].cross(v[1]).normalize();
    }
    let u = Mat3::from_cols(u[0], u[1], u[2]);
    let mut v = Mat3::from_cols(v[0], v[1], v[2]);
    if (v * u.transpose()).determinant() < 0.0 {
        // 只允许正向刚体，不把镜像当成旋转；修正在最小奇异方向。
        v.z_axis = -v.z_axis;
    }
    let rotation = v * u.transpose();
    let axes = [rotation.x_axis, rotation.y_axis, rotation.z_axis];
    if axes.iter().any(|&p| !numerics::finite(p)) || (rotation.determinant() - 1.0).abs() > 1.0e-8 {
        return Err(PointCloudError::NumericalFailure);
    }
    let translation = target_center - rotation * source_center;
    Ok(from_rotation_translation(rotation, translation))
}
