//! 整片仿射能力、真实资源反例与非仿射负控制。

use alloc::vec;
use rcmg_surface::{PlaneSurface, RuledSurface};

use super::{
    SurfaceGeometry, TessellationOptions, XYZ, grid_steps, is_affine_patch, offset,
    rectangular_grid,
};
use crate::CurveGeometry;

fn point(bits: [u32; 3]) -> XYZ<f32> {
    let [x, y, z] = bits.map(f32::from_bits);
    XYZ::new(x, y, z)
}

fn observed_affine_surface() -> SurfaceGeometry {
    // Root 原 sample2/face1/transformed；来自原 Debug 的可往返 f32，独立oracle逐位核对。
    SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Line {
            start: point([3_323_550_864, 3_312_943_635, 1_132_575_750]),
            end: point([3_323_462_902, 3_313_088_872, 1_131_305_932]),
        },
        direction: point([1_095_976_279, 1_102_706_885, 1_097_527_867]),
    }
}

#[test]
fn observed_line_extrusion_uses_two_original_corner_triangles() {
    let surface = observed_affine_surface();
    for depth in [1, 4, 16] {
        for u_range in [(0.0, 1.0), (1.0, 0.0)] {
            let v_range = (-0.25, 1.25);
            let options = TessellationOptions {
                chord_tolerance: 1.0e-4,
                max_curve_depth: depth,
            };
            // 先检查选择，回归时不得在测试中申请原33554432个三角形。
            assert_eq!(
                grid_steps(&surface, u_range, v_range, options).unwrap(),
                [1, 1]
            );
            let corners = [
                offset::surface_point(&surface, [u_range.0, v_range.0]).unwrap(),
                offset::surface_point(&surface, [u_range.1, v_range.0]).unwrap(),
                offset::surface_point(&surface, [u_range.1, v_range.1]).unwrap(),
                offset::surface_point(&surface, [u_range.0, v_range.1]).unwrap(),
            ];
            assert_eq!(
                rectangular_grid(&surface, u_range, v_range, options).unwrap(),
                vec![
                    [corners[0], corners[1], corners[2]],
                    [corners[0], corners[2], corners[3]],
                ]
            );
        }
    }
    let options = TessellationOptions {
        chord_tolerance: 1.0e-4,
        max_curve_depth: 16,
    };
    assert_eq!(
        grid_steps(&surface, (0.0, 1.0), (0.0, 1.0), options).unwrap(),
        [1, 1]
    );
}

#[test]
fn arc_profile_keeps_original_non_affine_refinement() {
    let surface = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Arc {
            center: XYZ::new(0.0, 0.0, 0.0),
            radius: 2.0,
            start_angle: 0.0,
            end_angle: core::f32::consts::FRAC_PI_2,
        },
        direction: XYZ::new(0.0, 0.0, 3.0),
    };
    assert!(!is_affine_patch(&surface));
    let options = TessellationOptions {
        chord_tolerance: 1.0e-4,
        max_curve_depth: 16,
    };
    let u = (0.0, core::f32::consts::FRAC_PI_2);
    let steps = grid_steps(&surface, u, (0.0, 1.0), options).unwrap();
    assert!(steps[0] > 1, "圆弧母线不能因v仿射而丢掉u曲率");
}

#[test]
fn ruled_mixed_term_is_not_a_certified_affine_patch() {
    // S(u,v)=(u,v,uv)：两个参数轴各自线性，仍含混合项，四角非共面。
    let surface = SurfaceGeometry::Ruled(RuledSurface::new(
        vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
        vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 1.0)],
    ));
    assert!(!is_affine_patch(&surface));
    assert!(is_affine_patch(&SurfaceGeometry::Plane(PlaneSurface::xy())));
}

#[test]
fn affine_shortcut_preserves_original_degenerate_and_nonfinite_rejection() {
    let options = TessellationOptions {
        chord_tolerance: 1.0e-4,
        max_curve_depth: 16,
    };
    for end in [XYZ::new(1.0, 0.0, 0.0), XYZ::new(f32::NAN, 0.0, 0.0)] {
        let surface = SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::Line {
                start: XYZ::new(0.0, 0.0, 0.0),
                end,
            },
            direction: XYZ::new(1.0, 0.0, 0.0),
        };
        assert_eq!(
            grid_steps(&surface, (0.0, 1.0), (0.0, 1.0), options).unwrap(),
            [1, 1]
        );
        let triangles = rectangular_grid(&surface, (0.0, 1.0), (0.0, 1.0), options).unwrap();
        assert!(super::super::quality::clean(triangles).is_err());
    }
}
