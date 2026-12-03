use super::input;
use crate::model::{Label, Output, array64, count, line, number};
use rcmg_core::XYZ;
use rcmg_spatial::{EuclideanMetric, KDTree, KdEntry, VpMetric, VpTree};
use serde_json::{Value, json};

struct Euclidean64;
impl VpMetric<XYZ<f64>> for Euclidean64 {
    fn distance(&self, a: &XYZ<f64>, b: &XYZ<f64>) -> f64 {
        // 策略只投影到原XYZ距离计算，不另造近邻内核。
        (*a - *b).length()
    }
}
pub fn run(id: &str, v: &Value) -> Result<Output, String> {
    let rows = input::rows(v, "points", 3)?;
    let target = array64(v, "target", 3)?;
    let radius = number(v, "radius", 0., 1e3)?;
    let k = count(v, "k", 1, 32)?;
    let highlights;
    let summary = if id == "spatial-kd" {
        let points: Vec<_> = rows.iter().map(|row| input::point(row)).collect();
        let mut tree = KDTree::from_entries(
            points
                .iter()
                .enumerate()
                .map(|(i, p)| KdEntry::new(*p, i))
                .collect(),
        )
        .map_err(|e| format!("{e:?}"))?;
        let target = input::point(&target);
        let nearest = tree
            .nearest_by(&target, &EuclideanMetric)
            .map(|(_, id, d)| json!({"id":id,"distance_squared":d}));
        let near: Vec<_> = tree
            .k_nearest(&target, k)
            .iter()
            .map(|(_, id, d)| json!({"id":id,"distance_squared":d}))
            .collect();
        highlights = tree
            .radius_search(&target, radius as f32)
            .iter()
            .map(|(_, id, _)| **id)
            .collect::<Vec<_>>();
        tree.try_insert(target, points.len())
            .map_err(|e| format!("{e:?}"))?;
        tree.rebalance();
        let inserted = tree
            .nearest_by(&target, &EuclideanMetric)
            .map(|(_, id, d)| json!({"id":id,"distance_squared":d}));
        json!({"coordinate_type":"f32","nearest":nearest,"k_nearest":near,"within_radius":highlights,"after_insert_and_rebalance":inserted})
    } else {
        let points: Vec<_> = rows.iter().map(|p| XYZ::new(p[0], p[1], p[2])).collect();
        let target = XYZ::new(target[0], target[1], target[2]);
        let tree = VpTree::build(
            points.into_iter().enumerate().map(|(i, p)| (i as u64, p)),
            Euclidean64,
        )
        .map_err(|e| format!("{e:?}"))?;
        let nearest = tree
            .nearest(&target)
            .map_err(|e| format!("{e:?}"))?
            .map(|hit| json!({"id":hit.id,"distance":hit.distance}));
        let near: Vec<_> = tree
            .k_nearest(&target, k)
            .map_err(|e| format!("{e:?}"))?
            .iter()
            .map(|hit| json!({"id":hit.id,"distance":hit.distance}))
            .collect();
        highlights = tree
            .within_radius(&target, radius)
            .map_err(|e| format!("{e:?}"))?
            .iter()
            .map(|hit| hit.id as usize)
            .collect::<Vec<_>>();
        json!({"coordinate_type":"f64","nearest":nearest,"k_nearest":near,"within_radius":highlights,"update_contract":"immutable build"})
    };
    let mut paths = vec![];
    let mut labels = vec![];
    for (i, row) in rows.iter().enumerate() {
        let p = [row[0], row[1], row[2]];
        paths.extend(input::marker(
            p,
            if highlights.contains(&i) {
                "#00a878"
            } else {
                "#728097"
            },
        ));
        labels.push(Label {
            point: p,
            text: i.to_string(),
        });
        if highlights.contains(&i) {
            paths.push(line(vec![[target[0], target[1], target[2]], p], "#00a878"));
        }
    }
    paths.extend(input::marker([target[0], target[1], target[2]], "#e38a16"));
    Ok(Output::mesh(summary, vec![], paths).with_labels(labels))
}
