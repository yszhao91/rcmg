//! 共享边参数域上的认证 p-curve 迁移。

use rcmg_topo::{PCurveError, ParametricCurve2D};

/// 将来源面的 p-curve 迁移到缝合后共享边的权威参数域。
///
/// 能保持解析类型时底层返回解析曲线；任意非单位角度缩放等无法保持解析类型的
/// 情况，统一降为携带最大偏差证书的自适应参数折线。
pub(super) fn migrate_to_shared_edge_domain(
    curve: &ParametricCurve2D,
    source_range: (f32, f32),
    target_range: (f32, f32),
    same_direction: bool,
    tolerance: f32,
) -> Result<ParametricCurve2D, PCurveError> {
    let source_start = if same_direction {
        source_range.0
    } else {
        source_range.1
    };
    let source_end = if same_direction {
        source_range.1
    } else {
        source_range.0
    };
    curve.piecewise_reparameterized(
        &[(target_range.0, source_start), (target_range.1, source_end)],
        tolerance,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_quantized_micro_arc_with_non_unit_scale() {
        let source = ParametricCurve2D::CircularArc {
            center: [0.0, 0.0],
            radius: 2.0,
        };
        let source_range = (-0.047_548_86, -0.047_547_914);
        let target_range = (6.274_11, 6.274_111);

        let migrated =
            migrate_to_shared_edge_domain(&source, source_range, target_range, true, 1.0e-5)
                .expect("量化后的微圆弧应迁移为带证书的 p-curve");

        assert!(matches!(
            migrated,
            ParametricCurve2D::AdaptivePolyline { .. }
        ));
        for (target, expected_source) in [
            (target_range.0, source_range.0),
            (target_range.1, source_range.1),
        ] {
            let actual = migrated.evaluate(target).expect("结果参数应可求值");
            let expected = source.evaluate(expected_source).expect("来源参数应可求值");
            assert!(distance(actual, expected) <= 1.0e-5);
        }
    }

    #[test]
    fn tiny_line_ratio_migration_keeps_line_and_exact_endpoint_identity() {
        // source参数跨度2^-26、target跨度1；UV轨迹跨度1，不是微小空间线。
        let span = f32::from_bits(101_u32 << 23);
        let source = ParametricCurve2D::Line {
            origin: [3.0, -2.0],
            direction: [67_108_864.0, -33_554_432.0],
        };
        let before = source.clone();
        for same_direction in [true, false] {
            let migrated = migrate_to_shared_edge_domain(
                &source,
                (0.0, span),
                (0.0, 1.0),
                same_direction,
                1.0e-5,
            )
            .unwrap();
            let expected = if same_direction {
                [[3.0_f32, -2.0], [4.0, -2.5]]
            } else {
                [[4.0_f32, -2.5], [3.0, -2.0]]
            };
            assert!(matches!(migrated, ParametricCurve2D::Line { .. }));
            for (index, parameter) in [0.0, 1.0].into_iter().enumerate() {
                assert_eq!(
                    migrated.evaluate(parameter).unwrap().map(f32::to_bits),
                    expected[index].map(f32::to_bits),
                );
            }
            let midpoint = migrated.evaluate(0.5).unwrap();
            assert_eq!(
                midpoint.map(f32::to_bits),
                [3.5_f32, -2.25].map(f32::to_bits)
            );
        }
        assert_eq!(source, before);
    }

    fn distance(first: [f32; 2], second: [f32; 2]) -> f32 {
        let x = first[0] - second[0];
        let y = first[1] - second[1];
        (x * x + y * y).sqrt()
    }
}
