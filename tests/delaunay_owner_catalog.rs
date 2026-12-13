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

#[test]
fn root_voronoi_is_the_same_owner_and_material_kernel() {
    use rcmg_core::XY;
    let graph = rcmg::algorithmic::generic::delaunay2::Delaunay2::from_points(
        &[(7, XY::new(0., 0.))],
        Default::default(),
    )
    .unwrap();
    let view = graph.voronoi();
    let dual: rcmg_algo::delaunay2::voronoi::VoronoiSnapshot = view.snapshot(100).unwrap();
    assert_eq!(dual.primal.source_ids, vec![7]);
    let domain = rcmg_geometry::Polygon2::new(vec![
        XY::new(-1., -1.),
        XY::new(1., -1.),
        XY::new(1., 1.),
        XY::new(-1., 1.),
    ]);
    let cell = view
        .cell(7)
        .unwrap()
        .clip_to_domain(&[domain], Default::default(), |_| true)
        .unwrap();
    assert!((cell.material.area_m2().unwrap() - 4.).abs() < 1e-10);
}
