//! 原能力接口对自适应后端的转发；不增加算法或独立状态。
use super::*;
impl<I: Ord + Clone + 'static> SpatialIndexView for AdaptiveBoundsIndex<I> {
    fn spatial_runtime_plan(&self) -> SpatialRuntimePlan {
        self.plan()
    }
}

impl<I: Ord + Clone + 'static> SpatialStructureView for AdaptiveBoundsIndex<I> {
    fn spatial_structure(&self) -> &'static SpatialStructureDescriptor {
        self.backend.spatial_structure()
    }
}

impl<I: Ord + Clone + 'static> BoundsQueryIndex<I> for AdaptiveBoundsIndex<I> {
    type Error = AdaptiveBoundsError;

    fn query_bounds(&self, bounds: &AABB) -> Result<Vec<&I>, Self::Error> {
        self.query_aabb(bounds)
    }

    fn query_sphere_ids(&self, center: XYZ<f32>, radius: f32) -> Result<Vec<&I>, Self::Error> {
        self.query_sphere(center, radius)
    }

    fn query_ray_ids(
        &self,
        origin: XYZ<f32>,
        direction: XYZ<f32>,
        max_distance: f32,
    ) -> Result<Vec<&I>, Self::Error> {
        self.query_ray(origin, direction, max_distance)
    }

    fn query_volume_ids(&self, volume: &ConvexVolume) -> Result<Vec<&I>, Self::Error> {
        self.query_convex_volume(volume)
    }
}

impl<I: Ord + Clone + 'static> SpatialIndexView for AdaptivePointIndex<I> {
    fn spatial_runtime_plan(&self) -> SpatialRuntimePlan {
        self.plan()
    }
}

impl<I: Ord + Clone + 'static> SpatialStructureView for AdaptivePointIndex<I> {
    fn spatial_structure(&self) -> &'static SpatialStructureDescriptor {
        self.backend.spatial_structure()
    }
}

impl<I: Ord + Clone + 'static> PointQueryIndex<I> for AdaptivePointIndex<I> {
    type Error = AdaptivePointError;

    fn nearest_point(&self, target: XYZ<f32>) -> Result<Option<PointQueryHit<'_, I>>, Self::Error> {
        self.query_nearest(target)
    }

    fn nearest_points(
        &self,
        target: XYZ<f32>,
        count: usize,
    ) -> Result<Vec<PointQueryHit<'_, I>>, Self::Error> {
        self.query_k_nearest(target, count)
    }

    fn points_in_radius(
        &self,
        target: XYZ<f32>,
        radius: f32,
    ) -> Result<Vec<PointQueryHit<'_, I>>, Self::Error> {
        self.query_radius(target, radius)
    }

    fn points_in_range(
        &self,
        minimum: XYZ<f32>,
        maximum: XYZ<f32>,
    ) -> Result<Vec<PointEntryRef<'_, I>>, Self::Error> {
        self.query_range(minimum, maximum)
    }
}

impl<P: PlanePartitionPrimitive<T>, T: FloatScalar> SpatialIndexView
    for AdaptivePartitionIndex<P, T>
{
    fn spatial_runtime_plan(&self) -> SpatialRuntimePlan {
        self.plan().into()
    }
}

impl<P: PlanePartitionPrimitive<T>, T: FloatScalar> SpatialStructureView
    for AdaptivePartitionIndex<P, T>
{
    fn spatial_structure(&self) -> &'static SpatialStructureDescriptor {
        spatial_structure_descriptor(self.plan().kind.catalog_id())
            .expect("自适应空间分割后端必须登记空间结构目录")
    }
}

impl<P: PlanePartitionPrimitive<T>, T: FloatScalar> PartitionQueryIndex<P, T>
    for AdaptivePartitionIndex<P, T>
{
    fn classify_point(&self, point: XYZ<T>) -> Result<PlaneRelation, crate::PlaneBspBuildError> {
        AdaptivePartitionIndex::classify_point(self, point)
    }

    fn classify_primitive(
        &self,
        primitive: &P,
    ) -> Result<PlaneRelation, crate::PlaneBspBuildError> {
        AdaptivePartitionIndex::classify_primitive(self, primitive)
    }
}
