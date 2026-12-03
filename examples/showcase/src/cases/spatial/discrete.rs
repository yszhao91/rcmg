use super::input;
use crate::model::{Label, Output, array64, count, line, number};
use rcmg_scalar::Interval64;
use rcmg_spatial::{
    EventTime, IntervalTree, KineticEventCalendar, MortonQuantizer3, SweepAndPruneIndex,
    order_points_by_morton,
};
use serde_json::{Value, json};

pub fn sweep(v: &Value) -> Result<Output, String> {
    let mut entries = input::boxes(v)?;
    let mut tree = SweepAndPruneIndex::build(entries.clone(), Default::default())
        .map_err(|e| format!("{e:?}"))?;
    let before: Vec<_> = tree.query_pairs().iter().map(|(a, b)| [**a, **b]).collect();
    let moved = input::aabb(&array64(v, "move_first", 6)?)?;
    tree.update(&0, moved).map_err(|e| format!("{e:?}"))?;
    let after_move: Vec<_> = tree.query_pairs().iter().map(|(a, b)| [**a, **b]).collect();
    let last = entries.len() - 1;
    tree.remove(&last);
    let after_remove: Vec<_> = tree.query_pairs().iter().map(|(a, b)| [**a, **b]).collect();
    entries[0].1 = moved;
    entries.pop();
    let paths = entries
        .iter()
        .flat_map(|(_, b)| input::box_lines(*b, "#285ed0"))
        .collect();
    Ok(Output::mesh(
        json!({"initial_pairs":before,"after_move":after_move,"after_remove_last":after_remove,"scope":"AABB broad phase; exact shape narrow phase still required"}),
        vec![],
        paths,
    ))
}
pub fn morton(v: &Value) -> Result<Output, String> {
    let rows = input::rows(v, "points", 3)?;
    let bounds = input::aabb(&array64(v, "bounds", 6)?)?;
    let depth = count(v, "depth", 1, 21)? as u8;
    let q = MortonQuantizer3::new(bounds, depth).map_err(|e| format!("{e:?}"))?;
    let points: Vec<_> = rows.iter().map(|p| input::point(p)).collect();
    let ordered = order_points_by_morton(&q, points.iter().enumerate().map(|(id, p)| (id, *p)))
        .map_err(|e| format!("{e:?}"))?;
    let mut labels = vec![];
    let mut values = vec![];
    let mut path = vec![];
    for (rank, e) in ordered.iter().enumerate() {
        let p = crate::model::xyz(points[e.id]);
        let decoded = e.code.decode();
        labels.push(Label {
            point: p,
            text: format!("{}: #{}", e.id, rank),
        });
        path.push(p);
        // 63位整数使用十进制文本传出，不能经JS Number静默损失低位。
        values.push(json!({"id":e.id,"code_u64":e.code.value().to_string(),"decoded":[decoded.x,decoded.y,decoded.z]}));
    }
    let mut lines = input::box_lines(bounds, "#7b8296");
    lines.push(line(path, "#00a878"));
    Ok(Output::mesh(
        json!({"order":values,"depth":depth,"outside_bounds":"clamped by original quantizer"}),
        vec![],
        lines,
    )
    .with_labels(labels))
}
pub fn interval(v: &Value) -> Result<Output, String> {
    let rows = input::rows(v, "intervals", 2)?;
    let entries: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(id, p)| {
            Interval64::new(p[0], p[1])
                .map(|i| (id, i))
                .map_err(|e| format!("{e:?}"))
        })
        .collect::<Result<_, _>>()?;
    let tree = IntervalTree::build(entries).map_err(|e| format!("{e:?}"))?;
    let parameter = number(v, "parameter", -1e6, 1e6)?;
    let q = array64(v, "query", 2)?;
    let domain = Interval64::new(q[0], q[1]).map_err(|e| format!("{e:?}"))?;
    let contains = input::ids(tree.query_parameter(parameter));
    let overlap = input::ids(tree.query_interval(domain));
    let mut lines = vec![];
    let mut labels = vec![];
    for (id, p) in rows.iter().enumerate() {
        lines.push(line(
            vec![[p[0], id as f64, 0.], [p[1], id as f64, 0.]],
            if overlap.contains(&id) {
                "#00a878"
            } else {
                "#728097"
            },
        ));
        labels.push(Label {
            point: [p[0], id as f64, 0.],
            text: id.to_string(),
        });
    }
    lines.push(line(
        vec![[parameter, -1., 0.], [parameter, rows.len() as f64, 0.]],
        "#e38a16",
    ));
    Ok(Output::plot(json!({"point_hits":contains,"overlap_hits":overlap,"nodes":tree.node_count(),"endpoint_contract":"closed intervals"}),lines).with_labels(labels))
}
pub fn events(v: &Value) -> Result<Output, String> {
    let rows = input::rows(v, "events", 2)?;
    let mut queue = KineticEventCalendar::new();
    for (id, p) in rows.iter().enumerate() {
        queue
            .schedule(
                id,
                EventTime::new(p[0]).map_err(|e| format!("{e:?}"))?,
                p[1],
            )
            .map_err(|e| format!("{e:?}"))?;
    }
    let moved = count(v, "reschedule_id", 0, rows.len() - 1)?;
    let time = EventTime::new(number(v, "new_time", -1e6, 1e6)?).map_err(|e| format!("{e:?}"))?;
    queue
        .reschedule(&moved, time)
        .map_err(|e| format!("{e:?}"))?;
    let cancelled = count(v, "cancel_id", 0, rows.len() - 1)?;
    queue.cancel(&cancelled);
    let cutoff = EventTime::new(number(v, "cutoff", -1e6, 1e6)?).map_err(|e| format!("{e:?}"))?;
    let due = queue.drain_through(cutoff);
    let next = queue
        .peek_next()
        .map(|(id, time, payload)| json!({"id":id,"time":time.value(),"payload":payload}));
    // 显示事件时间，不把载荷误用作第三维坐标；即使没有到期事件也保留截止线。
    let mut lines: Vec<_> = due
        .iter()
        .map(|(id, t, _)| {
            line(
                vec![
                    [t.value(), *id as f64, 0.],
                    [t.value(), *id as f64 + 0.4, 0.],
                ],
                "#00a878",
            )
        })
        .collect();
    lines.push(line(
        vec![
            [cutoff.value(), -1., 0.],
            [cutoff.value(), rows.len() as f64, 0.],
        ],
        "#e38a16",
    ));
    let labels = due
        .iter()
        .map(|(id, t, p)| Label {
            point: [t.value(), *id as f64, 0.],
            text: format!("{id}: {p}"),
        })
        .collect();
    Ok(Output::plot(
        json!({"due":due.iter().map(|(id,t,p)|json!({"id":id,"time":t.value(),"payload":p})).collect::<Vec<_>>(),"next":next,"remaining":queue.len(),"order_contract":"time, then original schedule sequence; reschedule appends a new sequence"}),
        lines,
    ).with_labels(labels))
}
