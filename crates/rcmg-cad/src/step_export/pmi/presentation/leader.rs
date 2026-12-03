//! AP242 Edition 3 placeholder leader-line 实体编码。

use alloc::{format, vec, vec::Vec};

use crate::exchange::{
    Ap242LeaderLine, Ap242LeaderLineKind, Ap242LeaderPoint, Ap242LeaderPointSymbol,
};

use super::super::super::StepExportError;
use super::super::super::bindings::{StepEntityCatalog, StepPmiTargetBinding};
use super::super::super::writer::{StepWriter, refs, step_number_f64};

pub(super) fn write_all(
    writer: &mut StepWriter,
    lines: &[Ap242LeaderLine],
    bindings: &[StepPmiTargetBinding],
    entities: &StepEntityCatalog,
) -> Result<Vec<i32>, StepExportError> {
    let mut output = vec![0; lines.len()];
    for (index, line) in lines.iter().enumerate() {
        if !matches!(line.kind, Ap242LeaderLineKind::Auxiliary { .. }) {
            output[index] = write_line(writer, line, None, bindings, entities)?;
        }
    }
    for (index, line) in lines.iter().enumerate() {
        let Ap242LeaderLineKind::Auxiliary { controlling_leader } = line.kind else {
            continue;
        };
        let controller = output
            .get(controlling_leader)
            .copied()
            .filter(|entity| *entity > 0)
            .ok_or_else(|| {
                StepExportError::InvalidInput(format!(
                    "辅助 PMI 引线 {index} 的控制引线 {controlling_leader} 无效",
                ))
            })?;
        output[index] = write_line(writer, line, Some(controller), bindings, entities)?;
    }
    Ok(output)
}

fn write_line(
    writer: &mut StepWriter,
    line: &Ap242LeaderLine,
    controller: Option<i32>,
    bindings: &[StepPmiTargetBinding],
    entities: &StepEntityCatalog,
) -> Result<i32, StepExportError> {
    let points = line
        .points
        .iter()
        .map(|point| write_point(writer, point, bindings, entities))
        .collect::<Result<Vec<_>, _>>()?;
    let value = match line.kind {
        Ap242LeaderLineKind::AnnotationToModel => {
            format!("ANNOTATION_TO_MODEL_LEADER_LINE('',{})", refs(&points),)
        }
        Ap242LeaderLineKind::AnnotationToAnnotation => {
            format!("ANNOTATION_TO_ANNOTATION_LEADER_LINE('',{})", refs(&points),)
        }
        Ap242LeaderLineKind::Auxiliary { .. } => format!(
            "AUXILIARY_LEADER_LINE('',{},#{})",
            refs(&points),
            controller.expect("辅助引线必须在第二阶段写入"),
        ),
    };
    Ok(writer.add(value))
}

fn write_point(
    writer: &mut StepWriter,
    point: &Ap242LeaderPoint,
    bindings: &[StepPmiTargetBinding],
    entities: &StepEntityCatalog,
) -> Result<i32, StepExportError> {
    let coordinates = tuple3(point.position);
    let symbol = symbol(point.symbol);
    let value = if let Some(surface) = &point.associated_surface {
        let binding = bindings
            .iter()
            .find(|binding| {
                binding.source_id == surface.source_id
                    && binding.persistent_name == surface.persistent_name
            })
            .ok_or_else(|| {
                StepExportError::InvalidInput(format!(
                    "PMI 引线曲面没有 STEP 拓扑绑定: {}/{}",
                    surface.source_id, surface.persistent_name,
                ))
            })?;
        let face = entities.resolve(binding.element).ok_or_else(|| {
            StepExportError::InvalidInput(format!(
                "PMI 引线曲面没有 STEP 实体: {}/{}",
                surface.source_id, surface.persistent_name,
            ))
        })?;
        format!("APLL_POINT_WITH_SURFACE('',{coordinates},{symbol},#{face})")
    } else {
        format!("APLL_POINT('',{coordinates},{symbol})")
    };
    Ok(writer.add(value))
}

fn tuple3(value: [f64; 3]) -> alloc::string::String {
    format!(
        "({},{},{})",
        step_number_f64(value[0]),
        step_number_f64(value[1]),
        step_number_f64(value[2]),
    )
}

const fn symbol(value: Ap242LeaderPointSymbol) -> &'static str {
    match value {
        Ap242LeaderPointSymbol::Circle => ".CIRCLE.",
        Ap242LeaderPointSymbol::Dot => ".DOT.",
        Ap242LeaderPointSymbol::InternalPairForwardArrowhead => ".INTERNAL_PAIR_FORWARD_ARROWHEAD.",
        Ap242LeaderPointSymbol::InternalPairReverseArrowhead => ".INTERNAL_PAIR_REVERSE_ARROWHEAD.",
        Ap242LeaderPointSymbol::None => ".NONE.",
        Ap242LeaderPointSymbol::PositiveArrowhead => ".POSITIVE_ARROWHEAD.",
        Ap242LeaderPointSymbol::Triangle => ".TRIANGLE.",
    }
}
