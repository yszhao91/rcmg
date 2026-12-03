//! 已连通面域的闭边界角色；只复用原参数环求值，不用折线替换作者边。
use super::{ExactParameterLoop, PCurveDomainError, PCurveDomainOptions};

/// 在已连通合面域找到绝对面积最大的外环；其余闭环完整保留作孔候选。
///
/// 输入先经拓扑消枝且来自同一连通原面域；本函数不推断任意散环的填充规则。
/// 原生Curve和pcurve仍保留；离散仅沿既有面域验证策略判别角色。
pub fn connected_parameter_outer_boundary(
    reference: &ExactParameterLoop,
    boundaries: &[ExactParameterLoop],
    options: PCurveDomainOptions,
) -> Result<usize, PCurveDomainError> {
    let area = reference.signed_area_expansion(options)?;
    if area.sign() == 0 {
        return Err(PCurveDomainError::InvalidTopology);
    }
    let mut outer = None;
    let mut largest = rcmg_scalar::Expansion64::scalar(0.);
    for (i, ring) in boundaries.iter().enumerate() {
        let signed = ring.signed_area_expansion(options)?;
        if signed.sign() == 0 {
            return Err(PCurveDomainError::InvalidTopology);
        }
        // 原多边形validator仍逐孔确认包含和不交；不假设合法旧孔一定反向编码。
        let magnitude = if signed.sign() < 0 {
            rcmg_scalar::Expansion64::scalar(0.).sub(&signed)
        } else {
            signed
        };
        if magnitude.sub(&largest).sign() > 0 {
            largest = magnitude;
            outer = Some(i);
        }
    }
    outer.ok_or(PCurveDomainError::InvalidTopology)
}
