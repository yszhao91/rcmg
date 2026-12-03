//! 三角曲面的权威有理 Bezier 边界控制网。

use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::{RationalTriangularBezierSurface, TriangularBezierBoundary};

/// 一条 canonical 边界的单段有理 Bezier 控制网。
#[derive(Debug, Clone, PartialEq)]
pub struct TriangularBezierBoundaryControlNet {
    degree: usize,
    control_points: Vec<XYZ<f32>>,
    weights: Vec<f32>,
}

impl TriangularBezierBoundaryControlNet {
    /// 边界次数，与来源三角曲面次数一致。
    pub const fn degree(&self) -> usize {
        self.degree
    }

    /// 按 canonical 边界参数递增排列的控制点。
    pub fn control_points(&self) -> &[XYZ<f32>] {
        &self.control_points
    }

    /// 与控制点对应的严格正权。
    pub fn weights(&self) -> &[f32] {
        &self.weights
    }
}

impl RationalTriangularBezierSurface {
    /// 提取不经过采样的权威边界控制网。
    ///
    /// `UZero`、`VZero` 分别按 `v`、`u` 从 0 到 1；`WZero` 按 `u`
    /// 从 0 到 1，即从 V 顶点到 U 顶点。
    pub fn boundary_control_net(
        &self,
        boundary: TriangularBezierBoundary,
    ) -> TriangularBezierBoundaryControlNet {
        let degree = self.degree();
        let indices = match boundary {
            TriangularBezierBoundary::UZero => (0..=degree)
                .map(|j| triangular_index(degree, 0, j))
                .collect::<Vec<_>>(),
            TriangularBezierBoundary::VZero => (0..=degree)
                .map(|i| triangular_index(degree, i, 0))
                .collect(),
            TriangularBezierBoundary::WZero => (0..=degree)
                .map(|i| triangular_index(degree, i, degree - i))
                .collect(),
        };
        TriangularBezierBoundaryControlNet {
            degree,
            control_points: indices
                .iter()
                .map(|index| self.control_points()[*index])
                .collect(),
            weights: indices.iter().map(|index| self.weights()[*index]).collect(),
        }
    }
}

fn triangular_index(degree: usize, i: usize, j: usize) -> usize {
    i * (degree + 1) - i * i.saturating_sub(1) / 2 + j
}
