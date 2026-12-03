use alloc::{collections::BTreeMap, vec::Vec};

use rcmg_core::XYZ;
use rcmg_geometry::{AABB, Point3, Triangle3, projection::closest_point_on_triangle};
use rcmg_spatial::{
    AdaptiveBoundsIndex, AdaptiveBoundsOptions, AdaptivePointIndex, AdaptivePointOptions,
    SpatialOptimizationPriority, SpatialWorkloadProfile,
};

use super::{ClearanceResult, SpatialAnalysisError, mesh::MeshView};

/// 对三角网格表面执行确定性双向采样的间隙分析器。
pub struct ClearanceAnalysis {
    sample_density: usize,
}

/// 已完成网格校验并构建空间索引的间隙分析表面。
///
/// 同一装配组件参与多个组件对时应复用此对象，禁止为每个组件对重复建索引。
pub struct PreparedClearanceSurface<'a> {
    mesh: MeshView<'a>,
    points: AdaptivePointIndex<usize>,
    triangles: AdaptiveBoundsIndex<usize>,
    triangle_bounds: Vec<(usize, AABB)>,
}

impl PreparedClearanceSurface<'_> {
    /// 判断两个表面是否存在 AABB 距离不大于阈值的三角簇。
    pub fn may_be_within_distance(
        &self,
        other: &Self,
        maximum_distance: f32,
    ) -> Result<bool, SpatialAnalysisError> {
        if !maximum_distance.is_finite() || maximum_distance < 0.0 {
            return Err(SpatialAnalysisError::InvalidSearchDistance);
        }
        let (source, target) = if self.triangle_bounds.len() <= other.triangle_bounds.len() {
            (self, other)
        } else {
            (other, self)
        };
        let extent = XYZ::new(maximum_distance, maximum_distance, maximum_distance);
        for (_, bounds) in &source.triangle_bounds {
            let search = AABB::from_min_max(bounds.min - extent, bounds.max + extent);
            if !target.triangles.query_aabb(&search)?.is_empty() {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl ClearanceAnalysis {
    pub fn new(sample_density: usize) -> Self {
        Self { sample_density }
    }

    pub fn analyze(
        &self,
        mesh1_vertices: &[XYZ],
        mesh1_indices: &[u32],
        mesh2_vertices: &[XYZ],
        mesh2_indices: &[u32],
    ) -> Result<ClearanceResult, SpatialAnalysisError> {
        let mesh1 = self.prepare_surface(1, mesh1_vertices, mesh1_indices)?;
        let mesh2 = self.prepare_surface(2, mesh2_vertices, mesh2_indices)?;
        self.analyze_prepared(&mesh1, &mesh2)
    }

    /// 校验一个网格并构建可在多次组件对分析中复用的空间索引。
    pub fn prepare_surface<'a>(
        &self,
        mesh_id: u8,
        vertices: &'a [XYZ],
        indices: &'a [u32],
    ) -> Result<PreparedClearanceSurface<'a>, SpatialAnalysisError> {
        if self.sample_density == 0 {
            return Err(SpatialAnalysisError::InvalidSampleDensity);
        }
        let mesh = MeshView::validate(mesh_id, vertices, indices)?;
        if mesh.triangle_count() == 0 {
            return Err(SpatialAnalysisError::EmptySurface { mesh: mesh_id });
        }
        let point_entries = mesh.referenced_points();
        let point_profile = SpatialWorkloadProfile::static_points_nearest(
            point_entries.len(),
            SpatialOptimizationPriority::QueryQuality,
        );
        let points = AdaptivePointIndex::build(
            point_profile,
            point_entries,
            AdaptivePointOptions::default(),
        )?;
        let triangle_profile = SpatialWorkloadProfile::static_bounds_overlap(
            mesh.triangle_count(),
            SpatialOptimizationPriority::QueryQuality,
        );
        let triangle_bounds = mesh.triangle_bounds();
        let triangles = AdaptiveBoundsIndex::build(
            triangle_profile,
            triangle_bounds.clone(),
            AdaptiveBoundsOptions::default(),
        )?;
        Ok(PreparedClearanceSurface {
            mesh,
            points,
            triangles,
            triangle_bounds,
        })
    }

    /// 对两个已准备表面执行确定性双向间隙分析。
    pub fn analyze_prepared(
        &self,
        mesh1: &PreparedClearanceSurface<'_>,
        mesh2: &PreparedClearanceSurface<'_>,
    ) -> Result<ClearanceResult, SpatialAnalysisError> {
        if self.sample_density == 0 {
            return Err(SpatialAnalysisError::InvalidSampleDensity);
        }
        let mut accumulator = ClearanceAccumulator::default();
        self.analyze_direction(mesh1, mesh2, false, &mut accumulator)?;
        self.analyze_direction(mesh2, mesh1, true, &mut accumulator)?;
        Ok(accumulator.finish())
    }

    fn analyze_direction(
        &self,
        source: &PreparedClearanceSurface<'_>,
        target: &PreparedClearanceSurface<'_>,
        reverse_pair: bool,
        accumulator: &mut ClearanceAccumulator,
    ) -> Result<(), SpatialAnalysisError> {
        for triangle in 0..source.mesh.triangle_count() {
            let vertices = source.mesh.triangle(triangle);
            for sample in sample_triangle(vertices, self.sample_density) {
                let (target_point, distance) =
                    nearest_surface_point(sample, &target.mesh, &target.points, &target.triangles)?;
                let pair = if reverse_pair {
                    (target_point, sample)
                } else {
                    (sample, target_point)
                };
                accumulator.record(pair, distance);
            }
        }
        Ok(())
    }
}

fn nearest_surface_point(
    point: XYZ,
    mesh: &MeshView<'_>,
    points: &AdaptivePointIndex<usize>,
    triangles: &AdaptiveBoundsIndex<usize>,
) -> Result<(XYZ, f32), SpatialAnalysisError> {
    let nearest = points
        .query_nearest(point)?
        .ok_or(SpatialAnalysisError::InternalInvariant(
            "非空表面缺少最近顶点",
        ))?;
    let mut best_point = nearest.point;
    let mut best_squared = nearest.distance_squared;
    let radius = best_squared.sqrt();
    let extent = XYZ::new(radius, radius, radius);
    let search = AABB::from_min_max(point - extent, point + extent);
    for triangle in triangles.query_aabb(&search)? {
        let vertices = mesh.triangle(*triangle);
        let primitive = Triangle3::new(
            Point3::new(vertices[0].x, vertices[0].y, vertices[0].z),
            Point3::new(vertices[1].x, vertices[1].y, vertices[1].z),
            Point3::new(vertices[2].x, vertices[2].y, vertices[2].z),
        );
        let candidate = closest_point_on_triangle(point, &primitive);
        let delta = point - candidate;
        let squared = delta.x * delta.x + delta.y * delta.y + delta.z * delta.z;
        if squared < best_squared {
            best_squared = squared;
            best_point = candidate;
        }
    }
    Ok((best_point, best_squared.sqrt()))
}

fn sample_triangle(vertices: [XYZ; 3], count: usize) -> impl Iterator<Item = XYZ> {
    (0..count).map(move |sample| {
        let first = (sample as f32 + 0.5) / count as f32;
        let second = (sample as u32).reverse_bits() as f32 / u32::MAX as f32;
        let root = first.sqrt();
        vertices[0] * (1.0 - root)
            + vertices[1] * (root * (1.0 - second))
            + vertices[2] * (root * second)
    })
}

#[derive(Default)]
struct ClearanceAccumulator {
    minimum: Option<(f32, (XYZ, XYZ))>,
    histogram: BTreeMap<u32, usize>,
}

impl ClearanceAccumulator {
    fn record(&mut self, points: (XYZ, XYZ), distance: f32) {
        if self.minimum.is_none_or(|(current, _)| distance < current) {
            self.minimum = Some((distance, points));
        }
        let bucket = (distance * 10.0) as u32;
        *self.histogram.entry(bucket).or_insert(0) += 1;
    }

    fn finish(self) -> ClearanceResult {
        let (min_clearance, closest_points) = self
            .minimum
            .map_or((f32::INFINITY, None), |(distance, points)| {
                (distance, Some(points))
            });
        ClearanceResult {
            min_clearance,
            closest_points,
            clearance_histogram: self.histogram,
        }
    }
}
