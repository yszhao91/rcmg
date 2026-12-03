//! 同一几何/端点策略的预算视图；冷资格和实际编辑不互相冒充端口额度。
use super::*;

#[derive(Clone)]
pub(in crate::planar_arrangement) struct PortLimit<'a, P> {
    pub inner: &'a P,
    pub limit: usize,
}
impl<I, C, P: PlanarConnectionPolicy<I, C>> PlanarConnectionPolicy<I, C> for PortLimit<'_, P> {
    type EndpointKey = P::EndpointKey;
    const CERTIFIED_LINES: bool = P::CERTIFIED_LINES;
    fn max_ports(&self) -> usize {
        self.limit
    }
    fn project_line(
        &self,
        source: &I,
        curve: &C,
    ) -> Result<PlanarLineInput<Self::EndpointKey>, PlanarConnectionError> {
        self.inner.project_line(source, curve)
    }
}
