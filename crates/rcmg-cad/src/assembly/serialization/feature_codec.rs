//! 装配序列化职责模块。

use super::*;

impl AssemblySerializer {
    /// 将运行时装配特征转换为稳定 schema。
    pub fn feature_to_schema(feature: &AssemblyFeature) -> AssemblyFeatureSchema {
        match feature {
            AssemblyFeature::Hole(hole) => AssemblyFeatureSchema::Hole(AssemblyHoleSchema {
                name: hole.name.clone(),
                hole_type: format!("{:?}", hole.hole_type),
                position: [hole.position.x, hole.position.y, hole.position.z],
                direction: [hole.direction.x, hole.direction.y, hole.direction.z],
                diameter: Self::parametric_value_to_schema(&hole.diameter),
                depth: Self::parametric_value_to_schema(&hole.depth),
                affected_components: hole
                    .affected_components
                    .iter()
                    .map(|id| format!("{}", id))
                    .collect(),
            }),
            AssemblyFeature::Pattern(pattern) => {
                let pattern_type_schema = match &pattern.pattern_type {
                    PatternType::Linear { direction, spacing } => PatternTypeSchema::Linear {
                        direction: [direction.x, direction.y, direction.z],
                        spacing: Self::parametric_value_to_schema(spacing),
                    },
                    PatternType::Circular {
                        axis_position,
                        axis_direction,
                        angle_spacing,
                    } => PatternTypeSchema::Circular {
                        axis_position: [axis_position.x, axis_position.y, axis_position.z],
                        axis_direction: [axis_direction.x, axis_direction.y, axis_direction.z],
                        angle_spacing: Self::parametric_value_to_schema(angle_spacing),
                    },
                    PatternType::Rectangular {
                        direction1,
                        spacing1,
                        count1,
                        direction2,
                        spacing2,
                        count2,
                    } => PatternTypeSchema::Rectangular {
                        direction1: [direction1.x, direction1.y, direction1.z],
                        spacing1: Self::parametric_value_to_schema(spacing1),
                        count1: Self::parametric_value_to_schema(count1),
                        direction2: [direction2.x, direction2.y, direction2.z],
                        spacing2: Self::parametric_value_to_schema(spacing2),
                        count2: Self::parametric_value_to_schema(count2),
                    },
                };

                AssemblyFeatureSchema::Pattern(AssemblyPatternSchema {
                    name: pattern.name.clone(),
                    pattern_type: pattern_type_schema,
                    source_component: format!("{}", pattern.source_component),
                    count: Self::parametric_value_to_schema(&pattern.count),
                })
            }
            AssemblyFeature::Cut(cut) => {
                let cut_type_schema = match &cut.cut_type {
                    CutType::Extrude { depth, profile } => CutTypeSchema::Extrude {
                        depth: Self::parametric_value_to_schema(depth),
                        profile: profile.iter().map(|p| [p.x, p.y, p.z]).collect(),
                    },
                    CutType::Revolve {
                        angle,
                        axis,
                        profile,
                    } => CutTypeSchema::Revolve {
                        angle: Self::parametric_value_to_schema(angle),
                        axis: [axis.x, axis.y, axis.z],
                        profile: profile.iter().map(|p| [p.x, p.y, p.z]).collect(),
                    },
                    CutType::Sweep { path, profile } => CutTypeSchema::Sweep {
                        path: path.iter().map(|p| [p.x, p.y, p.z]).collect(),
                        profile: profile.iter().map(|p| [p.x, p.y, p.z]).collect(),
                    },
                };

                AssemblyFeatureSchema::Cut(AssemblyCutSchema {
                    name: cut.name.clone(),
                    cut_type: cut_type_schema,
                    position: [cut.position.x, cut.position.y, cut.position.z],
                    direction: [cut.direction.x, cut.direction.y, cut.direction.z],
                    affected_components: cut
                        .affected_components
                        .iter()
                        .map(|id| format!("{}", id))
                        .collect(),
                })
            }
            AssemblyFeature::Weld(weld) => {
                let weld_type_schema = match &weld.weld_type {
                    WeldType::Fillet { leg_size, length } => WeldTypeSchema::Fillet {
                        leg_size: Self::parametric_value_to_schema(leg_size),
                        length: Self::parametric_value_to_schema(length),
                    },
                    WeldType::Butt { width, length } => WeldTypeSchema::Butt {
                        width: Self::parametric_value_to_schema(width),
                        length: Self::parametric_value_to_schema(length),
                    },
                    WeldType::Spot { diameter } => WeldTypeSchema::Spot {
                        diameter: Self::parametric_value_to_schema(diameter),
                    },
                };

                AssemblyFeatureSchema::Weld(WeldFeatureSchema {
                    name: weld.name.clone(),
                    weld_type: weld_type_schema,
                    component1: format!("{}", weld.component1),
                    component2: format!("{}", weld.component2),
                    position: [weld.position.x, weld.position.y, weld.position.z],
                    direction: [weld.direction.x, weld.direction.y, weld.direction.z],
                })
            }
            AssemblyFeature::Mirror(mirror) => {
                AssemblyFeatureSchema::Mirror(AssemblyMirrorSchema {
                    name: mirror.name.clone(),
                    source_component: format!("{}", mirror.source_component),
                    plane_position: [
                        mirror.plane_position.x,
                        mirror.plane_position.y,
                        mirror.plane_position.z,
                    ],
                    plane_normal: [
                        mirror.plane_normal.x,
                        mirror.plane_normal.y,
                        mirror.plane_normal.z,
                    ],
                })
            }
        }
    }

    pub(super) fn parametric_value_to_schema(value: &ParametricValue) -> ParametricValueSchema {
        match value {
            ParametricValue::Constant(v) => ParametricValueSchema::Constant(*v),
            ParametricValue::Parameter(param_id) => {
                ParametricValueSchema::Parameter(format!("{}", param_id.0))
            }
            ParametricValue::Expression(expression) => ParametricValueSchema::ExpressionAst(
                crate::serialization::expression_to_schema(expression),
            ),
        }
    }

    pub(super) fn parametric_value_from_schema(
        schema: &ParametricValueSchema,
    ) -> Result<ParametricValue, AssemblyError> {
        match schema {
            ParametricValueSchema::Constant(v) => Ok(ParametricValue::Constant(*v)),
            ParametricValueSchema::Parameter(id_str) => {
                let id = id_str.parse::<u64>().map_err(|_| {
                    AssemblyError::SerializationError(format!("Invalid parameter ID: {}", id_str))
                })?;
                Ok(ParametricValue::Parameter(ParameterId(id)))
            }
            ParametricValueSchema::Expression(value) => Err(AssemblyError::SerializationError(
                format!("旧字符串表达式无法无损迁移，请使用 AST schema: {value}"),
            )),
            ParametricValueSchema::ExpressionAst(expression) =>
                crate::serialization::expression_from_schema(expression)
                    .map(ParametricValue::Expression)
                    .map_err(|error| AssemblyError::SerializationError(format!(
                        "表达式 AST 恢复失败: {error:?}",
                    ))),
        }
    }

    /// 从稳定 schema 恢复运行时装配特征。
    pub fn feature_from_schema(
        schema: &AssemblyFeatureSchema,
    ) -> Result<AssemblyFeature, AssemblyError> {
        use crate::assembly::features::*;

        match schema {
            AssemblyFeatureSchema::Hole(hole_schema) => {
                let hole_type = match hole_schema.hole_type.as_str() {
                    "Simple" => HoleType::Simple,
                    "Countersink" => HoleType::Countersink,
                    "Counterbore" => HoleType::Counterbore,
                    "Threaded" => HoleType::Threaded,
                    _ => {
                        return Err(AssemblyError::SerializationError(format!(
                            "Unknown hole type: {}",
                            hole_schema.hole_type
                        )));
                    }
                };

                Ok(AssemblyFeature::Hole(AssemblyHole {
                    name: hole_schema.name.clone(),
                    hole_type,
                    position: XYZ::new(
                        hole_schema.position[0],
                        hole_schema.position[1],
                        hole_schema.position[2],
                    ),
                    direction: XYZ::new(
                        hole_schema.direction[0],
                        hole_schema.direction[1],
                        hole_schema.direction[2],
                    ),
                    diameter: Self::parametric_value_from_schema(&hole_schema.diameter)?,
                    depth: Self::parametric_value_from_schema(&hole_schema.depth)?,
                    affected_components: hole_schema
                        .affected_components
                        .iter()
                        .filter_map(|s| s.parse::<usize>().ok())
                        .collect(),
                }))
            }
            AssemblyFeatureSchema::Pattern(pattern_schema) => {
                let pattern_type = match &pattern_schema.pattern_type {
                    PatternTypeSchema::Linear { direction, spacing } => PatternType::Linear {
                        direction: XYZ::new(direction[0], direction[1], direction[2]),
                        spacing: Self::parametric_value_from_schema(spacing)?,
                    },
                    PatternTypeSchema::Circular {
                        axis_position,
                        axis_direction,
                        angle_spacing,
                    } => PatternType::Circular {
                        axis_position: XYZ::new(
                            axis_position[0],
                            axis_position[1],
                            axis_position[2],
                        ),
                        axis_direction: XYZ::new(
                            axis_direction[0],
                            axis_direction[1],
                            axis_direction[2],
                        ),
                        angle_spacing: Self::parametric_value_from_schema(angle_spacing)?,
                    },
                    PatternTypeSchema::Rectangular {
                        direction1,
                        spacing1,
                        count1,
                        direction2,
                        spacing2,
                        count2,
                    } => PatternType::Rectangular {
                        direction1: XYZ::new(direction1[0], direction1[1], direction1[2]),
                        spacing1: Self::parametric_value_from_schema(spacing1)?,
                        count1: Self::parametric_value_from_schema(count1)?,
                        direction2: XYZ::new(direction2[0], direction2[1], direction2[2]),
                        spacing2: Self::parametric_value_from_schema(spacing2)?,
                        count2: Self::parametric_value_from_schema(count2)?,
                    },
                };

                Ok(AssemblyFeature::Pattern(AssemblyPattern {
                    name: pattern_schema.name.clone(),
                    pattern_type,
                    source_component: pattern_schema.source_component.parse::<usize>().map_err(
                        |_| {
                            AssemblyError::SerializationError(
                                "Invalid source component ID".to_string(),
                            )
                        },
                    )?,
                    count: Self::parametric_value_from_schema(&pattern_schema.count)?,
                }))
            }
            AssemblyFeatureSchema::Cut(cut_schema) => {
                let cut_type = match &cut_schema.cut_type {
                    CutTypeSchema::Extrude { depth, profile } => CutType::Extrude {
                        depth: Self::parametric_value_from_schema(depth)?,
                        profile: profile.iter().map(|p| XYZ::new(p[0], p[1], p[2])).collect(),
                    },
                    CutTypeSchema::Revolve {
                        angle,
                        axis,
                        profile,
                    } => CutType::Revolve {
                        angle: Self::parametric_value_from_schema(angle)?,
                        axis: XYZ::new(axis[0], axis[1], axis[2]),
                        profile: profile.iter().map(|p| XYZ::new(p[0], p[1], p[2])).collect(),
                    },
                    CutTypeSchema::Sweep { path, profile } => CutType::Sweep {
                        path: path.iter().map(|p| XYZ::new(p[0], p[1], p[2])).collect(),
                        profile: profile.iter().map(|p| XYZ::new(p[0], p[1], p[2])).collect(),
                    },
                };

                Ok(AssemblyFeature::Cut(AssemblyCut {
                    name: cut_schema.name.clone(),
                    cut_type,
                    position: XYZ::new(
                        cut_schema.position[0],
                        cut_schema.position[1],
                        cut_schema.position[2],
                    ),
                    direction: XYZ::new(
                        cut_schema.direction[0],
                        cut_schema.direction[1],
                        cut_schema.direction[2],
                    ),
                    affected_components: cut_schema
                        .affected_components
                        .iter()
                        .filter_map(|s| s.parse::<usize>().ok())
                        .collect(),
                }))
            }
            AssemblyFeatureSchema::Weld(weld_schema) => {
                let weld_type = match &weld_schema.weld_type {
                    WeldTypeSchema::Fillet { leg_size, length } => WeldType::Fillet {
                        leg_size: Self::parametric_value_from_schema(leg_size)?,
                        length: Self::parametric_value_from_schema(length)?,
                    },
                    WeldTypeSchema::Butt { width, length } => WeldType::Butt {
                        width: Self::parametric_value_from_schema(width)?,
                        length: Self::parametric_value_from_schema(length)?,
                    },
                    WeldTypeSchema::Spot { diameter } => WeldType::Spot {
                        diameter: Self::parametric_value_from_schema(diameter)?,
                    },
                };

                Ok(AssemblyFeature::Weld(WeldFeature {
                    name: weld_schema.name.clone(),
                    weld_type,
                    component1: weld_schema.component1.parse::<usize>().map_err(|_| {
                        AssemblyError::SerializationError("Invalid component1 ID".to_string())
                    })?,
                    component2: weld_schema.component2.parse::<usize>().map_err(|_| {
                        AssemblyError::SerializationError("Invalid component2 ID".to_string())
                    })?,
                    position: XYZ::new(
                        weld_schema.position[0],
                        weld_schema.position[1],
                        weld_schema.position[2],
                    ),
                    direction: XYZ::new(
                        weld_schema.direction[0],
                        weld_schema.direction[1],
                        weld_schema.direction[2],
                    ),
                }))
            }
            AssemblyFeatureSchema::Mirror(mirror_schema) => {
                Ok(AssemblyFeature::Mirror(AssemblyMirror {
                    name: mirror_schema.name.clone(),
                    source_component: mirror_schema.source_component.parse::<usize>().map_err(
                        |_| {
                            AssemblyError::SerializationError(
                                "Invalid source component ID".to_string(),
                            )
                        },
                    )?,
                    plane_position: XYZ::new(
                        mirror_schema.plane_position[0],
                        mirror_schema.plane_position[1],
                        mirror_schema.plane_position[2],
                    ),
                    plane_normal: XYZ::new(
                        mirror_schema.plane_normal[0],
                        mirror_schema.plane_normal[1],
                        mirror_schema.plane_normal[2],
                    ),
                }))
            }
        }
    }
}
