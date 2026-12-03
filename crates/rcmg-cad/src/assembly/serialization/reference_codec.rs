//! 装配序列化职责模块。

use super::*;

impl AssemblySerializer {
    pub(super) fn part_reference_to_schema(part_ref: &PartReference) -> PartReferenceSchema {
        match part_ref {
            PartReference::Catalog { catalog_id } => PartReferenceSchema::Catalog {
                catalog_id: catalog_id.clone(),
            },
            PartReference::External { path, format } => PartReferenceSchema::External {
                path: path.clone(),
                format: Self::part_format_to_string(*format),
            },
            PartReference::Internal { data } => PartReferenceSchema::Internal {
                data: hex_encode(data),
            },
            PartReference::Parametric {
                generator,
                parameters,
            } => PartReferenceSchema::Parametric {
                generator: generator.clone(),
                parameters: parameters.clone(),
            },
        }
    }

    pub(super) fn part_reference_from_schema(
        schema: &PartReferenceSchema,
    ) -> Result<PartReference, SerializationError> {
        match schema {
            PartReferenceSchema::Catalog { catalog_id } => Ok(PartReference::Catalog {
                catalog_id: catalog_id.clone(),
            }),
            PartReferenceSchema::External { path, format } => Ok(PartReference::External {
                path: path.clone(),
                format: Self::part_format_from_string(format)?,
            }),
            PartReferenceSchema::Internal { data } => {
                let decoded = hex_decode(data).map_err(|e| {
                    SerializationError::FormatError(format!("Failed to decode hex: {}", e))
                })?;
                Ok(PartReference::Internal { data: decoded })
            }
            PartReferenceSchema::Parametric {
                generator,
                parameters,
            } => Ok(PartReference::Parametric {
                generator: generator.clone(),
                parameters: parameters.clone(),
            }),
        }
    }

    pub(super) fn component_to_schema(
        comp_id: &ComponentId,
        component: &ComponentInstance,
    ) -> ComponentSchema {
        ComponentSchema {
            id: format!("{}", comp_id.raw()),
            name: component.name.clone(),
            part_id: format!("{}", component.part_id.raw()),
            transform: Self::transform_to_schema(&component.transform),
            is_fixed: component.is_fixed,
            is_visible: component.is_visible(),
            is_suppressed: component.is_suppressed,
            properties: BTreeMap::new(),
        }
    }

    pub(super) fn transform_to_schema(transform: &rcmg_geometry::CoordinateSystem) -> TransformSchema {
        let rotation = rcmg_core::Quat::from_mat3(rcmg_core::Mat3::from_cols(
            transform.x_axis, transform.y_axis, transform.z_axis,
        ));
        TransformSchema {
            translation: [transform.origin.x, transform.origin.y, transform.origin.z],
            rotation: [rotation.x, rotation.y, rotation.z, rotation.w],
            scale: None,
        }
    }

    pub(super) fn transform_from_schema(schema: &TransformSchema) -> rcmg_geometry::CoordinateSystem {
        let origin = XYZ::new(
            schema.translation[0],
            schema.translation[1],
            schema.translation[2],
        );

        let rotation = rcmg_core::Quat::from_xyzw(
            schema.rotation[0], schema.rotation[1], schema.rotation[2], schema.rotation[3],
        );
        let axes = rcmg_core::Mat3::from_quat(rotation);
        rcmg_geometry::CoordinateSystem::new(origin, axes.x_axis, axes.y_axis, axes.z_axis)
    }

    pub(super) fn part_format_to_string(format: PartFormat) -> String {
        match format {
            PartFormat::STEP => "STEP".to_string(),
            PartFormat::IGES => "IGES".to_string(),
            PartFormat::STL => "STL".to_string(),
            PartFormat::OBJ => "OBJ".to_string(),
            PartFormat::Native => "Native".to_string(),
            PartFormat::Unknown => "Unknown".to_string(),
        }
    }

    pub(super) fn part_format_from_string(s: &str) -> Result<PartFormat, SerializationError> {
        match s {
            "STEP" => Ok(PartFormat::STEP),
            "IGES" => Ok(PartFormat::IGES),
            "STL" => Ok(PartFormat::STL),
            "OBJ" => Ok(PartFormat::OBJ),
            "Native" => Ok(PartFormat::Native),
            _ => Ok(PartFormat::Unknown),
        }
    }
}
