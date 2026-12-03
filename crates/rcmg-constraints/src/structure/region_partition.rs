//! 基于通用并查集的约束二部图确定性区域分解。

use std::collections::{BTreeMap, BTreeSet};

use rcmg_core::DisjointSet;

use super::incidence_graph::{
    ConstraintIncidenceGraph, ConstraintNodeId, ConstraintRegion, IncidenceGraphError,
    VariableNodeId,
};

struct RegionPartition {
    disjoint_set: DisjointSet,
    variables: Vec<VariableNodeId>,
    constraints: Vec<ConstraintNodeId>,
    variable_indices: BTreeMap<VariableNodeId, usize>,
    constraint_indices: BTreeMap<ConstraintNodeId, usize>,
}

impl RegionPartition {
    fn build(graph: &ConstraintIncidenceGraph) -> Self {
        let variables: Vec<_> = graph.variables().collect();
        let constraints: Vec<_> = graph.constraints().collect();
        let variable_indices: BTreeMap<_, _> = variables
            .iter()
            .enumerate()
            .map(|(index, id)| (*id, index))
            .collect();
        let constraint_indices: BTreeMap<_, _> = constraints
            .iter()
            .enumerate()
            .map(|(index, id)| (*id, variables.len() + index))
            .collect();
        let mut disjoint_set = DisjointSet::with_len(variables.len() + constraints.len());
        for variable in &variables {
            let variable_index = variable_indices[variable];
            let Some(neighbors) = graph.constraints_for_variable(*variable) else {
                continue;
            };
            for constraint in neighbors {
                let constraint_index = constraint_indices[&constraint];
                disjoint_set
                    .union(variable_index, constraint_index)
                    .expect("索引由当前二部图节点表构造，必须处于并查集范围内");
            }
        }
        Self {
            disjoint_set,
            variables,
            constraints,
            variable_indices,
            constraint_indices,
        }
    }

    fn variable_root(&mut self, id: VariableNodeId) -> usize {
        self.disjoint_set
            .find(self.variable_indices[&id])
            .expect("变量索引由同一分区构造")
    }

    fn constraint_root(&mut self, id: ConstraintNodeId) -> usize {
        self.disjoint_set
            .find(self.constraint_indices[&id])
            .expect("约束索引由同一分区构造")
    }
}

pub(super) fn all_regions(graph: &ConstraintIncidenceGraph) -> Vec<ConstraintRegion> {
    let mut partition = RegionPartition::build(graph);
    let mut root_keys = BTreeMap::new();
    for constraint in partition.constraints.clone() {
        let root = partition.constraint_root(constraint);
        root_keys.entry(root).or_insert(constraint);
    }
    let mut regions: BTreeMap<_, ConstraintRegion> = root_keys
        .values()
        .copied()
        .map(|key| {
            (
                key,
                ConstraintRegion {
                    graph_revision: graph.revision(),
                    variables: Vec::new(),
                    constraints: Vec::new(),
                },
            )
        })
        .collect();
    for constraint in partition.constraints.clone() {
        let root = partition.constraint_root(constraint);
        regions
            .get_mut(&root_keys[&root])
            .expect("每个约束根均已建立区域")
            .constraints
            .push(constraint);
    }
    for variable in partition.variables.clone() {
        let root = partition.variable_root(variable);
        if let Some(key) = root_keys.get(&root) {
            regions
                .get_mut(key)
                .expect("根键来自区域表")
                .variables
                .push(variable);
        }
    }
    regions.into_values().collect()
}

pub(super) fn region_from_variables(
    graph: &ConstraintIncidenceGraph,
    seeds: impl IntoIterator<Item = VariableNodeId>,
) -> Result<ConstraintRegion, IncidenceGraphError> {
    let seeds: BTreeSet<_> = seeds.into_iter().collect();
    if let Some(id) = seeds
        .iter()
        .find(|id| !graph.variables().any(|known| known == **id))
    {
        return Err(IncidenceGraphError::UnknownVariable(*id));
    }
    let mut partition = RegionPartition::build(graph);
    let roots: BTreeSet<_> = seeds
        .iter()
        .map(|id| partition.variable_root(*id))
        .collect();
    let variables = partition
        .variables
        .clone()
        .into_iter()
        .filter(|id| roots.contains(&partition.variable_root(*id)))
        .collect();
    let constraints = partition
        .constraints
        .clone()
        .into_iter()
        .filter(|id| roots.contains(&partition.constraint_root(*id)))
        .collect();
    Ok(ConstraintRegion {
        graph_revision: graph.revision(),
        variables,
        constraints,
    })
}
