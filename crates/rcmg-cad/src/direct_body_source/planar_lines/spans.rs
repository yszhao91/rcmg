//! 原证书的全来源0..1覆盖、连续端口和native顺序；两个CAD消费者只提供长度政策。
use super::*;
pub(in crate::direct_body_source) type Span = (f32, f32, usize, usize);
pub(in crate::direct_body_source) struct Spans {
    pub rows: BTreeMap<usize, Vec<Span>>,
    pub cuts: BTreeMap<usize, Vec<(f32, usize)>>,
    pub endpoints: BTreeMap<usize, [usize; 2]>,
}
pub(in crate::direct_body_source) fn build<P: Projection>(
    projection: &P,
    graph: &PlanarArrangement<usize>,
    curves: &BTreeMap<usize, [[f32; 2]; 2]>,
    parameters: &BTreeMap<(usize, usize), f32>,
    points: &[XYZ<f32>],
    budget: Budget,
    certify_length: impl Fn([XYZ<f32>; 2]) -> Result<(), Error>,
) -> Result<Spans, Error> {
    let mut spans = BTreeMap::<usize, Vec<Span>>::new();
    let mut span_count = 0usize;
    for (at, half) in graph.half_edges.iter().enumerate() {
        if at >= half.twin {
            continue;
        }
        for source in graph.atom_sources(at).ok_or(Error::UncertifiedJunction)? {
            span_count = span_count.checked_add(1).ok_or(Error::Budget)?;
            if span_count
                > budget
                    .max_arrangement_half_edges
                    .min(budget.max_source_elements)
            {
                return Err(Error::Budget);
            }
            let endpoints = [
                (source.parameter_start, half.origin),
                (source.parameter_end, half.target),
            ];
            for (alpha, node) in endpoints {
                if !alpha.is_finite()
                    || !(0.0..=1.0).contains(&alpha)
                    || !parameters.contains_key(&(*source.source_id, node))
                {
                    return Err(Error::UncertifiedJunction);
                }
            }
            let mut row = (
                endpoints[0].0,
                endpoints[1].0,
                endpoints[0].1,
                endpoints[1].1,
            );
            if row.0 > row.1 {
                row = (row.1, row.0, row.3, row.2);
            }
            if row.0 == row.1 {
                return Err(Error::UnsupportedIntersection);
            }
            // 原证书已证明端口/native残差；每个来源都保全正段，不能仅消费代表。
            certify_length([points[row.2], points[row.3]])?;
            spans.entry(*source.source_id).or_default().push(row);
        }
    }
    if spans.len() != curves.len() {
        return Err(Error::UnsupportedIntersection);
    }
    let mut cuts = BTreeMap::new();
    let mut endpoints = BTreeMap::new();
    for (id, rows) in &mut spans {
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        if rows.first().is_none_or(|row| row.0 != 0.0)
            || rows.last().is_none_or(|row| row.1 != 1.0)
            || rows
                .windows(2)
                .any(|pair| pair[0].1 != pair[1].0 || pair[0].3 != pair[1].2)
        {
            return Err(Error::UnsupportedIntersection);
        }
        endpoints.insert(*id, [rows[0].2, rows[rows.len() - 1].3]);
        let internal = rows
            .iter()
            .take(rows.len() - 1)
            .map(|row| {
                parameters
                    .get(&(*id, row.3))
                    .copied()
                    .map(|parameter| (parameter, row.3))
                    .ok_or(Error::UncertifiedJunction)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let range = projection.line(*id)?.range;
        let increasing = range[0] < range[1];
        if internal.windows(2).any(|rows| {
            if increasing {
                rows[0].0 >= rows[1].0
            } else {
                rows[0].0 <= rows[1].0
            }
        }) {
            return Err(Error::UncertifiedJunction);
        }
        if !internal.is_empty() {
            cuts.insert(*id, internal);
        }
    }
    Ok(Spans {
        rows: spans,
        cuts,
        endpoints,
    })
}
