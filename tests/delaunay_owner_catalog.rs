//! 独立有限Owner登记不误抬高原认证/Voronoi规划条目。
#![cfg(feature = "algorithm")]
use rcmg_algo::structure_catalog::ALGORITHM_STRUCTURE_CATALOG;
use rcmg_core::{LeafBackendMaturity, LeafStructureBackend, StructureDimensionality};
#[test]
fn ordinary_delaunay_is_one_bounded_experimental_owner() {
    let boundary = rcmg::architecture::capability_boundary(
        rcmg::architecture::Capability::ProximitySubdivision,
    )
    .unwrap();
    assert_eq!(boundary.canonical_path, "algorithmic::generic::delaunay2");
    let graph =
        rcmg::algorithmic::generic::delaunay2::Delaunay2::from_points(&[], Default::default())
            .unwrap();
    let _: rcmg_algo::delaunay2::Delaunay2 = graph;
    let rows: Vec<_> = ALGORITHM_STRUCTURE_CATALOG
        .iter()
        .filter(|r| r.implementation_type == Some("rcmg_algo::delaunay2::Delaunay2"))
        .collect();
    assert_eq!(rows.len(), 1);
    let row = rows[0];
    assert_eq!(row.id, "proximity.delaunay2_f64");
    assert_eq!(row.maturity, LeafBackendMaturity::Experimental);
    assert_eq!(row.dimensionality(), StructureDimensionality::Two);
    let broad = ALGORITHM_STRUCTURE_CATALOG
        .iter()
        .find(|r| r.id == "proximity.certified_delaunay")
        .unwrap();
    assert_eq!(broad.maturity, LeafBackendMaturity::Planned);
    assert!(broad.implementation_type.is_none());
    rcmg::architecture::validate_rcmg_structure_catalogs().unwrap();
}
