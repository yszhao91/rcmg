//! 装配工艺序列 schema 转换。

use super::*;
use crate::serialization::{AssemblySequenceSchema, AssemblyStepSchema};

impl AssemblySerializer {
    pub(super) fn sequence_to_schema(value: &AssemblySequence) -> AssemblySequenceSchema {
        AssemblySequenceSchema {
            id: value.id.raw().to_string(),
            name: value.name.clone(),
            direction: direction_name(value.direction).to_string(),
            steps: value.steps.iter().map(step_to_schema).collect(),
            properties: value.properties.clone(),
        }
    }

    pub(super) fn sequence_from_schema(
        value: &AssemblySequenceSchema,
    ) -> Result<AssemblySequence, SerializationError> {
        let id = AssemblySequenceId::new(parse_id(&value.id, "装配序列")?);
        let mut sequence = AssemblySequence::new(id, value.name.clone(), parse_direction(&value.direction)?);
        sequence.properties = value.properties.clone();
        sequence.steps = value.steps.iter().map(step_from_schema).collect::<Result<_, _>>()?;
        Ok(sequence)
    }
}

fn step_to_schema(value: &AssemblyStep) -> AssemblyStepSchema {
    AssemblyStepSchema {
        id: value.id.raw().to_string(),
        name: value.name.clone(),
        kind: kind_name(value.kind).to_string(),
        component_ids: value.component_ids.iter().map(|id| id.raw().to_string()).collect(),
        predecessors: value.predecessors.iter().map(|id| id.raw().to_string()).collect(),
        tools: value.tools.clone(),
        station: value.station.clone(),
        estimated_duration_seconds: value.estimated_duration_seconds,
        instruction: value.instruction.clone(),
        safety_notes: value.safety_notes.clone(),
        configuration: value.configuration.map(|id| id.raw().to_string()),
        properties: value.properties.clone(),
    }
}

fn step_from_schema(value: &AssemblyStepSchema) -> Result<AssemblyStep, SerializationError> {
    let mut step = AssemblyStep::new(
        AssemblyStepId::new(parse_id(&value.id, "装配工序")?),
        value.name.clone(),
        parse_kind(&value.kind)?,
    );
    step.component_ids = value.component_ids.iter().map(|id| {
        parse_id(id, "工序组件").map(ComponentId::new)
    }).collect::<Result<_, _>>()?;
    step.predecessors = value.predecessors.iter().map(|id| {
        parse_id(id, "前置工序").map(AssemblyStepId::new)
    }).collect::<Result<_, _>>()?;
    step.tools = value.tools.clone();
    step.station = value.station.clone();
    step.estimated_duration_seconds = value.estimated_duration_seconds;
    step.instruction = value.instruction.clone();
    step.safety_notes = value.safety_notes.clone();
    step.configuration = value.configuration.as_deref()
        .map(|id| parse_id(id, "工序配置").map(ConfigurationId::new)).transpose()?;
    step.properties = value.properties.clone();
    Ok(step)
}

fn parse_id(value: &str, label: &str) -> Result<u64, SerializationError> {
    value.parse().map_err(|_| SerializationError::FormatError(
        format!("{label} ID 无效: {value}"),
    ))
}

fn direction_name(value: AssemblySequenceDirection) -> &'static str {
    match value { AssemblySequenceDirection::Assembly => "assembly", AssemblySequenceDirection::Disassembly => "disassembly", AssemblySequenceDirection::Service => "service" }
}

fn parse_direction(value: &str) -> Result<AssemblySequenceDirection, SerializationError> {
    match value {
        "assembly" => Ok(AssemblySequenceDirection::Assembly),
        "disassembly" => Ok(AssemblySequenceDirection::Disassembly),
        "service" => Ok(AssemblySequenceDirection::Service),
        _ => Err(SerializationError::FormatError(format!("未知装配序列方向: {value}"))),
    }
}

fn kind_name(value: AssemblyStepKind) -> &'static str {
    match value {
        AssemblyStepKind::Insert => "insert", AssemblyStepKind::Remove => "remove",
        AssemblyStepKind::Fasten => "fasten", AssemblyStepKind::Unfasten => "unfasten",
        AssemblyStepKind::Join => "join", AssemblyStepKind::Separate => "separate",
        AssemblyStepKind::Adjust => "adjust", AssemblyStepKind::Inspect => "inspect",
        AssemblyStepKind::Mark => "mark", AssemblyStepKind::Custom => "custom",
    }
}

fn parse_kind(value: &str) -> Result<AssemblyStepKind, SerializationError> {
    match value {
        "insert" => Ok(AssemblyStepKind::Insert), "remove" => Ok(AssemblyStepKind::Remove),
        "fasten" => Ok(AssemblyStepKind::Fasten), "unfasten" => Ok(AssemblyStepKind::Unfasten),
        "join" => Ok(AssemblyStepKind::Join), "separate" => Ok(AssemblyStepKind::Separate),
        "adjust" => Ok(AssemblyStepKind::Adjust), "inspect" => Ok(AssemblyStepKind::Inspect),
        "mark" => Ok(AssemblyStepKind::Mark), "custom" => Ok(AssemblyStepKind::Custom),
        _ => Err(SerializationError::FormatError(format!("未知装配工序类型: {value}"))),
    }
}
