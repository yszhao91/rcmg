use rcmg_core::XYZ;
use rcmg_geometry::geodesy::{GeodesyError, GeodeticPosition, ReferenceEllipsoid};
fn point(lon: f64, lat: f64, h: f64) -> GeodeticPosition {
    GeodeticPosition {
        longitude_rad: lon.to_radians(),
        latitude_rad: lat.to_radians(),
        height_m: h,
    }
}
fn close(a: XYZ<f64>, b: XYZ<f64>, eps: f64) {
    assert!(
        (a.x - b.x)
            .abs()
            .max((a.y - b.y).abs())
            .max((a.z - b.z).abs())
            < eps,
        "{a:?} vs {b:?}"
    );
}

#[test]
fn proj_topocentric_example() {
    // PROJ 9.9.1 topocentric 文档样例，默认 GRS80，公布至 0.001 m。
    let earth = ReferenceEllipsoid::new(6378137., 6356752.314140356).unwrap();
    let origin = XYZ::new(3652755.3058, 319574.6799, 5201547.3536);
    let f = earth.enu_frame(earth.from_fixed(origin).unwrap()).unwrap();
    let q = XYZ::new(3771793.968, 140253.342, 5124304.349);
    close(
        f.to_local(q),
        XYZ::new(-189013.869, -128642.040, -4220.171),
        0.00051,
    );
}

#[test]
fn seam_poles_and_negative_heights_roundtrip() {
    for (a, b) in [
        (6378137., 6356752.314245179),
        (1737400., 1737400.),
        (5000000., 4000000.),
    ] {
        let model = ReferenceEllipsoid::new(a, b).unwrap();
        for lat in -90_i32..=90 {
            for lon in [-180., -120., -0.01, 0., 87., 179.999999, 180.] {
                for h in [-0.25 * b, -300., 0., 0.01, 400000., 35800000.] {
                    let p = point(lon, lat as f64, h);
                    let q = model.to_fixed(p).unwrap();
                    let t = model.from_fixed(q).unwrap();
                    assert!((t.height_m - h).abs() < 5e-8);
                    assert!((t.latitude_rad - p.latitude_rad).abs() < 2e-14);
                    if lat.abs() != 90 {
                        assert!((t.longitude_rad - p.longitude_rad).sin().abs() < 2e-14);
                    } else {
                        assert_eq!(t.longitude_rad, 0.);
                    }
                    close(q, model.to_fixed(t).unwrap(), 5e-8);
                }
            }
        }
        assert_eq!(
            model.to_fixed(point(180., 56., 1.)),
            model.to_fixed(point(-180., 56., 1.))
        );
        let pole = model.enu_frame(point(90., 90., 0.)).unwrap();
        let offset = XYZ::new(0.01, 0.003, -0.02);
        close(pole.to_local(pole.to_global(offset)), offset, 1e-9);
        close(pole.x_axis, XYZ::new(-1., 0., 0.), 1e-14);
    }
}

#[test]
fn refuse_undefined_or_out_of_domain_coordinates() {
    assert!(ReferenceEllipsoid::new(0., 0.).is_err());
    assert!(ReferenceEllipsoid::new(10., 11.).is_err());
    let moon = ReferenceEllipsoid::new(1737400., 1737400.).unwrap();
    assert_eq!(
        moon.from_fixed(XYZ::new(0., 0., 0.)),
        Err(GeodesyError::UndefinedNormal)
    );
    for p in [
        point(181., 0., 0.),
        point(0., 91., 0.),
        point(0., 0., -1e6),
        point(0., 0., f64::NAN),
    ] {
        assert!(moon.to_fixed(p).is_err());
    }
    assert!(moon.from_fixed(XYZ::new(f64::MAX, 0., 0.)).is_err());
}
