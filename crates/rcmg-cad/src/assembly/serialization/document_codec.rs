//! 装配序列化职责模块。

use super::*;

impl AssemblySerializer {
    /// 将完整装配聚合根转换为稳定 schema。
    pub fn to_schema(assembly: &Assembly) -> Result<AssemblySchema, SerializationError> {
        let mut schema = AssemblySchema::new(assembly.name.clone());

        // 转换元数据
        schema.metadata = AssemblyMetadataSchema {
            name: assembly.name.clone(),
            created_at: assembly.metadata.created_at.clone(),
            modified_at: assembly.metadata.modified_at.clone(),
            author: assembly.metadata.author.clone(),
            description: assembly.metadata.description.clone(),
            units: "mm".to_string(),
            custom_properties: assembly.metadata.custom_properties.clone(),
        };

        // 转换零件库
        for (part_id, part_ref) in assembly.part_library_iter() {
            schema.part_library.push(PartLibraryEntrySchema {
                id: format!("{}", part_id.raw()),
                reference: Self::part_reference_to_schema(part_ref),
            });
        }

        // 转换组件
        for (comp_id, component) in assembly.components_iter() {
            schema
                .components
                .push(Self::component_to_schema(comp_id, component));
        }

        // 转换配合
        for (mate_id, mate) in assembly.mates_iter() {
            let mut mate_schema = Self::mate_to_schema(mate_id, mate)?;
            for (entity_schema, entity) in mate_schema.entities.iter_mut().zip(&mate.entities) {
                entity_schema.geometry = assembly.get_mate_entity_geometry(
                    entity.component_id(), entity.entity_id(),
                ).map(Self::mate_geometry_to_schema);
            }
            mate_schema.reference_state = assembly
                .get_mate_reference_state(*mate_id)
                .map(Self::mate_reference_to_schema);
            schema.mates.push(mate_schema);
        }

        // 转换装配树
        schema.tree = Self::tree_to_schema(&assembly.tree)?;

        // 转换装配特征
        for feature in assembly.features_iter() {
            schema.features.push(Self::feature_to_schema(feature));
        }

        // 转换配置
        for (config_id, config) in assembly.configurations_iter() {
            schema
                .configurations
                .push(Self::configuration_to_schema(config_id, config));
        }

        // 设置激活配置
        schema.active_configuration = assembly
            .active_configuration()
            .map(|id| format!("{}", id.raw()));

        // 装配工艺序列独立于配置，但和装配文档一起持久化。
        for (_, sequence) in assembly.sequences_iter() {
            schema.sequences.push(Self::sequence_to_schema(sequence));
        }

        Ok(schema)
    }

    /// 从稳定 schema 恢复装配聚合根。
    pub fn from_schema(schema: &AssemblySchema) -> Result<Assembly, SerializationError> {
        // 所有入口统一执行版本范围检查和确定性迁移。
        let schema = crate::serialization::migrate_assembly_schema(schema.clone())
            .map_err(|error| SerializationError::FormatError(error.to_string()))?;
        schema.validate()?;

        let mut assembly = Assembly::new(schema.metadata.name.clone());

        // 恢复元数据
        assembly.metadata.created_at = schema.metadata.created_at.clone();
        assembly.metadata.modified_at = schema.metadata.modified_at.clone();
        assembly.metadata.author = schema.metadata.author.clone();
        assembly.metadata.description = schema.metadata.description.clone();
        assembly.metadata.custom_properties = schema.metadata.custom_properties.clone();

        // 恢复零件库
        for part_entry in &schema.part_library {
            let part_id = PartId::new(part_entry.id.parse::<u64>().map_err(|_| {
                SerializationError::FormatError(format!("Invalid part ID: {}", part_entry.id))
            })?);
            let part_ref = Self::part_reference_from_schema(&part_entry.reference)?;
            assembly.add_part_to_library(part_id, part_ref);
        }

        // 恢复组件
        for comp_schema in &schema.components {
            let component_id = ComponentId::new(comp_schema.id.parse::<u64>().map_err(|_| {
                SerializationError::FormatError(format!("Invalid component ID: {}", comp_schema.id))
            })?);
            let part_id = PartId::new(comp_schema.part_id.parse::<u64>().map_err(|_| {
                SerializationError::FormatError(format!("Invalid part ID: {}", comp_schema.part_id))
            })?);

            assembly
                .restore_component_record(component_id, &comp_schema.name, part_id)
                .map_err(|e| {
                    SerializationError::FormatError(format!("Failed to add component: {:?}", e))
                })?;

            // 设置变换
            let transform = Self::transform_from_schema(&comp_schema.transform);
            assembly
                .set_component_transform(component_id, transform)
                .map_err(|e| {
                    SerializationError::FormatError(format!("Failed to set transform: {:?}", e))
                })?;

            // 设置固定状态
            if comp_schema.is_fixed {
                assembly.fix_component(component_id).map_err(|e| {
                    SerializationError::FormatError(format!("Failed to fix component: {:?}", e))
                })?;
            }

            // 设置可见性和抑制状态
            if let Some(comp) = assembly.get_component_mut(component_id) {
                comp.is_hidden = !comp_schema.is_visible;
                comp.is_suppressed = comp_schema.is_suppressed;
            }
        }

        // 恢复配合（需要在组件创建后）
        for mate_schema in &schema.mates {
            let mate = Self::mate_from_schema(mate_schema)?;
            let mate_id = mate.id;
            assembly.restore_mate_record(mate).map_err(|e| {
                SerializationError::FormatError(format!("Failed to add mate: {:?}", e))
            })?;
            if let Some(reference) = &mate_schema.reference_state {
                let reference = Self::mate_reference_from_schema(reference)?;
                assembly.set_mate_reference_state(mate_id, reference).map_err(|error| {
                    SerializationError::FormatError(format!(
                        "Failed to restore mate reference state: {error:?}",
                    ))
                })?;
            }
            for entity in &mate_schema.entities {
                if let Some(geometry) = &entity.geometry {
                    let component = ComponentId::new(entity.component_id.parse::<u64>().map_err(|_| {
                        SerializationError::FormatError(format!("Invalid component ID: {}", entity.component_id))
                    })?);
                    let entity_id = entity.stable_entity_id.unwrap_or(u64::from(entity.entity_id));
                    if let Some(runtime_geometry) = Self::mate_geometry_from_schema(geometry) {
                        assembly.set_mate_entity_geometry(component, entity_id, runtime_geometry)
                            .map_err(|error| SerializationError::FormatError(format!(
                                "Failed to restore mate geometry: {error:?}",
                            )))?;
                    }
                }
            }
        }

        let tree = Self::tree_from_schema(&schema.tree, &assembly)?;
        assembly.restore_tree(tree);

        for feature_schema in &schema.features {
            let feature = Self::feature_from_schema(feature_schema).map_err(|error| {
                SerializationError::FormatError(format!("Failed to restore feature: {error:?}"))
            })?;
            assembly.add_feature(feature);
        }

        for configuration_schema in &schema.configurations {
            let id = ConfigurationId::new(configuration_schema.id.parse::<u64>().map_err(|_| {
                SerializationError::FormatError(format!(
                    "Invalid configuration ID: {}", configuration_schema.id,
                ))
            })?);
            let mut configuration = Configuration::new(id, &configuration_schema.name);
            configuration.description = configuration_schema.description.clone();
            for component in &configuration_schema.suppressed_components {
                let value = component.parse::<u64>().map_err(|_| {
                    SerializationError::FormatError(format!("Invalid component ID: {component}"))
                })?;
                configuration.suppress_component(ComponentId::new(value));
            }
            for mate in &configuration_schema.suppressed_mates {
                let value = mate.parse::<u64>().map_err(|_| {
                    SerializationError::FormatError(format!("Invalid mate ID: {mate}"))
                })?;
                configuration.suppress_mate(MateId::new(value));
            }
            if configuration_schema.parameters.is_empty() {
                for (name, value) in &configuration_schema.parameter_overrides {
                    configuration.set_parameter(name, ParameterValue::Float(*value));
                }
            } else {
                for (name, value) in &configuration_schema.parameters {
                    let runtime = match value {
                        ConfigurationValueSchema::Float(number) => ParameterValue::Float(*number),
                        ConfigurationValueSchema::Integer(number) => ParameterValue::Integer(*number),
                        ConfigurationValueSchema::Boolean(value) => ParameterValue::Boolean(*value),
                        ConfigurationValueSchema::String(value) => ParameterValue::String(value.clone()),
                    };
                    configuration.set_parameter(name, runtime);
                }
            }
            assembly.restore_configuration(configuration).map_err(|error| {
                SerializationError::FormatError(format!("Failed to restore configuration: {error:?}"))
            })?;
        }

        for sequence_schema in &schema.sequences {
            let sequence = Self::sequence_from_schema(sequence_schema)?;
            assembly.restore_sequence(sequence).map_err(|error| {
                SerializationError::FormatError(format!("Failed to restore assembly sequence: {error}"))
            })?;
        }

        if let Some(active) = &schema.active_configuration {
            let id = ConfigurationId::new(active.parse::<u64>().map_err(|_| {
                SerializationError::FormatError(format!("Invalid active configuration ID: {active}"))
            })?);
            assembly.activate_configuration(id).map_err(|error| {
                SerializationError::FormatError(format!("Failed to activate configuration: {error:?}"))
            })?;
        }

        Ok(assembly)
    }
}
