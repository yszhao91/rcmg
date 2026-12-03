//! 分段矩形与真实全圆世界边界回归；坏域不靠近似包围盒冒充矩形。
use super::{TessellationOptions, XYZ, extrusion, segmented_rectangle};
use crate::{CurveGeometry, SurfaceGeometry};
use alloc::{vec, vec::Vec};

fn rectangle() -> Vec<[f32; 2]> {
    vec![
        [0., 0.],
        [1., 0.],
        [2., 0.],
        [3., 0.],
        [3., 1.],
        [2., 1.],
        [1., 1.],
        [0., 1.],
    ]
}
#[test]
fn exact_segmented_rectangle_accepts_both_windings_and_every_start_port() {
    let original = rectangle();
    for reverse in [false, true] {
        let mut points = original.clone();
        if reverse {
            points.reverse();
        }
        for _ in 0..points.len() {
            assert_eq!(
                segmented_rectangle::ranges(&points),
                Some(((0., 3.), (0., 1.)))
            );
            points.rotate_left(1);
        }
    }
}
#[test]
fn segmented_rectangle_rejects_jog_backtrack_duplicate_diagonal_and_multiple_turns() {
    let original = rectangle();
    let mut twice = original.clone();
    twice.extend_from_slice(&original);
    let mut duplicate = original.clone();
    duplicate.insert(1, original[0]);
    let mut jog = original.clone();
    jog[1][1] = f32::from_bits(1);
    let mut backtrack = original.clone();
    backtrack.swap(1, 2);
    let mut diagonal = original.clone();
    diagonal.remove(3);
    let mut nonfinite = original.clone();
    nonfinite[2][0] = f32::NAN;
    for points in [twice, duplicate, jog, backtrack, diagonal, nonfinite] {
        assert!(segmented_rectangle::ranges(&points).is_none());
    }
    assert!(segmented_rectangle::ranges(&[[0., 0.]; 8]).is_none());
}
#[test]
fn complete_circle_segmented_strip_keeps_all_native_ports_in_a_translated_yz_frame() {
    let tau = core::f32::consts::TAU;
    let profile = CurveGeometry::CircularArc {
        center: XYZ::new(10., 20., 30.),
        normal: XYZ::new(1., 0., 0.),
        reference_direction: XYZ::new(0., 1., 0.),
        radius: 1.,
        start_angle: 0.,
        end_angle: tau,
    };
    // 与真实generic erase首红相同的YZ Frame，另保斜向拉伸而非偷换直圆柱。
    let direction = XYZ::new(2., 0.25, 0.5);
    for count in [3, 4, 8, 12] {
        let mut ports = (0..=count)
            .map(|i| {
                if i == count {
                    tau
                } else {
                    tau * i as f32 / count as f32
                }
            })
            .collect::<Vec<_>>();
        let mut boundary = ports.iter().map(|&u| [u, 0.]).collect::<Vec<_>>();
        boundary.extend(ports.iter().rev().map(|&u| [u, 1.]));
        let ranges = segmented_rectangle::ranges(&boundary).unwrap();
        let triangles = extrusion::segmented_strip(
            &profile,
            direction,
            &boundary,
            ranges,
            TessellationOptions {
                chord_tolerance: 0.02,
                max_curve_depth: 12,
            },
        )
        .unwrap();
        assert!(triangles.len() > count * 2);
        assert!(triangles.iter().all(|triangle| {
            let [a, b, c] = *triangle;
            (b - a).cross(c - a).length() > 0.
        }));
        ports.pop();
        for u in ports {
            let base = super::super::curve::evaluate(&profile, u);
            for expected in [base, base + direction] {
                assert!(triangles.iter().flatten().any(|&actual| actual == expected));
            }
        }
        // 非矩形CurveExtrusion曲面资格仍借既有surface，不替换其native定义。
        let surface = SurfaceGeometry::CurveExtrusion {
            profile: profile.clone(),
            direction,
        };
        assert_eq!(
            super::offset::surface_point(&surface, [0., 0.]).unwrap(),
            super::super::curve::evaluate(&profile, 0.)
        );
    }
}
