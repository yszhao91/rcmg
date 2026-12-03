//! 唯一公共Spatial索引的数据投影；AABB只授权候选查询，不授权touched或身份。
use super::*;
use crate::constraints::ParametricCurve;
use rcmg_geometry::AABB;
use rcmg_spatial::{
    AdaptiveBoundsIndex, AdaptiveBoundsOptions, SpatialOptimizationPriority, SpatialWorkloadProfile,
};
use rcmg_topo::planar_arrangement::PlanarCurveInput;

pub(super) fn index(
    inputs: &[PlanarCurveInput<usize, ParametricCurve>],
) -> Result<AdaptiveBoundsIndex<usize>, Error> {
    let entries = inputs
        .iter()
        .map(|input| {
            let ParametricCurve::Line { start, end } = &input.curve else {
                return Err(Error::UnsupportedIntersection);
            };
            if start.z != 0. || end.z != 0. {
                return Err(Error::UncertifiedJunction);
            }
            // 当前Line域[0,1]；原有限端点AABB保守覆盖所有真实事件，不从RN碎片猜界。
            Ok((input.source_id, AABB::from_points(&[*start, *end])))
        })
        .collect::<Result<Vec<_>, Error>>()?;
    AdaptiveBoundsIndex::build(
        SpatialWorkloadProfile::static_bounds_pairs(
            entries.len(),
            SpatialOptimizationPriority::QueryQuality,
        ),
        entries,
        AdaptiveBoundsOptions::default(),
    )
    .map_err(|_| Error::RegionClassification("catalog.bounds: 公共空间索引构造失败"))
}
