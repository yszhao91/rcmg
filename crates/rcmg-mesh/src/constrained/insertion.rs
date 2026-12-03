//! 原Spade插点的确定性调度：先按作者顺序准入，再粗到细分散插入。
//! 这不是BRIO/Hilbert或随机复杂度保证；不改点、约束、后端谓词与来源身份。
use super::{
    Cdt, ConstraintExclusion, ConstraintRoute, Node, PlanarConstraintError,
    PlanarConstraintWorkError,
};
use alloc::{collections::BTreeMap, vec::Vec};
use spade::{Point2, Triangulation, handles::FixedVertexHandle};

type PreparedPoints = ConstraintRoute<(Cdt, Vec<FixedVertexHandle>)>;

/// 验证仍逐点计费；实际insert另有停止检查，新增工作不退款也不重置调用方账本。
pub(super) fn prepare<E>(
    points: &[[f64; 2]],
    polygon_route: bool,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<PreparedPoints, PlanarConstraintWorkError<E>> {
    use PlanarConstraintError as Error;
    if points.len() > u32::MAX as usize {
        return Err(Error::Capacity.into());
    }
    if points.is_empty() {
        return Err(Error::InvalidVertex.into());
    }
    if let ConstraintRoute::NotApplicable(reason) = validate(points, polygon_route, work)? {
        return Ok(ConstraintRoute::NotApplicable(reason));
    }
    // 来源句柄表是唯一映射，不要求Spade内部编号与作者输入顺序相同。
    work(points.len()).map_err(PlanarConstraintWorkError::Stopped)?;
    let mut handles = Vec::new();
    handles
        .try_reserve_exact(points.len())
        .map_err(|_| Error::Allocation)?;
    let mut mesh = Cdt::new();
    let first = insert(&mut mesh, 0, points[0], work)?;
    // source 0最先插入；其有效句柄仅作未发布的占位，后续每个source恰好覆盖一次。
    handles.resize(points.len(), first);
    for source in order(points.len()).skip(1) {
        handles[source] = insert(&mut mesh, source, points[source], work)?;
    }
    Ok(ConstraintRoute::Ready((mesh, handles)))
}

fn validate<E>(
    points: &[[f64; 2]],
    polygon_route: bool,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<ConstraintRoute<()>, PlanarConstraintWorkError<E>> {
    use PlanarConstraintError as Error;
    let mut identities = BTreeMap::new();
    for (source, point) in points.iter().enumerate() {
        work(1).map_err(PlanarConstraintWorkError::Stopped)?;
        // 保原逐点首错顺序：非有限、完全重复、Spade数值范围；严格入口同样检查范围。
        if point.iter().any(|v| !v.is_finite()) {
            return Err(Error::InvalidVertex.into());
        }
        let identity = point.map(|v| if v == 0.0 { 0 } else { v.to_bits() });
        if identities.insert(identity, source).is_some() {
            return if polygon_route {
                Ok(ConstraintRoute::NotApplicable(
                    ConstraintExclusion::RepeatedPoint,
                ))
            } else {
                Err(Error::DuplicateVertex.into())
            };
        }
        if point
            .iter()
            .any(|v| spade::validate_coordinate(*v).is_err())
        {
            return if polygon_route {
                Ok(ConstraintRoute::NotApplicable(
                    ConstraintExclusion::CoordinateRange,
                ))
            } else {
                Err(Error::InvalidVertex.into())
            };
        }
    }
    Ok(ConstraintRoute::Ready(()))
}

fn insert<E>(
    mesh: &mut Cdt,
    source: usize,
    point: [f64; 2],
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<FixedVertexHandle, PlanarConstraintWorkError<E>> {
    work(1).map_err(PlanarConstraintWorkError::Stopped)?;
    mesh.insert(Node {
        point: Point2::new(point[0], point[1]),
        source,
    })
    .map_err(|_| PlanarConstraintError::InvalidVertex.into())
}

/// 在最小2幂域枚举完整位反转置换再过滤空槽，非2幂N也恰好覆盖0..N。
/// 输入已限定u32数量，使用u64调度域，32位平台的u32::MAX也不溢出。
fn order(count: usize) -> impl Iterator<Item = usize> {
    let bits = u64::BITS - (count.saturating_sub(1) as u64).leading_zeros();
    let slots = if count == 0 { 0 } else { 1u64 << bits };
    (0..slots).filter_map(move |slot| {
        let source = if bits == 0 {
            0
        } else {
            slot.reverse_bits() >> (u64::BITS - bits)
        };
        (source < count as u64).then_some(source as usize)
    })
}

#[cfg(test)]
mod tests {
    use super::order;
    use alloc::vec::Vec;

    #[test]
    fn insertion_order_covers_non_power_of_two_sources_once() {
        for count in 0..=1025 {
            let mut actual = order(count).collect::<Vec<_>>();
            assert!(count == 0 || actual[0] == 0);
            actual.sort_unstable();
            assert_eq!(actual, (0..count).collect::<Vec<_>>());
        }
        assert_eq!(order(8).collect::<Vec<_>>(), [0, 4, 2, 6, 1, 5, 3, 7]);
        assert_eq!(order(5).collect::<Vec<_>>(), [0, 4, 2, 1, 3]);
    }

    #[test]
    fn insertion_order_handles_u32_capacity_without_platform_shift_overflow() {
        let count = u32::MAX as usize;
        let mut prefix = order(count).take(1024).collect::<Vec<_>>();
        assert_eq!(&prefix[..3], &[0, 1usize << 31, 1usize << 30]);
        assert!(prefix.iter().all(|&source| source < count));
        prefix.sort_unstable();
        prefix.dedup();
        assert_eq!(prefix.len(), 1024);
    }
}
