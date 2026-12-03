//! 作者只投影稳定边ID；面域/桥/壳连通性由公共Topo唯一计划。
use super::super::{DecodedDirectBody, DirectBodyElementKind as Kind, DirectBodySource, index};
use super::{DirectBodyEraseBudget as Budget, DirectBodyEraseError as Error};
use alloc::{collections::BTreeSet, string::String, vec::Vec};
use rcmg_topo::{BRepEdgeErasePlan, EdgeId};

pub(super) struct Plan {
    pub decoded: DecodedDirectBody,
    pub selected: BTreeSet<String>,
    pub topology: BRepEdgeErasePlan,
    pub budget: Budget,
    pub retired_vertices: BTreeSet<String>,
    pub retired_loops: BTreeSet<String>,
}
pub(super) fn prepare(
    source: &DirectBodySource,
    edges: &[&str],
    budget: Budget,
) -> Result<Plan, Error> {
    if edges.is_empty() {
        return Err(Error::EmptySelection);
    }
    let count = super::direct_body_erase_source_element_count(source)?;
    if count > budget.max_source_elements || edges.len() > budget.max_selected_edges {
        return Err(Error::Budget);
    }
    let decoded = source.to_brep()?;
    let mut dense = Vec::new();
    let mut selected = BTreeSet::new();
    for &id in edges {
        let at = index::locate(&decoded.index, id, Kind::Edge)?;
        if selected.insert(String::from(id)) {
            dense.push(EdgeId(at));
        }
    }
    let topology =
        rcmg_topo::plan_brep_edge_erase(&decoded.topology, &dense, budget.max_source_elements)
            .map_err(Error::Topology)?;
    Ok(Plan {
        decoded,
        selected,
        topology,
        budget,
        retired_vertices: BTreeSet::new(),
        retired_loops: BTreeSet::new(),
    })
}

/// 业务只投原stable Kind/ID；通用依赖/壳分区仍复用Topo同一计划。
pub(super) fn prepare_elements(
    source: &DirectBodySource,
    elements: &[super::super::DirectBodyElementRef],
    budget: super::DirectBodyElementEraseBudget,
) -> Result<Plan, Error> {
    if elements.is_empty() {
        return Err(Error::EmptySelection);
    }
    if elements.len() > budget.max_selected_elements
        || super::direct_body_erase_source_element_count(source)? > budget.max_source_elements
    {
        return Err(Error::Budget);
    }
    let decoded = source.to_brep()?;
    let mut dense = Vec::new();
    for element in elements.iter().collect::<BTreeSet<_>>() {
        let at = index::locate(&decoded.index, &element.id, element.kind)?;
        use rcmg_topo::ExactTopologyEntity as E;
        dense.push(match element.kind {
            Kind::Vertex => E::Vertex(rcmg_topo::VertexId(at)),
            Kind::Edge => E::Edge(EdgeId(at)),
            Kind::Loop => E::Loop(rcmg_topo::LoopId(at)),
            Kind::Face => E::Face(rcmg_topo::FaceId(at)),
            Kind::Shell => E::Shell(rcmg_topo::ShellId(at)),
            Kind::Solid => E::Solid(at),
        });
    }
    let plan = rcmg_topo::plan_brep_element_erase(
        &decoded.topology,
        &decoded.roots,
        &dense,
        budget.max_source_elements,
    )
    .map_err(Error::ElementTopology)?;
    let selected = plan
        .topology
        .erased_edges
        .iter()
        .map(|e| source.edges[e.0].id.clone())
        .collect();
    let retired_vertices = plan
        .erased_vertices
        .iter()
        .map(|v| source.vertices[v.0].id.clone())
        .collect();
    let retired_loops = plan
        .erased_loops
        .iter()
        .map(|l| source.loops[l.0].id.clone())
        .collect();
    Ok(Plan {
        decoded,
        selected,
        topology: plan.topology,
        budget: Budget {
            max_source_elements: budget.max_source_elements,
            max_selected_edges: budget.max_selected_elements,
        },
        retired_vertices,
        retired_loops,
    })
}
