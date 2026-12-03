//! 原内置后端适配从316行runtime机械拆叶；不改变既有查询/维护合同。
use super::*;
impl<I: Ord + Clone + 'static> AdaptiveBoundsBackendPort<I> for BuiltInBoundsBackend<I> {
    fn backend_id(&self) -> &'static str {
        match self {
            Self::Bvh(value)
                if value.tree().options().strategy == BvhBuildStrategy::LinearMorton =>
            {
                "bounds.lbvh"
            }
            Self::Bvh(_) => "bounds.bvh",
            Self::DynamicAabbTree(_) => "broad_phase.dynamic_aabb_tree",
            Self::PackedRTree(_) => "range.packed_rtree",
            Self::RStarTree(_) => "range.rstar_tree",
            Self::Octree(_) => "range.loose_octree",
            Self::UniformGrid(_) => "broad_phase.uniform_grid",
        }
    }
    fn spatial_structure(&self) -> &'static SpatialStructureDescriptor {
        spatial_structure_descriptor(self.backend_id())
            .expect("内建包围盒后端必须存在于唯一空间结构目录")
    }
    fn clone_box(&self) -> Box<dyn AdaptiveBoundsBackendPort<I>> {
        Box::new(self.clone())
    }
    fn rebuild(
        &self,
        plan: SpatialRuntimePlan,
        entries: &BTreeMap<I, AABB>,
        options: AdaptiveBoundsOptions,
    ) -> Result<Box<dyn AdaptiveBoundsBackendPort<I>>, AdaptiveBoundsError> {
        super::super::factory::build_bounds_backend(plan, entries, options)
    }
    fn query_aabb<'a>(&'a self, b: &AABB) -> Result<Vec<&'a I>, AdaptiveBoundsError> {
        match self {
            Self::Bvh(v) => Ok(v.query_intersections(b)),
            Self::Octree(v) => Ok(v.query_aabb(b)),
            Self::UniformGrid(v) => Ok(v.query_aabb(b)?),
            Self::DynamicAabbTree(v) => Ok(v.query_aabb(b)),
            Self::PackedRTree(v) => Ok(v.query_aabb(b)),
            Self::RStarTree(v) => Ok(v.query_aabb(b)),
        }
    }
    fn query_aabb_budgeted<'a>(
        &'a self,
        bounds: &AABB,
        budget: &mut crate::query_work::SpatialQueryBudget,
    ) -> Result<Vec<&'a I>, AdaptiveBoundsError> {
        match self {
            Self::Bvh(v) => v
                .query_intersections_budgeted(bounds, budget)
                .map_err(AdaptiveBoundsError::QueryWork),
            _ => Err(AdaptiveBoundsError::UnsupportedBackend(self.backend_id())),
        }
    }
    fn query_sphere<'a>(
        &'a self,
        entries: &'a BTreeMap<I, AABB>,
        c: XYZ<f32>,
        r: f32,
    ) -> Result<Vec<&'a I>, AdaptiveBoundsError> {
        match self {
            Self::Bvh(v) => {
                filter_sphere(v.query_intersections(&sphere_bounds(c, r)), entries, c, r)
            }
            Self::Octree(v) => Ok(v.query_sphere(c, r)),
            Self::UniformGrid(v) => Ok(v.query_sphere(c, r)?),
            Self::DynamicAabbTree(v) => {
                filter_sphere(v.query_aabb(&sphere_bounds(c, r)), entries, c, r)
            }
            Self::PackedRTree(v) => Ok(v.query_sphere(c, r)),
            Self::RStarTree(v) => Ok(v.query_sphere(c, r)),
        }
    }
    fn query_ray<'a>(
        &'a self,
        entries: &'a BTreeMap<I, AABB>,
        o: XYZ<f32>,
        d: XYZ<f32>,
        max: f32,
    ) -> Result<Vec<&'a I>, AdaptiveBoundsError> {
        match self {
            Self::Bvh(v) => Ok(v
                .query_ray(o, d)
                .into_iter()
                .filter(|id| entries.get(*id).is_some_and(|b| ray_hit(b, o, d, max)))
                .collect()),
            Self::Octree(v) => Ok(v.query_ray(o, d, max)),
            Self::UniformGrid(v) => Ok(v.query_ray(o, d, max)?),
            Self::DynamicAabbTree(v) => Ok(v.query_ray(o, d, max)),
            Self::PackedRTree(v) => Ok(v.query_ray(o, d, max)),
            Self::RStarTree(v) => Ok(v.query_ray(o, d, max)),
        }
    }
    fn insert(&mut self, id: &I, b: AABB) -> Result<BoundsBackendMutation, AdaptiveBoundsError> {
        match self {
            Self::Octree(v) => v.insert(id.clone(), b)?,
            Self::UniformGrid(v) => v.insert(id.clone(), b)?,
            Self::DynamicAabbTree(v) => v.insert(id.clone(), b)?,
            Self::RStarTree(v) => v.insert(id.clone(), b)?,
            Self::PackedRTree(_) | Self::Bvh(_) => {
                return Ok(BoundsBackendMutation::RebuildRequired);
            }
        }
        Ok(BoundsBackendMutation::Applied)
    }
    fn update(
        &mut self,
        id: &I,
        b: AABB,
        replacement: &BTreeMap<I, AABB>,
        strategy: SpatialUpdateStrategy,
    ) -> Result<BoundsBackendMutation, AdaptiveBoundsError> {
        match self {
            Self::Octree(v) => v.update(id, b)?,
            Self::UniformGrid(v) => v.update(id, b)?,
            Self::DynamicAabbTree(v) => {
                v.update(id, b)?;
            }
            Self::RStarTree(v) => v.update(id, b)?,
            Self::Bvh(v) if strategy == SpatialUpdateStrategy::RefitThenRebuild => v
                .refit(&replacement.values().copied().collect::<Vec<_>>())
                .map_err(|_| {
                    AdaptiveBoundsError::InternalInvariant("BVH 稳定 ID 顺序与包围盒顺序不一致")
                })?,
            Self::PackedRTree(_) | Self::Bvh(_) => {
                return Ok(BoundsBackendMutation::RebuildRequired);
            }
        }
        Ok(BoundsBackendMutation::Applied)
    }
    fn remove(&mut self, id: &I) -> Result<BoundsBackendMutation, AdaptiveBoundsError> {
        let removed = match self {
            Self::Octree(v) => v.remove(id),
            Self::UniformGrid(v) => v.remove(id),
            Self::DynamicAabbTree(v) => v.remove(id),
            Self::RStarTree(v) => v.remove(id),
            Self::PackedRTree(_) | Self::Bvh(_) => {
                return Ok(BoundsBackendMutation::RebuildRequired);
            }
        };
        removed.ok_or(AdaptiveBoundsError::InternalInvariant(
            "包围盒后端缺少已登记稳定 ID",
        ))?;
        Ok(BoundsBackendMutation::Applied)
    }
    fn clear(&mut self) -> Result<BoundsBackendMutation, AdaptiveBoundsError> {
        match self {
            Self::Octree(v) => v.clear(),
            Self::UniformGrid(v) => v.clear(),
            Self::DynamicAabbTree(v) => v.clear(),
            Self::RStarTree(v) => v.clear(),
            Self::PackedRTree(_) | Self::Bvh(_) => {
                return Ok(BoundsBackendMutation::RebuildRequired);
            }
        }
        Ok(BoundsBackendMutation::Applied)
    }
}

fn filter_sphere<'a, I: Ord>(
    candidates: Vec<&'a I>,
    entries: &'a BTreeMap<I, AABB>,
    c: XYZ<f32>,
    r: f32,
) -> Result<Vec<&'a I>, AdaptiveBoundsError> {
    Ok(candidates
        .into_iter()
        .filter(|id| {
            entries
                .get(*id)
                .is_some_and(|b| distance_squared(b, c) <= r * r)
        })
        .collect())
}
fn sphere_bounds(c: XYZ<f32>, r: f32) -> AABB {
    AABB::from_min_max(
        XYZ::new(c.x - r, c.y - r, c.z - r),
        XYZ::new(c.x + r, c.y + r, c.z + r),
    )
}
fn distance_squared(b: &AABB, p: XYZ<f32>) -> f32 {
    [
        (p.x, b.min.x, b.max.x),
        (p.y, b.min.y, b.max.y),
        (p.z, b.min.z, b.max.z),
    ]
    .into_iter()
    .map(|(v, lo, hi)| {
        let d = if v < lo {
            lo - v
        } else if v > hi {
            v - hi
        } else {
            0.0
        };
        d * d
    })
    .sum()
}
fn ray_hit(b: &AABB, o: XYZ<f32>, d: XYZ<f32>, max: f32) -> bool {
    let os = [o.x, o.y, o.z];
    let ds = [d.x, d.y, d.z];
    let mins = [b.min.x, b.min.y, b.min.z];
    let maxs = [b.max.x, b.max.y, b.max.z];
    let mut near = 0.0_f32;
    let mut far = max;
    for axis in 0..3 {
        if ds[axis].abs() <= f32::EPSILON {
            if os[axis] < mins[axis] || os[axis] > maxs[axis] {
                return false;
            }
            continue;
        }
        let inv = ds[axis].recip();
        let mut a = (mins[axis] - os[axis]) * inv;
        let mut z = (maxs[axis] - os[axis]) * inv;
        if a > z {
            core::mem::swap(&mut a, &mut z);
        }
        near = near.max(a);
        far = far.min(z);
        if near > far {
            return false;
        }
    }
    true
}
