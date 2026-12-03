//! 装配求解的尺度感知浮点容差报告。

use super::*;

/// 坐标变换、差值和增量提交累计使用的保守 ULP 预算。
const POSITION_ROUNDING_ULPS: f32 = 8.0;

impl AssemblySolver {
    pub(super) fn tolerance_report(
        &self,
        assembly: &Assembly,
    ) -> AssemblyResult<SolverToleranceReport> {
        let requested_absolute = self.params.tolerance;
        if !requested_absolute.is_finite() || requested_absolute <= 0.0 {
            return Err(AssemblyError::SolveFailed(
                "求解容差必须是有限正数".into(),
            ));
        }
        let coordinate_scale = assembly
            .get_all_components()
            .iter()
            .filter(|component| !assembly.is_component_effectively_suppressed(component.id))
            .map(|component| {
                let origin = component.transform.origin;
                origin.x.abs().max(origin.y.abs()).max(origin.z.abs())
            })
            .fold(1.0_f32, f32::max);
        if !coordinate_scale.is_finite() {
            return Err(AssemblyError::SolveFailed(
                "组件位姿包含非有限坐标，无法建立数值容差".into(),
            ));
        }
        let numerical_floor = coordinate_scale * f32::EPSILON * POSITION_ROUNDING_ULPS;
        Ok(SolverToleranceReport {
            requested_absolute,
            coordinate_scale,
            numerical_floor,
            effective: requested_absolute.max(numerical_floor),
        })
    }

    /// 局部配合只需要考虑两端组件的坐标尺度，避免每次局部松弛扫描整个装配体。
    pub(super) fn mate_effective_tolerance(
        &self,
        assembly: &Assembly,
        mate: &MateConstraint,
    ) -> AssemblyResult<f32> {
        if !self.params.tolerance.is_finite() || self.params.tolerance <= 0.0 {
            return Err(AssemblyError::SolveFailed(
                "求解容差必须是有限正数".into(),
            ));
        }
        let mut scale = 1.0_f32;
        for entity in mate.entities.iter().take(2) {
            let component_id = entity.component_id();
            let origin = assembly
                .get_component(component_id)
                .ok_or(AssemblyError::ComponentNotFound(component_id))?
                .transform
                .origin;
            scale = scale.max(origin.x.abs()).max(origin.y.abs()).max(origin.z.abs());
        }
        if !scale.is_finite() {
            return Err(AssemblyError::SolveFailed(
                "配合组件位姿包含非有限坐标".into(),
            ));
        }
        Ok(self
            .params
            .tolerance
            .max(scale * f32::EPSILON * POSITION_ROUNDING_ULPS))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assembly::{PartId, PartReference};
    use rcmg_geometry::CoordinateSystem;

    #[test]
    fn large_coordinates_report_their_float_floor() {
        let mut assembly = Assembly::new("容差报告");
        let part_id = PartId::new(1);
        assembly.add_part_to_library(part_id, PartReference::external("part.step"));
        let component = assembly.add_component("零件", part_id).unwrap();
        assembly.fix_component(component).unwrap();
        assembly
            .set_component_transform(
                component,
                CoordinateSystem::identity().translated(XYZ::new(1_000.0, 0.0, 0.0)),
            )
            .unwrap();

        let report = AssemblySolver::new().tolerance_report(&assembly).unwrap();
        assert_eq!(report.requested_absolute, 1.0e-6);
        assert_eq!(report.coordinate_scale, 1_000.0);
        assert!(report.numerical_floor > report.requested_absolute);
        assert_eq!(report.effective, report.numerical_floor);
    }
}
