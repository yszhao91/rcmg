//! 默认build和受控查询共同的原Cache装配；数学/组件/DCEL正文仍唯一。
use super::*;
use crate::planar_arrangement::connections::PortLimit;

impl<I, C, P> PlanarArrangementCache<I, C, P>
where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    pub(in crate::planar_arrangement) fn from_prequeried(
        curves: BTreeMap<I, C>,
        records: PlanarIntersectionRecords<I>,
        options: PlanarArrangementOptions,
        connections: P,
        port_limit: usize,
    ) -> Self {
        let mut result = Self {
            connections,
            curves,
            records,
            arrangement: Default::default(),
            components: Vec::new(),
            options,
        };
        result.assemble_prequeried(port_limit);
        result
    }

    pub(in crate::planar_arrangement) fn replace_prequeried(
        &mut self,
        curves: BTreeMap<I, C>,
        records: PlanarIntersectionRecords<I>,
        port_limit: usize,
    ) {
        self.curves = curves;
        self.records = records;
        self.assemble_prequeried(port_limit);
    }

    fn assemble_prequeried(&mut self, port_limit: usize) {
        let connections = PortLimit {
            inner: &self.connections,
            limit: port_limit,
        };
        self.components = build_all(&self.curves, &self.records, self.options, &connections);
        self.arrangement = merge(
            &self.components,
            &self.records,
            &self.curves,
            self.options,
            &connections,
        );
    }
}
