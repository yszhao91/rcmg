//! 与独立有理数 oracle 固定案例核对，验证原 public kernel，不替代谓词本身。
use rcmg_geometry::{PredicateError, SignedWinding, WindingError, winding_number};

const SQUARE: [[f64; 2]; 4] = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];

#[test]
fn signed_winding_preserves_raw_half_open_boundary_and_reversal() {
    for (point, count, boundary) in [
        ([5.0, 5.0], 1, false),
        ([11.0, 5.0], 0, false),
        ([0.0, 5.0], 1, true),
        ([10.0, 5.0], 0, true),
        ([5.0, 0.0], 1, true),
        ([5.0, 10.0], 0, true),
        ([0.0, 0.0], 1, true),
        ([10.0, 10.0], 0, true),
    ] {
        let result = winding_number(point, SQUARE).expect("有理数 oracle 的普通范围");
        assert_eq!(result, SignedWinding { count, boundary });
        let reversed = winding_number(point, SQUARE.into_iter().rev()).expect("反向");
        assert_eq!(reversed.count, -count);
        assert_eq!(reversed.boundary, boundary);
    }
}

#[test]
fn signed_winding_counts_self_crossing_and_combines_opposite_holes() {
    let star = [
        [250.0, 75.0],
        [323.0, 301.0],
        [131.0, 161.0],
        [369.0, 161.0],
        [177.0, 301.0],
    ];
    assert_eq!(
        winding_number([250.0, 188.0], star)
            .expect("W3C 星形深处")
            .count,
        2
    );
    let outer = winding_number([5.0, 5.0], SQUARE).unwrap();
    let inner = [[3.0, 3.0], [3.0, 7.0], [7.0, 7.0], [7.0, 3.0]];
    let hole = winding_number([5.0, 5.0], inner).unwrap();
    assert_eq!(outer.checked_add(hole).unwrap(), SignedWinding::default());
    let same = winding_number([5.0, 5.0], inner.into_iter().rev()).unwrap();
    assert_eq!(outer.checked_add(same).unwrap().count, 2);
}

#[test]
fn signed_winding_ignores_repeated_points_but_preserves_real_segment_boundary() {
    assert_eq!(
        winding_number([0.0, 0.0], []).unwrap(),
        SignedWinding::default()
    );
    assert_eq!(
        winding_number([0.0, 0.0], [[0.0, 0.0]]).unwrap(),
        SignedWinding::default()
    );
    assert_eq!(
        winding_number([0.0, 0.0], [[0.0, 0.0]; 4]).unwrap(),
        SignedWinding::default()
    );
    assert_eq!(
        winding_number([5.0, 0.0], [[0.0, 0.0], [10.0, 0.0]]).unwrap(),
        SignedWinding {
            count: 0,
            boundary: true
        }
    );
    let repeated = SQUARE.into_iter().flat_map(|p| [p, p]);
    assert_eq!(winding_number([5.0, 5.0], repeated).unwrap().count, 1);
}

#[test]
fn signed_winding_never_wraps_or_silently_accepts_nonfinite_or_rejected_range() {
    for point in [[f64::NAN, 0.0], [0.0, f64::INFINITY]] {
        assert_eq!(
            winding_number(point, []),
            Err(WindingError::Predicate(PredicateError::NonFiniteInput))
        );
    }
    assert_eq!(
        winding_number([0.0, 0.0], [[0.0, 0.0], [f64::INFINITY, 0.0]]),
        Err(WindingError::Predicate(PredicateError::NonFiniteInput))
    );
    assert_eq!(
        SignedWinding {
            count: i64::MAX,
            boundary: false
        }
        .checked_add(SignedWinding {
            count: 1,
            boundary: true
        }),
        Err(WindingError::CountOverflow)
    );
    assert_eq!(
        SignedWinding {
            count: i64::MIN,
            boundary: false
        }
        .checked_add(SignedWinding {
            count: -1,
            boundary: false
        }),
        Err(WindingError::CountOverflow)
    );
    let extreme = [
        [0.0, 0.0],
        [f64::from_bits(0x7fe0000000000000), 0.0],
        [0.0, f64::from_bits(0x0010000000000000)],
    ];
    assert!(
        matches!(
            winding_number([0.0, 0.0], extreme),
            Err(WindingError::Predicate(_))
        ),
        "有限但不受保证的原f64动态范围必须显式拒绝"
    );
}

#[test]
fn signed_winding_accepts_f32_extreme_points_without_float_downcast() {
    let maximum = f32::MAX as f64;
    let minimum = f32::from_bits(1) as f64;
    let result = winding_number([0.0, 0.0], [[0.0, 0.0], [maximum, 0.0], [0.0, minimum]])
        .expect("唯一二维谓词的degree域必须支持完整有限f32提升，不借全f64假设");
    assert!(result.boundary);
}

#[test]
fn polygon_raw_boundary_compatibility_uses_same_kernel_and_checked_error() {
    use rcmg_core::XY;
    let polygon = rcmg_geometry::Polygon2::rectangle(XY::new(0.0, 0.0), XY::new(10.0, 10.0));
    for (point, inside) in [
        ([0.0, 5.0], true),
        ([10.0, 5.0], false),
        ([5.0, 0.0], true),
        ([5.0, 10.0], false),
    ] {
        assert_eq!(polygon.contains(XY::new(point[0], point[1])), inside);
        assert_eq!(
            polygon.contains_checked(XY::new(point[0], point[1])),
            Ok(inside)
        );
    }
    assert!(polygon.contains_checked(XY::new(f32::NAN, 0.0)).is_err());
    assert!(!polygon.contains(XY::new(f32::NAN, 0.0)));
}
