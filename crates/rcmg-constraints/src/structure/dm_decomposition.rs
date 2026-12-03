//! 变量-约束二部图的 Dulmage-Mendelsohn 结构分解。

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::{ConstraintIncidenceGraph, ConstraintNodeId, VariableNodeId};

/// 最大匹配中的一个约束-变量配对。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstraintVariableMatch {
    pub constraint: ConstraintNodeId,
    pub variable: VariableNodeId,
}

/// 一个 DM 结构区的稳定节点集合。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DmNodeSet {
    pub variables: Vec<VariableNodeId>,
    pub constraints: Vec<ConstraintNodeId>,
}

/// 欠约束、良定和过约束三个结构区及最大匹配证据。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DulmageMendelsohnDecomposition {
    pub underconstrained: DmNodeSet,
    pub well_constrained: DmNodeSet,
    pub overconstrained: DmNodeSet,
    pub matching: Vec<ConstraintVariableMatch>,
}

impl DulmageMendelsohnDecomposition {
    pub fn structural_rank(&self) -> usize {
        self.matching.len()
    }
    pub fn unmatched_variable_count(&self) -> usize {
        self.underconstrained
            .variables
            .len()
            .saturating_sub(self.underconstrained.constraints.len())
    }
    pub fn unmatched_constraint_count(&self) -> usize {
        self.overconstrained
            .constraints
            .len()
            .saturating_sub(self.overconstrained.variables.len())
    }
}

/// 对完整二部图执行确定性最大匹配和 DM 分解。
pub fn decompose_incidence_graph(
    graph: &ConstraintIncidenceGraph,
) -> DulmageMendelsohnDecomposition {
    let (constraint_match, variable_match) = maximum_matching(graph);
    let unmatched_variables = graph
        .variables()
        .filter(|variable| !variable_match.contains_key(variable))
        .collect::<Vec<_>>();
    let unmatched_constraints = graph
        .constraints()
        .filter(|constraint| !constraint_match.contains_key(constraint))
        .collect::<Vec<_>>();

    let under = reachable_from_variables(graph, &unmatched_variables, &constraint_match);
    let mut over = reachable_from_constraints(
        graph,
        &unmatched_constraints,
        &constraint_match,
        &variable_match,
    );
    over.0.retain(|variable| !under.0.contains(variable));
    over.1.retain(|constraint| !under.1.contains(constraint));

    let well_variables = graph
        .variables()
        .filter(|variable| !under.0.contains(variable) && !over.0.contains(variable))
        .collect();
    let well_constraints = graph
        .constraints()
        .filter(|constraint| !under.1.contains(constraint) && !over.1.contains(constraint))
        .collect();
    let matching = constraint_match
        .into_iter()
        .map(|(constraint, variable)| ConstraintVariableMatch {
            constraint,
            variable,
        })
        .collect();

    DulmageMendelsohnDecomposition {
        underconstrained: node_set(under),
        well_constrained: DmNodeSet {
            variables: well_variables,
            constraints: well_constraints,
        },
        overconstrained: node_set(over),
        matching,
    }
}

fn maximum_matching(
    graph: &ConstraintIncidenceGraph,
) -> (
    BTreeMap<ConstraintNodeId, VariableNodeId>,
    BTreeMap<VariableNodeId, ConstraintNodeId>,
) {
    let mut constraint_match = BTreeMap::new();
    let mut variable_match = BTreeMap::new();
    for constraint in graph.constraints() {
        let mut visited_variables = BTreeSet::new();
        augment(
            graph,
            constraint,
            &mut visited_variables,
            &mut constraint_match,
            &mut variable_match,
        );
    }
    (constraint_match, variable_match)
}

fn augment(
    graph: &ConstraintIncidenceGraph,
    constraint: ConstraintNodeId,
    visited_variables: &mut BTreeSet<VariableNodeId>,
    constraint_match: &mut BTreeMap<ConstraintNodeId, VariableNodeId>,
    variable_match: &mut BTreeMap<VariableNodeId, ConstraintNodeId>,
) -> bool {
    let Some(neighbors) = graph.variables_for_constraint(constraint) else {
        return false;
    };
    let neighbors = neighbors.collect::<Vec<_>>();
    for variable in neighbors {
        if !visited_variables.insert(variable) {
            continue;
        }
        let previous = variable_match.get(&variable).copied();
        if previous.is_none_or(|matched| {
            augment(
                graph,
                matched,
                visited_variables,
                constraint_match,
                variable_match,
            )
        }) {
            variable_match.insert(variable, constraint);
            constraint_match.insert(constraint, variable);
            return true;
        }
    }
    false
}

fn reachable_from_variables(
    graph: &ConstraintIncidenceGraph,
    seeds: &[VariableNodeId],
    constraint_match: &BTreeMap<ConstraintNodeId, VariableNodeId>,
) -> (BTreeSet<VariableNodeId>, BTreeSet<ConstraintNodeId>) {
    let mut variables = seeds.iter().copied().collect::<BTreeSet<_>>();
    let mut constraints = BTreeSet::new();
    let mut queue = seeds.iter().copied().collect::<VecDeque<_>>();
    while let Some(variable) = queue.pop_front() {
        let Some(neighbors) = graph.constraints_for_variable(variable) else {
            continue;
        };
        for constraint in neighbors {
            if constraint_match.get(&constraint) == Some(&variable) {
                continue;
            }
            if constraints.insert(constraint) {
                if let Some(matched) = constraint_match.get(&constraint).copied() {
                    if variables.insert(matched) {
                        queue.push_back(matched);
                    }
                }
            }
        }
    }
    (variables, constraints)
}

fn reachable_from_constraints(
    graph: &ConstraintIncidenceGraph,
    seeds: &[ConstraintNodeId],
    constraint_match: &BTreeMap<ConstraintNodeId, VariableNodeId>,
    variable_match: &BTreeMap<VariableNodeId, ConstraintNodeId>,
) -> (BTreeSet<VariableNodeId>, BTreeSet<ConstraintNodeId>) {
    let mut variables = BTreeSet::new();
    let mut constraints = seeds.iter().copied().collect::<BTreeSet<_>>();
    let mut queue = seeds.iter().copied().collect::<VecDeque<_>>();
    while let Some(constraint) = queue.pop_front() {
        let Some(neighbors) = graph.variables_for_constraint(constraint) else {
            continue;
        };
        for variable in neighbors {
            if constraint_match.get(&constraint) == Some(&variable) {
                continue;
            }
            if variables.insert(variable) {
                if let Some(matched) = variable_match.get(&variable).copied() {
                    if constraints.insert(matched) {
                        queue.push_back(matched);
                    }
                }
            }
        }
    }
    (variables, constraints)
}

fn node_set(value: (BTreeSet<VariableNodeId>, BTreeSet<ConstraintNodeId>)) -> DmNodeSet {
    DmNodeSet {
        variables: value.0.into_iter().collect(),
        constraints: value.1.into_iter().collect(),
    }
}
