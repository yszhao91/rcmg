//! 从公开SDK核验总目录、唯一后端描述及二维距离语义，防止新Owner只登记在叶库。
#![cfg(all(feature = "geometry", feature = "algorithm"))]

use rcmg::algorithmic::spatial::{
    SegmentIndex2, SpatialQueryCapability, SpatialStructureView,
    ports_2d::NearestSegmentDistance2D, spatial_structure_descriptor,
};
use rcmg::geometry::primitives::{Point2, Segment2};

#[test]
fn segment_distance_backend_is_visible_from_the_integrated_owner_catalog() {
    rcmg::architecture::validate_rcmg_structure_catalogs().unwrap();
    let descriptor = spatial_structure_descriptor("bounds.segment_bvh_2d").unwrap();
    assert!(descriptor.supports(SpatialQueryCapability::Nearest, 2));
    assert!(!descriptor.supports(SpatialQueryCapability::BoundsOverlap, 2));
    assert!(!descriptor.supports(SpatialQueryCapability::Nearest, 3));
    let index = SegmentIndex2::new(
        vec![Segment2::new(
            Point2::new(1e8_f64, 0.),
            Point2::new(1e8_f64, 2.),
        )],
        Default::default(),
    )
    .unwrap();
    assert!(core::ptr::eq(index.spatial_structure(), descriptor));
    let x = 1e8_f64 + 0.0001;
    assert_eq!(
        index.nearest_distance_squared(Point2::new(x, 0.5)),
        Ok(Some((x - 1e8_f64).powi(2)))
    );
}
