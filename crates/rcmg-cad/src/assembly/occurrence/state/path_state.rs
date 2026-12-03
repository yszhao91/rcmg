use super::super::{AssemblyOccurrenceDag, OccurrencePath};
use super::{
    OccurrenceOverride, OccurrenceOverrideScope, OccurrenceStateError,
    OccurrenceStateStore, ResolvedOccurrenceState,
};

impl OccurrenceStateStore {
    /// 写入具体展开路径的覆写。
    pub fn set_path_override(
        &mut self,
        dag: &AssemblyOccurrenceDag,
        scope: OccurrenceOverrideScope,
        path: OccurrencePath,
        value: OccurrenceOverride,
    ) -> Result<Option<OccurrenceOverride>, OccurrenceStateError> {
        dag.resolve_path(&path)
            .map_err(|_| OccurrenceStateError::InvalidPath(path.clone()))?;
        Ok(self.layer_mut(scope)?.set_path(path, value))
    }

    /// 清除具体展开路径的覆写。
    pub fn clear_path_override(
        &mut self,
        scope: OccurrenceOverrideScope,
        path: &OccurrencePath,
    ) -> Result<Option<OccurrenceOverride>, OccurrenceStateError> {
        Ok(self.layer_mut(scope)?.clear_path(path))
    }

    /// 按“定义覆写后路径覆写”的规则解析具体实例状态。
    pub fn resolve_path(
        &self,
        dag: &AssemblyOccurrenceDag,
        path: &OccurrencePath,
    ) -> Result<ResolvedOccurrenceState, OccurrenceStateError> {
        let occurrence = dag.resolve_path(path)
            .map_err(|_| OccurrenceStateError::InvalidPath(path.clone()))?;
        let mut resolved = ResolvedOccurrenceState::new(occurrence.id);
        apply_layer(&mut resolved, &self.base, occurrence.id, path);
        for configuration_id in self.configuration_chain()? {
            let configuration = self.configurations.get(&configuration_id)
                .ok_or(OccurrenceStateError::MissingConfiguration(configuration_id))?;
            apply_layer(&mut resolved, configuration.layer(), occurrence.id, path);
        }
        apply_layer(&mut resolved, &self.session, occurrence.id, path);
        Ok(resolved)
    }
}

fn apply_layer(
    resolved: &mut ResolvedOccurrenceState,
    layer: &super::OccurrenceOverrideLayer,
    occurrence_id: crate::assembly::component::ComponentId,
    path: &OccurrencePath,
) {
    if let Some(value) = layer.get(occurrence_id) {
        resolved.apply(value);
    }
    if let Some(value) = layer.get_path(path) {
        resolved.apply(value);
    }
}
