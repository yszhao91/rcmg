//! 点采样保持历史合同，网格提取委托唯一公共内核。
use super::*;
#[cfg(test)]
mod tests;
use rcmg_mesh::{
    IndexedTriangleMesh,
    isosurface::{
        IsosurfaceError as Error, IsosurfaceLimits, IsosurfaceOptions, ScalarGrid, marching_cubes,
    },
};

impl OccupancyNetwork {
    /// 从占用概率生成共享顶点三角网格；每轴 resolution 个采样点，包含两端边界。
    ///
    /// 高占用侧为内侧，面朝低占用侧。空间单位沿 bounds 输入；经典 MC
    /// 不提供鞍点歧义的拓扑认证，不能用作精确 CAD 实体。
    pub fn extract_mesh(
        &self,
        bounds_min: XYZ<f32>,
        bounds_max: XYZ<f32>,
        resolution: usize,
        threshold: f32,
        limits: IsosurfaceLimits,
    ) -> Result<IndexedTriangleMesh, Error> {
        if resolution < 2 {
            return Err(Error::InvalidDimensions);
        }
        if !threshold.is_finite() {
            return Err(Error::NonFiniteValue);
        }
        let cells = (resolution - 1).checked_pow(3).ok_or(Error::Capacity)?;
        let count = resolution.checked_pow(3).ok_or(Error::Capacity)?;
        let cache = resolution
            .checked_mul(resolution)
            .and_then(|n| n.checked_mul(8))
            .ok_or(Error::Capacity)?;
        if cells > limits.max_cells || cache > limits.max_cache_entries {
            return Err(Error::Capacity);
        }
        let origin = [bounds_min.x, bounds_min.y, bounds_min.z].map(f64::from);
        let end = [bounds_max.x, bounds_max.y, bounds_max.z].map(f64::from);
        let mut spacing = [0.0; 3];
        for i in 0..3 {
            spacing[i] = (end[i] - origin[i]) / (resolution - 1) as f64;
            if !origin[i].is_finite() || !spacing[i].is_finite() || spacing[i] <= 0.0 {
                return Err(Error::InvalidCoordinates);
            }
        }
        let mut values = Vec::new();
        values
            .try_reserve_exact(count)
            .map_err(|_| Error::Allocation)?;
        for z in 0..resolution {
            for y in 0..resolution {
                for x in 0..resolution {
                    let cell = [x, y, z];
                    let p = core::array::from_fn::<_, 3, _>(|i| {
                        (origin[i] + cell[i] as f64 * spacing[i]) as f32
                    });
                    values.push(-self.query(XYZ::new(p[0], p[1], p[2])));
                }
            }
        }
        marching_cubes(
            ScalarGrid {
                dimensions: [resolution; 3],
                values: &values,
            },
            IsosurfaceOptions {
                iso_level: -threshold,
                origin,
                spacing,
                limits,
            },
        )
    }

    /// 返回阈值内的网格采样点；保留旧名，它不是等值面或 Marching Cubes。
    ///
    /// # 参数
    /// - `bounds_min`: 边界最小值
    /// - `bounds_max`: 边界最大值
    /// - `resolution`: 分辨率（每个维度的采样点数）
    /// - `threshold`: 占用阈值（默认 0.5）
    ///
    /// # 返回
    /// 满足阈值的采样点（不包含 bounds_max）；需要三角面使用 extract_mesh。
    pub fn extract_surface(
        &self,
        bounds_min: XYZ<f32>,
        bounds_max: XYZ<f32>,
        resolution: usize,
        threshold: f32,
    ) -> Vec<XYZ<f32>> {
        let mut surface_points = Vec::new();

        let step = (bounds_max - bounds_min) / (resolution as f32);

        for i in 0..resolution {
            for j in 0..resolution {
                for k in 0..resolution {
                    let p = bounds_min
                        + XYZ::new(i as f32 * step.x, j as f32 * step.y, k as f32 * step.z);

                    let occupancy = self.query(p);

                    if occupancy >= threshold {
                        surface_points.push(p);
                    }
                }
            }
        }

        surface_points
    }
}
