//! 圆形截面管道扫掠。

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

use crate::features::Profile;
use super::{SweepError, SweepParams, SweepResult, sweep};

/// 沿路径构造恒定半径圆管实体。
pub fn pipe_sweep<T: FloatScalar>(
    path_points: &[XYZ<T>],
    radius: f32,
    segments: usize,
) -> Result<SweepResult<T>, SweepError> {
    if path_points.len() < 2 { return Err(SweepError::InsufficientPathPoints); }
    if segments < 3 { return Err(SweepError::InsufficientProfilePoints); }
    if !radius.is_finite() || radius <= 0.0 { return Err(SweepError::InvalidParameter); }
    let mut points = Vec::with_capacity(segments);
    for index in 0..segments {
        let angle = core::f32::consts::TAU * index as f32 / segments as f32;
        points.push(XYZ::new(radius * angle.cos(), radius * angle.sin(), 0.0));
    }
    sweep(SweepParams {
        profile: Profile::new(points),
        path_points: path_points.to_vec(),
        twist: None,
        scale_start: T::ONE,
        scale_end: T::ONE,
    })
}
