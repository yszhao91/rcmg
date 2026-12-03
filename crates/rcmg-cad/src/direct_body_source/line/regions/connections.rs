//! 已获Frame/原Vertex资格的working Line中性投影；无求交/排列算法或作者引用缓存。
use super::super::{DirectBodyLineBudget as Budget, DirectBodyLineError as Error};
use crate::constraints::ParametricCurve;
use alloc::collections::BTreeMap;
use rcmg_topo::{
    BRepTopology, VertexId,
    planar_arrangement::{
        PlanarConnectionError, PlanarConnectionPolicy, PlanarCurveInput, PlanarLineInput,
    },
};

#[derive(Clone)]
pub(super) struct Connections {
    keys: BTreeMap<usize, [Option<VertexId>; 2]>,
    pending_id: Option<usize>,
    max_ports: usize,
}
impl Connections {
    /// 冷目录只登记原稳定Key；实际K/事件容量由Receipt激活时收费，不用全N平方预扣。
    pub fn from_inputs(
        topology: &BRepTopology,
        inputs: &[PlanarCurveInput<usize, ParametricCurve>],
        pending_id: Option<usize>,
        budget: Budget,
    ) -> Result<Self, Error> {
        // 完整目录只受Source额度约束；冷图和K图的真实端口分别在唯一Receipt准入。
        let n = inputs
            .len()
            .checked_add(usize::from(pending_id.is_some()))
            .ok_or(Error::Budget)?;
        let max_ports = budget
            .max_arrangement_half_edges
            .min(budget.max_source_elements);
        if n > budget.max_source_elements {
            return Err(Error::Budget);
        }
        let keys = inputs
            .iter()
            .map(|input| {
                let edge = topology
                    .edges
                    .get(input.source_id)
                    .ok_or(Error::UncertifiedJunction)?;
                Ok((
                    input.source_id,
                    [Some(edge.start_vertex), Some(edge.end_vertex)],
                ))
            })
            .collect::<Result<_, Error>>()?;
        Ok(Self {
            keys,
            pending_id,
            max_ports,
        })
    }
}
impl PlanarConnectionPolicy<usize, ParametricCurve> for Connections {
    type EndpointKey = VertexId;
    const CERTIFIED_LINES: bool = true;
    fn max_ports(&self) -> usize {
        self.max_ports
    }
    fn project_line(
        &self,
        source: &usize,
        curve: &ParametricCurve,
    ) -> Result<PlanarLineInput<VertexId>, PlanarConnectionError> {
        let ParametricCurve::Line { start, end } = curve else {
            return Err(PlanarConnectionError::Uncertified);
        };
        if start.z != 0. || end.z != 0. {
            return Err(PlanarConnectionError::Uncertified);
        }
        let endpoint_keys = match self.keys.get(source) {
            Some(keys) => *keys,
            None if self.pending_id == Some(*source) => [None, None],
            _ => return Err(PlanarConnectionError::Uncertified),
        };
        // workingLine两端来自原input::native_edge_input的稳定Vertex UV；当前域严格0..1。
        Ok(PlanarLineInput {
            points: [[start.x, start.y], [end.x, end.y]],
            endpoint_keys,
        })
    }
}
