use super::*;
use rcmg_core::XYZ;

#[test]
fn signed_zero_distance_ties_follow_input_order() {
    let ray = Ray3::new(XYZ::ZERO, XYZ::Z).unwrap();
    let targets = [
        RayTarget3::Plane {
            point: XYZ::ZERO,
            normal: XYZ::Z,
        },
        RayTarget3::Plane {
            point: XYZ::ZERO,
            normal: XYZ::new(0., 0., -1.),
        },
    ];
    let hits = ray_query(&ray, &targets, RayQueryLimits::default()).unwrap();
    assert_eq!(
        hits.iter().map(|h| h.distance).collect::<Vec<_>>(),
        [0., 0.]
    );
    assert_eq!(
        hits.iter().map(|h| h.target_index).collect::<Vec<_>>(),
        [0, 1]
    );
}

#[test]
fn normalized_direction_inside_exit_and_f64_translation_keep_source_indices() {
    let base = 1e12;
    let ray = Ray3::new(XYZ::new(base, 0., 0.), XYZ::new(0., 0., 7.)).unwrap();
    let targets = [
        RayTarget3::Aabb {
            min: XYZ::new(base - 1., -1., -2.),
            max: XYZ::new(base + 1., 1., 2.),
        },
        RayTarget3::Plane {
            point: XYZ::new(base, 0., 2.),
            normal: XYZ::Z,
        },
        RayTarget3::Sphere {
            center: XYZ::new(base, 0., 4.),
            radius: 0.25,
        },
    ];
    let hits = ray_query(&ray, &targets, RayQueryLimits::default()).unwrap();
    assert_eq!(
        hits.iter().map(|h| h.target_index).collect::<Vec<_>>(),
        [0, 1, 2]
    );
    assert_eq!(
        hits.iter().map(|h| h.distance).collect::<Vec<_>>(),
        [2., 2., 3.75]
    );
    assert_eq!(hits[2].point, XYZ::new(base, 0., 3.75));
}

#[test]
fn mixed_targets_return_nearest_hits_in_stable_order() {
    let ray = Ray3::new(XYZ::ZERO, XYZ::Z).unwrap();
    let targets = [
        RayTarget3::Aabb {
            min: XYZ::new(-1.0, -1.0, 8.0),
            max: XYZ::new(1.0, 1.0, 9.0),
        },
        RayTarget3::Sphere {
            center: XYZ::new(0.0, 0.0, 5.0),
            radius: 1.0,
        },
        RayTarget3::Plane {
            point: XYZ::new(0.0, 0.0, 4.0),
            normal: XYZ::Z,
        },
        RayTarget3::Triangle {
            a: XYZ::new(-1.0, -1.0, 6.0),
            b: XYZ::new(1.0, -1.0, 6.0),
            c: XYZ::new(0.0, 1.0, 6.0),
        },
    ];

    let hits = ray_query(&ray, &targets, RayQueryLimits::default()).unwrap();
    assert_eq!(
        hits.iter().map(|hit| hit.target_index).collect::<Vec<_>>(),
        [1, 2, 3, 0]
    );
    assert_eq!(
        hits.iter().map(|hit| hit.distance).collect::<Vec<_>>(),
        [4.0, 4.0, 6.0, 8.0]
    );
    assert_eq!(hits[0].kind, RayTargetKind::Sphere);
    assert!(hits[2].barycentric.is_some());
}

#[test]
fn invalid_targets_and_exceeded_budget_reject_the_whole_batch() {
    let ray = Ray3::new(XYZ::ZERO, XYZ::Z).unwrap();
    let targets = [
        RayTarget3::Sphere {
            center: XYZ::new(0.0, 0.0, 2.0),
            radius: 1.0,
        },
        RayTarget3::Aabb {
            min: XYZ::ONE,
            max: XYZ::splat(-1.0),
        },
    ];

    assert_eq!(
        ray_query(&ray, &targets, RayQueryLimits { max_targets: 1 }),
        Err(RayQueryError::Budget {
            requested: 2,
            maximum: 1,
        })
    );
    assert_eq!(
        ray_query(&ray, &targets, RayQueryLimits::default()),
        Err(RayQueryError::InvalidTarget {
            index: 1,
            source: RayError::InvalidBounds,
        })
    );
}
