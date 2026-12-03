use crate::assembly::component::{ComponentInstance, DisplayMode};
use crate::assembly::configuration::{
    Configuration, DisplayState as ConfigurationDisplayState, DisplayStateConfig,
};

use super::super::{AssemblyOccurrenceDag, OccurrenceTarget};
use super::{
    OccurrenceAppearance, OccurrenceOverride, OccurrenceOverrideScope, OccurrenceStateError,
    OccurrenceStateStore, OccurrenceSuppression, OccurrenceVisibility,
};

impl OccurrenceOverride {
    /// 从旧零件实例提取 occurrence 专属状态。
    ///
    /// 质量和惯量属于共享零件定义，求解状态属于求解快照，均不会被复制到覆写层。
    pub fn from_component_compatibility(component: &ComponentInstance) -> Self {
        Self {
            name: Some(component.name.clone()),
            local_transform: Some(component.transform),
            suppression: Some(if component.is_suppressed {
                OccurrenceSuppression::Suppressed
            } else {
                OccurrenceSuppression::Active
            }),
            visibility: Some(if component.is_hidden {
                OccurrenceVisibility::Hidden
            } else {
                OccurrenceVisibility::Visible
            }),
            fixed: Some(component.is_fixed),
            reference: Some(component.is_reference),
            appearance: Some(OccurrenceAppearance {
                color: component.display.color,
                opacity: component.display.transparency,
                material: None,
                display_mode: component.display.display_mode,
                show_edges: component.display.show_edges,
                edge_color: component.display.edge_color,
                edge_width: component.display.edge_width,
            }),
            properties: component
                .properties
                .iter()
                .map(|(key, value)| (key.clone(), Some(value.clone())))
                .collect(),
        }
    }
}

impl OccurrenceStateStore {
    /// 将旧零件实例迁移到基础覆写层，并核对共享零件定义。
    pub fn import_component_compatibility(
        &mut self,
        dag: &AssemblyOccurrenceDag,
        component: &ComponentInstance,
    ) -> Result<(), OccurrenceStateError> {
        let occurrence = dag
            .occurrence(component.id)
            .ok_or(OccurrenceStateError::UnknownOccurrence(component.id))?;
        if occurrence.target != OccurrenceTarget::Part(component.part_id) {
            return Err(OccurrenceStateError::TargetMismatch(component.id));
        }
        self.set_override(
            dag,
            OccurrenceOverrideScope::Base,
            component.id,
            OccurrenceOverride::from_component_compatibility(component),
        )?;
        Ok(())
    }

    /// 合并旧配置的抑制和显示数据。
    ///
    /// 旧模型没有可靠配置继承语义，因此迁移配置默认没有父配置。
    pub fn import_configuration_compatibility(
        &mut self,
        dag: &AssemblyOccurrenceDag,
        configuration: &Configuration,
        display: Option<&DisplayStateConfig>,
    ) -> Result<(), OccurrenceStateError> {
        // 先验证全部稳定引用，保证迁移失败时仓库保持原样。
        for occurrence_id in &configuration.suppressed_components {
            ensure_occurrence(dag, *occurrence_id)?;
        }
        if let Some(display) = display {
            for occurrence_id in display.component_states.keys() {
                ensure_occurrence(dag, *occurrence_id)?;
            }
            for occurrence_id in display.component_appearances.keys() {
                ensure_occurrence(dag, *occurrence_id)?;
            }
        }
        if self.configuration(configuration.id).is_none() {
            self.add_configuration(configuration.id, configuration.name.clone(), None)?;
        }
        let scope = OccurrenceOverrideScope::Configuration(configuration.id);
        for occurrence_id in &configuration.suppressed_components {
            self.layer_mut(scope)?.entry_mut(*occurrence_id).suppression =
                Some(OccurrenceSuppression::Suppressed);
        }
        if let Some(display) = display {
            for (occurrence_id, state) in &display.component_states {
                apply_display_state(self.layer_mut(scope)?.entry_mut(*occurrence_id), *state);
            }
            for (occurrence_id, appearance) in &display.component_appearances {
                let value = self.layer_mut(scope)?.entry_mut(*occurrence_id);
                let mut resolved = value.appearance.clone().unwrap_or_default();
                resolved.color = appearance.color.map(|(r, g, b)| [r, g, b]);
                resolved.opacity = appearance.opacity;
                resolved.material = appearance.material.clone();
                value.appearance = Some(resolved);
            }
        }
        Ok(())
    }
}

fn ensure_occurrence(
    dag: &AssemblyOccurrenceDag,
    occurrence_id: crate::assembly::component::ComponentId,
) -> Result<(), OccurrenceStateError> {
    if dag.occurrence(occurrence_id).is_none() {
        return Err(OccurrenceStateError::UnknownOccurrence(occurrence_id));
    }
    Ok(())
}

fn apply_display_state(value: &mut OccurrenceOverride, state: ConfigurationDisplayState) {
    match state {
        ConfigurationDisplayState::Normal => {
            value.visibility = Some(OccurrenceVisibility::Visible);
        }
        ConfigurationDisplayState::Hidden => {
            value.visibility = Some(OccurrenceVisibility::Hidden);
        }
        ConfigurationDisplayState::Transparent => {
            value.visibility = Some(OccurrenceVisibility::Visible);
            let appearance = value
                .appearance
                .get_or_insert_with(OccurrenceAppearance::default);
            appearance.display_mode = DisplayMode::Transparent;
        }
        ConfigurationDisplayState::Wireframe => {
            value.visibility = Some(OccurrenceVisibility::Visible);
            let appearance = value
                .appearance
                .get_or_insert_with(OccurrenceAppearance::default);
            appearance.display_mode = DisplayMode::Wireframe;
        }
    }
}
