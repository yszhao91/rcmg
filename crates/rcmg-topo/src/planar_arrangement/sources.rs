//! 一个几何atom的来源出现；默认单来源借原half，重叠只在稀疏侧表存完整来源。
use super::types::PlanarArrangement;
use core::slice;

/// 相对canonical half方向的一条来源裁剪区间；不属于作者/BRep持久数据。
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarSourceSpan<I> {
    /// 原稳定来源ID。
    pub source_id: I,
    /// 沿canonical half起点的原曲线参数。
    pub parameter_start: f32,
    /// 沿canonical half终点的原曲线参数。
    pub parameter_end: f32,
}
/// 相对请求half方向的借用来源；不克隆来源ID或创建临时Vec。
#[derive(Debug, PartialEq)]
pub struct PlanarSourceSpanRef<'a, I> {
    /// 原稳定来源ID。
    pub source_id: &'a I,
    /// 请求half起点的该来源参数。
    pub parameter_start: f32,
    /// 请求half终点的该来源参数。
    pub parameter_end: f32,
}
impl<I> Copy for PlanarSourceSpanRef<'_, I> {}
impl<I> Clone for PlanarSourceSpanRef<'_, I> {
    fn clone(&self) -> Self {
        *self
    }
}

enum Sources<'a, I> {
    Single(Option<PlanarSourceSpanRef<'a, I>>),
    Shared {
        rows: slice::Iter<'a, PlanarSourceSpan<I>>,
        reverse: bool,
    },
}
/// 可重复从同一不可变Graph取得的借用迭代器；顺序为来源ID升序。
pub struct PlanarAtomSources<'a, I> {
    inner: Sources<'a, I>,
}
impl<'a, I> Iterator for PlanarAtomSources<'a, I> {
    type Item = PlanarSourceSpanRef<'a, I>;
    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.inner {
            Sources::Single(value) => value.take(),
            Sources::Shared { rows, reverse } => rows.next().map(|row| {
                let (start, end) = if *reverse {
                    (row.parameter_end, row.parameter_start)
                } else {
                    (row.parameter_start, row.parameter_end)
                };
                PlanarSourceSpanRef {
                    source_id: &row.source_id,
                    parameter_start: start,
                    parameter_end: end,
                }
            }),
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.len();
        (n, Some(n))
    }
}
impl<I> ExactSizeIterator for PlanarAtomSources<'_, I> {
    fn len(&self) -> usize {
        match &self.inner {
            Sources::Single(value) => usize::from(value.is_some()),
            Sources::Shared { rows, .. } => rows.len(),
        }
    }
}
impl<I: Ord> PlanarArrangement<I> {
    /// 借给定half全部来源。无共享仍Some(single)；无效half/twin或侧表才None。
    /// 不检查未被本次消费的其它图区域，也不赋予领域原生参数或作者身份资格。
    pub fn atom_sources(&self, half: usize) -> Option<PlanarAtomSources<'_, I>> {
        let edge = self.half_edges.get(half)?;
        let twin = self.half_edges.get(edge.twin)?;
        if twin.twin != half
            || twin.origin != edge.target
            || twin.target != edge.origin
            || twin.source_id != edge.source_id
            || twin.parameter_start != edge.parameter_end
            || twin.parameter_end != edge.parameter_start
            || !finite_span(edge.parameter_start, edge.parameter_end)
        {
            return None;
        }
        let key = half.min(edge.twin);
        // 同一pair的非canonical键无资格；不能静默忽略损坏侧表并冒充单来源。
        if self.shared_source_spans.contains_key(&half.max(edge.twin)) {
            return None;
        }
        let Some(rows) = self.shared_source_spans.get(&key) else {
            return Some(PlanarAtomSources {
                inner: Sources::Single(Some(PlanarSourceSpanRef {
                    source_id: &edge.source_id,
                    parameter_start: edge.parameter_start,
                    parameter_end: edge.parameter_end,
                })),
            });
        };
        let canonical = &self.half_edges[key];
        let first = rows.first()?;
        if rows.len() < 2
            || first.source_id != canonical.source_id
            || first.parameter_start != canonical.parameter_start
            || first.parameter_end != canonical.parameter_end
            || rows.iter().any(|row| {
                !finite_span(row.parameter_start, row.parameter_end)
                    || !(0.0..=1.0).contains(&row.parameter_start)
                    || !(0.0..=1.0).contains(&row.parameter_end)
            })
            || rows
                .windows(2)
                .any(|pair| pair[0].source_id >= pair[1].source_id)
        {
            return None;
        }
        Some(PlanarAtomSources {
            inner: Sources::Shared {
                rows: rows.iter(),
                reverse: half != key,
            },
        })
    }
}
fn finite_span(start: f32, end: f32) -> bool {
    start.is_finite() && end.is_finite() && start != end
}
