//! 同一Receipt/Cache的旧N资格→含pending候选审图→K编辑移交；首片仍有全域装配成本。
use super::super::{boundaries, connections::Connections, domains::Domains};
use super::*;
use alloc::collections::BTreeSet;
use rcmg_spatial::query_work::SpatialQueryBudget;
use rcmg_topo::planar_arrangement::{
    PlanarArrangementOptions, PlanarDiagnostic, PlanarDiagnosticCode, PlanarDiagnosticSeverity,
    PlanarQueryError, PlanarQueryReceipt,
};

impl Catalog {
    pub(in crate::direct_body_source::line::regions) fn affected(
        self,
        mut domains: Domains,
        uv: [[f32; 2]; 2],
        ids: [Option<&str>; 2],
        tolerance: f32,
        budget: Budget,
    ) -> Result<Option<Work>, Error> {
        let endpoints = self.resolve(uv, ids, tolerance)?;
        let mut inputs = self
            .edges
            .iter()
            .map(|&id| {
                self.edge_input(id, tolerance, |old| {
                    input::certify_endpoint_separation(old, endpoints.points, tolerance)
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        // 完整Source/native/手势及原端点分离资格之后，精确重复仍先于任何全网拒绝，0ID。
        if input::duplicate(&self.decoded, &self.edges, endpoints.points) {
            return Ok(None);
        }
        let pending = self.decoded.topology.edges.len();
        let old = inputs
            .iter()
            .map(|row| row.source_id)
            .collect::<BTreeSet<_>>();
        let policy =
            Connections::from_inputs(&self.decoded.topology, &inputs, Some(pending), budget)?;
        inputs.push(input::line(pending, endpoints.uv));
        let all = inputs
            .iter()
            .map(|row| row.source_id)
            .collect::<BTreeSet<_>>();
        let index = bounds::index(&inputs)?;
        // 三个独立计数域复用已有Source总额度；命中前不收K额度，不按全部N枚举Miss。
        let mut spatial =
            SpatialQueryBudget::new(budget.max_source_elements, budget.max_source_elements);
        let mut receipt = PlanarQueryReceipt::new(
            &inputs,
            PlanarArrangementOptions {
                tolerance: self.options.tolerance,
                ..Default::default()
            },
            policy,
            budget.max_source_elements,
        )
        .map_err(query_error)?;
        if let Err(error) = receipt.cover_pairs(&index, &old, source, &mut spatial) {
            return Err(pair_error(error, receipt.failed_pair()));
        }
        receipt
            .select_sources_for_qualification(&old, budget.max_source_elements)
            .map_err(query_error)?;
        let graph = receipt.arrangement().ok_or(Error::UncertifiedJunction)?;
        arrangement::diagnostics(graph)?;
        junctions::require_atomic(graph)?;
        let old_boundaries = boundaries(&inputs, graph, budget)?;
        let old_owners = domains.owners(graph, budget)?;
        let changed =
            audit::changed_faces(&self, &domains, graph, &old_boundaries, &old_owners, budget)?;
        // 同一Cache再审原全域候选，保K外原诊断；原net regions/owners负责包含与void，不复制算法。
        if let Err(error) = receipt.cover_pairs(&index, &all, source, &mut spatial) {
            return Err(pair_error(error, receipt.failed_pair()));
        }
        receipt
            .select_sources_for_qualification(&all, budget.max_source_elements)
            .map_err(query_error)?;
        let graph = receipt.arrangement().ok_or(Error::UncertifiedJunction)?;
        arrangement::diagnostics(graph)?;
        let candidate_boundaries = boundaries(&inputs, graph, budget)?;
        let owners = domains.owners(graph, budget)?;
        let (selected, faces) = closure::select(
            &self,
            graph,
            receipt.source_components(),
            &candidate_boundaries,
            &owners,
            changed,
            budget,
        )?;
        receipt.select_sources(&selected).map_err(query_error)?;
        arrangement::diagnostics(receipt.arrangement().ok_or(Error::UncertifiedJunction)?)?;
        junctions::require_atomic(receipt.arrangement().ok_or(Error::UncertifiedJunction)?)?;
        receipt.activate_source(&pending).map_err(query_error)?;
        let cache = receipt.into_cache().map_err(query_error)?;
        domains.retain_faces(&faces);
        let faces = self
            .faces
            .iter()
            .copied()
            .filter(|id| faces.contains(id))
            .collect();
        Ok(Some(Work {
            prepared: self.finish(endpoints, inputs, &selected),
            cache,
            domains,
            faces,
        }))
    }
}
fn query_error(error: PlanarQueryError) -> Error {
    match error {
        PlanarQueryError::Budget | PlanarQueryError::CapacityOverflow => Error::Budget,
        _ => Error::UncertifiedJunction,
    }
}
fn pair_error(error: PlanarQueryError, pair: Option<(&usize, &usize)>) -> Error {
    if error == PlanarQueryError::Uncertified
        && let Some((&a, &b)) = pair
    {
        return Error::Arrangement(alloc::vec![PlanarDiagnostic {
            intersection_query: None,
            code: PlanarDiagnosticCode::UncertifiedInterval,
            severity: PlanarDiagnosticSeverity::Error,
            message: "原Line pair没有获得认证连接证书".into(),
            source_ids: alloc::vec![a, b],
            point: None,
        }]);
    }
    query_error(error)
}

// 显式晚绑定借用投影兑现cover_pairs的for<'b>合同；枚举构造器Some不能替代该函数。
fn source(id: &usize) -> Option<&usize> {
    Some(id)
}
