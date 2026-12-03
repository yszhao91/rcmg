//! 闭壳包含关系到 B-Rep 多实体与空腔结构的事务式装配。

extern crate alloc;

use alloc::{vec, vec::Vec};
use core::fmt;
use rcmg_topo::{BRepTopology, ShellId};

/// 一条严格闭壳包含关系，表示 `outer` 的内部包含 `inner`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactShellContainment {
    /// 外层闭壳。
    pub outer: ShellId,
    /// 内层闭壳。
    pub inner: ShellId,
}

/// 闭壳嵌套装配结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactSolidAssembly {
    /// 本次新增的实体索引。
    pub solid_indices: Vec<usize>,
    /// 每个输入壳及其嵌套深度；偶数层是材料外壳，奇数层是空腔壳。
    pub shell_depths: Vec<(ShellId, usize)>,
}

/// 闭壳嵌套装配错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactShellNestingError {
    /// 没有输入闭壳。
    EmptyInput,
    /// 输入壳 ID 重复。
    DuplicateShell(ShellId),
    /// 输入壳不存在或未标记为闭合。
    InvalidShell(ShellId),
    /// 拓扑已经包含实体，不能重复装配。
    ExistingSolids,
    /// 包含关系引用了输入集合之外的壳。
    UnknownShell(ShellId),
    /// 包含关系把壳指向自身。
    SelfContainment(ShellId),
    /// 包含关系形成循环或相互包含。
    CyclicContainment,
    /// 一个壳存在无法确定的多个直接父壳。
    AmbiguousParent(ShellId),
    /// 结果拓扑未通过一致性检查。
    InvalidResultTopology,
}

impl fmt::Display for ExactShellNestingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => formatter.write_str("闭壳装配至少需要一个壳"),
            Self::DuplicateShell(shell_id) => write!(formatter, "闭壳 {:?} 被重复装配", shell_id),
            Self::InvalidShell(shell_id) => {
                write!(formatter, "闭壳 {:?} 不存在或没有闭合", shell_id)
            }
            Self::ExistingSolids => formatter.write_str("闭壳装配要求输入拓扑尚未创建实体"),
            Self::UnknownShell(shell_id) => write!(formatter, "包含关系引用未知壳 {:?}", shell_id),
            Self::SelfContainment(shell_id) => {
                write!(formatter, "闭壳 {:?} 不能包含自身", shell_id)
            }
            Self::CyclicContainment => formatter.write_str("闭壳包含关系存在循环"),
            Self::AmbiguousParent(shell_id) => {
                write!(formatter, "闭壳 {:?} 的直接父壳不唯一", shell_id)
            }
            Self::InvalidResultTopology => formatter.write_str("闭壳实体装配结果拓扑不一致"),
        }
    }
}

/// 根据空间分类器给出的包含关系，事务式创建多实体与内空腔结构。
///
/// `relations` 可以只提供直接关系，也可以提供完整传递关系；本函数会统一求传递闭包。
pub fn assemble_nested_shells(
    topology: &mut BRepTopology,
    shell_ids: &[ShellId],
    relations: &[ExactShellContainment],
) -> Result<ExactSolidAssembly, ExactShellNestingError> {
    validate_input(topology, shell_ids, relations)?;
    let mut contains = vec![vec![false; shell_ids.len()]; shell_ids.len()];
    for relation in relations {
        let outer = shell_index(shell_ids, relation.outer)?;
        let inner = shell_index(shell_ids, relation.inner)?;
        if outer == inner {
            return Err(ExactShellNestingError::SelfContainment(relation.outer));
        }
        contains[outer][inner] = true;
    }
    transitive_closure(&mut contains);
    if (0..shell_ids.len()).any(|index| contains[index][index]) {
        return Err(ExactShellNestingError::CyclicContainment);
    }
    let parents = direct_parents(shell_ids, &contains)?;
    let depths = nesting_depths(&parents);
    let mut candidate = topology.clone();
    let mut solid_indices = Vec::new();
    for (index, shell_id) in shell_ids.iter().copied().enumerate() {
        if !depths[index].is_multiple_of(2) {
            continue;
        }
        let solid_index = candidate.add_solid(shell_id);
        for (child, parent) in parents.iter().enumerate() {
            if *parent == Some(index) && !depths[child].is_multiple_of(2) {
                candidate.solids[solid_index].add_inner_shell(shell_ids[child]);
            }
        }
        solid_indices.push(solid_index);
    }
    if candidate.validate().is_err() {
        return Err(ExactShellNestingError::InvalidResultTopology);
    }
    *topology = candidate;
    Ok(ExactSolidAssembly {
        solid_indices,
        shell_depths: shell_ids.iter().copied().zip(depths).collect(),
    })
}

fn validate_input(
    topology: &BRepTopology,
    shell_ids: &[ShellId],
    relations: &[ExactShellContainment],
) -> Result<(), ExactShellNestingError> {
    if shell_ids.is_empty() {
        return Err(ExactShellNestingError::EmptyInput);
    }
    if !topology.solids.is_empty() {
        return Err(ExactShellNestingError::ExistingSolids);
    }
    for (index, shell_id) in shell_ids.iter().copied().enumerate() {
        let shell = topology
            .shells
            .get(shell_id.0)
            .ok_or(ExactShellNestingError::InvalidShell(shell_id))?;
        if !shell.closed || shell.faces.is_empty() {
            return Err(ExactShellNestingError::InvalidShell(shell_id));
        }
        if shell_ids[..index].contains(&shell_id) {
            return Err(ExactShellNestingError::DuplicateShell(shell_id));
        }
    }
    for relation in relations {
        shell_index(shell_ids, relation.outer)?;
        shell_index(shell_ids, relation.inner)?;
    }
    Ok(())
}

fn shell_index(shell_ids: &[ShellId], shell_id: ShellId) -> Result<usize, ExactShellNestingError> {
    shell_ids
        .iter()
        .position(|candidate| *candidate == shell_id)
        .ok_or(ExactShellNestingError::UnknownShell(shell_id))
}

fn transitive_closure(contains: &mut [Vec<bool>]) {
    for middle in 0..contains.len() {
        for outer in 0..contains.len() {
            for inner in 0..contains.len() {
                contains[outer][inner] |= contains[outer][middle] && contains[middle][inner];
            }
        }
    }
}

fn direct_parents(
    shell_ids: &[ShellId],
    contains: &[Vec<bool>],
) -> Result<Vec<Option<usize>>, ExactShellNestingError> {
    let mut parents = vec![None; shell_ids.len()];
    for inner in 0..shell_ids.len() {
        let candidates = (0..shell_ids.len())
            .filter(|outer| contains[*outer][inner])
            .collect::<Vec<_>>();
        for candidate in candidates.iter().copied() {
            let is_direct = candidates
                .iter()
                .all(|other| *other == candidate || contains[*other][candidate]);
            if is_direct && parents[inner].replace(candidate).is_some() {
                return Err(ExactShellNestingError::AmbiguousParent(shell_ids[inner]));
            }
        }
        if !candidates.is_empty() && parents[inner].is_none() {
            return Err(ExactShellNestingError::AmbiguousParent(shell_ids[inner]));
        }
    }
    Ok(parents)
}

fn nesting_depths(parents: &[Option<usize>]) -> Vec<usize> {
    let mut depths = vec![0; parents.len()];
    for index in 0..parents.len() {
        let mut parent = parents[index];
        while let Some(parent_index) = parent {
            depths[index] += 1;
            parent = parents[parent_index];
        }
    }
    depths
}
