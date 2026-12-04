//! 独立解析边界与非法输入验证；不借用后端或待测包围盒算法生成期望值。
use rcmg_core::{Quat, XYZ};
use rcmg_physics::{
    ColliderError, HeightfieldResolution, HeightfieldScale, PhysicsColliderDescriptor,
    PhysicsContactEvent, PhysicsContactState, PhysicsShape, RigidBodyDataError,
    RigidBodyDescriptor, RigidBodyId, RigidBodyType,
};
use std::sync::Arc;

fn mesh() -> PhysicsShape {
    PhysicsShape::TriMesh {
        vertices: vec![
            XYZ::new(-1., -2., 0.),
            XYZ::new(3., 1., 0.),
            XYZ::new(0., 4., 1.),
        ],
        triangles: vec![[0, 1, 2]],
    }
}

#[test]
fn primitive_and_mesh_bounds_are_meter_valued() {
    for (shape, min, max) in [
        (
            PhysicsShape::Sphere { radius_m: 2. },
            XYZ::splat(-2.),
            XYZ::splat(2.),
        ),
        (
            PhysicsShape::Box {
                half_extents_m: XYZ::new(1., 2., 3.),
            },
            XYZ::new(-1., -2., -3.),
            XYZ::new(1., 2., 3.),
        ),
        (
            PhysicsShape::Capsule {
                radius_m: 0.5,
                half_height_m: 1.5,
            },
            XYZ::new(-0.5, -2., -0.5),
            XYZ::new(0.5, 2., 0.5),
        ),
        (mesh(), XYZ::new(-1., -2., 0.), XYZ::new(3., 4., 1.)),
    ] {
        let bounds = shape.local_bounds().unwrap();
        assert_eq!((bounds.min, bounds.max), (min, max));
    }
}

#[test]
fn rectangular_heightfield_keeps_axes_height_units_and_shared_samples() {
    let samples: Arc<[f32]> = Arc::from([-1., 0., 2., 1., 3., 4.]);
    let shape = PhysicsShape::Heightfield {
        resolution: HeightfieldResolution {
            samples_x: 3,
            samples_z: 2,
        },
        heights: samples.clone(),
        scale: HeightfieldScale {
            span_x_m: 8.,
            height_scale_m: 2.,
            span_z_m: 4.,
        },
    };
    let bounds = shape.local_bounds().unwrap();
    assert_eq!(bounds.min, XYZ::new(-4., -2., -2.));
    assert_eq!(bounds.max, XYZ::new(4., 8., 2.));
    let PhysicsShape::Heightfield { heights, .. } = shape.clone() else {
        unreachable!()
    };
    assert!(Arc::ptr_eq(&samples, &heights));
    assert_eq!(samples.as_ref(), &[-1., 0., 2., 1., 3., 4.]);
}

#[test]
fn world_bounds_follow_quaternion_pose_and_reject_zero_rotation() {
    let shape = PhysicsShape::Box {
        half_extents_m: XYZ::new(1., 2., 3.),
    };
    let bounds = shape
        .world_bounds(
            XYZ::new(10., 0., 0.),
            Quat::from_rotation_z(core::f32::consts::FRAC_PI_2),
        )
        .unwrap();
    for (actual, expected) in [
        (bounds.min, XYZ::new(8., -1., -3.)),
        (bounds.max, XYZ::new(12., 1., 3.)),
    ] {
        assert!((actual - expected).length() < 1e-5);
    }
    assert_eq!(
        shape.world_bounds(XYZ::ZERO, Quat::from_xyzw(0., 0., 0., 0.)),
        Err(ColliderError::InvalidTransform)
    );
}

fn body() -> RigidBodyDescriptor {
    RigidBodyDescriptor {
        id: RigidBodyId(9),
        body_type: RigidBodyType::Dynamic,
        position_m: XYZ::ZERO,
        rotation: Quat::IDENTITY,
        linear_velocity_mps: XYZ::ZERO,
        angular_velocity_radps: XYZ::ZERO,
        mass_kg: 1.,
        gravity_scale: 1.,
        collider: PhysicsColliderDescriptor {
            shape: PhysicsShape::Sphere { radius_m: 1. },
            sensor: false,
            friction: 0.5,
            restitution: 0.1,
        },
    }
}

#[test]
fn body_contract_validates_units_rotation_static_surfaces_and_contact_identity() {
    let mut input = body();
    assert_eq!(input.validate(), Ok(()));
    input.rotation = Quat::from_xyzw(0., 0., 0., 2.);
    assert_eq!(input.validate(), Err(RigidBodyDataError::InvalidRotation));
    input = body();
    input.mass_kg = f32::NAN;
    assert_eq!(input.validate(), Err(RigidBodyDataError::InvalidMass));
    input = body();
    input.collider.shape = mesh();
    assert_eq!(
        input.validate(),
        Err(RigidBodyDataError::StaticSurfaceRequiresStaticBody)
    );
    input.body_type = RigidBodyType::Static;
    assert_eq!(input.validate(), Ok(()));
    let event = PhysicsContactEvent::new(
        RigidBodyId(9),
        RigidBodyId(2),
        PhysicsContactState::Started,
        true,
    );
    assert_eq!(
        (event.first, event.second),
        (RigidBodyId(2), RigidBodyId(9))
    );
    assert!(event.trigger);
}

#[test]
fn illegal_geometry_and_unrepresentable_derived_bounds_are_errors() {
    for radius_m in [0., -1., f32::NAN, f32::INFINITY] {
        assert!(PhysicsShape::Sphere { radius_m }.validate().is_err());
    }
    let bad = PhysicsShape::TriMesh {
        vertices: vec![XYZ::ZERO, XYZ::new(1., 0., 0.), XYZ::new(2., 0., 0.)],
        triangles: vec![[0, 1, 2]],
    };
    assert_eq!(bad.validate(), Err(ColliderError::InvalidTriangleMesh));
    // 输入尺寸均有限，但它们的和不可表示，不能返回成功的无限包围盒。
    assert!(
        PhysicsShape::Capsule {
            radius_m: f32::MAX,
            half_height_m: f32::MAX
        }
        .local_bounds()
        .is_err()
    );
}

#[test]
fn finite_thin_triangle_is_not_confused_with_exact_collinearity() {
    // 数值合法域压力输入，不是游戏场景尺度；普通f64差分会丢掉第三点的微小Y差值。
    let shape = PhysicsShape::TriMesh {
        vertices: vec![XYZ::new(1e30, 1e30, 0.), XYZ::ZERO, XYZ::new(0., 1e-30, 0.)],
        triangles: vec![[0, 1, 2]],
    };
    assert_eq!(shape.validate(), Ok(()));
}
