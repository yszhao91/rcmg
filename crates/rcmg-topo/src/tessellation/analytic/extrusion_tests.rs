//! 原唯一解析入口的永久合同：节点角点不是整体直线，Line提升保逐位语义。

extern crate alloc;
use alloc::vec;
use rcmg_curve::NurbsCurve;

use super::{SurfaceGeometry, TessellationOptions, XYZ, rectangular_grid};
use crate::CurveGeometry;

fn c0_surface() -> SurfaceGeometry {
    SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Nurbs(NurbsCurve::new(
            vec![
                XYZ::new(0.0, 0.0, 0.0),
                XYZ::new(1.0, 0.0, 0.0),
                XYZ::new(1.0, 1.0, 0.0),
            ],
            vec![1.0; 3],
            vec![0.0, 0.0, f32::from_bits(0x3eaa_aaab), 1.0, 1.0],
            1,
        )),
        direction: XYZ::new(0.75, -1.0, 2.0),
    }
}

#[test]
fn c0_knot_extrusion_keeps_corner_with_zero_per_span_depth() {
    let surface = c0_surface();
    let direction = XYZ::new(0.75, -1.0, 2.0);
    for u_range in [(0.0_f32, 1.0_f32), (1.0, 0.0)] {
        for v_range in [(0.0_f32, 1.0_f32), (1.0, 0.0), (-0.25, 1.25)] {
            let mut profile = [
                XYZ::new(0.0, 0.0, 0.0),
                XYZ::new(1.0, 0.0, 0.0),
                XYZ::new(1.0, 1.0, 0.0),
            ];
            if u_range.0 > u_range.1 {
                profile.reverse();
            }
            let [a, b, c] = profile.map(|point| point + direction * v_range.0);
            let [d, e, f] = profile.map(|point| point + direction * v_range.1);
            let triangles = rectangular_grid(
                &surface,
                u_range,
                v_range,
                TessellationOptions {
                    chord_tolerance: 1.0e-4,
                    max_curve_depth: 0,
                },
            )
            .expect("两段各自仿射的母线必须保留C0角点，而非强迫一个全域均匀格");
            assert_eq!(
                triangles,
                vec![[a, b, e], [a, e, d], [b, c, f], [b, f, e]],
                "非整片仿射的拐角必须生成两组四边形"
            );
        }
    }
}

fn point(bits: [u32; 3]) -> XYZ<f32> {
    let [x, y, z] = bits.map(f32::from_bits);
    XYZ::new(x, y, z)
}

#[test]
fn line_strip_keeps_original_endpoint_lift_bits_and_degenerate_output() {
    let surface = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Line {
            start: point([1176256512, 3323740160, 981668463]),
            end: point([1176256517, 3323740153, 994352038]),
        },
        direction: point([994352038, 3148076810, 1097859072]),
    };
    // 独立Fraction oracle逐操作ties-even，先原evaluate，再direction*v，最后加。
    let [a, b, c, d] = [
        [1176256511, 3323740158, 3228560471],
        [1176256512, 3323740157, 3228559213],
        [1176256517, 3323740164, 1100350226],
        [1176256516, 3323740165, 1100350069],
    ]
    .map(point);
    let range = (f32::from_bits(0x3dcc_cccc), 0.25);
    for depth in [0, 8, 12, 16] {
        let options = TessellationOptions {
            chord_tolerance: 1.0e-4,
            max_curve_depth: depth,
        };
        assert_eq!(
            rectangular_grid(&surface, range, (-0.25, 1.25), options).unwrap(),
            vec![[a, b, c], [a, c, d]]
        );
        assert_eq!(
            rectangular_grid(&surface, (range.1, range.0), (-0.25, 1.25), options).unwrap(),
            vec![[b, a, d], [b, d, c]]
        );
        assert!(
            rectangular_grid(&surface, (0.25, 0.25), (0.0, 1.0), options)
                .unwrap()
                .is_empty()
        );
        assert!(
            rectangular_grid(&surface, range, (0.0, 0.0), options)
                .unwrap()
                .is_empty()
        );
    }
}
