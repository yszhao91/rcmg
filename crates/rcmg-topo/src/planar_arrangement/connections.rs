//! 默认容差连接与有限Line认证连接的静态选择；领域只投影中性端点身份。
use super::types::{PlanarArrangementCurve, PlanarCurveInput};
mod groups;
mod port_limit;
pub(super) use port_limit::PortLimit;
pub(super) mod plan;

/// 当前Arrangement Line域必须为`[0,1]`，points必须是该Line的原两端；不填BRep trim域。
#[derive(Debug, Clone)]
pub struct PlanarLineInput<K> {
    /// 原有限UV两端，不能把近点吸附结果伪装为作者端点。
    pub points: [[f32; 2]; 2],
    /// 领域证明过的原端点身份；None不从坐标生成身份。
    pub endpoint_keys: [Option<K>; 2],
}
/// 认证连接不可取得资格；不能退回容差连接后声称成功。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarConnectionError {
    /// 非Line、无效域、身份冲突、端口不可表示或证书/容量不足。
    Uncertified,
}
/// 唯一业务适配：投影完整当前Line及原端点Key；不实现求交、排序或图算法。
pub trait PlanarConnectionPolicy<I, C>: Clone {
    /// 可借缓存的中性旧端点身份，不持有作者/App引用。
    type EndpointKey: Clone + Ord;
    /// 默认容差实现为false；Line认证策略必须保持true，不允许局部降级。
    const CERTIFIED_LINES: bool;
    /// 本次来源端口出现容量：每Line两端，每hit的双侧；Overlap双端共有四个侧端口。
    fn max_ports(&self) -> usize;
    /// 只投影当前Line；整个Line/domain/Frame资格由所属领域提供。
    fn project_line(
        &self,
        source: &I,
        curve: &C,
    ) -> Result<PlanarLineInput<Self::EndpointKey>, PlanarConnectionError>;
}
/// 原入口的零尺寸静态策略；保原求交、容差焊接及所有既有阈值。
#[derive(Debug, Clone, Copy, Default)]
pub struct ToleranceConnections;
impl<I, C> PlanarConnectionPolicy<I, C> for ToleranceConnections {
    type EndpointKey = ();
    const CERTIFIED_LINES: bool = false;
    fn max_ports(&self) -> usize {
        usize::MAX
    }
    fn project_line(&self, _: &I, _: &C) -> Result<PlanarLineInput<()>, PlanarConnectionError> {
        Err(PlanarConnectionError::Uncertified)
    }
}
pub(super) fn project<I, C, P>(
    input: &PlanarCurveInput<I, C>,
    policy: &P,
) -> Result<PlanarLineInput<P::EndpointKey>, PlanarConnectionError>
where
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    project_curve(&input.source_id, &input.curve, policy)
}
pub(super) fn project_curve<I, C, P>(
    source: &I,
    curve: &C,
    policy: &P,
) -> Result<PlanarLineInput<P::EndpointKey>, PlanarConnectionError>
where
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    let line = policy.project_line(source, curve)?;
    if curve.parameter_range() != (0., 1.)
        || curve.is_closed()
        || line.points.into_iter().flatten().any(|v| !v.is_finite())
        || line.points[0] == line.points[1]
        || curve.point(0.) != line.points[0]
        || curve.point(1.) != line.points[1]
    {
        return Err(PlanarConnectionError::Uncertified);
    }
    Ok(line)
}
pub(super) fn capacity_ok<I, C, P: PlanarConnectionPolicy<I, C>>(n: usize, policy: &P) -> bool {
    // 只在建图前收费真实source两端；Point/Overlap出现由Records写前checked准入。
    // 不再以全pair最坏数量n(n+1)冒充已发生的端口，额度本身不改变。
    !P::CERTIFIED_LINES
        || n.checked_mul(2)
            .is_some_and(|ports| ports <= policy.max_ports())
}

#[cfg(test)]
mod contract_tests;

// 测试域唯一有限Line数据适配器；契约与Overlap回归借同一实现。
#[cfg(test)]
pub(super) mod adapter;
