//! 装配体序列化支持
//!
//! 实现装配体与序列化 schema 之间的转换

extern crate alloc;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::serialization::schema::{
    AdvancedMateSchema, AssemblyCutSchema, AssemblyFeatureSchema, AssemblyHoleSchema,
    AssemblyMetadataSchema, AssemblyMirrorSchema, AssemblyPatternSchema, AssemblySchema,
    AssemblyTreeSchema, ComponentSchema, ConfigurationSchema, CutTypeSchema, MateEntitySchema,
    MateGeometrySchema, MateReferenceFrameSchema, MateReferenceStateSchema, MateSchema,
    MateTypeSchema, MechanicalMateSchema, ParametricValueSchema,
    ConfigurationValueSchema,
    PartLibraryEntrySchema, PartReferenceSchema, PatternTypeSchema, SerializationError,
    StandardMateSchema, TangentContactModeSchema, TransformSchema, TreeNodeSchema,
    WeldFeatureSchema, WeldTypeSchema,
};

use super::{
    AdvancedMate, Alignment, Assembly, AssemblyError, AssemblyFeature, AssemblyNode, AssemblyTree,
    AssemblySequence, AssemblySequenceDirection, AssemblySequenceId, AssemblyStep, AssemblyStepId,
    AssemblyStepKind, ComponentId,
    ComponentInstance, Configuration, ConfigurationId, ParameterValue, MateConstraint, MateEntity,
    MateId, MateReferenceState,
    MateType, MechanicalMate, PartFormat, PartId, PartReference, StandardMate,
    TangentContactMode, TreePath,
    EntityType, FaceType, EdgeType, GeometryData,
};

use super::features::{CutType, PatternType, WeldType};

use crate::features_parametric::ParametricValue;
use crate::parametric::ParameterId;
use rcmg_core::XYZ;
/// 将装配体转换为稳定 schema。
pub fn to_schema(assembly: &Assembly) -> AssemblySchema {
    AssemblySerializer::to_schema(assembly)
        .unwrap_or_else(|_| AssemblySchema::new(assembly.name.clone()))
}

/// 从稳定 schema 创建装配体。
pub fn from_schema(schema: &AssemblySchema) -> Result<Assembly, super::AssemblyError> {
    AssemblySerializer::from_schema(schema).map_err(|error| {
        super::AssemblyError::SerializationError(alloc::format!("反序列化失败: {error:?}"))
    })
}

/// 装配体与稳定 schema 的无状态转换器。
pub struct AssemblySerializer;

mod configuration_codec;
mod document_codec;
mod feature_codec;
mod mate_codec;
mod reference_codec;
mod reference_state_codec;
mod sequence_codec;
mod tree_codec;

pub(super) fn hex_encode(data: &[u8]) -> String {
    data.iter().map(|byte| format!("{byte:02x}")).collect::<Vec<_>>().join("")
}

pub(super) fn hex_decode(value: &str) -> Result<Vec<u8>, String> {
    if !value.len().is_multiple_of(2) { return Err("Invalid hex string length".to_string()); }
    (0..value.len()).step_by(2).map(|index| {
        u8::from_str_radix(&value[index..index + 2], 16)
            .map_err(|error| format!("Invalid hex: {error}"))
    }).collect()
}

#[cfg(test)]
#[path = "serialization/tests.rs"]
mod tests;
