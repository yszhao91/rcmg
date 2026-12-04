use rcmg_core::XYZ;

use super::{RigidBodyDataError, RigidBodyDescriptor, RigidBodyType};

impl RigidBodyDescriptor {
    /// 验证刚体输入合同，不分配后端对象或修改调用者数据。
    pub fn validate(&self) -> Result<(), RigidBodyDataError> {
        if !finite_xyz(self.position_m) {
            return Err(RigidBodyDataError::InvalidPosition);
        }
        let rotation = self.rotation;
        let rotation_length_squared = rotation.length_squared();
        if ![rotation.x, rotation.y, rotation.z, rotation.w]
            .into_iter()
            .all(f32::is_finite)
            || !rotation_length_squared.is_finite()
            || rotation_length_squared <= f32::MIN_POSITIVE
            || (rotation_length_squared - 1.0).abs() > 1.0e-4
        {
            return Err(RigidBodyDataError::InvalidRotation);
        }
        if !finite_xyz(self.linear_velocity_mps) || !finite_xyz(self.angular_velocity_radps) {
            return Err(RigidBodyDataError::InvalidVelocity);
        }
        if !self.mass_kg.is_finite() || self.mass_kg < 0.0 {
            return Err(RigidBodyDataError::InvalidMass);
        }
        if !self.gravity_scale.is_finite() || self.gravity_scale < 0.0 {
            return Err(RigidBodyDataError::InvalidGravityScale);
        }
        self.collider
            .validate()
            .map_err(RigidBodyDataError::Collider)?;
        if self.collider.shape.is_static_surface() && self.body_type != RigidBodyType::Static {
            return Err(RigidBodyDataError::StaticSurfaceRequiresStaticBody);
        }
        Ok(())
    }
}

fn finite_xyz(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
