//! 对应组织归本Owner，最近邻和稳定ID归原Spatial索引；不每轮平方扫描目标表。
use super::super::{PointCloudError, numerics};
use super::{IcpTarget, transform};
use alloc::vec::Vec;
use rcmg_core::{Mat4, XYZ, reduction::norm};

#[derive(Debug, Clone, Copy)]
pub(super) struct Correspondence {
    pub source: XYZ<f64>,
    pub target: XYZ<f64>,
}

pub(super) fn find_correspondences(
    source: &[XYZ<f64>],
    target: &IcpTarget,
    pose: &Mat4<f64>,
    gate: Option<f64>,
) -> Result<Vec<Correspondence>, PointCloudError> {
    let mut pairs = Vec::with_capacity(source.len());
    for &point in source {
        let moved = transform::transform_point(pose, point);
        if !numerics::finite(moved) {
            return Err(PointCloudError::NumericalFailure);
        }
        let nearest = target
            .index
            .nearest(&moved)
            .map_err(|_| PointCloudError::NumericalFailure)?
            .ok_or(PointCloudError::NoCorrespondences)?;
        if gate.is_none_or(|max| nearest.distance <= max) {
            pairs.push(Correspondence {
                source: moved,
                target: *nearest.value,
            });
        }
    }
    Ok(pairs)
}

pub(super) fn compute_error(pairs: &[Correspondence]) -> Result<f64, PointCloudError> {
    let components = pairs.iter().flat_map(|p| (p.source - p.target).into_iter());
    let rms = norm(components) / rcmg_traits::DifferentiableScalar::sqrt(pairs.len() as f64);
    if rms.is_finite() {
        Ok(rms)
    } else {
        Err(PointCloudError::NumericalFailure)
    }
}

// 收集对应与刚体拟合准入分开；最近邻本身允许查询少量源点。
pub(super) fn ensure_fit(pairs: &[Correspondence]) -> Result<(), PointCloudError> {
    match pairs.len() {
        0 => Err(PointCloudError::NoCorrespondences),
        1 | 2 => Err(PointCloudError::InsufficientCorrespondences),
        _ => Ok(()),
    }
}
