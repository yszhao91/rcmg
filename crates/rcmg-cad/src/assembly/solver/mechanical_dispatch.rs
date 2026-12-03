//! 机械配合类型分派。

use super::*;

impl AssemblySolver {
    /// 求解机械配合
    pub(super) fn solve_mechanical_mate(
        &self,
        assembly: &mut Assembly,
        mate: &MateConstraint,
        mechanical_mate: &MechanicalMate,
    ) -> AssemblyResult<f32> {
        // 从 entities 数组获取组件和实体
        if mate.entities.len() < 2 {
            return Ok(0.0);
        }

        let comp1_id = mate.entities[0].component_id();
        let comp2_id = mate.entities[1].component_id();
        let entity1 = &mate.entities[0];
        let entity2 = &mate.entities[1];
        let entities = MateEntityPair::new(comp1_id, comp2_id, entity1, entity2);

        match mechanical_mate {
            MechanicalMate::Gear { ratio, reverse } => {
                self.solve_gear(assembly, mate, entities, *ratio, *reverse)
            }
            MechanicalMate::Cam { cam_type } => {
                self.solve_cam(assembly, comp1_id, comp2_id, entity1, entity2, cam_type)
            }
            MechanicalMate::Hinge { angle_limits } => {
                // 铰链配合需要第三个实体（轴线）
                if mate.entities.len() < 3 {
                    return Err(AssemblyError::InvalidMateEntity(
                        "Hinge mate requires 3 entities".into(),
                    ));
                }
                let axis_entity = &mate.entities[2];
                self.solve_hinge(assembly, entities, axis_entity, *angle_limits)
            }
            MechanicalMate::Slider { distance_limits } => {
                // 滑块配合需要第三个实体（轨道轴线）
                if mate.entities.len() < 3 {
                    return Err(AssemblyError::InvalidMateEntity(
                        "Slider mate requires 3 entities".into(),
                    ));
                }
                let track_entity = &mate.entities[2];
                self.solve_slider(assembly, entities, track_entity, *distance_limits)
            }
            MechanicalMate::Screw {
                pitch,
                right_handed,
            } => self.solve_screw(assembly, entities, *pitch, *right_handed),
            MechanicalMate::UniversalJoint => {
                self.solve_universal_joint(assembly, comp1_id, comp2_id, entity1, entity2)
            }
            MechanicalMate::RackPinion {
                pitch_diameter,
                reverse,
            } => self.solve_rack_pinion(assembly, entities, *pitch_diameter, *reverse),
        }
    }
}
