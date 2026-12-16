use core::f64::consts::{FRAC_PI_2, PI};
use rcmg_geometry::geodesy::{GeodeticPosition, ReferenceEllipsoid};
use rcmg_spatial::tile_hierarchy::*;

#[test]
fn seam_pole_and_deep_shared_edges() {
    for level in 0..=30 {
        let n = 1u32 << level;
        assert_eq!(
            GeographicTile::locate(level, -PI, 0.).unwrap(),
            GeographicTile::locate(level, PI, 0.).unwrap()
        );
        assert_eq!(
            GeographicTile::locate(level, PI.next_down(), 0.)
                .unwrap()
                .key(),
            [level, n * 2 - 1, n / 2]
        );
        assert_eq!(
            GeographicTile::locate(level, 1., FRAC_PI_2).unwrap().key(),
            [level, 0, n - 1]
        );
        assert_eq!(
            GeographicTile::locate(level, 1., -FRAC_PI_2).unwrap().key(),
            [level, 0, 0]
        );
        assert_eq!(
            GeographicTile::locate(level, -f64::MIN_POSITIVE, 0.)
                .unwrap()
                .key()[1],
            n - 1
        );
        let a = GeographicTile::new(level, n, n - 1).unwrap();
        let [w, s, e, north] = a.bounds_rad();
        assert_eq!(
            GeographicTile::locate(level, w, (s + north) / 2.).unwrap(),
            a
        );
        if level < 30 {
            let last = GeographicTile::new(level + 1, n * 2 + 1, n * 2 - 1).unwrap();
            assert_eq!(last.bounds_rad()[2..], [e, north]);
        }
    }
    assert!(GeographicTile::locate(31, 0., 0.).is_err());
    assert!(GeographicTile::locate(1, 0., f64::NAN).is_err());
}

#[test]
fn curved_patch_encloses_surface_and_height_limits() {
    for body in [
        ReferenceEllipsoid::new(1737400., 1737400.).unwrap(),
        ReferenceEllipsoid::new(6378137., 6356752.314245).unwrap(),
    ] {
        for (l, x, y) in [(0, 0, 0), (4, 31, 15), (21, 1, 1), (30, 100000, 1000000)] {
            let root = GeographicTile::new(l, x, y).unwrap();
            let errors = &[20., 10., 5.][..(31 - l as usize).min(3)];
            let (tree, keys) = root.hierarchy(body, [-600., 1300.], errors).unwrap();
            assert_eq!(keys.len(), tree.nodes().len());
            for (key, node) in keys.iter().zip(tree.nodes()) {
                let [w, s, e, n] = key.bounds_rad();
                for i in 0..=4 {
                    for j in 0..=4 {
                        for h in [-600., 0., 1300.] {
                            let q = body
                                .to_fixed(GeodeticPosition {
                                    longitude_rad: w + (e - w) * i as f64 / 4.,
                                    latitude_rad: s + (n - s) * j as f64 / 4.,
                                    height_m: h,
                                })
                                .unwrap();
                            let [x, y, z] = node.center;
                            assert!((q.x - x).hypot(q.y - y).hypot(q.z - z) <= node.radius);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn fallback_counter_only_counts_final_cut() {
    let body = ReferenceEllipsoid::new(1737400., 1737400.).unwrap();
    let root = GeographicTile::new(9, 1023, 255).unwrap();
    for bad in [&[][..], &[1., 2.], &[1.; 9], &[f64::NAN]] {
        assert!(root.hierarchy(body, [0., 0.], bad).is_err());
    }
    let (tree, _) = root.hierarchy(body, [-5., 10.], &[100., 50., 0.]).unwrap();
    let view = TileView {
        position: [0.; 3],
        projection: TileProjection::Orthographic {
            vertical_size: 1000.,
        },
        height_pixels: 1000,
        maximum_error_pixels: 1.,
    };
    let res = tree
        .select(
            &[view],
            Default::default(),
            |i| i == 0 || i == 1,
            |_, _| true,
        )
        .unwrap();
    assert_eq!(res.selected, [0]);
    assert_eq!(res.coarse_tiles, 1);
    assert!(res.complete);
}
