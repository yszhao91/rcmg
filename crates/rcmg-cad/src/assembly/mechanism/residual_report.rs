//! 机构残差块合同、秩分析和结构化诊断。

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};
use rcmg_linalg::{DenseMatrix, DensePivotedQr, DenseRankOptions, analyze_dense_rank};

use super::{
    ContactKind, CoordinateKind, GeneralizedCoordinate, JointKind, MechanismError, MechanismSystem,
    TransmissionKind, constraint_manifold, kinematics,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// 机构残差块的来源类别。
pub enum MechanismResidualClass {
    /// 传动关系残差。
    Transmission,
    /// 接触或限位残差。
    Contact,
    /// 运动副闭合残差。
    JointClosure,
    /// 主动驱动残差。
    Driver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// 机构残差的物理量纲。
pub enum MechanismResidualUnit {
    /// 线位移量纲。
    Linear,
    /// 转角量纲。
    Angular,
    /// 无量纲。
    Dimensionless,
    /// 同时涉及线位移和转角的混合量纲。
    Mixed,
}

/// 一个可追溯到领域关系的连续残差块。
#[derive(Debug, Clone, PartialEq)]
pub struct MechanismResidualBlock {
    /// 残差块稳定标识。
    pub id: String,
    /// 产生该残差块的关系标识。
    pub relation_id: String,
    /// 残差来源类别。
    pub class: MechanismResidualClass,
    /// 参与该残差块的广义坐标标识。
    pub coordinates: Vec<String>,
    /// 在完整残差向量中的起始行。
    pub row_start: usize,
    /// 残差标量方程数量。
    pub dimension: usize,
    /// 残差物理量纲。
    pub unit: MechanismResidualUnit,
    /// 用于无量纲化的特征尺度。
    pub scale: f64,
    /// 未缩放的残差值。
    pub residuals: Vec<f64>,
    /// 该块中的最大无量纲残差。
    pub maximum_scaled_residual: f64,
}

/// 机构约束系统的秩、自由度、冲突和冗余诊断。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MechanismConstraintReport {
    /// 广义坐标总数。
    pub coordinate_count: usize,
    /// 标量残差方程总数。
    pub residual_dimension: usize,
    /// 位置 Jacobian 的数值秩。
    pub position_rank: usize,
    /// 线性化后的剩余自由度。
    pub remaining_degrees_of_freedom: usize,
    /// 全系统最大无量纲残差。
    pub maximum_scaled_residual: f64,
    /// 线位移残差的特征尺度。
    pub linear_scale: f64,
    /// 转角残差的特征尺度。
    pub angular_scale: f64,
    /// 数值秩判定阈值。
    pub rank_tolerance: f64,
    /// 位置 Jacobian 的奇异值。
    pub singular_values: Vec<f64>,
    /// 原始条件数。
    pub condition_number: f64,
    /// 忽略数值零奇异值后的有效条件数。
    pub effective_condition_number: f64,
    /// 秩分解是否在预算内收敛。
    pub decomposition_converged: bool,
    /// 按求解顺序排列的残差块。
    pub blocks: Vec<MechanismResidualBlock>,
    /// 超过容差的关系标识。
    pub unsatisfied_relation_ids: Vec<String>,
    /// 参与线性化冲突集的关系标识。
    pub conflicting_relation_ids: Vec<String>,
    /// 在线性化点发现的局部最小冲突集。
    pub linearized_conflict_sets: Vec<Vec<String>>,
    /// 不增加位置 Jacobian 秩的关系标识。
    pub redundant_relation_ids: Vec<String>,
}

pub(super) fn analyze(
    system: &MechanismSystem,
    coordinates: &[GeneralizedCoordinate],
    time: f64,
    tolerance: f64,
) -> Result<MechanismConstraintReport, MechanismError> {
    let linearization =
        constraint_manifold::report_linearization(system, coordinates, time, tolerance)?;
    let kinds = coordinates
        .iter()
        .map(|value| (value.id.as_str(), value.kind))
        .collect::<BTreeMap<_, _>>();
    let closures = kinematics::solve(
        &system.component_poses,
        &system.joints,
        coordinates,
        tolerance,
    )
    .map_err(MechanismError::InvalidDefinition)?
    .closures;
    let mut blocks = Vec::new();
    let mut row = 0;
    for relation in system.transmissions.iter().filter(|value| value.enabled) {
        let ids = transmission_coordinates(&relation.kind);
        push_block(
            &mut blocks,
            &linearization.residual,
            &mut row,
            ResidualBlockRequest {
                id: relation.id.clone(),
                relation_id: relation.id.clone(),
                class: MechanismResidualClass::Transmission,
                coordinates: ids.clone(),
                dimension: 1,
                unit: transmission_residual_unit(&relation.kind, &kinds),
            },
        )?;
    }
    for relation in system.contacts.iter().filter(|value| value.enabled) {
        let ids = contact_coordinates(&relation.kind);
        push_block(
            &mut blocks,
            &linearization.residual,
            &mut row,
            ResidualBlockRequest {
                id: relation.id.clone(),
                relation_id: relation.id.clone(),
                class: MechanismResidualClass::Contact,
                coordinates: ids.clone(),
                dimension: 1,
                unit: unit_for(&ids, &kinds),
            },
        )?;
    }
    for (joint_id, _) in closures {
        let ids = system
            .joints
            .iter()
            .find(|joint| joint.id == joint_id)
            .map(|joint| joint_coordinates(&joint.kind))
            .unwrap_or_default();
        push_block(
            &mut blocks,
            &linearization.residual,
            &mut row,
            ResidualBlockRequest {
                id: alloc::format!("{joint_id}:translation"),
                relation_id: joint_id.clone(),
                class: MechanismResidualClass::JointClosure,
                coordinates: ids.clone(),
                dimension: 3,
                unit: MechanismResidualUnit::Linear,
            },
        )?;
        push_block(
            &mut blocks,
            &linearization.residual,
            &mut row,
            ResidualBlockRequest {
                id: alloc::format!("{joint_id}:rotation"),
                relation_id: joint_id,
                class: MechanismResidualClass::JointClosure,
                coordinates: ids,
                dimension: 3,
                unit: MechanismResidualUnit::Angular,
            },
        )?;
    }
    for relation in system.drivers.iter().filter(|value| value.enabled) {
        let ids = alloc::vec![relation.coordinate_id.clone()];
        push_block(
            &mut blocks,
            &linearization.residual,
            &mut row,
            ResidualBlockRequest {
                id: relation.id.clone(),
                relation_id: relation.id.clone(),
                class: MechanismResidualClass::Driver,
                coordinates: ids.clone(),
                dimension: 1,
                unit: unit_for(&ids, &kinds),
            },
        )?;
    }
    if row != linearization.residual.len() {
        return Err(MechanismError::InvalidDefinition(alloc::format!(
            "机构残差块维数 {row} 与装配残差维数 {} 不一致",
            linearization.residual.len()
        )));
    }
    let linear_scale = characteristic_linear_scale(system, coordinates);
    let angular_scale = 1.0;
    apply_characteristic_scales(&mut blocks, linear_scale, angular_scale);
    let rows = linearization.jacobian.to_rows();
    let rank_rows = scaled_jacobian_rows(&rows, &blocks);
    let has_columns = rows.first().is_some_and(|values| !values.is_empty());
    let rank_analysis = analyze_dense_rank(
        &rank_rows,
        DenseRankOptions {
            relative_tolerance: 1.0e-10,
        },
    )
    .map_err(|error| {
        MechanismError::InvalidDefinition(alloc::format!("机构位置 Jacobian 秩分析失败：{error}"))
    })?;
    let position_rank = rank_analysis.rank;
    let redundant_rows = if rows.is_empty() {
        Vec::new()
    } else {
        if !has_columns {
            // 无广义坐标时残差只描述固定闭环的一致性，所有行对自由度均无贡献。
            (0..rows.len()).collect()
        } else {
            let scaled_matrix = DenseMatrix::from_rows(&rank_rows).map_err(|error| {
                MechanismError::InvalidDefinition(alloc::format!(
                    "机构归一化 Jacobian 构造失败：{error}"
                ))
            })?;
            let factor = DensePivotedQr::decompose(&scaled_matrix.transpose(), 1.0e-10).map_err(
                |error| {
                    MechanismError::InvalidDefinition(alloc::format!(
                        "机构残差行相关性分析失败：{error}"
                    ))
                },
            )?;
            factor.column_permutation()[factor.rank().min(factor.column_permutation().len())..]
                .to_vec()
        }
    };
    let unsatisfied_relation_ids = unique(
        blocks
            .iter()
            .filter(|block| block.maximum_scaled_residual > tolerance)
            .map(|block| block.relation_id.clone()),
    );
    let redundant_relation_ids = unique(redundant_rows.into_iter().filter_map(|row| {
        blocks
            .iter()
            .find(|block| row >= block.row_start && row < block.row_start + block.dimension)
            .map(|block| block.relation_id.clone())
    }));
    let maximum_scaled_residual = blocks
        .iter()
        .map(|block| block.maximum_scaled_residual)
        .fold(0.0_f64, f64::max);
    let linearized_conflict_sets =
        find_linearized_conflict_sets(&blocks, &rows, &linearization.residual, tolerance)?;
    let conflicting_relation_ids = unique(linearized_conflict_sets.iter().flatten().cloned());
    Ok(MechanismConstraintReport {
        coordinate_count: coordinates.len(),
        residual_dimension: row,
        position_rank,
        remaining_degrees_of_freedom: coordinates.len().saturating_sub(position_rank),
        maximum_scaled_residual,
        linear_scale,
        angular_scale,
        rank_tolerance: rank_analysis.rank_threshold,
        singular_values: rank_analysis.singular_values,
        condition_number: rank_analysis.condition_number,
        effective_condition_number: rank_analysis.effective_condition_number,
        decomposition_converged: rank_analysis.decomposition_converged,
        blocks,
        unsatisfied_relation_ids,
        conflicting_relation_ids,
        linearized_conflict_sets,
        redundant_relation_ids,
    })
}

struct ResidualBlockRequest {
    id: String,
    relation_id: String,
    class: MechanismResidualClass,
    coordinates: Vec<String>,
    dimension: usize,
    unit: MechanismResidualUnit,
}

fn push_block(
    blocks: &mut Vec<MechanismResidualBlock>,
    values: &[f64],
    row: &mut usize,
    request: ResidualBlockRequest,
) -> Result<(), MechanismError> {
    let ResidualBlockRequest {
        id,
        relation_id,
        class,
        coordinates,
        dimension,
        unit,
    } = request;
    let end = row.saturating_add(dimension);
    if end > values.len() {
        return Err(MechanismError::InvalidDefinition(
            "机构残差块越过残差向量边界".into(),
        ));
    }
    let residuals = values[*row..end].to_vec();
    let scale = 1.0;
    let maximum_scaled_residual = residuals
        .iter()
        .map(|value| value.abs() / scale)
        .fold(0.0_f64, f64::max);
    blocks.push(MechanismResidualBlock {
        id,
        relation_id,
        class,
        coordinates,
        row_start: *row,
        dimension,
        unit,
        scale,
        residuals,
        maximum_scaled_residual,
    });
    *row = end;
    Ok(())
}

fn unit_for(ids: &[String], kinds: &BTreeMap<&str, CoordinateKind>) -> MechanismResidualUnit {
    let mut linear = false;
    let mut angular = false;
    for id in ids {
        match kinds.get(id.as_str()) {
            Some(CoordinateKind::Linear) => linear = true,
            Some(CoordinateKind::Angular) => angular = true,
            None => {}
        }
    }
    match (linear, angular) {
        (true, false) => MechanismResidualUnit::Linear,
        (false, true) => MechanismResidualUnit::Angular,
        (true, true) => MechanismResidualUnit::Mixed,
        (false, false) => MechanismResidualUnit::Dimensionless,
    }
}

/// 传动方程的残差量纲由被驱动输出决定，而不是由全部参与坐标的并集决定。
///
/// 例如齿条齿轮和丝杠同时包含角坐标与线坐标，但方程经过节圆半径或导程
/// 换算后的输出是线位移，因此必须报告为 Linear，不能报告为 Mixed。
fn transmission_residual_unit(
    kind: &TransmissionKind,
    kinds: &BTreeMap<&str, CoordinateKind>,
) -> MechanismResidualUnit {
    let output = match kind {
        TransmissionKind::Gear { output_angle, .. }
        | TransmissionKind::Universal { output_angle, .. } => output_angle,
        TransmissionKind::RackPinion { displacement, .. }
        | TransmissionKind::Screw { displacement, .. } => displacement,
        TransmissionKind::Belt { driven_angle, .. }
        | TransmissionKind::Chain { driven_angle, .. } => driven_angle,
        TransmissionKind::Planetary { carrier_angle, .. } => carrier_angle,
        TransmissionKind::Differential {
            right_output_angle, ..
        } => right_output_angle,
        TransmissionKind::LinearCoupler { output, .. } => output,
        TransmissionKind::CamFollower { follower, .. } => follower,
    };
    match kinds.get(output.as_str()) {
        Some(CoordinateKind::Linear) => MechanismResidualUnit::Linear,
        Some(CoordinateKind::Angular) => MechanismResidualUnit::Angular,
        None => MechanismResidualUnit::Dimensionless,
    }
}

fn characteristic_linear_scale(
    system: &MechanismSystem,
    coordinates: &[GeneralizedCoordinate],
) -> f64 {
    let mut minimum = [f64::INFINITY; 3];
    let mut maximum = [f64::NEG_INFINITY; 3];
    for component in &system.component_poses {
        for axis in 0..3 {
            minimum[axis] = minimum[axis].min(component.pose.translation[axis]);
            maximum[axis] = maximum[axis].max(component.pose.translation[axis]);
        }
    }
    let extent = if system.component_poses.len() < 2 {
        0.0
    } else {
        let squared = (0..3)
            .map(|axis| {
                let value = maximum[axis] - minimum[axis];
                value * value
            })
            .sum::<f64>();
        squared.sqrt()
    };
    let coordinate_extent = coordinates
        .iter()
        .filter(|coordinate| coordinate.kind == CoordinateKind::Linear)
        .map(|coordinate| coordinate.position.abs())
        .fold(0.0_f64, f64::max);
    // 机构模型采用 SI 单位；1 mm 下限避免初始零位机构产生退化尺度。
    extent.max(coordinate_extent).max(1.0e-3)
}

fn apply_characteristic_scales(
    blocks: &mut [MechanismResidualBlock],
    linear_scale: f64,
    angular_scale: f64,
) {
    for block in blocks {
        block.scale = match block.unit {
            MechanismResidualUnit::Linear => linear_scale,
            MechanismResidualUnit::Angular => angular_scale,
            MechanismResidualUnit::Dimensionless | MechanismResidualUnit::Mixed => 1.0,
        };
        block.maximum_scaled_residual = block
            .residuals
            .iter()
            .map(|value| value.abs() / block.scale)
            .fold(0.0_f64, f64::max);
    }
}

fn scaled_jacobian_rows(rows: &[Vec<f64>], blocks: &[MechanismResidualBlock]) -> Vec<Vec<f64>> {
    rows.iter()
        .enumerate()
        .map(|(row, values)| {
            let scale = blocks
                .iter()
                .find(|block| row >= block.row_start && row < block.row_start + block.dimension)
                .map_or(1.0, |block| block.scale.max(f64::MIN_POSITIVE));
            values.iter().map(|value| value / scale).collect()
        })
        .collect()
}

fn transmission_coordinates(kind: &TransmissionKind) -> Vec<String> {
    match kind {
        TransmissionKind::Gear {
            input_angle,
            output_angle,
            ..
        }
        | TransmissionKind::Universal {
            input_angle,
            output_angle,
            ..
        } => alloc::vec![input_angle.clone(), output_angle.clone()],
        TransmissionKind::RackPinion {
            angle,
            displacement,
            ..
        }
        | TransmissionKind::Screw {
            angle,
            displacement,
            ..
        } => alloc::vec![angle.clone(), displacement.clone()],
        TransmissionKind::Belt {
            driver_angle,
            driven_angle,
            ..
        }
        | TransmissionKind::Chain {
            driver_angle,
            driven_angle,
            ..
        } => alloc::vec![driver_angle.clone(), driven_angle.clone()],
        TransmissionKind::Planetary {
            sun_angle,
            ring_angle,
            carrier_angle,
            ..
        } => alloc::vec![sun_angle.clone(), ring_angle.clone(), carrier_angle.clone()],
        TransmissionKind::Differential {
            input_angle,
            left_output_angle,
            right_output_angle,
            ..
        } => alloc::vec![
            input_angle.clone(),
            left_output_angle.clone(),
            right_output_angle.clone()
        ],
        TransmissionKind::LinearCoupler { input, output, .. } => {
            alloc::vec![input.clone(), output.clone()]
        }
        TransmissionKind::CamFollower {
            cam_angle,
            follower,
            ..
        } => alloc::vec![cam_angle.clone(), follower.clone()],
    }
}

fn contact_coordinates(kind: &ContactKind) -> Vec<String> {
    match kind {
        ContactKind::JointLimit { coordinate_id, .. }
        | ContactKind::UnilateralStop { coordinate_id, .. }
        | ContactKind::Brake { coordinate_id, .. }
        | ContactKind::CoulombFriction { coordinate_id, .. } => alloc::vec![coordinate_id.clone()],
        ContactKind::Backlash { first, second, .. } => alloc::vec![first.clone(), second.clone()],
        ContactKind::Clutch { input, output, .. } => alloc::vec![input.clone(), output.clone()],
    }
}

fn joint_coordinates(kind: &JointKind) -> Vec<String> {
    match kind {
        JointKind::Fixed => Vec::new(),
        JointKind::Revolute { angle } => alloc::vec![angle.clone()],
        JointKind::Prismatic { displacement } => alloc::vec![displacement.clone()],
        JointKind::Cylindrical {
            angle,
            displacement,
        }
        | JointKind::Helical {
            angle,
            displacement,
        } => alloc::vec![angle.clone(), displacement.clone()],
        JointKind::Planar { x, y, angle } => alloc::vec![x.clone(), y.clone(), angle.clone()],
        JointKind::Spherical { rx, ry, rz } => alloc::vec![rx.clone(), ry.clone(), rz.clone()],
        JointKind::Universal {
            input_angle,
            output_angle,
        } => alloc::vec![input_angle.clone(), output_angle.clone()],
    }
}

/// 在当前线性化点寻找按关系包含最小的不可兼容约束集。
///
/// 判据是 Newton 校正方程 `J * dx = -r` 的增广矩阵秩大于 Jacobian 秩。
/// 对每个关系作为必选种子执行删除过滤，可以枚举出覆盖各关系的局部 IIS，
/// 并避免把单纯尚未迭代收敛、但仍存在校正方向的关系误报为冲突。
fn find_linearized_conflict_sets(
    blocks: &[MechanismResidualBlock],
    jacobian_rows: &[Vec<f64>],
    residual: &[f64],
    tolerance: f64,
) -> Result<Vec<Vec<String>>, MechanismError> {
    let relation_ids = unique(blocks.iter().map(|block| block.relation_id.clone()));
    if relation_ids.is_empty()
        || !relations_are_inconsistent(&relation_ids, blocks, jacobian_rows, residual, tolerance)?
    {
        return Ok(Vec::new());
    }
    let mut conflict_sets = Vec::new();
    for seed in &relation_ids {
        let mut active = relation_ids.clone();
        for candidate in &relation_ids {
            if candidate == seed || !active.contains(candidate) {
                continue;
            }
            let trial = active
                .iter()
                .filter(|id| *id != candidate)
                .cloned()
                .collect::<Vec<_>>();
            if relations_are_inconsistent(&trial, blocks, jacobian_rows, residual, tolerance)? {
                active = trial;
            }
        }
        let without_seed = active
            .iter()
            .filter(|id| *id != seed)
            .cloned()
            .collect::<Vec<_>>();
        if relations_are_inconsistent(&without_seed, blocks, jacobian_rows, residual, tolerance)? {
            continue;
        }
        active.sort();
        if !conflict_sets.contains(&active) {
            conflict_sets.push(active);
        }
    }
    conflict_sets.sort();
    Ok(conflict_sets)
}

fn relations_are_inconsistent(
    relation_ids: &[String],
    blocks: &[MechanismResidualBlock],
    jacobian_rows: &[Vec<f64>],
    residual: &[f64],
    tolerance: f64,
) -> Result<bool, MechanismError> {
    if relation_ids.is_empty() {
        return Ok(false);
    }
    let mut rows = Vec::new();
    let mut augmented = Vec::new();
    for block in blocks
        .iter()
        .filter(|block| relation_ids.contains(&block.relation_id))
    {
        let scale = block.scale.max(f64::MIN_POSITIVE);
        for row in block.row_start..block.row_start + block.dimension {
            let Some(source) = jacobian_rows.get(row) else {
                return Err(MechanismError::InvalidDefinition(
                    "机构冲突分析的 Jacobian 行越界".into(),
                ));
            };
            let Some(value) = residual.get(row) else {
                return Err(MechanismError::InvalidDefinition(
                    "机构冲突分析的残差行越界".into(),
                ));
            };
            let scaled = source.iter().map(|entry| entry / scale).collect::<Vec<_>>();
            let mut extended = scaled.clone();
            extended.push(if value.abs() / scale > tolerance {
                -value / scale
            } else {
                0.0
            });
            rows.push(scaled);
            augmented.push(extended);
        }
    }
    let rank = dense_rank(&rows)?;
    let augmented_rank = dense_rank(&augmented)?;
    Ok(augmented_rank > rank)
}

fn dense_rank(rows: &[Vec<f64>]) -> Result<usize, MechanismError> {
    if rows.is_empty() || rows.first().is_none_or(Vec::is_empty) {
        return Ok(0);
    }
    analyze_dense_rank(
        rows,
        DenseRankOptions {
            relative_tolerance: 1.0e-10,
        },
    )
    .map(|analysis| analysis.rank)
    .map_err(|error| {
        MechanismError::InvalidDefinition(alloc::format!("机构冲突集秩分析失败：{error}"))
    })
}

fn unique(values: impl IntoIterator<Item = String>) -> Vec<String> {
    values
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}
