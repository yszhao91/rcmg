//! 原split出现的认证node消费者；RN排序、相邻精确参数认证，不作点云聚类。
use super::super::{
    intersections::{EventRef, PlanarIntersectionRecords, SplitOccurrence},
    types::{PlanarArrangementCurve, PlanarCurveInput, PlanarNode},
};
use super::{PlanarConnectionError as Error, PlanarConnectionPolicy, groups::Groups, project};
use alloc::{collections::BTreeMap, format, vec::Vec};
use core::cmp::Ordering;
use rcmg_geometry::line_incidence::ExactLineParameter;

pub(in crate::planar_arrangement) struct ConnectionPlan {
    pub nodes: Vec<PlanarNode>,
    pub bounds: Vec<[rcmg_scalar::Interval64; 2]>,
    pub ports: Vec<Vec<(f32, usize)>>,
}
enum Parameter<'a> {
    Start,
    End,
    Event(&'a ExactLineParameter),
}
impl Parameter<'_> {
    fn compare(&self, other: &Self) -> Ordering {
        use Parameter::*;
        match (self, other) {
            (Start, Start) | (End, End) => Ordering::Equal,
            (Start, End) => Ordering::Less,
            (End, Start) => Ordering::Greater,
            (Event(a), Event(b)) => a.compare(b),
            (Event(a), Start) => a.compare_endpoint(false),
            (Event(a), End) => a.compare_endpoint(true),
            (Start, Event(b)) => b.compare_endpoint(false).reverse(),
            (End, Event(b)) => b.compare_endpoint(true).reverse(),
        }
    }
}
struct Port<'a> {
    stored: f32,
    exact: Parameter<'a>,
    group: usize,
}

pub(in crate::planar_arrangement) fn prepare<I, C, P>(
    inputs: &[PlanarCurveInput<I, C>],
    records: &PlanarIntersectionRecords<I>,
    occurrences: &[Vec<SplitOccurrence<'_, I>>],
    policy: &P,
) -> Result<Option<ConnectionPlan>, Error>
where
    I: Clone + Ord,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    if !P::CERTIFIED_LINES {
        return Ok(None);
    }
    let count = occurrences
        .iter()
        .try_fold(0_usize, |n, row| n.checked_add(row.len()))
        .ok_or(Error::Uncertified)?;
    if count > policy.max_ports() {
        return Err(Error::Uncertified);
    }
    let mut groups = Groups::new(policy.max_ports());
    let mut keys = BTreeMap::new();
    let mut events = BTreeMap::new();
    let mut rows = Vec::new();
    for (input, raw) in inputs.iter().zip(occurrences) {
        let line = project(input, policy)?;
        let mut ends = [0; 2];
        for (side, end) in ends.iter_mut().enumerate() {
            *end = groups.push(
                line.points[side],
                line.points[side].map(|v| {
                    rcmg_scalar::Interval64::point(f64::from(v)).expect("project已证有限f32")
                }),
                line.endpoint_keys[side].clone(),
            )?;
            if let Some(key) = &line.endpoint_keys[side] {
                if let Some(previous) = keys.get(key) {
                    groups.join(*previous, *end)?;
                } else {
                    keys.insert(key.clone(), *end);
                }
            }
        }
        let mut ports = Vec::new();
        for occurrence in raw {
            let (exact, group) = match occurrence {
                SplitOccurrence::DomainStart(_) => (Parameter::Start, ends[0]),
                SplitOccurrence::DomainEnd(_) => (Parameter::End, ends[1]),
                SplitOccurrence::Intersection {
                    event: EventRef::Pair { sources, hit, slot },
                    side,
                } => {
                    let hits = records.pair_hits.get(*sources).ok_or(Error::Uncertified)?;
                    let expected = if records.overlap_evidence.contains_key(*sources) {
                        2
                    } else {
                        1
                    };
                    if hits.len() != expected
                        || hits
                            .get(*slot)
                            .is_none_or(|original| !core::ptr::eq(original, *hit))
                        || event_source(sources, *side)? != &input.source_id
                    {
                        return Err(Error::Uncertified);
                    }
                    let evidence = records.evidence(sources, *slot).ok_or(Error::Uncertified)?;
                    let event_key = (*sources, *slot);
                    let group = if let Some(group) = events.get(&event_key) {
                        *group
                    } else {
                        let group = groups.push(hit.point, evidence.point_bounds, None)?;
                        events.insert(event_key, group);
                        group
                    };
                    (Parameter::Event(&evidence.parameters[*side]), group)
                }
                _ => return Err(Error::Uncertified),
            };
            let stored = occurrence.parameter_for(&input.source_id);
            if !stored.is_finite() || !(0.0..=1.0).contains(&stored) {
                return Err(Error::Uncertified);
            }
            ports.push(Port {
                stored: if stored == 0. { 0. } else { stored },
                exact,
                group,
            });
        }
        // 原f32排序只作单调RN分桶；所有exact组仍逐相邻消费缓存证书认证。
        ports.sort_by(|a, b| a.stored.total_cmp(&b.stored));
        for pair in ports.windows(2) {
            match pair[0].exact.compare(&pair[1].exact) {
                Ordering::Equal if pair[0].stored == pair[1].stored => {
                    groups.join(pair[0].group, pair[1].group)?
                }
                Ordering::Less if pair[0].stored < pair[1].stored => {}
                _ => return Err(Error::Uncertified),
            }
        }
        rows.push(ports);
    }
    let mut nodes = Vec::new();
    let mut bounds = Vec::new();
    let mut node_by_root = BTreeMap::new();
    let mut point_by_root = BTreeMap::new();
    for at in 0..groups.rows.len() {
        let root = groups.root(at)?;
        if node_by_root.contains_key(&root) {
            continue;
        }
        let point = groups.rows[root].point;
        let bits = point.map(|v| if v == 0. { 0 } else { v.to_bits() });
        // 不同获证事件若同UV表示，不能以坐标焊点制造相同嵌入。
        if point_by_root.insert(bits, root).is_some() {
            return Err(Error::Uncertified);
        }
        let index = nodes.len();
        node_by_root.insert(root, index);
        bounds.push(groups.rows[root].bounds);
        nodes.push(PlanarNode {
            id: format!("node_exact_{index}"),
            point,
            outgoing: Vec::new(),
        });
    }
    let ports = rows
        .into_iter()
        .map(|ports| {
            let mut output = Vec::new();
            for port in ports {
                let node = node_by_root[&groups.root(port.group)?];
                if output
                    .last()
                    .is_none_or(|last| *last != (port.stored, node))
                {
                    output.push((port.stored, node));
                }
            }
            Ok(output)
        })
        .collect::<Result<_, Error>>()?;
    Ok(Some(ConnectionPlan {
        nodes,
        bounds,
        ports,
    }))
}
fn event_source<I>(sources: &(I, I), side: usize) -> Result<&I, Error> {
    match side {
        0 => Ok(&sources.0),
        1 => Ok(&sources.1),
        _ => Err(Error::Uncertified),
    }
}
