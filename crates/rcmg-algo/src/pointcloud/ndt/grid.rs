//! 体素统计归本 Owner，分解直接复用 Linalg SVD；不复制通用最近邻后端。
use super::{NdtCell, NdtTargetOptions};
use crate::pointcloud::{PointCloudError, numerics};
use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_core::{Mat3, XYZ};
use rcmg_linalg::DenseMatrix;

#[derive(Debug)]
pub(super) struct Gaussian {
    pub mean: XYZ<f64>,
    pub inverse: Mat3<f64>,
    pub diagnostic: NdtCell,
}

/// 拥有并冻结的目标高斯模型，可跨求解、线程复用；改变目标须重新准备。
#[derive(Debug)]
pub struct NdtTarget {
    pub(super) cells: BTreeMap<[i64; 3], Gaussian>,
    pub(super) origin: XYZ<f64>,
    pub(super) resolution: f64,
    count: usize,
    occupied: usize,
}
impl NdtTarget {
    /// 检查容量、数值和格预算后准备模型；不修改或窄化作者 f64 数据。
    pub fn new(points: &[XYZ<f64>], options: NdtTargetOptions) -> Result<Self, PointCloudError> {
        let o = options;
        if !o.resolution_m.is_finite()
            || o.resolution_m <= 0.
            || o.minimum_points_per_cell < 3
            || !o.covariance_floor_ratio.is_finite()
            || o.covariance_floor_ratio <= 0.
            || o.covariance_floor_ratio > 1.
        {
            return Err(PointCloudError::InvalidOptions);
        }
        if points.len() > o.maximum_points {
            return Err(PointCloudError::CapacityExceeded);
        }
        if points.len() < 3 {
            return Err(PointCloudError::InsufficientPoints);
        }
        if points.iter().any(|&p| !numerics::finite(p)) {
            return Err(PointCloudError::NonFiniteInput);
        }
        let origin = points.iter().copied().fold(points[0], |a, p| {
            XYZ::new(a.x.min(p.x), a.y.min(p.y), a.z.min(p.z))
        });
        let mut groups = BTreeMap::<[i64; 3], Vec<XYZ<f64>>>::new();
        for &p in points {
            let q = (p - origin) / o.resolution_m;
            let k = key(q)?;
            if !groups.contains_key(&k) && groups.len() >= o.maximum_cells {
                return Err(PointCloudError::CapacityExceeded);
            }
            groups.entry(k).or_default().push(q);
        }
        let occupied = groups.len();
        let mut cells = BTreeMap::new();
        for (k, p) in groups {
            if p.len() < o.minimum_points_per_cell {
                continue;
            }
            match gaussian(k, &p, origin, o) {
                Ok(g) => {
                    cells.insert(k, g);
                }
                // 重合采样没有统计形状；不捏造单位协方差。
                Err(PointCloudError::Degenerate) => {}
                Err(e) => return Err(e),
            }
        }
        if cells.is_empty() {
            return Err(PointCloudError::NoDistributions);
        }
        Ok(Self {
            cells,
            origin,
            resolution: o.resolution_m,
            count: points.len(),
            occupied,
        })
    }
    /// 原始目标点数，包括稀疏格点。
    pub fn point_count(&self) -> usize {
        self.count
    }
    /// 有效高斯格数。
    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }
    /// 因采样不足或完全重合而没有形成分布的占用格数。
    pub fn discarded_cell_count(&self) -> usize {
        self.occupied - self.cells.len()
    }
    /// 目标体素边长，m。
    pub fn resolution_m(&self) -> f64 {
        self.resolution
    }
    /// 按格键稳定排序的工作分布诊断，借用原模型，不生成另一份缓存。
    pub fn cells(&self) -> impl ExactSizeIterator<Item = &NdtCell> {
        self.cells.values().map(|g| &g.diagnostic)
    }
}

pub(super) fn key(q: XYZ<f64>) -> Result<[i64; 3], PointCloudError> {
    let coordinates = [q.x, q.y, q.z];
    if coordinates
        .iter()
        .any(|x| !x.is_finite() || x.abs() >= 4_503_599_627_370_496.)
    {
        return Err(PointCloudError::CoordinateRange);
    }
    Ok(coordinates.map(|x| x.floor() as i64))
}

fn gaussian(
    k: [i64; 3],
    points: &[XYZ<f64>],
    origin: XYZ<f64>,
    o: NdtTargetOptions,
) -> Result<Gaussian, PointCloudError> {
    let (mean, scale) = numerics::frame(points)?;
    let rows: Vec<_> = points
        .iter()
        .flat_map(|&p| {
            let q = (p - mean) / scale;
            [q.x, q.y, q.z]
        })
        .collect();
    let a =
        DenseMatrix::new(points.len(), 3, rows).map_err(|_| PointCloudError::NumericalFailure)?;
    let svd = numerics::decompose(&a)?;
    let lambda: Vec<_> = svd
        .singular_values()
        .iter()
        .map(|&s| (s * scale).powi(2) / (points.len() - 1) as f64)
        .collect();
    let largest = lambda.iter().copied().fold(0., f64::max);
    if largest <= 0. {
        return Err(PointCloudError::Degenerate);
    }
    let values: [f64; 3] =
        core::array::from_fn(|i| lambda[i].max(largest * o.covariance_floor_ratio));
    if values.iter().any(|x| !x.is_finite() || *x <= 0.) {
        return Err(PointCloudError::NumericalFailure);
    }
    let v = svd.right_vectors();
    let axes = core::array::from_fn::<_, 3, _>(|i| XYZ::new(v[(0, i)], v[(1, i)], v[(2, i)]));
    let rotation = Mat3::from_cols(axes[0], axes[1], axes[2]);
    let compose = |weights: [f64; 3]| {
        Mat3::from_cols(
            axes[0] * weights[0],
            axes[1] * weights[1],
            axes[2] * weights[2],
        ) * rotation.transpose()
    };
    let inverse = compose(values.map(|x| 1. / x));
    let covariance = compose(values.map(|x| x * o.resolution_m * o.resolution_m));
    let mean_m = origin + mean * o.resolution_m;
    if !numerics::finite(mean_m)
        || [
            covariance.x_axis.x,
            covariance.y_axis.y,
            covariance.z_axis.z,
        ]
        .iter()
        .any(|x| *x <= 0.)
        || [
            inverse.x_axis,
            inverse.y_axis,
            inverse.z_axis,
            covariance.x_axis,
            covariance.y_axis,
            covariance.z_axis,
        ]
        .into_iter()
        .any(|p| !numerics::finite(p))
    {
        return Err(PointCloudError::NumericalFailure);
    }
    Ok(Gaussian {
        mean,
        inverse,
        diagnostic: NdtCell {
            key: k,
            mean_m,
            covariance_m2: covariance,
            sample_count: points.len(),
        },
    })
}
