//! 同一原端点与参数证据的线段/射线/无限线集合关系；不使用世界长度epsilon。
mod collinear;
use super::*;
use core::cmp::Ordering;

/// 原始两点`a,b`的无量纲参数`a+(b-a)t`有效域；不归一化方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineParameterDomain {
    /// 闭区间`[0,1]`。
    Segment,
    /// 闭半线[0,+∞)。
    Ray,
    /// 整条实数线。
    Infinite,
}
impl LineParameterDomain {
    /// 对同一次来源构造的精确局部参数作域判定，不拿舍入值认领端点。
    pub fn contains_exact(self, parameter: &ExactLineParameter) -> bool {
        match self {
            Self::Segment => {
                parameter.compare_endpoint(false) != Ordering::Less
                    && parameter.compare_endpoint(true) != Ordering::Greater
            }
            Self::Ray => parameter.compare_endpoint(false) != Ordering::Less,
            Self::Infinite => true,
        }
    }
}

/// 认证原有限非零f32端点所定义的线性集合。坐标单位由调用方统一（Xor为m）。
/// 两点保持原生参数，不把through-origin先窄化成f32方向；不交/点/连续重叠分开。
/// 病态区间或不可构造的证据明确Uncertain，不返回伪空集。无分配工作随输入数固定。
pub fn certify_line_incidence_domains_f32(
    first: [[f32; 2]; 2],
    first_domain: LineParameterDomain,
    second: [[f32; 2]; 2],
    second_domain: LineParameterDomain,
) -> Result<LineIncidenceExact, LineIncidenceError> {
    if first
        .into_iter()
        .chain(second)
        .flatten()
        .any(|v| !v.is_finite())
        || first[0] == first[1]
        || second[0] == second[1]
    {
        return Err(LineIncidenceError::InvalidInput);
    }
    if first_domain == LineParameterDomain::Segment && second_domain == LineParameterDomain::Segment
    {
        return certify_line_incidence_exact_f32(first, second);
    }
    if !parameter::independent_directions(first, second) {
        return if sign(first[0], first[1], second[0])? == PredicateSign::Zero {
            collinear::query(first, first_domain, second, second_domain)
        } else {
            Ok(LineIncidenceExact::Disjoint)
        };
    }
    let proof = evidence::from_hit(first, second, support_hit(first, second)?)?;
    let parameters = proof.parameters();
    Ok(
        if first_domain.contains_exact(&parameters[0])
            && second_domain.contains_exact(&parameters[1])
        {
            LineIncidenceExact::Point(proof)
        } else {
            LineIncidenceExact::Disjoint
        },
    )
}
