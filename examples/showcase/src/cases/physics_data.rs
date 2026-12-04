//! 物理数据的原生/WASM消费者；只做输入投影和显示，不复制校验或范围算法。
use crate::model::{Output, array, xyz};
use rcmg_core::{Quat, XYZ};
use rcmg_physics::{
    HeightfieldResolution, HeightfieldScale, PhysicsColliderDescriptor, PhysicsShape,
    RigidBodyDescriptor, RigidBodyId, RigidBodyType,
};
use serde_json::{Value, json};

pub fn run(v: &Value) -> Result<Output, String> {
    let position = array(v, "position_m", 3)?;
    let rotation = array(v, "rotation_xyzw", 4)?;
    let shape = match v["kind"].as_str() {
        Some("box") => {
            let h = array(v, "half_extents_m", 3)?;
            PhysicsShape::Box {
                half_extents_m: XYZ::new(h[0], h[1], h[2]),
            }
        }
        Some("heightfield") => {
            let samples_x = crate::model::count(v, "samples_x", 2, 32)? as u32;
            let samples_z = crate::model::count(v, "samples_z", 2, 32)? as u32;
            let scale = array(v, "scale_m", 3)?;
            PhysicsShape::Heightfield {
                resolution: HeightfieldResolution {
                    samples_x,
                    samples_z,
                },
                heights: array(v, "heights", (samples_x * samples_z) as usize)?.into(),
                scale: HeightfieldScale {
                    span_x_m: scale[0],
                    height_scale_m: scale[1],
                    span_z_m: scale[2],
                },
            }
        }
        _ => return Err("kind must be box or heightfield".into()),
    };
    let body = RigidBodyDescriptor {
        id: RigidBodyId(u64::MAX),
        body_type: RigidBodyType::Static,
        position_m: XYZ::new(position[0], position[1], position[2]),
        rotation: Quat::from_xyzw(rotation[0], rotation[1], rotation[2], rotation[3]),
        linear_velocity_mps: XYZ::ZERO,
        angular_velocity_radps: XYZ::ZERO,
        mass_kg: 0.,
        gravity_scale: 1.,
        collider: PhysicsColliderDescriptor {
            shape,
            sensor: false,
            friction: 0.5,
            restitution: 0.,
        },
    };
    body.validate().map_err(|e| e.to_string())?;
    let local = body
        .collider
        .shape
        .local_bounds()
        .map_err(|e| e.to_string())?;
    let world = body
        .collider
        .shape
        .world_bounds(body.position_m, body.rotation)
        .map_err(|e| e.to_string())?;
    let mut lines = super::spatial::box_lines(local, "#9aa3ad");
    lines.extend(super::spatial::box_lines(world, "#148563"));
    Ok(Output::mesh(
        json!({"id":body.id.0.to_string(),"scalar":"f32","length_unit":"m",
        "local_bounds_m":{"min":xyz(local.min),"max":xyz(local.max)},
        "world_bounds_m":{"min":xyz(world.min),"max":xyz(world.max)},
        "contract":"static body validation; conservative AABB; no simulation step"}),
        vec![],
        lines,
    ))
}
