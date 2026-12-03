//! 后端名称必须对应实际存储，不能把相邻实现绑定成未交付算法。
use rcmg_spatial::{SpatialStructureMaturity, spatial_structure_descriptor};

#[test]
fn ordered_uniform_grid_is_not_registered_as_spatial_hash() {
    let grid = spatial_structure_descriptor("broad_phase.uniform_grid").unwrap();
    assert_eq!(grid.implementation_module, Some("uniform_grid"));
    assert_eq!(grid.maturity, SpatialStructureMaturity::Implemented);
    let hash = spatial_structure_descriptor("broad_phase.spatial_hash").unwrap();
    assert_eq!(hash.implementation_module, None);
    assert_eq!(hash.maturity, SpatialStructureMaturity::Planned);
}
