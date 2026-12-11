//! 原方向数据不变量与失败合同；合法serde输入保留原位模式，非法数据不生成NaN方向。
use rcmg_core::{XY, XYZ};
use rcmg_geometry::{Direction2, Direction3};

#[test]
fn constructors_reject_undefined_directions_and_cross_reports_parallel() {
    for bad in [0., f64::NAN, f64::INFINITY] {
        assert!(std::panic::catch_unwind(|| Direction2::new(bad, 0.)).is_err());
        assert!(std::panic::catch_unwind(|| Direction3::new(bad, 0., 0.)).is_err());
    }
    for scale in [f64::from_bits(1), 1e-200, 1., 1e200, f64::MAX] {
        assert_eq!(Direction2::from_vec(XY::new(scale, 0.)).as_vec(), XY::X);
        assert_eq!(
            Direction3::from_vec(XYZ::new(0., scale, 0.)).as_vec(),
            XYZ::Y
        );
    }
    assert!(
        Direction3::<f64>::x_axis()
            .cross(&Direction3::x_axis())
            .is_none()
    );
    assert_eq!(
        Direction3::<f64>::x_axis()
            .cross(&Direction3::y_axis())
            .unwrap()
            .as_vec(),
        XYZ::Z
    );
}

#[test]
fn repeated_rotations_preserve_the_unit_invariant() {
    let mut d = Direction2::new(1_f64, 0.);
    for _ in 0..10000 {
        d = d.rotate(0.001);
    }
    assert!((d.as_vec().length() - 1.).abs() < 8. * f64::EPSILON);
}

#[cfg(feature = "serde")]
mod wire {
    use super::*;
    use serde::{
        Deserialize,
        de::{
            DeserializeOwned, IntoDeserializer,
            value::{Error, MapDeserializer},
        },
    };
    fn read2<T>(v: [T; 2]) -> Result<Direction2<T>, Error>
    where
        T: rcmg_core::FloatScalar + DeserializeOwned + IntoDeserializer<'static, Error>,
    {
        let [x, y] = v;
        let inner = MapDeserializer::<_, Error>::new([("x", x), ("y", y)].into_iter());
        Direction2::deserialize(MapDeserializer::<_, Error>::new(
            [("inner", inner)].into_iter(),
        ))
    }
    fn read3<T>(v: [T; 3]) -> Result<Direction3<T>, Error>
    where
        T: rcmg_core::FloatScalar + DeserializeOwned + IntoDeserializer<'static, Error>,
    {
        let [x, y, z] = v;
        let inner = MapDeserializer::<_, Error>::new([("x", x), ("y", y), ("z", z)].into_iter());
        Direction3::deserialize(MapDeserializer::<_, Error>::new(
            [("inner", inner)].into_iter(),
        ))
    }
    #[test]
    fn unit_wire_is_validated_without_renormalizing_authored_bits() {
        let x = 1_f64 + 8. * f64::EPSILON;
        assert_eq!(read2([x, 0.]).unwrap().x().to_bits(), x.to_bits());
        assert_eq!(read3([x, 0., 0.]).unwrap().x().to_bits(), x.to_bits());
        let x = 1_f32 + 8. * f32::EPSILON;
        assert_eq!(read2([x, 0.]).unwrap().x().to_bits(), x.to_bits());
        assert_eq!(read3([x, 0., 0.]).unwrap().x().to_bits(), x.to_bits());
    }
    #[test]
    fn invalid_wire_does_not_create_a_false_unit_value() {
        for x in [0., 2., f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(read2([x, 0.]).is_err());
            assert!(read3([0., x, 0.]).is_err());
        }
        assert!(read2([2_f32, 0.]).is_err());
        assert!(read3([0_f32, 0., 0.]).is_err());
    }
}
