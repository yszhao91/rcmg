//! 原生传动关系的装配参考重捕获。

use alloc::{collections::BTreeMap, string::{String, ToString}, vec::Vec};

use super::{
    CoordinateKind, MechanismError, MechanismSystem, TransmissionKind,
    scalar_equations::expected_position,
};

/// 传动参考参数的物理语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransmissionReferenceParameter {
    /// 角向零位相位参数。
    Phase,
    /// 线向零位偏移参数。
    Offset,
}

/// 从当前机构状态捕获的传动参考及捕获前原始残差。
#[derive(Debug, Clone, PartialEq)]
pub struct TransmissionReferenceCapture {
    /// 被捕获传动的稳定标识。
    pub transmission_id: String,
    /// 被更新参考参数的物理语义。
    pub parameter: TransmissionReferenceParameter,
    /// 输出坐标的物理维度。
    pub coordinate_kind: CoordinateKind,
    /// 捕获前的参考参数。
    pub previous_reference: f64,
    /// 使当前姿态成为零残差基准的参考参数。
    pub captured_reference: f64,
    /// 捕获前的原始传动残差。
    pub raw_residual: f64,
}

/// 把指定传动的当前姿态设为零残差装配基准。
pub fn capture_transmission_reference(
    system: &MechanismSystem,
    transmission_id: &str,
) -> Result<TransmissionReferenceCapture, MechanismError> {
    let transmission = system.transmissions.iter()
        .find(|item| item.id == transmission_id)
        .ok_or_else(|| MechanismError::InvalidDefinition(
            alloc::format!("传动不存在: {transmission_id}")))?;
    let indices = system.coordinates.iter().enumerate()
        .map(|(index, item)| (item.id.clone(), index))
        .collect::<BTreeMap<_, _>>();
    let positions = system.coordinates.iter().map(|item| item.position).collect::<Vec<_>>();
    let mut expected = expected_position(&transmission.kind, &positions, &indices)?;
    if expected.len() != 1 {
        return Err(MechanismError::InvalidDefinition(
            "传动参考捕获要求一个稳定输出坐标".to_string()));
    }
    let (output_id, target) = expected.pop().expect("长度已经验证");
    let output_index = indices.get(&output_id).copied()
        .ok_or_else(|| MechanismError::MissingCoordinate(output_id.clone()))?;
    let output = &system.coordinates[output_index];
    let raw_residual = output.position - target;
    let (parameter, previous_reference) = reference(&transmission.kind);
    let sensitivity = if matches!(&transmission.kind, TransmissionKind::Differential { .. }) {
        2.0
    } else {
        1.0
    };
    Ok(TransmissionReferenceCapture {
        transmission_id: transmission.id.clone(),
        parameter,
        coordinate_kind: output.kind,
        previous_reference,
        captured_reference: previous_reference + raw_residual / sensitivity,
        raw_residual,
    })
}

fn reference(kind: &TransmissionKind) -> (TransmissionReferenceParameter, f64) {
    match kind {
        TransmissionKind::Gear { phase, .. }
        | TransmissionKind::Belt { phase, .. }
        | TransmissionKind::Chain { phase, .. }
        | TransmissionKind::Universal { phase, .. }
        | TransmissionKind::Planetary { phase, .. }
        | TransmissionKind::Differential { phase, .. } =>
            (TransmissionReferenceParameter::Phase, *phase),
        TransmissionKind::RackPinion { offset, .. }
        | TransmissionKind::Screw { offset, .. }
        | TransmissionKind::LinearCoupler { offset, .. }
        | TransmissionKind::CamFollower { offset, .. } =>
            (TransmissionReferenceParameter::Offset, *offset),
    }
}
