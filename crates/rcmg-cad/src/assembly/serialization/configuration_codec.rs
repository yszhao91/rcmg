//! 装配序列化职责模块。

use super::*;

impl AssemblySerializer {
    pub(super) fn configuration_to_schema(
        _config_id: &ConfigurationId,
        config: &Configuration,
    ) -> ConfigurationSchema {
        ConfigurationSchema {
            id: format!("{}", config.id.raw()),
            name: config.name.clone(),
            description: config.description.clone(),
            suppressed_components: config.suppressed_components.iter()
                .map(|id| id.raw().to_string()).collect(),
            suppressed_mates: config.suppressed_mates.iter()
                .map(|id| id.raw().to_string()).collect(),
            parameter_overrides: config.parameters.iter().filter_map(|(name, value)| match value {
                ParameterValue::Float(number) => Some((name.clone(), *number)),
                _ => None,
            }).collect(),
            parameters: config.parameters.iter().map(|(name, value)| {
                let schema = match value {
                    ParameterValue::Float(number) => ConfigurationValueSchema::Float(*number),
                    ParameterValue::Integer(number) => ConfigurationValueSchema::Integer(*number),
                    ParameterValue::Boolean(value) => ConfigurationValueSchema::Boolean(*value),
                    ParameterValue::String(value) => ConfigurationValueSchema::String(value.clone()),
                };
                (name.clone(), schema)
            }).collect(),
        }
    }
}
