//! 唯一真实Line交点的原生范围参数舍入；区间不足时证精确零或比较精确中点。
use super::*;
use rcmg_scalar::Expansion64 as Exact;

/// 返回第一条线的交点参数映射到`range`后，按最近值、恰中点取偶舍入的有限f32。
/// 输入只接受有限f32闭线段及有限范围端点，范围可反向或为常量。
/// 无唯一交点、非零结果的区间跨度超过相邻f32或表示不足时明确拒绝。
/// 可证的精确内部零不受相邻区间限制；不使用容差或区间中点猜数。
/// 原交点位于首/尾端点或range为同位型常量时，保原范围值位型。
/// 其余可证的内部零规范为+0；负的下溢保留-0。
pub fn round_line_parameter_f32(
    first: [[f32; 2]; 2],
    second: [[f32; 2]; 2],
    range: [f32; 2],
) -> Result<f32, LineIncidenceError> {
    if range.iter().any(|x| !x.is_finite()) {
        return Err(LineIncidenceError::InvalidInput);
    }
    let LineIncidence::Point(hit) = certify_line_incidence_f32(first, second)? else {
        return Err(LineIncidenceError::Uncertain);
    };
    round_with_hit(first, second, range, hit, None)
}

/// 只供本Owner已获证构造使用；不再次求交，缓存参数仅来自同一原输入。
pub(super) fn round_with_hit(
    first: [[f32; 2]; 2],
    second: [[f32; 2]; 2],
    range: [f32; 2],
    hit: CertifiedLinePoint,
    parameter: Option<&super::ExactLineParameter>,
) -> Result<f32, LineIncidenceError> {
    let alpha = hit.parameters[0];
    if alpha.lower() == alpha.upper() {
        if alpha.lower() == 0. {
            return Ok(range[0]);
        }
        if alpha.lower() == 1. {
            return Ok(range[1]);
        }
    }
    if range[0].to_bits() == range[1].to_bits() {
        return Ok(range[0]);
    }
    let native = mapped_bounds(range, alpha);
    // 只在Scalar要求精确比较时构造native N；有原Evidence时借缓存N/D，不重新求交。
    // 有限f32差/积及native映射最高三次，指数保守界[-448,390]仍在Expansion64安全域。
    let mut computed = None;
    let mut exact_native = None;
    rcmg_scalar::round_interval_f32_with_cmp(native, |threshold| {
        let (source_numerator, denominator) = match parameter {
            Some(parameter) => parameter.ratio(),
            None => {
                if computed.is_none() {
                    computed = Some(
                        ratio(first, second, hit)
                            .map_err(|_| rcmg_scalar::F32RoundError::Uncertain)?,
                    );
                }
                let (numerator, denominator) = computed.as_ref().expect("本分支已构造原ratio");
                (numerator, denominator)
            }
        };
        let numerator = exact_native.get_or_insert_with(|| {
            exact(range[0]).mul(denominator).add(
                &Exact::difference(f64::from(range[1]), f64::from(range[0])).mul(source_numerator),
            )
        });
        let sign = if threshold == 0. {
            numerator.sign()
        } else {
            numerator
                .sub(&denominator.mul(&Exact::scalar(threshold)))
                .sign()
        } * denominator.sign();
        Ok(sign.cmp(&0))
    })
    .map_err(|_| LineIncidenceError::Uncertain)
}

/// 同一获证局部参数的仿射范围界；二维/三维构造与原舍入正文共用。
pub(super) fn mapped_bounds(range: [f32; 2], alpha: Interval64) -> Interval64 {
    scalar(range[0]) + (scalar(range[1]) - scalar(range[0])) * alpha
}
/// 仅选择可逆坐标投影，复用原精确差/叉积；不构造或注入新比值。
pub(super) fn independent_directions(first: [[f32; 2]; 2], second: [[f32; 2]; 2]) -> bool {
    cross(&delta(first[0], first[1]), &delta(second[0], second[1])).sign() != 0
}

fn exact(value: f32) -> Exact {
    Exact::scalar(f64::from(value))
}
fn delta(a: [f32; 2], b: [f32; 2]) -> [Exact; 2] {
    core::array::from_fn(|i| Exact::difference(f64::from(b[i]), f64::from(a[i])))
}
fn cross(a: &[Exact; 2], b: &[Exact; 2]) -> Exact {
    a[0].mul(&b[1]).sub(&a[1].mul(&b[0]))
}
pub(super) fn ratio(
    first: [[f32; 2]; 2],
    second: [[f32; 2]; 2],
    hit: CertifiedLinePoint,
) -> Result<(Exact, Exact), LineIncidenceError> {
    let ab = delta(first[0], first[1]);
    let cd = delta(second[0], second[1]);
    let denominator = cross(&ab, &cd);
    if denominator.sign() != 0 {
        return Ok((cross(&delta(first[0], second[0]), &cd), denominator));
    }
    // 唯一共线交点/Overlap边界端点必是某个原端点；
    // 原incidence已证明共线与两闭线段归属，二者共用该差商，不开放任意点注入。
    let p = [first[0], first[1], second[0], second[1]]
        .into_iter()
        .find(|p| hit.point == p.map(scalar))
        .ok_or(LineIncidenceError::Uncertain)?;
    let i = usize::from(first[0][0] == first[1][0]);
    Ok((
        Exact::difference(f64::from(p[i]), f64::from(first[0][i])),
        ab[i].clone(),
    ))
}

#[cfg(test)]
mod tests;
