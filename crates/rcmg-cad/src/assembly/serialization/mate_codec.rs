//! 装配序列化职责模块。

use super::*;

impl AssemblySerializer {
    pub(super) fn mate_to_schema(
        _mate_id: &MateId,
        mate: &MateConstraint,
    ) -> Result<MateSchema, SerializationError> {
        Ok(MateSchema {
            id: format!("{}", mate.id.raw()),
            name: mate.name.clone(),
            mate_type: Self::mate_type_to_schema(&mate.mate_type)?,
            entities: mate
                .entities
                .iter()
                .map(Self::mate_entity_to_schema)
                .collect(),
            status: format!("{:?}", mate.status),
            enabled: mate.enabled,
            is_reference: mate.is_reference,
            priority: mate.priority as i32,
            reference_state: None,
        })
    }

    pub(super) fn mate_from_schema(schema: &MateSchema) -> Result<MateConstraint, SerializationError> {
        let mate_id = MateId::new(schema.id.parse::<u64>().map_err(|_| {
            SerializationError::FormatError(format!("Invalid mate ID: {}", schema.id))
        })?);

        let mate_type = Self::mate_type_from_schema(&schema.mate_type)?;
        let entities: Vec<MateEntity> = schema
            .entities
            .iter()
            .map(Self::mate_entity_from_schema)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(MateConstraint {
            id: mate_id,
            name: schema.name.clone(),
            mate_type,
            entities,
            status: Self::mate_status_from_string(&schema.status)?,
            enabled: schema.enabled,
            is_reference: schema.is_reference,
            priority: schema.priority as u8,
        })
    }

    pub(super) fn mate_type_to_schema(mate_type: &MateType) -> Result<MateTypeSchema, SerializationError> {
        match mate_type {
            MateType::Standard(standard) => Ok(MateTypeSchema::Standard(
                Self::standard_mate_to_schema(standard)?,
            )),
            MateType::Mechanical(mechanical) => Ok(MateTypeSchema::Mechanical(
                Self::mechanical_mate_to_schema(mechanical)?,
            )),
            MateType::Advanced(advanced) => Ok(MateTypeSchema::Advanced(
                Self::advanced_mate_to_schema(advanced)?,
            )),
        }
    }

    pub(super) fn mate_type_from_schema(schema: &MateTypeSchema) -> Result<MateType, SerializationError> {
        match schema {
            MateTypeSchema::Standard(standard) => Ok(MateType::Standard(
                Self::standard_mate_from_schema(standard)?,
            )),
            MateTypeSchema::Mechanical(mechanical) => Ok(MateType::Mechanical(
                Self::mechanical_mate_from_schema(mechanical)?,
            )),
            MateTypeSchema::Advanced(advanced) => Ok(MateType::Advanced(
                Self::advanced_mate_from_schema(advanced)?,
            )),
        }
    }

    pub(super) fn standard_mate_to_schema(
        mate: &StandardMate,
    ) -> Result<StandardMateSchema, SerializationError> {
        match mate {
            StandardMate::Coincident { alignment } => Ok(StandardMateSchema::Coincident {
                alignment: Self::alignment_to_string(*alignment),
            }),
            StandardMate::Concentric { alignment } => Ok(StandardMateSchema::Concentric {
                alignment: Self::alignment_to_string(*alignment),
            }),
            StandardMate::Distance {
                distance,
                alignment,
                flip_dimension,
            } => Ok(StandardMateSchema::Distance {
                distance: *distance,
                alignment: Self::alignment_to_string(*alignment),
                flip_dimension: *flip_dimension,
            }),
            StandardMate::Parallel { alignment } => Ok(StandardMateSchema::Parallel {
                alignment: Self::alignment_to_string(*alignment),
            }),
            StandardMate::Perpendicular => Ok(StandardMateSchema::Perpendicular),
            StandardMate::Tangent { alignment, contact_mode } => Ok(StandardMateSchema::Tangent {
                alignment: Self::alignment_to_string(*alignment),
                contact_mode: match contact_mode {
                    TangentContactMode::External => TangentContactModeSchema::External,
                    TangentContactMode::Internal => TangentContactModeSchema::Internal,
                },
            }),
            StandardMate::Angle {
                angle,
                alignment,
                flip_dimension,
            } => Ok(StandardMateSchema::Angle {
                angle: *angle,
                alignment: Self::alignment_to_string(*alignment),
                flip_dimension: *flip_dimension,
            }),
            StandardMate::Lock => Ok(StandardMateSchema::Lock),
            StandardMate::Fixed => Ok(StandardMateSchema::Fixed),
            StandardMate::CoaxialConcentric { alignment } =>
                Ok(StandardMateSchema::CoaxialConcentric {
                    alignment: Self::alignment_to_string(*alignment),
                }),
        }
    }

    pub(super) fn standard_mate_from_schema(
        schema: &StandardMateSchema,
    ) -> Result<StandardMate, SerializationError> {
        match schema {
            StandardMateSchema::Coincident { alignment } => Ok(StandardMate::Coincident {
                alignment: Self::alignment_from_string(alignment)?,
            }),
            StandardMateSchema::Concentric { alignment } => Ok(StandardMate::Concentric {
                alignment: Self::alignment_from_string(alignment)?,
            }),
            StandardMateSchema::Distance {
                distance,
                alignment,
                flip_dimension,
            } => Ok(StandardMate::Distance {
                distance: *distance,
                alignment: Self::alignment_from_string(alignment)?,
                flip_dimension: *flip_dimension,
            }),
            StandardMateSchema::Parallel { alignment } => Ok(StandardMate::Parallel {
                alignment: Self::alignment_from_string(alignment)?,
            }),
            StandardMateSchema::Perpendicular => Ok(StandardMate::Perpendicular),
            StandardMateSchema::Tangent { alignment, contact_mode } => Ok(StandardMate::Tangent {
                alignment: Self::alignment_from_string(alignment)?,
                contact_mode: match contact_mode {
                    TangentContactModeSchema::External => TangentContactMode::External,
                    TangentContactModeSchema::Internal => TangentContactMode::Internal,
                },
            }),
            StandardMateSchema::Angle {
                angle,
                alignment,
                flip_dimension,
            } => Ok(StandardMate::Angle {
                angle: *angle,
                alignment: Self::alignment_from_string(alignment)?,
                flip_dimension: *flip_dimension,
            }),
            StandardMateSchema::Lock => Ok(StandardMate::Lock),
            StandardMateSchema::Fixed => Ok(StandardMate::Fixed),
            StandardMateSchema::CoaxialConcentric { alignment } =>
                Ok(StandardMate::CoaxialConcentric {
                    alignment: Self::alignment_from_string(alignment)?,
                }),
        }
    }

    pub(super) fn mechanical_mate_to_schema(
        mate: &MechanicalMate,
    ) -> Result<MechanicalMateSchema, SerializationError> {
        match mate {
            MechanicalMate::Gear { ratio, reverse } => Ok(MechanicalMateSchema::Gear {
                ratio: *ratio,
                reverse: *reverse,
            }),
            MechanicalMate::Cam { cam_type } => Ok(MechanicalMateSchema::Cam {
                cam_type: format!("{:?}", cam_type),
            }),
            MechanicalMate::Hinge { angle_limits: Some((minimum, maximum)) } =>
                Ok(MechanicalMateSchema::HingeWithLimits { minimum: *minimum, maximum: *maximum }),
            MechanicalMate::Hinge { angle_limits: None } => Ok(MechanicalMateSchema::Hinge),
            MechanicalMate::Slider { distance_limits: Some((minimum, maximum)) } =>
                Ok(MechanicalMateSchema::SliderWithLimits { minimum: *minimum, maximum: *maximum }),
            MechanicalMate::Slider { distance_limits: None } => Ok(MechanicalMateSchema::Slider),
            MechanicalMate::Screw {
                pitch,
                right_handed,
            } => Ok(MechanicalMateSchema::Screw {
                pitch: *pitch,
                right_handed: *right_handed,
            }),
            MechanicalMate::UniversalJoint => Ok(MechanicalMateSchema::UniversalJoint),
            MechanicalMate::RackPinion {
                pitch_diameter,
                reverse,
            } => Ok(MechanicalMateSchema::RackPinion {
                pitch_diameter: *pitch_diameter,
                reverse: *reverse,
            }),
        }
    }

    pub(super) fn mechanical_mate_from_schema(
        schema: &MechanicalMateSchema,
    ) -> Result<MechanicalMate, SerializationError> {
        match schema {
            MechanicalMateSchema::Gear { ratio, reverse } => Ok(MechanicalMate::Gear {
                ratio: *ratio,
                reverse: *reverse,
            }),
            MechanicalMateSchema::Cam { cam_type } => Ok(MechanicalMate::Cam {
                cam_type: Self::cam_type_from_string(cam_type)?,
            }),
            MechanicalMateSchema::Hinge => Ok(MechanicalMate::Hinge { angle_limits: None }),
            MechanicalMateSchema::HingeWithLimits { minimum, maximum } =>
                Ok(MechanicalMate::Hinge { angle_limits: Some((*minimum, *maximum)) }),
            MechanicalMateSchema::Slider => Ok(MechanicalMate::Slider {
                distance_limits: None,
            }),
            MechanicalMateSchema::SliderWithLimits { minimum, maximum } =>
                Ok(MechanicalMate::Slider { distance_limits: Some((*minimum, *maximum)) }),
            MechanicalMateSchema::Screw {
                pitch,
                right_handed,
            } => Ok(MechanicalMate::Screw {
                pitch: *pitch,
                right_handed: *right_handed,
            }),
            MechanicalMateSchema::UniversalJoint => Ok(MechanicalMate::UniversalJoint),
            MechanicalMateSchema::RackPinion {
                pitch_diameter,
                reverse,
            } => Ok(MechanicalMate::RackPinion {
                pitch_diameter: *pitch_diameter,
                reverse: *reverse,
            }),
        }
    }

    pub(super) fn advanced_mate_to_schema(
        mate: &AdvancedMate,
    ) -> Result<AdvancedMateSchema, SerializationError> {
        match mate {
            AdvancedMate::Symmetric => Ok(AdvancedMateSchema::Symmetric),
            AdvancedMate::Width { centering } => Ok(AdvancedMateSchema::Width {
                centering: *centering,
            }),
            AdvancedMate::Path { distance, pitch } => Ok(AdvancedMateSchema::Path {
                distance: *distance,
                pitch: *pitch,
            }),
            AdvancedMate::LinearCoupler { ratio } => {
                Ok(AdvancedMateSchema::LinearCoupler { ratio: *ratio })
            }
            AdvancedMate::Limit { limit_type, minimum, maximum } =>
                Ok(AdvancedMateSchema::Limit { limit_type: format!("{limit_type:?}"),
                    minimum: *minimum, maximum: *maximum }),
            AdvancedMate::ProfileCenter => Ok(AdvancedMateSchema::ProfileCenter),
            AdvancedMate::BeltChain { belt_length } =>
                Ok(AdvancedMateSchema::BeltChain { belt_length: *belt_length }),
            AdvancedMate::CamFollower => Ok(AdvancedMateSchema::CamFollower),
        }
    }

    pub(super) fn advanced_mate_from_schema(
        schema: &AdvancedMateSchema,
    ) -> Result<AdvancedMate, SerializationError> {
        match schema {
            AdvancedMateSchema::Symmetric => Ok(AdvancedMate::Symmetric),
            AdvancedMateSchema::Width { centering } => Ok(AdvancedMate::Width {
                centering: *centering,
            }),
            AdvancedMateSchema::Path { distance, pitch } => Ok(AdvancedMate::Path {
                distance: *distance,
                pitch: *pitch,
            }),
            AdvancedMateSchema::LinearCoupler { ratio } => {
                Ok(AdvancedMate::LinearCoupler { ratio: *ratio })
            }
            AdvancedMateSchema::Limit { limit_type, minimum, maximum } =>
                Ok(AdvancedMate::Limit {
                    limit_type: Self::limit_type_from_string(limit_type)?,
                    minimum: *minimum, maximum: *maximum,
                }),
            AdvancedMateSchema::ProfileCenter => Ok(AdvancedMate::ProfileCenter),
            AdvancedMateSchema::BeltChain { belt_length } =>
                Ok(AdvancedMate::BeltChain { belt_length: *belt_length }),
            AdvancedMateSchema::CamFollower => Ok(AdvancedMate::CamFollower),
        }
    }

    pub(super) fn mate_entity_to_schema(entity: &MateEntity) -> MateEntitySchema {
        let (entity_type, vector) = match entity.entity_type() {
            EntityType::Face(value) => (format!("Face:{value:?}"), None),
            EntityType::Edge(value) => (format!("Edge:{value:?}"), None),
            EntityType::Vertex => ("Vertex".into(), None),
            EntityType::Axis => ("Axis".into(), None),
            EntityType::Plane => ("Plane".into(), None),
            EntityType::CoordinateSystem => ("CoordinateSystem".into(), None),
            EntityType::Point(value) => ("Point".into(), Some([value.x, value.y, value.z])),
            EntityType::Direction(value) => ("Direction".into(), Some([value.x, value.y, value.z])),
        };
        MateEntitySchema {
            component_id: format!("{}", entity.component_id().raw()),
            entity_type,
            entity_id: entity.entity_id() as u32,
            stable_entity_id: Some(entity.entity_id()),
            vector,
            geometry: None,
        }
    }

    pub(super) fn mate_entity_from_schema(
        schema: &MateEntitySchema,
    ) -> Result<MateEntity, SerializationError> {
        let comp_id = ComponentId::new(schema.component_id.parse::<u64>().map_err(|_| {
            SerializationError::FormatError(format!(
                "Invalid component ID: {}",
                schema.component_id
            ))
        })?);

        let value = schema.vector.map(|value| XYZ::new(value[0], value[1], value[2]));
        let entity_type = Self::entity_type_from_schema(&schema.entity_type, value)?;
        Ok(MateEntity::from_type(
            comp_id, entity_type, schema.stable_entity_id.unwrap_or(u64::from(schema.entity_id)),
        ))
    }

    pub(super) fn alignment_to_string(alignment: Alignment) -> String {
        match alignment {
            Alignment::Aligned => "Aligned".to_string(),
            Alignment::AntiAligned => "AntiAligned".to_string(),
        }
    }

    pub(super) fn alignment_from_string(s: &str) -> Result<Alignment, SerializationError> {
        match s {
            "Aligned" => Ok(Alignment::Aligned),
            "AntiAligned" => Ok(Alignment::AntiAligned),
            _ => Err(SerializationError::FormatError(format!(
                "Invalid alignment: {}",
                s
            ))),
        }
    }

    pub(super) fn mate_status_from_string(value: &str) -> Result<crate::assembly::MateStatus, SerializationError> {
        match value {
            "Unresolved" => Ok(crate::assembly::MateStatus::Unresolved),
            "Resolved" => Ok(crate::assembly::MateStatus::Resolved),
            "OverConstrained" => Ok(crate::assembly::MateStatus::OverConstrained),
            "UnderConstrained" => Ok(crate::assembly::MateStatus::UnderConstrained),
            "Failed" => Ok(crate::assembly::MateStatus::Failed),
            "Disabled" => Ok(crate::assembly::MateStatus::Disabled),
            _ => Err(SerializationError::FormatError(format!("Invalid mate status: {value}"))),
        }
    }

    pub(super) fn cam_type_from_string(value: &str) -> Result<crate::assembly::CamType, SerializationError> {
        match value {
            "Disk" => Ok(crate::assembly::CamType::Disk),
            "Cylindrical" => Ok(crate::assembly::CamType::Cylindrical),
            "Planar" => Ok(crate::assembly::CamType::Planar),
            _ => Err(SerializationError::FormatError(format!("Invalid cam type: {value}"))),
        }
    }

    pub(super) fn limit_type_from_string(value: &str) -> Result<crate::assembly::LimitType, SerializationError> {
        match value {
            "Distance" => Ok(crate::assembly::LimitType::Distance),
            "Angle" => Ok(crate::assembly::LimitType::Angle),
            _ => Err(SerializationError::FormatError(format!("Invalid limit type: {value}"))),
        }
    }

    pub(super) fn entity_type_from_schema(value: &str, vector: Option<XYZ<f32>>)
        -> Result<EntityType, SerializationError> {
        let face = |kind| EntityType::Face(kind);
        let edge = |kind| EntityType::Edge(kind);
        match value {
            "Face:Planar" | "Face(Planar)" => Ok(face(FaceType::Planar)),
            "Face:Cylindrical" | "Face(Cylindrical)" => Ok(face(FaceType::Cylindrical)),
            "Face:Conical" | "Face(Conical)" => Ok(face(FaceType::Conical)),
            "Face:Spherical" | "Face(Spherical)" => Ok(face(FaceType::Spherical)),
            "Face:Toroidal" | "Face(Toroidal)" => Ok(face(FaceType::Toroidal)),
            "Face:BSpline" | "Face(BSpline)" => Ok(face(FaceType::BSpline)),
            "Face:NURBS" | "Face(NURBS)" => Ok(face(FaceType::NURBS)),
            "Face:Other" | "Face(Other)" => Ok(face(FaceType::Other)),
            "Edge:Linear" | "Edge(Linear)" => Ok(edge(EdgeType::Linear)),
            "Edge:Circular" | "Edge(Circular)" => Ok(edge(EdgeType::Circular)),
            "Edge:Elliptical" | "Edge(Elliptical)" => Ok(edge(EdgeType::Elliptical)),
            "Edge:BSpline" | "Edge(BSpline)" => Ok(edge(EdgeType::BSpline)),
            "Edge:NURBS" | "Edge(NURBS)" => Ok(edge(EdgeType::NURBS)),
            "Edge:Other" | "Edge(Other)" => Ok(edge(EdgeType::Other)),
            "Vertex" => Ok(EntityType::Vertex),
            "Axis" => Ok(EntityType::Axis),
            "Plane" => Ok(EntityType::Plane),
            "CoordinateSystem" => Ok(EntityType::CoordinateSystem),
            "Point" => vector.map(EntityType::Point).ok_or_else(||
                SerializationError::FormatError("Point entity is missing vector".into())),
            "Direction" => vector.map(EntityType::Direction).ok_or_else(||
                SerializationError::FormatError("Direction entity is missing vector".into())),
            _ => Err(SerializationError::FormatError(format!("Invalid mate entity type: {value}"))),
        }
    }

    pub(super) fn mate_geometry_to_schema(value: &GeometryData) -> MateGeometrySchema {
        match value {
            GeometryData::Plane { origin, normal } => MateGeometrySchema::Plane {
                origin: [origin.x, origin.y, origin.z], normal: [normal.x, normal.y, normal.z],
            },
            GeometryData::Cylinder { axis_origin, axis_direction, radius } => MateGeometrySchema::Cylindrical {
                origin: [axis_origin.x, axis_origin.y, axis_origin.z],
                axis: [axis_direction.x, axis_direction.y, axis_direction.z], radius: *radius,
            },
            GeometryData::Cone { apex, axis_direction, half_angle } => MateGeometrySchema::Conical {
                apex: [apex.x, apex.y, apex.z], axis: [axis_direction.x, axis_direction.y, axis_direction.z],
                half_angle: *half_angle,
            },
            GeometryData::Sphere { center, radius } => MateGeometrySchema::Spherical {
                center: [center.x, center.y, center.z], radius: *radius,
            },
            GeometryData::Torus { center, axis_direction, major_radius, minor_radius } => MateGeometrySchema::Toroidal {
                center: [center.x, center.y, center.z], axis: [axis_direction.x, axis_direction.y, axis_direction.z],
                major_radius: *major_radius, minor_radius: *minor_radius,
            },
            GeometryData::SurfaceSample { point, normal, normal_curvature } => {
                MateGeometrySchema::SurfaceSample {
                    point: [point.x, point.y, point.z],
                    normal: [normal.x, normal.y, normal.z],
                    normal_curvature: *normal_curvature,
                }
            }
            GeometryData::Line { origin, direction } => MateGeometrySchema::Line {
                origin: [origin.x, origin.y, origin.z], direction: [direction.x, direction.y, direction.z],
            },
            GeometryData::Circle { center, normal, radius } => MateGeometrySchema::Circular {
                center: [center.x, center.y, center.z], normal: [normal.x, normal.y, normal.z], radius: *radius,
            },
            GeometryData::Point { position } => MateGeometrySchema::Point {
                position: [position.x, position.y, position.z],
            },
            GeometryData::Axis { origin, direction } => MateGeometrySchema::Axis {
                origin: [origin.x, origin.y, origin.z],
                direction: [direction.x, direction.y, direction.z],
            },
        }
    }

    pub(super) fn mate_geometry_from_schema(value: &MateGeometrySchema) -> Option<GeometryData> {
        let point = |value: &[f32; 3]| XYZ::new(value[0], value[1], value[2]);
        match value {
            MateGeometrySchema::Plane { origin, normal } => Some(GeometryData::Plane { origin: point(origin), normal: point(normal) }),
            MateGeometrySchema::Cylindrical { origin, axis, radius } => Some(GeometryData::Cylinder {
                axis_origin: point(origin), axis_direction: point(axis), radius: *radius,
            }),
            MateGeometrySchema::Conical { apex, axis, half_angle } => Some(GeometryData::Cone {
                apex: point(apex), axis_direction: point(axis), half_angle: *half_angle,
            }),
            MateGeometrySchema::Spherical { center, radius } => Some(GeometryData::Sphere { center: point(center), radius: *radius }),
            MateGeometrySchema::Toroidal { center, axis, major_radius, minor_radius } => Some(GeometryData::Torus {
                center: point(center), axis_direction: point(axis), major_radius: *major_radius, minor_radius: *minor_radius,
            }),
            MateGeometrySchema::SurfaceSample { point: sample, normal, normal_curvature } => {
                Some(GeometryData::SurfaceSample {
                    point: point(sample),
                    normal: point(normal),
                    normal_curvature: *normal_curvature,
                })
            }
            MateGeometrySchema::Line { origin, direction } => Some(GeometryData::Line { origin: point(origin), direction: point(direction) }),
            MateGeometrySchema::Circular { center, normal, radius } => Some(GeometryData::Circle {
                center: point(center), normal: point(normal), radius: *radius,
            }),
            MateGeometrySchema::Point { position } => Some(GeometryData::Point {
                position: point(position),
            }),
            MateGeometrySchema::Axis { origin, direction } => Some(GeometryData::Axis {
                origin: point(origin),
                direction: point(direction),
            }),
        }
    }
}
